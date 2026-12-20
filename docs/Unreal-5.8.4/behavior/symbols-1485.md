# Записи 1484001–1485000

[По модулям](README.md) · [Предыдущий том](symbols-1484.md) · [Следующий том](symbols-1486.md)

<a id="sym-1484001"></a>

## FRecastNavMeshGenerator::OnAreaAdded

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 806 · prototype

```
void FRecastNavMeshGenerator::OnAreaAdded(const UClass * AreaClass,int32 AreaID)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482294)

Комментарий исходника

```
update area data
```

<a id="sym-1484002"></a>

## FRecastNavMeshGenerator::OnAreaRemoved

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 807 · prototype

```
void FRecastNavMeshGenerator::OnAreaRemoved(const UClass * AreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482295)

<a id="sym-1484003"></a>

## FRecastNavMeshGenerator::GetWorld

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 810 · function

```
class:UWorld * FRecastNavMeshGenerator::GetWorld() const
```

Возвращает результат DestNavMesh->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает DestNavMesh->GetWorld()
```

<a id="sym-1484004"></a>

## FRecastNavMeshGenerator::GetConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 812 · function

```
const FRecastBuildConfig & FRecastNavMeshGenerator::GetConfig() const
```

Границы Ctags · строки 812–812

```
812 Возвращает Config
```

<a id="sym-1484005"></a>

## FRecastNavMeshGenerator::GetTileDebugSettings

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 814 · function

```
const FRecastNavMeshTileGenerationDebug & FRecastNavMeshGenerator::GetTileDebugSettings() const
```

Границы Ctags · строки 814–814

```
814 Возвращает DestNavMesh->TileGenerationDebug
```

<a id="sym-1484006"></a>

## FRecastNavMeshGenerator::GetInclusionBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 816 · function

```
const TNavStatArray<FBox> & FRecastNavMeshGenerator::GetInclusionBounds() const
```

Границы Ctags · строки 816–816

```
816 Возвращает InclusionBounds
```

<a id="sym-1484007"></a>

## FRecastNavMeshGenerator::GetRcNavMeshOrigin

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 818 · function

```
FVector FRecastNavMeshGenerator::GetRcNavMeshOrigin() const
```

AST · строки 818–818

```
818 Возвращает RcNavMeshOrigin
```

<a id="sym-1484008"></a>

## FRecastNavMeshGenerator::FindInclusionBoundEncapsulatingBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 822 · prototype

```
int32 FRecastNavMeshGenerator::FindInclusionBoundEncapsulatingBox(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482296)

Комментарий исходника

```
checks if any on InclusionBounds encapsulates given box.
@return index to first item in InclusionBounds that meets expectations
```

<a id="sym-1484009"></a>

## FRecastNavMeshGenerator::GetTotalBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 825 · function

```
FBox FRecastNavMeshGenerator::GetTotalBounds() const
```

AST · строки 825–825

```
825 Возвращает TotalNavBounds
```

<a id="sym-1484010"></a>

## FRecastNavMeshGenerator::GetAdditionalCachedData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 827 · function

```
const FRecastNavMeshCachedData & FRecastNavMeshGenerator::GetAdditionalCachedData() const
```

Границы Ctags · строки 827–827

```
827 Возвращает AdditionalCachedData
```

<a id="sym-1484011"></a>

## FRecastNavMeshGenerator::HasDirtyTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 829 · prototype

```
bool FRecastNavMeshGenerator::HasDirtyTiles() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482315)

<a id="sym-1484012"></a>

## FRecastNavMeshGenerator::HasDirtyTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 830 · prototype

```
bool FRecastNavMeshGenerator::HasDirtyTiles(const FBox & AreaBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482321)

<a id="sym-1484013"></a>

## FRecastNavMeshGenerator::GetDirtyTilesCount

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 831 · prototype

```
int32 FRecastNavMeshGenerator::GetDirtyTilesCount(const FBox & AreaBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482322)

<a id="sym-1484014"></a>

## FRecastNavMeshGenerator::GatherGeometryOnGameThread

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 833 · prototype

```
bool FRecastNavMeshGenerator::GatherGeometryOnGameThread() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482354)

<a id="sym-1484015"></a>

## FRecastNavMeshGenerator::IsTimeSliceRegenActive

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 834 · prototype

```
bool FRecastNavMeshGenerator::IsTimeSliceRegenActive() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482355)

<a id="sym-1484016"></a>

## FRecastNavMeshGenerator::GrowBoundingBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 836 · prototype

```
FBox FRecastNavMeshGenerator::GrowBoundingBox(const FBox & BBox,bool bIncludeAgentHeight) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482316)

<a id="sym-1484017"></a>

## FRecastNavMeshGenerator::ShouldGenerateGeometryForOctreeElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 839 · prototype

```
bool FRecastNavMeshGenerator::ShouldGenerateGeometryForOctreeElement(const FNavigationOctreeElement & Element,const FNavDataConfig & NavDataConfig) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482318)

Комментарий исходника

```
Returns if the provided Octree Element should generate geometry on the provided NavDataConfig. Can be used to extend the logic to decide what geometry is generated on what Navmesh
```

<a id="sym-1484018"></a>

## FRecastNavMeshGenerator::ExportNavigationData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 842 · prototype

```
void FRecastNavMeshGenerator::ExportNavigationData(const FString & FileName) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482362)

<a id="sym-1484019"></a>

## FRecastNavMeshGenerator::GrabDebugSnapshot

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 843 · prototype

```
void FRecastNavMeshGenerator::GrabDebugSnapshot(struct FVisualLogEntry * Snapshot,const FBox & BoundingBox,const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482358)

<a id="sym-1484020"></a>

## FRecastNavMeshGenerator::GetDebugGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 848 · prototype

```
void FRecastNavMeshGenerator::GetDebugGeometry(const FNavigationRelevantData & EncodedData,FNavDebugMeshData & DebugMeshData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482344)

Комментарий исходника

```
Converts data encoded in EncodedData.CollisionData to FNavDebugMeshData format
```

<a id="sym-1484021"></a>

## FRecastNavMeshGenerator::GetTimeSliceManager

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 851 · function

```
const FNavRegenTimeSliceManager * FRecastNavMeshGenerator::GetTimeSliceManager() const
```

AST · строки 851–851

```
851 Возвращает SyncTimeSlicedData.TimeSliceManager
```

<a id="sym-1484022"></a>

## FRecastNavMeshGenerator::SetNextTimeSliceRegenActive

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 853 · function

```
void FRecastNavMeshGenerator::SetNextTimeSliceRegenActive(bool bRegenState)
```

Выполняет присваивание SyncTimeSlicedData.bNextTimeSliceRegenActive из bRegenState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 853–853

```
853 Записывает в SyncTimeSlicedData.bNextTimeSliceRegenActive значение bRegenState
```

<a id="sym-1484023"></a>

## FRecastNavMeshGenerator::SetupTileConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 856 · prototype

```
void FRecastNavMeshGenerator::SetupTileConfig(const ENavigationDataResolution TileResolution,FRecastBuildConfig & OutConfig) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482277)

Комментарий исходника

```
Update the config according to the resolution
```

<a id="sym-1484024"></a>

## FRecastNavMeshGenerator::Init

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 861 · prototype

```
void FRecastNavMeshGenerator::Init()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482279)

Комментарий исходника

```
Performs initial setup of member variables so that generator is ready to
do its thing from this point on. Called just after construction by ARecastNavMesh
```

<a id="sym-1484025"></a>

## FRecastNavMeshGenerator::ConfigureBuildProperties

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 864 · prototype

```
void FRecastNavMeshGenerator::ConfigureBuildProperties(FRecastBuildConfig & OutConfig)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482278)

Комментарий исходника

```
Used to configure Config. Override to influence build properties
```

<a id="sym-1484026"></a>

## FRecastNavMeshGenerator::UpdateNavigationBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 867 · prototype

```
void FRecastNavMeshGenerator::UpdateNavigationBounds()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482280)

Комментарий исходника

```
Updates cached list of navigation bounds
```

<a id="sym-1484027"></a>

## FRecastNavMeshGenerator::SortPendingBuildTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 870 · prototype

```
void FRecastNavMeshGenerator::SortPendingBuildTiles()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482327)

Комментарий исходника

```
Sorts pending build tiles by proximity to player, so tiles closer to player will get generated first
```

<a id="sym-1484028"></a>

## FRecastNavMeshGenerator::GetSeedLocations

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 873 · prototype

```
void FRecastNavMeshGenerator::GetSeedLocations(UWorld & World,TArray<FVector2D> & OutSeedLocations) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482329)

Комментарий исходника

```
Get seed locations used for sorting pending build tiles. Tiles closer to these locations will be prioritized first.
```

<a id="sym-1484029"></a>

## FRecastNavMeshGenerator::ConstructTiledNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 876 · prototype

```
bool FRecastNavMeshGenerator::ConstructTiledNavMesh()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482281)

Комментарий исходника

```
Instantiates dtNavMesh and configures it for tiles generation. Returns false if failed
```

<a id="sym-1484030"></a>

## FRecastNavMeshGenerator::CalcNavMeshProperties

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 879 · prototype

```
void FRecastNavMeshGenerator::CalcNavMeshProperties(int32 & MaxTiles,int32 & MaxPolys)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482286)

Комментарий исходника

```
Determine bit masks for poly address
```

<a id="sym-1484031"></a>

## FRecastNavMeshGenerator::MarkDirtyTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 882 · prototype

```
void FRecastNavMeshGenerator::MarkDirtyTiles(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482324)

Комментарий исходника

```
Marks grid tiles affected by specified areas as dirty
```

<a id="sym-1484032"></a>

## FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByObject

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 885 · prototype

```
bool FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByObject(const UNavigationSystemV1 & NavSys,const FNavigationOctree & NavOctreeInstance,const UObject & SourceObject,const FNavDataConfig & NavDataConfig) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482325)

<a id="sym-1484033"></a>

## FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 892 · prototype

```
bool FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByElement(const UNavigationSystemV1 & NavSys,const FNavigationOctree & NavOctreeInstance,FNavigationElementHandle SourceElement,const FNavDataConfig & NavDataConfig) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482326)

Комментарий исходника

```
Returns if the provided FNavigationElement that requested a navmesh dirtying should dirty this Navmesh. Useful to avoid tiles regeneration from elements that are excluded from the provided NavDataConfig
```

<a id="sym-1484034"></a>

## FRecastNavMeshGenerator::MarkNavBoundsDirty

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 899 · prototype

```
bool FRecastNavMeshGenerator::MarkNavBoundsDirty()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482323)

Комментарий исходника

```
Marks all tiles overlapping with InclusionBounds dirty (via MarkDirtyTiles).
```

<a id="sym-1484035"></a>

## FRecastNavMeshGenerator::GetNumActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 902 · function

```
int32 FRecastNavMeshGenerator::GetNumActiveTiles() const
```

AST · строки 902–902

```
902 Возвращает NumActiveTiles
```

<a id="sym-1484036"></a>

## FRecastNavMeshGenerator::RemoveLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 904 · prototype

```
void FRecastNavMeshGenerator::RemoveLayers(const FIntPoint & Tile,TArray<FNavTileRef> & UpdatedTiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482332)

<a id="sym-1484037"></a>

## FRecastNavMeshGenerator::RemoveAllTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 905 · prototype

```
void FRecastNavMeshGenerator::RemoveAllTiles(TArray<FNavTileRef> & UpdatedTiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482331)

<a id="sym-1484038"></a>

## FRecastNavMeshGenerator::StoreCompressedTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 907 · prototype

```
void FRecastNavMeshGenerator::StoreCompressedTileCacheLayers(const FRecastTileGenerator & TileGenerator,int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482333)

<a id="sym-1484039"></a>

## FRecastNavMeshGenerator::StoreDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 910 · prototype

```
void FRecastNavMeshGenerator::StoreDebugData(const FRecastTileGenerator & TileGenerator,int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482334)

<a id="sym-1484040"></a>

## FRecastNavMeshGenerator::ProcessTileTasksAsyncAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 915 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksAsyncAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482335)

Комментарий исходника

```
Processes pending tile generation tasks Async
```

<a id="sym-1484041"></a>

## FRecastNavMeshGenerator::CreateTileGeneratorFromPendingElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 917 · prototype

```
TSharedRef<FRecastTileGenerator> FRecastNavMeshGenerator::CreateTileGeneratorFromPendingElement(FIntPoint & OutTileLocation,const int32 ForcedPendingTileIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482336)

<a id="sym-1484042"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 920 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482337)

Комментарий исходника

```
Processes pending tile generation tasks Sync with option for time slicing currently an experimental feature.
```

<a id="sym-1484043"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 921 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksSyncAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482342)

<a id="sym-1484044"></a>

## FRecastNavMeshGenerator::GetNextPendingDirtyTileToBuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 923 · prototype

```
int32 FRecastNavMeshGenerator::GetNextPendingDirtyTileToBuild() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482341)

<a id="sym-1484045"></a>

## FRecastNavMeshGenerator::ProcessTileTasksAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 926 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482343)

Комментарий исходника

```
Processes pending tile generation tasks
```

<a id="sym-1484046"></a>

## FRecastNavMeshGenerator::ResetTimeSlicedTileGeneratorSync

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 928 · prototype

```
void FRecastNavMeshGenerator::ResetTimeSlicedTileGeneratorSync()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482299)

<a id="sym-1484047"></a>

## FRecastNavMeshGenerator::AddGeneratedTilesTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 932 · prototype

```
ETimeSliceWorkResult FRecastNavMeshGenerator::AddGeneratedTilesTimeSliced(FRecastTileGenerator & TileGenerator,TArray<FNavTileRef> & OutResultTileRefs)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482312)

Комментарий исходника

```
Adds generated tiles to NavMesh, replacing old ones, uses time slicing returns Failed if any layer failed
```

<a id="sym-1484048"></a>

## FRecastNavMeshGenerator::AddGeneratedTilesAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 935 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::AddGeneratedTilesAndGetUpdatedTiles(FRecastTileGenerator & TileGenerator)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482313)

Комментарий исходника

```
Adds generated tiles to NavMesh, replacing old ones
```

<a id="sym-1484049"></a>

## FRecastNavMeshGenerator::RemoveTileLayersAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 939 · prototype

```
TArray<FNavTileRef> FRecastNavMeshGenerator::RemoveTileLayersAndGetUpdatedTiles(const int32 TileX,const int32 TileY,TMap<int32,dtPolyRef> * OldLayerTileIdMap=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482303)

Комментарий исходника

```
Removes all tiles at specified grid location and returns the updated FNavTileRef
```

<a id="sym-1484050"></a>

## FRecastNavMeshGenerator::RemoveTileLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 942 · prototype

```
void FRecastNavMeshGenerator::RemoveTileLayers(dtNavMesh * DetourMesh,const int32 TileX,const int32 TileY)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482304)

Комментарий исходника

```
Removes all tiles at specified grid location
```

<a id="sym-1484051"></a>

## FRecastNavMeshGenerator::RemoveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 944 · prototype

```
void FRecastNavMeshGenerator::RemoveTiles(const TArray<FIntPoint> & Tiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482300)

<a id="sym-1484052"></a>

## FRecastNavMeshGenerator::ReAddTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 946 · prototype

```
void FRecastNavMeshGenerator::ReAddTiles(const TArray<FNavMeshDirtyTileElement> & Tiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482301)

<a id="sym-1484053"></a>

## FRecastNavMeshGenerator::IsBuildingRestrictedToActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 948 · function

```
bool FRecastNavMeshGenerator::IsBuildingRestrictedToActiveTiles() const
```

AST · строки 948–948

```
948 Возвращает bRestrictBuildingToActiveTiles
```

<a id="sym-1484054"></a>

## FRecastNavMeshGenerator::IsInActiveSet

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 949 · prototype

```
bool FRecastNavMeshGenerator::IsInActiveSet(const FIntPoint & Tile) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482298)

<a id="sym-1484055"></a>

## FRecastNavMeshGenerator::SetMaxTileGeneratorTasks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 954 · function

```
void FRecastNavMeshGenerator::SetMaxTileGeneratorTasks(int32 NewLimit)
```

Выполняет присваивание MaxTileGeneratorTasks из NewLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 954–954

```
954 Записывает в MaxTileGeneratorTasks значение NewLimit
```

<a id="sym-1484056"></a>

## FRecastNavMeshGenerator::SetSortPendingTileMethod

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 956 · function

```
void FRecastNavMeshGenerator::SetSortPendingTileMethod(const ENavigationSortPendingTilesMethod InMethod)
```

Выполняет присваивание SortPendingTilesMethod из InMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 956–956

```
956 Записывает в SortPendingTilesMethod значение InMethod
```

<a id="sym-1484057"></a>

## FRecastNavMeshGenerator::CalcPolyRefBits

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 958 · prototype

```
void FRecastNavMeshGenerator::CalcPolyRefBits(ARecastNavMesh * NavMeshOwner,int32 & MaxTileBits,int32 & MaxPolyBits)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482282)

<a id="sym-1484058"></a>

## FRecastNavMeshGenerator::IsGeneratingLinks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 961 · prototype

```
bool FRecastNavMeshGenerator::IsGeneratingLinks() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482283)

Комментарий исходника

```
Returns true if bGenerateNavLinks is enabled and bAllowLinkGeneration is true.
```

<a id="sym-1484059"></a>

## FRecastNavMeshGenerator::ResolveGeneratedLinkAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 966 · prototype

```
void FRecastNavMeshGenerator::ResolveGeneratedLinkAreas(FRecastBuildConfig & OutConfig)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482284)

Комментарий исходника

```
Resolve area class from link generation config into recast areaIds and flags.
Must be called after AdditionalCachedData is constructed.
```

<a id="sym-1484060"></a>

## FRecastNavMeshGenerator::RestrictBuildingToActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 968 · prototype

```
void FRecastNavMeshGenerator::RestrictBuildingToActiveTiles(bool InRestrictBuildingToActiveTiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482297)

<a id="sym-1484061"></a>

## FRecastNavMeshGenerator::DiscardCurrentBuildingTasks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 971 · prototype

```
void FRecastNavMeshGenerator::DiscardCurrentBuildingTasks()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482314)

Комментарий исходника

```
Blocks until build for specified list of tiles is complete and discard results
```

<a id="sym-1484062"></a>

## FRecastNavMeshGenerator::CreateTileGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 973 · prototype

```
TSharedRef<FRecastTileGenerator> FRecastNavMeshGenerator::CreateTileGenerator(const FIntPoint & Coord,const TArray<FBox> & DirtyAreas,const double PendingTileCreationTime=0.)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482330)

<a id="sym-1484063"></a>

## FRecastNavMeshGenerator::ConstructTileGeneratorImpl

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 976 · function

```
TSharedRef<T> FRecastNavMeshGenerator::ConstructTileGeneratorImpl(const FIntPoint & Coord,const TArray<FBox> & DirtyAreas,const double PendingTileCreationTime)
```

AST · строки 976–981

```
978 Объявляет — TSharedRef<T> TileGenerator = MakeShareable(new T(*this, Coord, PendingTileCreationTime));
979 Вызывает TileGenerator->Setup(*this, DirtyAreas)
980 Возвращает TileGenerator
```

<a id="sym-1484064"></a>

## FRecastNavMeshGenerator::GrowDirtyBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 983 · prototype

```
FBox FRecastNavMeshGenerator::GrowDirtyBounds(const FBox & BBox,bool bIncludeAgentHeight) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482317)

<a id="sym-1484065"></a>

## FRecastNavMeshGenerator::LogMemUsed

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 988 · prototype

```
uint32 FRecastNavMeshGenerator::LogMemUsed() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482357)

Комментарий исходника

```
----------------------------------------------------------------------//
debug
----------------------------------------------------------------------//
```

<a id="sym-1484066"></a>

## FRecastNavMeshGenerator::IsAllowedToAddTileLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 990 · prototype

```
bool FRecastNavMeshGenerator::IsAllowedToAddTileLayers(const FIntPoint Tile) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482309)

<a id="sym-1484067"></a>

## FRecastNavMeshGenerator::AddGeneratedTileLayer

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 991 · prototype

```
void FRecastNavMeshGenerator::AddGeneratedTileLayer(int32 LayerIndex,FRecastTileGenerator & TileGenerator,const TMap<int32,dtPolyRef> & OldLayerTileIdMap,TArray<FNavTileRef> & OutResultTileRefs)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482306)

<a id="sym-1484068"></a>

## FRecastNavMeshGenerator::LogDirtyAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 1002 · prototype

```
void FRecastNavMeshGenerator::LogDirtyAreas(const UObject & OwnerNav,const TMap<FPendingTileElement,TArray<FNavigationDirtyAreaPerTileDebugInformation>> & DirtyAreasDebuggingInformation) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482310)

Комментарий исходника

```
Used internally, when LogNavigationDirtyArea is VeryVerbose, to log the number of tiles a dirty area is requesting.
```

<a id="sym-1484069"></a>

## FRecastNavMeshGenerator::FSyncTimeSlicedData::FSyncTimeSlicedData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 1081 · prototype

```
FRecastNavMeshGenerator::FSyncTimeSlicedData::FSyncTimeSlicedData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482305)

<a id="sym-1484070"></a>

## FRecastQueryFilter::FRecastQueryFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 19 · prototype

```
FRecastQueryFilter::FRecastQueryFilter(bool bIsVirtual=true)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481764)

<a id="sym-1484071"></a>

## FRecastQueryFilter::~FRecastQueryFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 20 · prototype

```
FRecastQueryFilter::~FRecastQueryFilter()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1484072"></a>

## FRecastQueryFilter::Reset

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 22 · prototype

```
void FRecastQueryFilter::Reset()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481767)

<a id="sym-1484073"></a>

## FRecastQueryFilter::SetAreaCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 24 · prototype

```
void FRecastQueryFilter::SetAreaCost(uint8 AreaType,float Cost)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481768)

<a id="sym-1484074"></a>

## FRecastQueryFilter::SetFixedAreaEnteringCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 25 · prototype

```
void FRecastQueryFilter::SetFixedAreaEnteringCost(uint8 AreaType,float Cost)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481769)

<a id="sym-1484075"></a>

## FRecastQueryFilter::SetExcludedArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 26 · prototype

```
void FRecastQueryFilter::SetExcludedArea(uint8 AreaType)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481770)

<a id="sym-1484076"></a>

## FRecastQueryFilter::SetAllAreaCosts

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 27 · prototype

```
void FRecastQueryFilter::SetAllAreaCosts(const float * CostArray,const int32 Count)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481771)

<a id="sym-1484077"></a>

## FRecastQueryFilter::GetAllAreaCosts

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 28 · prototype

```
void FRecastQueryFilter::GetAllAreaCosts(float * CostArray,float * FixedCostArray,const int32 Count) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481772)

<a id="sym-1484078"></a>

## FRecastQueryFilter::SetBacktrackingEnabled

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 29 · prototype

```
void FRecastQueryFilter::SetBacktrackingEnabled(const bool bBacktracking)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481773)

<a id="sym-1484079"></a>

## FRecastQueryFilter::IsBacktrackingEnabled

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 30 · prototype

```
bool FRecastQueryFilter::IsBacktrackingEnabled() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481775)

<a id="sym-1484080"></a>

## FRecastQueryFilter::GetHeuristicScale

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 31 · prototype

```
float FRecastQueryFilter::GetHeuristicScale() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481776)

<a id="sym-1484081"></a>

## FRecastQueryFilter::IsEqual

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 32 · prototype

```
bool FRecastQueryFilter::IsEqual(const INavigationQueryFilterInterface * Other) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481777)

<a id="sym-1484082"></a>

## FRecastQueryFilter::SetIncludeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 33 · prototype

```
void FRecastQueryFilter::SetIncludeFlags(uint16 Flags)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481778)

<a id="sym-1484083"></a>

## FRecastQueryFilter::GetIncludeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 34 · prototype

```
uint16 FRecastQueryFilter::GetIncludeFlags() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481779)

<a id="sym-1484084"></a>

## FRecastQueryFilter::SetExcludeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 35 · prototype

```
void FRecastQueryFilter::SetExcludeFlags(uint16 Flags)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481780)

<a id="sym-1484085"></a>

## FRecastQueryFilter::GetExcludeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 36 · prototype

```
uint16 FRecastQueryFilter::GetExcludeFlags() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481781)

<a id="sym-1484086"></a>

## FRecastQueryFilter::GetAdjustedEndLocation

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 37 · function

```
FVector FRecastQueryFilter::GetAdjustedEndLocation(const FVector & EndLocation) const
```

AST · строки 37–37

```
37 Возвращает EndLocation
```

<a id="sym-1484087"></a>

## FRecastQueryFilter::CreateCopy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 38 · prototype

```
INavigationQueryFilterInterface * FRecastQueryFilter::CreateCopy() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481765)

<a id="sym-1484088"></a>

## FRecastQueryFilter::GetAsDetourQueryFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 40 · function

```
const dtQueryFilter * FRecastQueryFilter::GetAsDetourQueryFilter() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 40–40

```
40 Возвращает this
```

<a id="sym-1484089"></a>

## FRecastQueryFilter::SetIsVirtual

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 44 · prototype

```
void FRecastQueryFilter::SetIsVirtual(bool bIsVirtual)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481766)

Комментарий исходника

```
Changes whether the filter will use virtual set of filtering functions (getVirtualCost and passVirtualFilter)
or the inlined ones (getInlineCost and passInlineFilter)
```

<a id="sym-1484090"></a>

## FRecastQueryFilter::SetShouldIgnoreClosedNodes

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 47 · prototype

```
void FRecastQueryFilter::SetShouldIgnoreClosedNodes(const bool bIgnoreClosed)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481774)

Комментарий исходника

```
Instruct filter whether it can reopen nodes already on closed list
```

<a id="sym-1484091"></a>

## FRecastSpeciaLinkFilter::FRecastSpeciaLinkFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 57 · function

```
FRecastSpeciaLinkFilter::FRecastSpeciaLinkFilter(UNavigationSystemV1 * NavSystem,const UObject * Owner)
```

AST · строки 57–57

```
57 Инициализирует — : NavSys(NavSystem), SearchOwner(Owner), CachedOwnerOb(nullptr)
57 Пустое тело функции.
```

<a id="sym-1484092"></a>

## FRecastSpeciaLinkFilter::isLinkAllowed

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 58 · prototype

```
bool FRecastSpeciaLinkFilter::isLinkAllowed(const uint64 UserId) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481782)

<a id="sym-1484093"></a>

## FRecastSpeciaLinkFilter::initialize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastQueryFilter.h, строка 59 · prototype

```
void FRecastSpeciaLinkFilter::initialize()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481783)

<a id="sym-1484094"></a>

## UNavModifierComponent::CalculateBounds

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 43 · prototype

```
void UNavModifierComponent::CalculateBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482376)

Комментарий исходника

```
Does the actual calculating and caching of the bounds when called by CalcAndCacheBounds
```

<a id="sym-1484095"></a>

## UNavModifierComponent::CalcAndCacheBounds

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 45 · prototype

```
void UNavModifierComponent::CalcAndCacheBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482377)

Комментарий исходника

```
@Note We might make this function non-virtual in the future in favor of child classes overriding CalculateBounds, see #jira UE-202451
```

<a id="sym-1484096"></a>

## UNavModifierComponent::GetNavigationData

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 46 · prototype

```
void UNavModifierComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482378)

<a id="sym-1484097"></a>

## UNavModifierComponent::SetAreaClass

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 49 · prototype

```
void UNavModifierComponent::SetAreaClass(TSubclassOf<UNavArea> NewAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482379)

<a id="sym-1484098"></a>

## UNavModifierComponent::SetAreaClassToReplace

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 51 · prototype

```
void UNavModifierComponent::SetAreaClassToReplace(TSubclassOf<UNavArea> NewAreaClassToReplace)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482380)

<a id="sym-1484099"></a>

## UNavModifierComponent::OnTransformUpdated

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 54 · prototype

```
void UNavModifierComponent::OnTransformUpdated(USceneComponent * RootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482381)

<a id="sym-1484100"></a>

## UNavModifierComponent::OnNavAreaRegistered

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 57 · prototype

```
void UNavModifierComponent::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482373)

<a id="sym-1484101"></a>

## UNavModifierComponent::OnNavAreaUnregistered

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 58 · prototype

```
void UNavModifierComponent::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482374)

<a id="sym-1484102"></a>

## UNavModifierComponent::OnRegister

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 62 · prototype

```
void UNavModifierComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482371)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1484103"></a>

## UNavModifierComponent::OnUnregister

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 63 · prototype

```
void UNavModifierComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482372)

<a id="sym-1484104"></a>

## UNavModifierComponent::PopulateComponentBounds

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 66 · prototype

```
void UNavModifierComponent::PopulateComponentBounds(FTransform InParentTransform,const UBodySetup & InBodySetup) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482375)

<a id="sym-1484105"></a>

## UNavModifierComponent::FRotatedBox::FRotatedBox

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 73 · function

```
UNavModifierComponent::FRotatedBox::FRotatedBox()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1484106"></a>

## UNavModifierComponent::FRotatedBox::FRotatedBox

Source/Runtime/NavigationSystem/Public/NavModifierComponent.h, строка 74 · function

```
UNavModifierComponent::FRotatedBox::FRotatedBox(const FBox & InBox,const FQuat & InQuat)
```

AST · строки 74–74

```
74 Инициализирует — : Box(InBox), Quat(InQuat)
74 Пустое тело функции.
```

<a id="sym-1484107"></a>

## ANavModifierVolume::ANavModifierVolume

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 49 · prototype

```
ANavModifierVolume::ANavModifierVolume(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482383)

<a id="sym-1484108"></a>

## ANavModifierVolume::SetAreaClass

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 52 · prototype

```
void ANavModifierVolume::SetAreaClass(TSubclassOf<UNavArea> NewAreaClass={})
```

[Разбор связанной реализации](symbols-1483.md#sym-1482394)

<a id="sym-1484109"></a>

## ANavModifierVolume::SetAreaClassToReplace

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 54 · prototype

```
void ANavModifierVolume::SetAreaClassToReplace(TSubclassOf<UNavArea> NewAreaClassToReplace={})
```

[Разбор связанной реализации](symbols-1483.md#sym-1482395)

<a id="sym-1484110"></a>

## ANavModifierVolume::GetAreaClass

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 56 · function

```
TSubclassOf<UNavArea> ANavModifierVolume::GetAreaClass() const
```

AST · строки 56–56

```
56 Возвращает AreaClass
```

<a id="sym-1484111"></a>

## ANavModifierVolume::GetAreaClassToReplace

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 57 · function

```
TSubclassOf<UNavArea> ANavModifierVolume::GetAreaClassToReplace() const
```

AST · строки 57–57

```
57 Возвращает AreaClassToReplace
```

<a id="sym-1484112"></a>

## ANavModifierVolume::GetNavigationData

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 59 · prototype

```
void ANavModifierVolume::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482392)

<a id="sym-1484113"></a>

## ANavModifierVolume::GetNavigationBounds

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 60 · prototype

```
FBox ANavModifierVolume::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482393)

<a id="sym-1484114"></a>

## ANavModifierVolume::RebuildNavigationData

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 61 · prototype

```
void ANavModifierVolume::RebuildNavigationData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482396)

<a id="sym-1484115"></a>

## ANavModifierVolume::PostEditUndo

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 64 · prototype

```
void ANavModifierVolume::PostEditUndo()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482397)

<a id="sym-1484116"></a>

## ANavModifierVolume::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 65 · prototype

```
void ANavModifierVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482398)

<a id="sym-1484117"></a>

## ANavModifierVolume::PostLoad

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 69 · prototype

```
void ANavModifierVolume::PostLoad()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482385)

<a id="sym-1484118"></a>

## ANavModifierVolume::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 70 · prototype

```
void ANavModifierVolume::PostInitProperties()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482384)

<a id="sym-1484119"></a>

## ANavModifierVolume::BeginDestroy

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 71 · prototype

```
void ANavModifierVolume::BeginDestroy()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482386)

<a id="sym-1484120"></a>

## ANavModifierVolume::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 74 · prototype

```
void ANavModifierVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482387)

<a id="sym-1484121"></a>

## ANavModifierVolume::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 75 · prototype

```
void ANavModifierVolume::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482389)

<a id="sym-1484122"></a>

## ANavModifierVolume::OnNavAreaRegistered

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 77 · prototype

```
void ANavModifierVolume::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482390)

<a id="sym-1484123"></a>

## ANavModifierVolume::OnNavAreaUnregistered

Source/Runtime/NavigationSystem/Public/NavModifierVolume.h, строка 78 · prototype

```
void ANavModifierVolume::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482391)

<a id="sym-1484124"></a>

## INavNodeInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/NavigationSystem/Public/NavNodeInterface.h, строка 17 · prototype

```
INavNodeInterface::GENERATED_IINTERFACE_BODY()
```

Явное объявление · строки 17–17

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484125"></a>

## UNavRelevantComponent::OnRegister

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 16 · prototype

```
void UNavRelevantComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482400)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1484126"></a>

## UNavRelevantComponent::OnUnregister

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 17 · prototype

```
void UNavRelevantComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482401)

<a id="sym-1484127"></a>

## UNavRelevantComponent::GetNavigationBounds

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 21 · prototype

```
FBox UNavRelevantComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482402)

Комментарий исходника

```
~ Begin INavRelevantInterface Interface
```

<a id="sym-1484128"></a>

## UNavRelevantComponent::IsNavigationRelevant

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 22 · prototype

```
bool UNavRelevantComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482403)

<a id="sym-1484129"></a>

## UNavRelevantComponent::UpdateNavigationBounds

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 23 · prototype

```
void UNavRelevantComponent::UpdateNavigationBounds()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482404)

<a id="sym-1484130"></a>

## UNavRelevantComponent::GetNavigationParent

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 24 · prototype

```
UObject * UNavRelevantComponent::GetNavigationParent() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482405)

<a id="sym-1484131"></a>

## UNavRelevantComponent::CalcAndCacheBounds

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 27 · prototype

```
void UNavRelevantComponent::CalcAndCacheBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482406)

<a id="sym-1484132"></a>

## UNavRelevantComponent::SetNavigationRelevancy

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 30 · prototype

```
void UNavRelevantComponent::SetNavigationRelevancy(bool bRelevant)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482408)

<a id="sym-1484133"></a>

## UNavRelevantComponent::ForceNavigationRelevancy

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 33 · prototype

```
void UNavRelevantComponent::ForceNavigationRelevancy(bool bForce)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482407)

Комментарий исходника

```
force relevancy and skip attaching navigation data to owner's root entry
```

<a id="sym-1484134"></a>

## UNavRelevantComponent::RefreshNavigationModifiers

Source/Runtime/NavigationSystem/Public/NavRelevantComponent.h, строка 36 · prototype

```
void UNavRelevantComponent::RefreshNavigationModifiers()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482409)

Комментарий исходника

```
force refresh in navigation octree
```

<a id="sym-1484135"></a>

## ANavSystemConfigOverride::ANavSystemConfigOverride

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 45 · prototype

```
ANavSystemConfigOverride::ANavSystemConfigOverride(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1483.md#sym-1482410)

<a id="sym-1484136"></a>

## ANavSystemConfigOverride::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 48 · prototype

```
void ANavSystemConfigOverride::PostInitProperties()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482414)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1484137"></a>

## ANavSystemConfigOverride::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 50 · prototype

```
void ANavSystemConfigOverride::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482421)

<a id="sym-1484138"></a>

## ANavSystemConfigOverride::BeginPlay

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 55 · prototype

```
void ANavSystemConfigOverride::BeginPlay()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482412)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1484139"></a>

## ANavSystemConfigOverride::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 57 · prototype

```
void ANavSystemConfigOverride::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482417)

<a id="sym-1484140"></a>

## ANavSystemConfigOverride::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 58 · prototype

```
void ANavSystemConfigOverride::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482418)

<a id="sym-1484141"></a>

## ANavSystemConfigOverride::ApplyChanges

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 65 · prototype

```
void ANavSystemConfigOverride::ApplyChanges()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482420)

Комментарий исходника

```
made an explicit function since rebuilding navigation system can be expensive
```

<a id="sym-1484142"></a>

## ANavSystemConfigOverride::OverrideNavSystem

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 72 · prototype

```
void ANavSystemConfigOverride::OverrideNavSystem()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482416)

Комментарий исходника

```
Creates a new navigation system and plugs it into the world. If there's a
nav system instance already in place it gets destroyed.
```

<a id="sym-1484143"></a>

## ANavSystemConfigOverride::AppendToNavSystem

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 76 · prototype

```
void ANavSystemConfigOverride::AppendToNavSystem(UNavigationSystemBase & PrevNavSys)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482415)

Комментарий исходника

```
Appends non-conflicting information (like supported agents) to a pre-existing 
nav system instance
```

<a id="sym-1484144"></a>

## ANavSystemConfigOverride::InitializeForWorld

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 80 · prototype

```
void ANavSystemConfigOverride::InitializeForWorld(UNavigationSystemBase * NewNavSys,UWorld * World,const FNavigationSystemRunMode RunMode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482419)

Комментарий исходника

```
Called only in the editor mode
```

<a id="sym-1484145"></a>

## ANavSystemConfigOverride::ApplyConfig

Source/Runtime/NavigationSystem/Public/NavSystemConfigOverride.h, строка 83 · prototype

```
void ANavSystemConfigOverride::ApplyConfig()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482413)

<a id="sym-1484146"></a>

## FSupportedAreaData::GENERATED_USTRUCT_BODY

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 31 · prototype

```
FSupportedAreaData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1484147"></a>

## FSupportedAreaData::FSupportedAreaData

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 42 · prototype

```
FSupportedAreaData::FSupportedAreaData(TSubclassOf<UNavArea> NavAreaClass={},int32 InAreaID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482428)

<a id="sym-1484148"></a>

## FNavPathRecalculationRequest::FNavPathRecalculationRequest

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 50 · function

```
FNavPathRecalculationRequest::FNavPathRecalculationRequest(const FNavPathSharedPtr & InPath,ENavPathUpdateType::Type InReason)
```

AST · строки 50–52

```
51 Инициализирует — : Path(InPath.ToSharedRef()), Reason(InReason)
52 Пустое тело функции.
```

<a id="sym-1484149"></a>

## FNavPathRecalculationRequest::operator ==

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 54 · function

```
bool FNavPathRecalculationRequest::operator ==(const FNavPathRecalculationRequest & Other) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Other.Path.

AST · строки 54–54

```
54 Возвращает Path == Other.Path
```

<a id="sym-1484150"></a>

## FPathFindingResult::FPathFindingResult

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 62 · function

```
FPathFindingResult::FPathFindingResult(ENavigationQueryResult::Type InResult=ENavigationQueryResult::Invalid)
```

AST · строки 62–63

```
62 Инициализирует — : Result(InResult)
63 Пустое тело функции.
```

<a id="sym-1484151"></a>

## FPathFindingResult::IsSuccessful

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 65 · function

```
bool FPathFindingResult::IsSuccessful() const
```

Результат определяет оператор == для левого операнда Result и правого операнда ENavigationQueryResult::Success.

AST · строки 65–68

```
67 Возвращает Result == ENavigationQueryResult::Success
```

<a id="sym-1484152"></a>

## FPathFindingResult::IsPartial

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 69 · prototype

```
bool FPathFindingResult::IsPartial() const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484362)

<a id="sym-1484153"></a>

## FNavigationPath::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 83 · prototype

```
FNavigationPath::DECLARE_MULTICAST_DELEGATE_TwoParams(FPathObserverDelegate,FNavigationPath *,ENavPathEvent::Type)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FPathObserverDelegate,FNavigationPath *,ENavPathEvent::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1484154"></a>

## FNavigationPath::FNavigationPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 85 · prototype

```
FNavigationPath::FNavigationPath()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482595)

<a id="sym-1484155"></a>

## FNavigationPath::FNavigationPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 86 · prototype

```
FNavigationPath::FNavigationPath(const TArray<FVector> & Points,AActor * Base=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482596)

<a id="sym-1484156"></a>

## FNavigationPath::~FNavigationPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 87 · prototype

```
FNavigationPath::~FNavigationPath()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482597)

<a id="sym-1484157"></a>

## FNavigationPath::FNavigationPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 90 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNavigationPath::FNavigationPath(const FNavigationPath &)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1484158"></a>

## FNavigationPath::operator =

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 91 · prototype

```
FNavigationPath & FNavigationPath::operator =(const FNavigationPath & Other)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1484159"></a>

## FNavigationPath::IsValid

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 94 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FNavigationPath::IsValid() const
```

AST · строки 94–97

```
96 Возвращает bIsReady && PathPoints.Num() > 1 && bUpToDate
```

<a id="sym-1484160"></a>

## FNavigationPath::IsUpToDate

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 98 · function

```
bool FNavigationPath::IsUpToDate() const
```

AST · строки 98–101

```
100 Возвращает bUpToDate
```

<a id="sym-1484161"></a>

## FNavigationPath::IsReady

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 102 · function

```
bool FNavigationPath::IsReady() const
```

AST · строки 102–105

```
104 Возвращает bIsReady
```

<a id="sym-1484162"></a>

## FNavigationPath::IsPartial

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 106 · function

```
bool FNavigationPath::IsPartial() const
```

AST · строки 106–109

```
108 Возвращает bIsPartial
```

<a id="sym-1484163"></a>

## FNavigationPath::DidSearchReachedLimit

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 110 · function

```
bool FNavigationPath::DidSearchReachedLimit() const
```

AST · строки 110–113

```
112 Возвращает bReachedSearchLimit
```

<a id="sym-1484164"></a>

## FNavigationPath::IsErrorStartLocationNonNavigable

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 117 · function

```
bool FNavigationPath::IsErrorStartLocationNonNavigable() const
```

AST · строки 117–120

```
119 Возвращает bErrorStartLocationNonNavigable
```

<a id="sym-1484165"></a>

## FNavigationPath::IsErrorEndLocationNonNavigable

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 124 · function

```
bool FNavigationPath::IsErrorEndLocationNonNavigable() const
```

AST · строки 124–127

```
126 Возвращает bErrorEndLocationNonNavigable
```

<a id="sym-1484166"></a>

## FNavigationPath::IsWaitingForRepath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 128 · function

```
bool FNavigationPath::IsWaitingForRepath() const
```

AST · строки 128–131

```
130 Возвращает bWaitingForRepath
```

<a id="sym-1484167"></a>

## FNavigationPath::SetManualRepathWaiting

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 132 · function

```
void FNavigationPath::SetManualRepathWaiting(const bool bInWaitingForRepath)
```

Выполняет присваивание bWaitingForRepath из bInWaitingForRepath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в bWaitingForRepath значение bInWaitingForRepath
```

<a id="sym-1484168"></a>

## FNavigationPath::ShouldUpdateStartPointOnRepath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 136 · function

```
bool FNavigationPath::ShouldUpdateStartPointOnRepath() const
```

AST · строки 136–139

```
138 Возвращает bUpdateStartPointOnRepath
```

<a id="sym-1484169"></a>

## FNavigationPath::ShouldUpdateEndPointOnRepath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 140 · function

```
bool FNavigationPath::ShouldUpdateEndPointOnRepath() const
```

AST · строки 140–143

```
142 Возвращает bUpdateEndPointOnRepath
```

<a id="sym-1484170"></a>

## FNavigationPath::GetDestinationLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 144 · function

```
FVector FNavigationPath::GetDestinationLocation() const
```

AST · строки 144–147

```
146 Возвращает IsValid() ? PathPoints.Last().Location : INVALID_NAVEXTENT
```

<a id="sym-1484171"></a>

## FNavigationPath::GetObserver

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 148 · function

```
FPathObserverDelegate & FNavigationPath::GetObserver()
```

Границы Ctags · строки 148–151

```
150 Возвращает ObserverDelegate
```

<a id="sym-1484172"></a>

## FNavigationPath::AddObserver

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 152 · function

```
FDelegateHandle FNavigationPath::AddObserver(FPathObserverDelegate::FDelegate NewObserver)
```

Возвращает результат ObserverDelegate.Add с аргументами NewObserver. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает ObserverDelegate.Add(NewObserver)
```

<a id="sym-1484173"></a>

## FNavigationPath::RemoveObserver

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 156 · function

```
void FNavigationPath::RemoveObserver(FDelegateHandle HandleOfObserverToRemove)
```

Передаёт управление ObserverDelegate.Remove с аргументами HandleOfObserverToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает ObserverDelegate.Remove(HandleOfObserverToRemove)
```

<a id="sym-1484174"></a>

## FNavigationPath::MarkReady

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 161 · function

```
void FNavigationPath::MarkReady()
```

Выполняет присваивание bIsReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в bIsReady значение true
```

<a id="sym-1484175"></a>

## FNavigationPath::SetNavigationDataUsed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 166 · prototype

```
void FNavigationPath::SetNavigationDataUsed(const ANavigationData * const NewData)
```

[Разбор связанной реализации](symbols-1485.md#sym-1484363)

<a id="sym-1484176"></a>

## FNavigationPath::GetNavigationDataUsed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 168 · function

```
ANavigationData * FNavigationPath::GetNavigationDataUsed() const
```

Возвращает результат NavigationDataUsed.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает NavigationDataUsed.Get()
```

<a id="sym-1484177"></a>

## FNavigationPath::SetQuerier

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 172 · function

```
void FNavigationPath::SetQuerier(const UObject * InQuerier)
```

Выполняет присваивание PathFindingQueryData.Owner из InQuerier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в PathFindingQueryData.Owner значение InQuerier
```

<a id="sym-1484178"></a>

## FNavigationPath::GetQuerier

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 176 · function

```
const UObject * FNavigationPath::GetQuerier() const
```

Возвращает результат PathFindingQueryData.Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает PathFindingQueryData.Owner.Get()
```

<a id="sym-1484179"></a>

## FNavigationPath::SetQueryData

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 180 · function

```
void FNavigationPath::SetQueryData(const FPathFindingQueryData & QueryData)
```

Выполняет присваивание PathFindingQueryData из QueryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в PathFindingQueryData значение QueryData
```

<a id="sym-1484180"></a>

## FNavigationPath::GetQueryData

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 184 · function

```
FPathFindingQueryData FNavigationPath::GetQueryData() const
```

AST · строки 184–188

```
187 Возвращает PathFindingQueryData
```

<a id="sym-1484181"></a>

## FNavigationPath::SetIsPartial

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 191 · function

```
void FNavigationPath::SetIsPartial(const bool bPartial)
```

Выполняет присваивание bIsPartial из bPartial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в bIsPartial значение bPartial
```

<a id="sym-1484182"></a>

## FNavigationPath::SetSearchReachedLimit

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 195 · function

```
void FNavigationPath::SetSearchReachedLimit(const bool bLimited)
```

Выполняет присваивание bReachedSearchLimit из bLimited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bReachedSearchLimit значение bLimited
```

<a id="sym-1484183"></a>

## FNavigationPath::SetErrorStartLocationNonNavigable

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 199 · function

```
void FNavigationPath::SetErrorStartLocationNonNavigable(const bool bErrorNonNavigable)
```

Выполняет присваивание bErrorStartLocationNonNavigable из bErrorNonNavigable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bErrorStartLocationNonNavigable значение bErrorNonNavigable
```

<a id="sym-1484184"></a>

## FNavigationPath::SetErrorEndLocationNonNavigable

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 203 · function

```
void FNavigationPath::SetErrorEndLocationNonNavigable(const bool bErrorNonNavigable)
```

Выполняет присваивание bErrorEndLocationNonNavigable из bErrorNonNavigable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в bErrorEndLocationNonNavigable значение bErrorNonNavigable
```

<a id="sym-1484185"></a>

## FNavigationPath::SetFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 207 · function

```
void FNavigationPath::SetFilter(FSharedConstNavQueryFilter InFilter)
```

AST · строки 207–211

```
209 Записывает в PathFindingQueryData.QueryFilter значение InFilter
210 Записывает в Filter значение InFilter
```

<a id="sym-1484186"></a>

## FNavigationPath::GetFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 212 · function

```
FSharedConstNavQueryFilter FNavigationPath::GetFilter() const
```

AST · строки 212–215

```
214 Возвращает PathFindingQueryData.QueryFilter
```

<a id="sym-1484187"></a>

## FNavigationPath::GetBaseActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 216 · function

```
AActor * FNavigationPath::GetBaseActor() const
```

Возвращает результат Base.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает Base.Get()
```

<a id="sym-1484188"></a>

## FNavigationPath::GetStartLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 221 · function

```
FVector FNavigationPath::GetStartLocation() const
```

AST · строки 221–224

```
223 Возвращает PathPoints.Num() > 0 ? PathPoints[0].Location : FNavigationSystem::InvalidLocation
```

<a id="sym-1484189"></a>

## FNavigationPath::GetEndLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 225 · function

```
FVector FNavigationPath::GetEndLocation() const
```

AST · строки 225–228

```
227 Возвращает PathPoints.Num() > 0 ? PathPoints.Last().Location : FNavigationSystem::InvalidLocation
```

<a id="sym-1484190"></a>

## FNavigationPath::DoneUpdating

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 230 · function

```
void FNavigationPath::DoneUpdating(ENavPathUpdateType::Type UpdateType)
```

AST · строки 230–249

```
232 Объявляет — static const ENavPathEvent::Type PathUpdateTypeToPathEvent[] = { ENavPathEvent::UpdatedDueToGoalMoved // GoalMoved, , ENavPathEvent::UpdatedDueToNavigationChanged // NavigationChanged, , ENavPathEvent::MetaPathUpdate // MetaPathUpdate, , ENavPathEvent::Custom // Custom, };
239 Записывает в bUpToDate значение true
240 Записывает в bWaitingForRepath значение false
242 Если (bUseOnPathUpdatedNotify)
245   Вызывает OnPathUpdated(UpdateType)
248 Вызывает ObserverDelegate.Broadcast(this, PathUpdateTypeToPathEvent[uint8(UpdateType)])
```

<a id="sym-1484191"></a>

## FNavigationPath::GetTimeStamp

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 251 · function

```
double FNavigationPath::GetTimeStamp() const
```

AST · строки 251–251

```
251 Возвращает LastUpdateTimeStamp
```

<a id="sym-1484192"></a>

## FNavigationPath::SetTimeStamp

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 252 · function

```
void FNavigationPath::SetTimeStamp(double TimeStamp)
```

Выполняет присваивание LastUpdateTimeStamp из TimeStamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в LastUpdateTimeStamp значение TimeStamp
```

<a id="sym-1484193"></a>

## FNavigationPath::Invalidate

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 254 · prototype

```
void FNavigationPath::Invalidate()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482606)

<a id="sym-1484194"></a>

## FNavigationPath::RePathFailed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 255 · prototype

```
void FNavigationPath::RePathFailed()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482607)

<a id="sym-1484195"></a>

## FNavigationPath::ResetForRepath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 259 · prototype

```
void FNavigationPath::ResetForRepath()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482608)

Комментарий исходника

```
Resets all variables describing generated path before attempting new pathfinding call. 
This function will NOT reset setup variables like goal actor, filter, observer, etc
```

<a id="sym-1484196"></a>

## FNavigationPath::RemoveOverlappingPoints

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 262 · prototype

```
void FNavigationPath::RemoveOverlappingPoints(const FVector & Tolerance)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482429)

Комментарий исходника

```
Remove points that are at the same location.
```

<a id="sym-1484197"></a>

## FNavigationPath::DebugDraw

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 264 · prototype

```
void FNavigationPath::DebugDraw(const ANavigationData * NavData,const FColor PathColor,class UCanvas * Canvas,const bool bPersistent,const float LifeTime,const uint32 NextPathPointIndex=0) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482609)

<a id="sym-1484198"></a>

## FNavigationPath::DescribeSelfToVisLog

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 267 · prototype

```
void FNavigationPath::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482619)

<a id="sym-1484199"></a>

## FNavigationPath::GetDescription

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 268 · prototype

```
FString FNavigationPath::GetDescription() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482620)

<a id="sym-1484200"></a>

## FNavigationPath::ContainsCustomLink

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 273 · function

```
bool FNavigationPath::ContainsCustomLink(uint32 UniqueLinkId) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-1484201"></a>

## FNavigationPath::ContainsCustomLink

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 275 · prototype

```
bool FNavigationPath::ContainsCustomLink(FNavLinkId UniqueLinkId) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482612)

<a id="sym-1484202"></a>

## FNavigationPath::ContainsAnyCustomLink

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 278 · prototype

```
bool FNavigationPath::ContainsAnyCustomLink() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482613)

Комментарий исходника

```
check if path contains any custom nav link
```

<a id="sym-1484203"></a>

## FNavigationPath::ContainsNode

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 281 · prototype

```
bool FNavigationPath::ContainsNode(NavNodeRef NodeRef) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482610)

Комментарий исходника

```
check if path contains given node
```

<a id="sym-1484204"></a>

## FNavigationPath::GetCostFromIndex

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 284 · function

```
FVector::FReal FNavigationPath::GetCostFromIndex(int32 PathPointIndex) const
```

AST · строки 284–287

```
286 Возвращает 0.
```

<a id="sym-1484205"></a>

## FNavigationPath::GetCostFromNode

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 290 · function

```
FVector::FReal FNavigationPath::GetCostFromNode(NavNodeRef PathNode) const
```

AST · строки 290–293

```
292 Возвращает 0.
```

<a id="sym-1484206"></a>

## FNavigationPath::GetCost

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 295 · function

```
FVector::FReal FNavigationPath::GetCost() const
```

Возвращает результат GetCostFromIndex с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает GetCostFromIndex(0)
```

<a id="sym-1484207"></a>

## FNavigationPath::GetLengthFromPosition

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 301 · prototype

```
FVector::FReal FNavigationPath::GetLengthFromPosition(FVector SegmentStart,uint32 NextPathPointIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482611)

Комментарий исходника

```
calculates total length of segments from NextPathPoint to the end of path, plus distance from CurrentPosition to NextPathPoint
```

<a id="sym-1484208"></a>

## FNavigationPath::GetLength

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 303 · function

```
FVector::FReal FNavigationPath::GetLength() const
```

AST · строки 303–306

```
305 Возвращает PathPoints.Num() ? GetLengthFromPosition(PathPoints[0].Location, 1) : 0.0f
```

<a id="sym-1484209"></a>

## FNavigationPath::GetPathPoint

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 308 · function

```
bool FNavigationPath::GetPathPoint(const FNavigationPath * Path,uint32 PathVertIdx,FNavPathPoint & PathPoint)
```

AST · строки 308–317

```
310 Если (Path && Path->GetPathPoints().IsValidIndex((int32)PathVertIdx))
312   Записывает в PathPoint значение Path->PathPoints[PathVertIdx]
313   Возвращает true
316 Возвращает false
```

<a id="sym-1484210"></a>

## FNavigationPath::GetPathPoints

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 319 · function

```
const TArray<FNavPathPoint> & FNavigationPath::GetPathPoints() const
```

Границы Ctags · строки 319–322

```
321 Возвращает PathPoints
```

<a id="sym-1484211"></a>

## FNavigationPath::GetPathPoints

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 323 · function

```
TArray<FNavPathPoint> & FNavigationPath::GetPathPoints()
```

Границы Ctags · строки 323–326

```
325 Возвращает PathPoints
```

<a id="sym-1484212"></a>

## FNavigationPath::GetPathPointLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 329 · prototype

```
FBasedPosition FNavigationPath::GetPathPointLocation(uint32 Index) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482618)

Комментарий исходника

```
get based position of path point
```

<a id="sym-1484213"></a>

## FNavigationPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 332 · prototype

```
bool FNavigationPath::DoesIntersectBox(const FBox & Box,uint32 StartingIndex=0,int32 * IntersectingSegmentIndex=NULL,FVector * AgentExtent=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482615)

Комментарий исходника

```
checks if given path, starting from StartingIndex, intersects with given AABB box
```

<a id="sym-1484214"></a>

## FNavigationPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 335 · prototype

```
bool FNavigationPath::DoesIntersectBox(const FBox & Box,const FVector & AgentLocation,uint32 StartingIndex=0,int32 * IntersectingSegmentIndex=NULL,FVector * AgentExtent=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482616)

Комментарий исходника

```
checks if given path, starting from StartingIndex, intersects with given AABB box. This version uses AgentLocation as beginning of the path
with segment between AgentLocation and path's StartingIndex-th node treated as first path segment to check
```

<a id="sym-1484215"></a>

## FNavigationPath::GetSegmentDirection

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 339 · prototype

```
FVector FNavigationPath::GetSegmentDirection(uint32 SegmentEndIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482617)

Комментарий исходника

```
retrieves normalized direction vector to given path segment
for '0'-th segment returns same as for 1st segment
```

<a id="sym-1484216"></a>

## FNavigationPath::DoesPathIntersectBoxImplementation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 342 · prototype

```
bool FNavigationPath::DoesPathIntersectBoxImplementation(const FBox & Box,const FVector & StartLocation,uint32 StartingIndex,int32 * IntersectingSegmentIndex,FVector * AgentExtent) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482614)

<a id="sym-1484217"></a>

## FNavigationPath::InternalResetNavigationPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 345 · prototype

```
void FNavigationPath::InternalResetNavigationPath()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482598)

Комментарий исходника

```
reset variables describing built path, leaves setup variables required for rebuilding
```

<a id="sym-1484218"></a>

## FNavigationPath::CastPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 351 · function

```
const PathClass * FNavigationPath::CastPath() const
```

AST · строки 351–354

```
353 Возвращает PathType.IsA(PathClass::Type) ? static_cast<const PathClass*>(this) : NULL
```

<a id="sym-1484219"></a>

## FNavigationPath::CastPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 357 · function

```
PathClass * FNavigationPath::CastPath()
```

AST · строки 357–360

```
359 Возвращает PathType.IsA(PathClass::Type) ? static_cast<PathClass*>(this) : NULL
```

<a id="sym-1484220"></a>

## FNavigationPath::SetGoalActorObservation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 363 · prototype

```
void FNavigationPath::SetGoalActorObservation(const AActor & ActorToObserve,float TetherDistance)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482601)

Комментарий исходника

```
enables path observing specified AActor's location and update itself if actor changes location
```

<a id="sym-1484221"></a>

## FNavigationPath::SetGoalActorTetherDistance

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 365 · function

```
void FNavigationPath::SetGoalActorTetherDistance(const float NewTetherDistace)
```

AST · строки 365–365

```
365 Записывает в GoalActorLocationTetherDistanceSq значение FMath::Square(NewTetherDistace)
```

<a id="sym-1484222"></a>

## FNavigationPath::DisableGoalActorObservation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 367 · prototype

```
void FNavigationPath::DisableGoalActorObservation()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482605)

Комментарий исходника

```
turns goal actor location's observation
```

<a id="sym-1484223"></a>

## FNavigationPath::SetSourceActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 369 · prototype

```
void FNavigationPath::SetSourceActor(const AActor & InSourceActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482602)

Комментарий исходника

```
set's up the path to use SourceActor's location in case of recalculation
```

<a id="sym-1484224"></a>

## FNavigationPath::GetSourceActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 371 · function

```
const AActor * FNavigationPath::GetSourceActor() const
```

Возвращает результат SourceActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает SourceActor.Get()
```

<a id="sym-1484225"></a>

## FNavigationPath::GetSourceActorAsNavAgent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 372 · function

```
const INavAgentInterface * FNavigationPath::GetSourceActorAsNavAgent() const
```

AST · строки 372–372

```
372 Возвращает SourceActorAsNavAgent
```

<a id="sym-1484226"></a>

## FNavigationPath::GetLastRepathGoalLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 374 · function

```
FVector FNavigationPath::GetLastRepathGoalLocation() const
```

AST · строки 374–374

```
374 Возвращает GoalActorLastLocation
```

<a id="sym-1484227"></a>

## FNavigationPath::UpdateLastRepathGoalLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 375 · prototype

```
void FNavigationPath::UpdateLastRepathGoalLocation()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482603)

<a id="sym-1484228"></a>

## FNavigationPath::GetLastUpdateTime

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 377 · function

```
double FNavigationPath::GetLastUpdateTime() const
```

AST · строки 377–377

```
377 Возвращает LastUpdateTimeStamp
```

<a id="sym-1484229"></a>

## FNavigationPath::GetGoalActorTetherDistance

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 378 · function

```
float FNavigationPath::GetGoalActorTetherDistance() const
```

Возвращает результат FMath::Sqrt с аргументами GoalActorLocationTetherDistanceSq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает FMath::Sqrt(GoalActorLocationTetherDistanceSq)
```

<a id="sym-1484230"></a>

## FNavigationPath::EnableRecalculationOnInvalidation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 381 · function

```
void FNavigationPath::EnableRecalculationOnInvalidation(bool bShouldAutoUpdate)
```

Выполняет присваивание bDoAutoUpdateOnInvalidation из bShouldAutoUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–384

```
383 Записывает в bDoAutoUpdateOnInvalidation значение bShouldAutoUpdate
```

<a id="sym-1484231"></a>

## FNavigationPath::WillRecalculateOnInvalidation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 385 · function

```
bool FNavigationPath::WillRecalculateOnInvalidation() const
```

AST · строки 385–388

```
387 Возвращает bDoAutoUpdateOnInvalidation
```

<a id="sym-1484232"></a>

## FNavigationPath::SetIgnoreInvalidation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 391 · function

```
void FNavigationPath::SetIgnoreInvalidation(bool bShouldIgnore)
```

Выполняет присваивание bIgnoreInvalidation из bShouldIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–391

```
391 Записывает в bIgnoreInvalidation значение bShouldIgnore
```

<a id="sym-1484233"></a>

## FNavigationPath::GetIgnoreInvalidation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 392 · function

```
bool FNavigationPath::GetIgnoreInvalidation() const
```

AST · строки 392–392

```
392 Возвращает bIgnoreInvalidation
```

<a id="sym-1484234"></a>

## FNavigationPath::TickPathObservation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 394 · prototype

```
EPathObservationResult::Type FNavigationPath::TickPathObservation()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482604)

<a id="sym-1484235"></a>

## FNavigationPath::GetGoalLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 397 · prototype

```
FVector FNavigationPath::GetGoalLocation() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482599)

Комментарий исходника

```
If GoalActor is set it retrieved its navigation location, if not retrieved last path point location
```

<a id="sym-1484236"></a>

## FNavigationPath::GetPathFindingStartLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 400 · prototype

```
FVector FNavigationPath::GetPathFindingStartLocation() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482600)

Комментарий исходника

```
retrieved location to start path finding from (in case of path recalculation)
```

<a id="sym-1484237"></a>

## FNavigationPath::GetGoalActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 402 · function

```
const AActor * FNavigationPath::GetGoalActor() const
```

AST · строки 402–405

```
404 Возвращает bObservingGoalActor ? GoalActor.Get() : nullptr
```

<a id="sym-1484238"></a>

## FNavigationPath::GetGoalActorAsNavAgent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 406 · function

```
const INavAgentInterface * FNavigationPath::GetGoalActorAsNavAgent() const
```

AST · строки 406–409

```
408 Возвращает GoalActor.IsValid() ? GoalActorAsNavAgent : NULL
```

<a id="sym-1484239"></a>

## FNavigationPath::OnPathUpdated

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 418 · function

```
void FNavigationPath::OnPathUpdated(ENavPathUpdateType::Type UpdateType)
```

Границы Ctags · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1484240"></a>

## ANavigationData::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 602 · prototype

```
void ANavigationData::PostInitProperties()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482432)

Комментарий исходника

```
~ Begin UObject/AActor Interface
```

<a id="sym-1484241"></a>

## ANavigationData::PostInitializeComponents

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 603 · prototype

```
void ANavigationData::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482433)

<a id="sym-1484242"></a>

## ANavigationData::PostLoad

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 604 · prototype

```
void ANavigationData::PostLoad()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482434)

<a id="sym-1484243"></a>

## ANavigationData::RerunConstructionScripts

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 606 · prototype

```
void ANavigationData::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482437)

<a id="sym-1484244"></a>

## ANavigationData::PostEditUndo

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 607 · prototype

```
void ANavigationData::PostEditUndo()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482443)

<a id="sym-1484245"></a>

## ANavigationData::IsBuildingOnLoad

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 608 · function

```
bool ANavigationData::IsBuildingOnLoad() const
```

AST · строки 608–608

```
608 Возвращает bIsBuildingOnLoad
```

<a id="sym-1484246"></a>

## ANavigationData::SetIsBuildingOnLoad

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 609 · function

```
void ANavigationData::SetIsBuildingOnLoad(bool bValue)
```

Выполняет присваивание bIsBuildingOnLoad из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 609–609

```
609 Записывает в bIsBuildingOnLoad значение bValue
```

<a id="sym-1484247"></a>

## ANavigationData::Destroyed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 611 · prototype

```
void ANavigationData::Destroyed()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482446)

<a id="sym-1484248"></a>

## ANavigationData::EndPlay

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 612 · prototype

```
void ANavigationData::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482445)

<a id="sym-1484249"></a>

## ANavigationData::CleanUp

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 615 · prototype

```
void ANavigationData::CleanUp()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482448)

<a id="sym-1484250"></a>

## ANavigationData::ApplyWorldOffset

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 616 · prototype

```
void ANavigationData::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482449)

<a id="sym-1484251"></a>

## ANavigationData::RequestRegistration

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 619 · prototype

```
void ANavigationData::RequestRegistration()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482435)

<a id="sym-1484252"></a>

## ANavigationData::UnregisterAndCleanUp

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 623 · prototype

```
void ANavigationData::UnregisterAndCleanUp()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482447)

Комментарий исходника

```
Simply unregisters self from navigation system and calls CleanUp
```

<a id="sym-1484253"></a>

## ANavigationData::DestroyActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 626 · prototype

```
void ANavigationData::DestroyActor()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482450)

<a id="sym-1484254"></a>

## ANavigationData::CleanUpAndMarkPendingKill

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 627 · prototype

```
void ANavigationData::CleanUpAndMarkPendingKill()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482451)

<a id="sym-1484255"></a>

## ANavigationData::IsRegistered

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 629 · function

```
bool ANavigationData::IsRegistered() const
```

AST · строки 629–629

```
629 Возвращает bRegistered
```

<a id="sym-1484256"></a>

## ANavigationData::OnRegistered

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 630 · prototype

```
void ANavigationData::OnRegistered()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482438)

<a id="sym-1484257"></a>

## ANavigationData::OnUnregistered

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 631 · prototype

```
void ANavigationData::OnUnregistered()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482439)

<a id="sym-1484258"></a>

## ANavigationData::GetNavDataUniqueID

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 633 · function

```
uint16 ANavigationData::GetNavDataUniqueID() const
```

AST · строки 633–633

```
633 Возвращает NavDataUniqueID
```

<a id="sym-1484259"></a>

## ANavigationData::TickActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 635 · prototype

```
void ANavigationData::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482436)

<a id="sym-1484260"></a>

## ANavigationData::NeedsRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 637 · function

```
bool ANavigationData::NeedsRebuild() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 637–637

```
637 Возвращает false
```

<a id="sym-1484261"></a>

## ANavigationData::SupportsRuntimeGeneration

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 638 · prototype

```
bool ANavigationData::SupportsRuntimeGeneration() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482452)

<a id="sym-1484262"></a>

## ANavigationData::SupportsStreaming

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 639 · prototype

```
bool ANavigationData::SupportsStreaming() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482453)

<a id="sym-1484263"></a>

## ANavigationData::OnNavigationBoundsChanged

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 640 · prototype

```
void ANavigationData::OnNavigationBoundsChanged()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482458)

<a id="sym-1484264"></a>

## ANavigationData::FillNavigationDataChunkActor

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 642 · function

```
void ANavigationData::FillNavigationDataChunkActor(const FBox & QueryBounds,class ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds) const
```

Границы Ctags · строки 642–642

```
642 Пустое тело функции.
```

<a id="sym-1484265"></a>

## ANavigationData::OnStreamingNavDataAdded

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 643 · function

```
void ANavigationData::OnStreamingNavDataAdded(class ANavigationDataChunkActor & InActor)
```

Границы Ctags · строки 643–643

```
643 Пустое тело функции.
```

<a id="sym-1484266"></a>

## ANavigationData::OnStreamingNavDataRemoved

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 644 · function

```
void ANavigationData::OnStreamingNavDataRemoved(class ANavigationDataChunkActor & InActor)
```

Границы Ctags · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-1484267"></a>

## ANavigationData::OnStreamingLevelAdded

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 646 · function

```
void ANavigationData::OnStreamingLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

Границы Ctags · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-1484268"></a>

## ANavigationData::OnStreamingLevelRemoved

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 647 · function

```
void ANavigationData::OnStreamingLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

Границы Ctags · строки 647–647

```
647 Пустое тело функции.
```

<a id="sym-1484269"></a>

## ANavigationData::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 650 · function

```
double ANavigationData::GetWorldPartitionNavigationDataBuilderOverlap() const
```

AST · строки 650–650

```
650 Возвращает 0
```

<a id="sym-1484270"></a>

## ANavigationData::GetConfig

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 657 · function

```
const FNavDataConfig & ANavigationData::GetConfig() const
```

Границы Ctags · строки 657–657

```
657 Возвращает NavDataConfig
```

<a id="sym-1484271"></a>

## ANavigationData::GetRuntimeGenerationMode

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 658 · function

```
ERuntimeGenerationType ANavigationData::GetRuntimeGenerationMode() const
```

AST · строки 658–658

```
658 Возвращает RuntimeGeneration
```

<a id="sym-1484272"></a>

## ANavigationData::RequiresInitialRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 659 · function

```
bool ANavigationData::RequiresInitialRebuild() const
```

AST · строки 659–659

```
659 Возвращает bRequiresInitialRebuild
```

<a id="sym-1484273"></a>

## ANavigationData::MarkRequiresInitialRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 660 · function

```
void ANavigationData::MarkRequiresInitialRebuild()
```

Выполняет присваивание bRequiresInitialRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–660

```
660 Записывает в bRequiresInitialRebuild значение true
```

<a id="sym-1484274"></a>

## ANavigationData::ClearRequiresInitialRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 661 · function

```
void ANavigationData::ClearRequiresInitialRebuild()
```

Выполняет присваивание bRequiresInitialRebuild из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 661–661

```
661 Записывает в bRequiresInitialRebuild значение false
```

<a id="sym-1484275"></a>

## ANavigationData::SetConfig

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 665 · prototype

```
void ANavigationData::SetConfig(const FNavDataConfig & Src)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482481)

Комментарий исходника

```
Populates NavDataConfig and sets NavAgentProperties with the Src config
 Should be used when initially configuring the navdata and not when updating
 values used in NavDataConfig
```

<a id="sym-1484276"></a>

## ANavigationData::SetSupportsDefaultAgent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 667 · function

```
void ANavigationData::SetSupportsDefaultAgent(bool bIsDefault)
```

AST · строки 667–667

```
667 Записывает в bSupportsDefaultAgent значение bIsDefault
667 Вызывает SetNavRenderingEnabled(bIsDefault)
```

<a id="sym-1484277"></a>

## ANavigationData::IsSupportingDefaultAgent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 668 · function

```
bool ANavigationData::IsSupportingDefaultAgent() const
```

AST · строки 668–668

```
668 Возвращает bSupportsDefaultAgent
```

<a id="sym-1484278"></a>

## ANavigationData::GetNavAgentProperties

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 669 · function

```
const FNavAgentProperties & ANavigationData::GetNavAgentProperties() const
```

Границы Ctags · строки 669–672

```
671 Возвращает NavAgentProperties
```

<a id="sym-1484279"></a>

## ANavigationData::DoesSupportAgent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 674 · prototype

```
bool ANavigationData::DoesSupportAgent(const FNavAgentProperties & AgentProps) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482444)

<a id="sym-1484280"></a>

## ANavigationData::RestrictBuildingToActiveTiles

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 676 · function

```
void ANavigationData::RestrictBuildingToActiveTiles(bool InRestrictBuildingToActiveTiles)
```

AST · строки 676–676

```
676 Пустое тело функции.
```

<a id="sym-1484281"></a>

## ANavigationData::CanBeMainNavData

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 678 · function

```
bool ANavigationData::CanBeMainNavData() const
```

AST · строки 678–678

```
678 Возвращает bCanBeMainNavData
```

<a id="sym-1484282"></a>

## ANavigationData::CanSpawnOnRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 679 · function

```
bool ANavigationData::CanSpawnOnRebuild() const
```

AST · строки 679–679

```
679 Возвращает bCanSpawnOnRebuild
```

<a id="sym-1484283"></a>

## ANavigationData::NeedsRebuildOnLoad

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 680 · function

```
bool ANavigationData::NeedsRebuildOnLoad() const
```

AST · строки 680–680

```
680 Возвращает bForceRebuildOnLoad || bRequiresInitialRebuild
```

<a id="sym-1484284"></a>

## ANavigationData::FillConfig

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 683 · function

```
void ANavigationData::FillConfig(FNavDataConfig & Dest)
```

Выполняет присваивание Dest из NavDataConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 683–683

```
683 Записывает в Dest значение NavDataConfig
```

<a id="sym-1484285"></a>

## ANavigationData::ConditionalConstructGenerator

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 687 · prototype

```
void ANavigationData::ConditionalConstructGenerator()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482454)

Комментарий исходника

```
Creates new generator in case navigation supports it
```

<a id="sym-1484286"></a>

## ANavigationData::LoadBeforeGeneratorRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 690 · function

```
void ANavigationData::LoadBeforeGeneratorRebuild()
```

AST · строки 690–690

```
690 Пустое тело функции.
```

<a id="sym-1484287"></a>

## ANavigationData::PostLoadPreRebuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 693 · function

```
void ANavigationData::PostLoadPreRebuild()
```

AST · строки 693–693

```
693 Пустое тело функции.
```

<a id="sym-1484288"></a>

## ANavigationData::RebuildAll

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 696 · prototype

```
void ANavigationData::RebuildAll()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482455)

Комментарий исходника

```
Triggers rebuild in case navigation supports it
```

<a id="sym-1484289"></a>

## ANavigationData::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 699 · prototype

```
void ANavigationData::EnsureBuildCompletion()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482456)

Комментарий исходника

```
Blocks until navigation build is complete
```

<a id="sym-1484290"></a>

## ANavigationData::CancelBuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 702 · prototype

```
void ANavigationData::CancelBuild()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482457)

Комментарий исходника

```
Cancels current build
```

<a id="sym-1484291"></a>

## ANavigationData::TickAsyncBuild

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 708 · prototype

```
void ANavigationData::TickAsyncBuild(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482459)

Комментарий исходника

```
Ticks navigation build
 If the generator is set to time sliced rebuild then this function will only get called when 
 there is sufficient time (effectively roughly once in n frames where n is the number of time sliced nav data generators currently building)
```

<a id="sym-1484292"></a>

## ANavigationData::GetGenerator

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 711 · function

```
FNavDataGenerator * ANavigationData::GetGenerator()
```

Возвращает результат NavDataGenerator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает NavDataGenerator.Get()
```

<a id="sym-1484293"></a>

## ANavigationData::GetGenerator

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 712 · function

```
const FNavDataGenerator * ANavigationData::GetGenerator() const
```

Возвращает результат NavDataGenerator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–712

```
712 Возвращает NavDataGenerator.Get()
```

<a id="sym-1484294"></a>

## ANavigationData::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 715 · prototype

```
void ANavigationData::RebuildDirtyAreas(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482460)

Комментарий исходника

```
Request navigation data update after changes in nav octree
```

<a id="sym-1484295"></a>

## ANavigationData::SetRebuildingSuspended

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 729 · prototype

```
void ANavigationData::SetRebuildingSuspended(const bool bNewSuspend)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482461)

Комментарий исходника

```
Configures this NavData instance's navigation generation to be suspended 
or active. It's active by default. If Suspended then all calls to 
RebuildDirtyAreas will result in caching the request in SuspendedDirtyAreas 
until SetRebuildingSuspended(false) gets call at which time all the contents 
of SuspendedDirtyAreas will get pushed to the nav generator and SuspendedDirtyAreas 
will be cleaned out. 
Note that calling SetRebuildingSuspended(true) won't suspend the nav generation 
already in progress.
Warning: Leaving generation suspended for extended periods of time can trigger a RebuildAll().
	To prevent the queue from growing out of control, it is limited by ai.navigation.MaxDirtyAreasCountWhileSuspended
	If that limit is reached, upon resuming, the entire navigation data will be rebuilt.
```

<a id="sym-1484296"></a>

## ANavigationData::IsRebuildingSuspended

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 732 · function

```
bool ANavigationData::IsRebuildingSuspended() const
```

AST · строки 732–732

```
732 Возвращает bRebuildingSuspended
```

<a id="sym-1484297"></a>

## ANavigationData::GetNumSuspendedDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 735 · function

```
int32 ANavigationData::GetNumSuspendedDirtyAreas() const
```

Возвращает результат SuspendedDirtyAreas.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–735

```
735 Возвращает SuspendedDirtyAreas.Num()
```

<a id="sym-1484298"></a>

## ANavigationData::RegisterAsNavAreaClassObserver

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 740 · prototype

```
void ANavigationData::RegisterAsNavAreaClassObserver()
```

Комментарий исходника

```
register self with navigation system as new NavAreaDefinition(s) observer
```

<a id="sym-1484299"></a>

## ANavigationData::CreatePathInstance

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 748 · function

```
FNavPathSharedPtr ANavigationData::CreatePathInstance(const FPathFindingQueryData & QueryData) const
```

AST · строки 748–757

```
750 Объявляет — FNavPathSharedPtr SharedPath = MakeShareable(new PathType());
751 Вызывает SharedPath->SetNavigationDataUsed(this)
752 Вызывает SharedPath->SetQueryData(QueryData)
753 Вызывает SharedPath->SetTimeStamp( GetWorldTimeStamp() )
755 Вызывает const_cast<ANavigationData*>(this)->RegisterActivePath(SharedPath)
756 Возвращает SharedPath
```

<a id="sym-1484300"></a>

## ANavigationData::RegisterObservedPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 759 · function

```
void ANavigationData::RegisterObservedPath(FNavPathSharedPtr SharedPath)
```

AST · строки 759–767

```
761 Вызывает check(IsInGameThread())
762 Если (ObservedPaths.Num() == 0)
764   Записывает в NextObservedPathsTickInSeconds значение ObservedPathsTickInterval
766 Вызывает ObservedPaths.Add(SharedPath)
```

<a id="sym-1484301"></a>

## ANavigationData::RequestRePath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 769 · function

```
void ANavigationData::RequestRePath(FNavPathSharedPtr Path,ENavPathUpdateType::Type Reason)
```

AST · строки 769–773

```
771 Вызывает check(IsInGameThread())
772 Вызывает RepathRequests.AddUnique(FNavPathRecalculationRequest(Path, Reason))
```

<a id="sym-1484302"></a>

## ANavigationData::PurgeUnusedPaths

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 777 · prototype

```
void ANavigationData::PurgeUnusedPaths()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482441)

Комментарий исходника

```
removes from ActivePaths all paths that no longer have shared references (and are invalid in fact)
```

<a id="sym-1484303"></a>

## ANavigationData::RegisterActivePath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 779 · prototype

```
void ANavigationData::RegisterActivePath(FNavPathSharedPtr SharedPath)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482442)

<a id="sym-1484304"></a>

## ANavigationData::GetBounds

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 783 · prototype

```
FBox ANavigationData::GetBounds() const
```

Явное объявление · строки 783–783

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484305"></a>

## ANavigationData::GetNavigableBounds

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 786 · prototype

```
TArray<FBox> ANavigationData::GetNavigableBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482462)

Комментарий исходника

```
Returns list of navigable bounds.
```

<a id="sym-1484306"></a>

## ANavigationData::GetNavigableBoundsInLevel

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 789 · prototype

```
TArray<FBox> ANavigationData::GetNavigableBoundsInLevel(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482463)

Комментарий исходника

```
Returns list of navigable bounds that belongs to specific level
```

<a id="sym-1484307"></a>

## ANavigationData::DrawDebugPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 794 · prototype

```
void ANavigationData::DrawDebugPath(FNavigationPath * Path,const FColor PathColor=FColor::White,class UCanvas * Canvas=nullptr,const bool bPersistent=true,const float LifeTime=-1.f,const uint32 NextPathPointIndex=0) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482464)

Комментарий исходника

```
----------------------------------------------------------------------//
Debug
----------------------------------------------------------------------//
```

<a id="sym-1484308"></a>

## ANavigationData::IsDrawingEnabled

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 796 · function

```
bool ANavigationData::IsDrawingEnabled() const
```

AST · строки 796–796

```
796 Возвращает bEnableDrawing
```

<a id="sym-1484309"></a>

## ANavigationData::LogMemUsed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 799 · prototype

```
uint32 ANavigationData::LogMemUsed() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482480)

Комментарий исходника

```
@return Total mem counted, including super calls.
```

<a id="sym-1484310"></a>

## ANavigationData::BeginBatchQuery

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 806 · function

```
void ANavigationData::BeginBatchQuery() const
```

AST · строки 806–806

```
806 Пустое тело функции.
```

<a id="sym-1484311"></a>

## ANavigationData::FinishBatchQuery

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 809 · function

```
void ANavigationData::FinishBatchQuery() const
```

Границы Ctags · строки 809–809

```
809 Пустое тело функции.
```

<a id="sym-1484312"></a>

## ANavigationData::GetDefaultQueryFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 814 · function

```
FSharedConstNavQueryFilter ANavigationData::GetDefaultQueryFilter() const
```

AST · строки 814–814

```
814 Возвращает DefaultQueryFilter
```

<a id="sym-1484313"></a>

## ANavigationData::GetDefaultQueryFilterImpl

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 815 · function

```
const class INavigationQueryFilterInterface * ANavigationData::GetDefaultQueryFilterImpl() const
```

Возвращает результат DefaultQueryFilter->GetImplementation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–815

```
815 Возвращает DefaultQueryFilter->GetImplementation()
```

<a id="sym-1484314"></a>

## ANavigationData::GetDefaultQueryExtent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 816 · function

```
FVector ANavigationData::GetDefaultQueryExtent() const
```

AST · строки 816–816

```
816 Возвращает NavDataConfig.DefaultQueryExtent
```

<a id="sym-1484315"></a>

## ANavigationData::FindPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 826 · function

```
FPathFindingResult ANavigationData::FindPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query) const
```

AST · строки 826–831

```
828 Вызывает check(FindPathImplementation)
830 Возвращает (*FindPathImplementation)(AgentProperties, Query)
```

<a id="sym-1484316"></a>

## ANavigationData::FindHierarchicalPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 841 · function

```
FPathFindingResult ANavigationData::FindHierarchicalPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query) const
```

AST · строки 841–846

```
843 Вызывает check(FindHierarchicalPathImplementation)
845 Возвращает (*FindHierarchicalPathImplementation)(AgentProperties, Query)
```

<a id="sym-1484317"></a>

## ANavigationData::TestPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 855 · function

```
bool ANavigationData::TestPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes) const
```

AST · строки 855–860

```
857 Вызывает check(TestPathImplementation)
859 Возвращает (*TestPathImplementation)(AgentProperties, Query, NumVisitedNodes)
```

<a id="sym-1484318"></a>

## ANavigationData::TestHierarchicalPath

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 869 · function

```
bool ANavigationData::TestHierarchicalPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes) const
```

AST · строки 869–874

```
871 Вызывает check(TestHierarchicalPathImplementation)
873 Возвращает (*TestHierarchicalPathImplementation)(AgentProperties, Query, NumVisitedNodes)
```

<a id="sym-1484319"></a>

## ANavigationData::Raycast

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 883 · function

```
bool ANavigationData::Raycast(const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL) const
```

Возвращает результат Raycast с аргументами RayStart, RayEnd, HitLocation, nullptr/*AdditionalResults*/, QueryFilter, Querier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает Raycast(RayStart, RayEnd, HitLocation, nullptr/*AdditionalResults*/, QueryFilter, Querier)
```

<a id="sym-1484320"></a>

## ANavigationData::Raycast

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 896 · function

```
bool ANavigationData::Raycast(const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL) const
```

AST · строки 896–901

```
898 Вызывает check(RaycastImplementationWithAdditionalResults)
900 Возвращает (*RaycastImplementationWithAdditionalResults)(this, RayStart, RayEnd, HitLocation, AdditionalResults, QueryFilter, Querier)
```

<a id="sym-1484321"></a>

## ANavigationData::BatchRaycast

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 904 · prototype

```
void ANavigationData::BatchRaycast(TArray<FNavigationRaycastWork> & Workload,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL) const
```

Явное объявление · строки 904–904

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484322"></a>

## ANavigationData::FindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 910 · prototype

```
bool ANavigationData::FindMoveAlongSurface(const FNavLocation & StartLocation,const FVector & TargetPosition,FNavLocation & OutLocation,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 910–910

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484323"></a>

## ANavigationData::BatchFindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 915 · prototype

```
void ANavigationData::BatchFindMoveAlongSurface(TArray<FNavigationFindMoveAlongSurfaceWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 915–915

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484324"></a>

## ANavigationData::FindOverlappingEdges

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 924 · prototype

```
bool ANavigationData::FindOverlappingEdges(const FNavLocation & StartLocation,TConstArrayView<FVector> ConvexPolygon,TArray<FVector> & OutEdges,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 924–924

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484325"></a>

## ANavigationData::GetPathSegmentBoundaryEdges

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 936 · prototype

```
bool ANavigationData::GetPathSegmentBoundaryEdges(const FNavigationPath & Path,const FNavPathPoint & StartPoint,const FNavPathPoint & EndPoint,const TConstArrayView<FVector> SearchArea,TArray<FVector> & OutEdges,const float MaxAreaEnterCost,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 936–936

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484326"></a>

## ANavigationData::GetRandomPoint

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 938 · prototype

```
FNavLocation ANavigationData::GetRandomPoint(FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 938–938

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484327"></a>

## ANavigationData::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 941 · prototype

```
bool ANavigationData::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 941–941

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484328"></a>

## ANavigationData::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 944 · prototype

```
bool ANavigationData::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 944–944

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484329"></a>

## ANavigationData::ProjectPoint

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 950 · prototype

```
bool ANavigationData::ProjectPoint(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 950–950

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484330"></a>

## ANavigationData::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 953 · prototype

```
void ANavigationData::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 953–953

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484331"></a>

## ANavigationData::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 958 · prototype

```
void ANavigationData::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 958–958

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484332"></a>

## ANavigationData::CalcPathCost

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 963 · prototype

```
ENavigationQueryResult::Type ANavigationData::CalcPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 963–963

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484333"></a>

## ANavigationData::CalcPathLength

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 968 · prototype

```
ENavigationQueryResult::Type ANavigationData::CalcPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 968–968

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484334"></a>

## ANavigationData::CalcPathLengthAndCost

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 973 · prototype

```
ENavigationQueryResult::Type ANavigationData::CalcPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

Явное объявление · строки 973–973

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484335"></a>

## ANavigationData::DoesNodeContainLocation

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 977 · prototype

```
bool ANavigationData::DoesNodeContainLocation(NavNodeRef NodeRef,const FVector & WorldSpaceLocation) const
```

Явное объявление · строки 977–977

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484336"></a>

## ANavigationData::GetWorldTimeStamp

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 979 · prototype

```
double ANavigationData::GetWorldTimeStamp() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482465)

<a id="sym-1484337"></a>

## ANavigationData::OnNavAreaAdded

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 986 · prototype

```
void ANavigationData::OnNavAreaAdded(const UClass * NavAreaClass,int32 AgentIndex)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482466)

Комментарий исходника

```
new area was registered in navigation system
```

<a id="sym-1484338"></a>

## ANavigationData::OnNavAreaRemoved

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 989 · prototype

```
void ANavigationData::OnNavAreaRemoved(const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482468)

Комментарий исходника

```
area was removed from navigation system
```

<a id="sym-1484339"></a>

## ANavigationData::OnNavAreaChanged

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 992 · prototype

```
void ANavigationData::OnNavAreaChanged()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482469)

Комментарий исходника

```
called after changes to registered area classes
```

<a id="sym-1484340"></a>

## ANavigationData::OnNavAreaEvent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 994 · prototype

```
void ANavigationData::OnNavAreaEvent(const UClass * NavAreaClass,ENavAreaEvent::Type Event)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482467)

<a id="sym-1484341"></a>

## ANavigationData::ProcessNavAreas

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 997 · prototype

```
void ANavigationData::ProcessNavAreas(const TSet<const UClass * > & AreaClasses,int32 AgentIndex)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482470)

Комментарий исходника

```
add all existing areas
```

<a id="sym-1484342"></a>

## ANavigationData::GetAreaClass

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1000 · prototype

```
const UClass * ANavigationData::GetAreaClass(int32 AreaID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482472)

Комментарий исходника

```
get class associated with AreaID
```

<a id="sym-1484343"></a>

## ANavigationData::IsAreaAssigned

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1003 · prototype

```
bool ANavigationData::IsAreaAssigned(int32 AreaID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482473)

Комментарий исходника

```
check if AreaID was assigned to class (class itself may not be loaded yet!)
```

<a id="sym-1484344"></a>

## ANavigationData::GetAreaID

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1006 · prototype

```
int32 ANavigationData::GetAreaID(const UClass * AreaClass) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482474)

Комментарий исходника

```
get ID assigned to AreaClas or -1 when not assigned
```

<a id="sym-1484345"></a>

## ANavigationData::GetMaxSupportedAreas

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1009 · function

```
int32 ANavigationData::GetMaxSupportedAreas() const
```

AST · строки 1009–1009

```
1009 Возвращает MAX_int32
```

<a id="sym-1484346"></a>

## ANavigationData::GetSupportedAreas

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1012 · function

```
void ANavigationData::GetSupportedAreas(TArray<FSupportedAreaData> & Areas) const
```

Выполняет присваивание Areas из SupportedAreas. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1012–1012

```
1012 Записывает в Areas значение SupportedAreas
```

<a id="sym-1484347"></a>

## ANavigationData::UpdateCustomLink

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1018 · prototype

```
void ANavigationData::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482476)

<a id="sym-1484348"></a>

## ANavigationData::GetQueryFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1025 · prototype

```
FSharedConstNavQueryFilter ANavigationData::GetQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482477)

Комментарий исходника

```
get cached query filter
```

<a id="sym-1484349"></a>

## ANavigationData::StoreQueryFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1028 · prototype

```
void ANavigationData::StoreQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass,FSharedConstNavQueryFilter NavFilter)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482478)

Комментарий исходника

```
store cached query filter
```

<a id="sym-1484350"></a>

## ANavigationData::RemoveQueryFilter

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1031 · prototype

```
void ANavigationData::RemoveQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482479)

Комментарий исходника

```
removes cached query filter
```

<a id="sym-1484351"></a>

## ANavigationData::ConstructRenderingComponent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1036 · function

```
UPrimitiveComponent * ANavigationData::ConstructRenderingComponent()
```

AST · строки 1036–1036

```
1036 Возвращает NULL
```

<a id="sym-1484352"></a>

## ANavigationData::SetNavRenderingEnabled

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1039 · prototype

```
void ANavigationData::SetNavRenderingEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482475)

Комментарий исходника

```
updates state of rendering component
```

<a id="sym-1484353"></a>

## ANavigationData::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1042 · function

```
bool ANavigationData::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1042–1042

```
1042 Возвращает false
```

<a id="sym-1484354"></a>

## ANavigationData::InstantiateAndRegisterRenderingComponent

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1046 · prototype

```
void ANavigationData::InstantiateAndRegisterRenderingComponent()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482440)

<a id="sym-1484355"></a>

## ANavigationData::GetNewAreaID

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1049 · prototype

```
int32 ANavigationData::GetNewAreaID(const UClass * AreaClass) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482471)

Комментарий исходника

```
get ID to assign for newly added area
```

<a id="sym-1484356"></a>

## ANavigationData::GetNextUniqueID

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1138 · prototype

```
uint16 ANavigationData::GetNextUniqueID()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482431)

<a id="sym-1484357"></a>

## ANavigationData::SetNavAgentProperties

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1146 · function

```
void ANavigationData::SetNavAgentProperties(const FNavAgentProperties & InNavAgentProperties)
```

Выполняет присваивание NavAgentProperties из InNavAgentProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1146–1149

```
1148 Записывает в NavAgentProperties значение InNavAgentProperties
```

<a id="sym-1484358"></a>

## FAsyncPathFindingQuery::FAsyncPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1159 · function

```
FAsyncPathFindingQuery::FAsyncPathFindingQuery()
```

AST · строки 1159–1162

```
1160 Инициализирует — : QueryID(INVALID_NAVQUERYID) , Mode(EPathFindingMode::Regular)
1162 Пустое тело функции.
```

<a id="sym-1484359"></a>

## FAsyncPathFindingQuery::FAsyncPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1164 · prototype

```
FAsyncPathFindingQuery::FAsyncPathFindingQuery(const UObject * InOwner,const ANavigationData & InNavData,const FVector & Start,const FVector & End,const FNavPathQueryDelegate & Delegate,FSharedConstNavQueryFilter SourceQueryFilter,const FVector::FReal CostLimit=TNumericLimits<FVector::FReal>::Max ())
```

[Разбор связанной реализации](symbols-1483.md#sym-1482426)

<a id="sym-1484360"></a>

## FAsyncPathFindingQuery::FAsyncPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1165 · prototype

```
FAsyncPathFindingQuery::FAsyncPathFindingQuery(const FPathFindingQuery & Query,const FNavPathQueryDelegate & Delegate,const EPathFindingMode::Type QueryMode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482427)

<a id="sym-1484361"></a>

## FAsyncPathFindingQuery::GetUniqueID

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1168 · function

```
uint32 FAsyncPathFindingQuery::GetUniqueID()
```

AST · строки 1168–1171

```
1170 Возвращает ++LastPathFindingUniqueID
```

<a id="sym-1484362"></a>

## FPathFindingResult::IsPartial

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1176 · function

```
bool FPathFindingResult::IsPartial() const
```

AST · строки 1176–1179

```
1178 Возвращает (Result != ENavigationQueryResult::Error) && Path.IsValid() && Path->IsPartial()
```

<a id="sym-1484363"></a>

## FNavigationPath::SetNavigationDataUsed

Source/Runtime/NavigationSystem/Public/NavigationData.h, строка 1181 · function

```
void FNavigationPath::SetNavigationDataUsed(const ANavigationData * const NavData)
```

AST · строки 1181–1184

```
1183 Записывает в NavigationDataUsed значение MakeWeakObjectPtr(const_cast<ANavigationData*>(NavData))
```

<a id="sym-1484364"></a>

## FNavigationDataHandler::FNavigationDataHandler

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 16 · prototype

```
FNavigationDataHandler::FNavigationDataHandler(FNavigationOctreeController & InOctreeController,FNavigationDirtyAreasController & InDirtyAreasController)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482484)

<a id="sym-1484365"></a>

## FNavigationDataHandler::ConstructNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 18 · prototype

```
void FNavigationDataHandler::ConstructNavOctree(const FVector & Origin,const double Radius,const ENavDataGatheringModeConfig DataGatheringMode,const float GatheringNavModifiersWarningLimitTime)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482485)

<a id="sym-1484366"></a>

## FNavigationDataHandler::RemoveFromNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 24 · prototype

```
void FNavigationDataHandler::RemoveFromNavOctree(const FOctreeElementId2 & ElementId,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482486)

Комментарий исходника

```
Removes the octree node and the NavigationElementHandle-OctreeElementId pair associated to the specified OctreeElementId.
It will also dirty the area base of the NavigationElement values and the specified update flags.
```

<a id="sym-1484367"></a>

## FNavigationDataHandler::RegisterElementWithNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 26 · prototype

```
FSetElementId FNavigationDataHandler::RegisterElementWithNavOctree(const TSharedRef<const FNavigationElement> & ElementRef,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482488)

<a id="sym-1484368"></a>

## FNavigationDataHandler::AddElementToNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 27 · prototype

```
void FNavigationDataHandler::AddElementToNavOctree(const FNavigationDirtyElement & DirtyElement)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482489)

<a id="sym-1484369"></a>

## FNavigationDataHandler::UnregisterElementWithNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 37 · prototype

```
bool FNavigationDataHandler::UnregisterElementWithNavOctree(const TSharedRef<const FNavigationElement> & ElementRef,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482493)

Комментарий исходника

```
Removes associated NavOctreeElement and invalidates associated pending updates. Also removes element from the list of children
of the NavigationParent, if any.
@param ElementRef		Navigation element for which we must remove the associated NavOctreeElement
@param UpdateFlags		Flags indicating in which context the method is called to allow/forbid certain operations

@return True if associated NavOctreeElement has been removed or pending update has been invalidated; false otherwise.
```

<a id="sym-1484370"></a>

## FNavigationDataHandler::UpdateNavOctreeElement

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 43 · prototype

```
void FNavigationDataHandler::UpdateNavOctreeElement(FNavigationElementHandle ElementHandle,const TSharedRef<const FNavigationElement> & UpdatedElement,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482494)

Комментарий исходника

```
Unregister element associated with the provided handle and register the new element.
Also update any pending update associated to that element.
```

<a id="sym-1484371"></a>

## FNavigationDataHandler::UpdateNavOctreeElementBounds

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 45 · prototype

```
bool FNavigationDataHandler::UpdateNavOctreeElementBounds(FNavigationElementHandle Element,const FBox & NewBounds,const TConstArrayView<FBox> DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482497)

<a id="sym-1484372"></a>

## FNavigationDataHandler::FindElementsInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 47 · prototype

```
void FNavigationDataHandler::FindElementsInNavOctree(const FBox & QueryBox,const FNavigationOctreeFilter & Filter,TArray<FNavigationOctreeElement> & Elements)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482499)

<a id="sym-1484373"></a>

## FNavigationDataHandler::ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 49 · prototype

```
bool FNavigationDataHandler::ReplaceAreaInOctreeData(FNavigationElementHandle Element,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool bReplaceChildClasses) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482501)

<a id="sym-1484374"></a>

## FNavigationDataHandler::AddLevelCollisionToOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 51 · prototype

```
void FNavigationDataHandler::AddLevelCollisionToOctree(ULevel & Level)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482502)

<a id="sym-1484375"></a>

## FNavigationDataHandler::RemoveLevelCollisionFromOctree

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 52 · prototype

```
void FNavigationDataHandler::RemoveLevelCollisionFromOctree(ULevel & Level)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482504)

<a id="sym-1484376"></a>

## FNavigationDataHandler::ProcessPendingOctreeUpdates

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 54 · prototype

```
void FNavigationDataHandler::ProcessPendingOctreeUpdates()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482505)

<a id="sym-1484377"></a>

## FNavigationDataHandler::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 56 · prototype

```
void FNavigationDataHandler::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482506)

<a id="sym-1484378"></a>

## FNavigationDataHandler::UpdateNavOctreeParentChain

Source/Runtime/NavigationSystem/Public/NavigationDataHandler.h, строка 59 · prototype

```
void FNavigationDataHandler::UpdateNavOctreeParentChain(const TSharedRef<const FNavigationElement> & Element,bool bSkipElementOwnerUpdate=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482495)

<a id="sym-1484379"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavigationDirtyArea,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1484380"></a>

## FNavigationDirtyAreasController::ShouldReportOversizedDirtyArea

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 46 · prototype

```
bool FNavigationDirtyAreasController::ShouldReportOversizedDirtyArea() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482520)

<a id="sym-1484381"></a>

## FNavigationDirtyAreasController::FNavigationDirtyAreasController

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 50 · prototype

```
FNavigationDirtyAreasController::FNavigationDirtyAreasController()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482508)

<a id="sym-1484382"></a>

## FNavigationDirtyAreasController::Reset

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 52 · prototype

```
void FNavigationDirtyAreasController::Reset()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482521)

<a id="sym-1484383"></a>

## FNavigationDirtyAreasController::ForceRebuildOnNextTick

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 55 · prototype

```
void FNavigationDirtyAreasController::ForceRebuildOnNextTick()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482509)

Комментарий исходника

```
sets cumulative time to at least one cycle so next tick will rebuild dirty areas
```

<a id="sym-1484384"></a>

## FNavigationDirtyAreasController::Tick

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 57 · prototype

```
void FNavigationDirtyAreasController::Tick(float DeltaSeconds,const TArray<ANavigationData * > & NavDataSet,bool bForceRebuilding=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482511)

<a id="sym-1484385"></a>

## FNavigationDirtyAreasController::AddArea

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 68 · prototype

```
void FNavigationDirtyAreasController::AddArea(const FBox & NewArea,const ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc=nullptr,const FNavigationDirtyElement * DirtyElement=nullptr,const FName & DebugReason=NAME_None)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482512)

Комментарий исходника

```
Add a dirty area to the queue based on the provided bounds and flags.
Bounds must be valid and non-empty otherwise the request will be ignored and a warning reported.
Accumulation must be allowed and flags valid otherwise the add is ignored.
@param NewArea Bounding box of the affected area
@param Flags Indicates the type of modification applied to the area
@param ElementProviderFunc Optional function to retrieve source element that can be used for error reporting and navmesh exclusion
@param DirtyElement Optional dirty element
@param DebugReason Source of the new area
```

<a id="sym-1484386"></a>

## FNavigationDirtyAreasController::AddAreas

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 81 · prototype

```
void FNavigationDirtyAreasController::AddAreas(const TConstArrayView<FBox> NewAreas,const ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc=nullptr,const FNavigationDirtyElement * DirtyElement=nullptr,const FName & DebugReason=NAME_None)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482513)

Комментарий исходника

```
Add non-empty list of dirty areas to the queue based on the provided bounds and flags.
Bounds must be valid and non-empty otherwise the request will be ignored and a warning reported.
Accumulation must be allowed and flags valid otherwise the add is ignored.
A check will be triggered if an empty array is provided.
@param NewAreas Array of bounding boxes of the affected areas
@param Flags Indicates the type of modification applied to the area
@param ElementProviderFunc Optional function to retrieve source element that can be used for error reporting and navmesh exclusion
@param DirtyElement Optional dirty element
@param DebugReason Source of the new area
```

<a id="sym-1484387"></a>

## FNavigationDirtyAreasController::IsDirty

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 84 · function

```
bool FNavigationDirtyAreasController::IsDirty() const
```

AST · строки 84–84

```
84 Возвращает GetNumDirtyAreas() > 0
```

<a id="sym-1484388"></a>

## FNavigationDirtyAreasController::GetNumDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 85 · function

```
int32 FNavigationDirtyAreasController::GetNumDirtyAreas() const
```

Возвращает результат DirtyAreas.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает DirtyAreas.Num()
```

<a id="sym-1484389"></a>

## FNavigationDirtyAreasController::OnNavigationBuildLocked

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 87 · prototype

```
void FNavigationDirtyAreasController::OnNavigationBuildLocked()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482515)

<a id="sym-1484390"></a>

## FNavigationDirtyAreasController::OnNavigationBuildUnlocked

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 88 · prototype

```
void FNavigationDirtyAreasController::OnNavigationBuildUnlocked()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482516)

<a id="sym-1484391"></a>

## FNavigationDirtyAreasController::SetUseWorldPartitionedDynamicMode

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 90 · prototype

```
void FNavigationDirtyAreasController::SetUseWorldPartitionedDynamicMode(bool bIsWPDynamic)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482518)

<a id="sym-1484392"></a>

## FNavigationDirtyAreasController::SetCanReportOversizedDirtyArea

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 91 · prototype

```
void FNavigationDirtyAreasController::SetCanReportOversizedDirtyArea(const bool bCanReport)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482519)

<a id="sym-1484393"></a>

## FNavigationDirtyAreasController::SetDirtyAreaWarningSizeThreshold

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 92 · prototype

```
void FNavigationDirtyAreasController::SetDirtyAreaWarningSizeThreshold(const float Threshold)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482517)

<a id="sym-1484394"></a>

## FNavigationDirtyAreasController::HadDirtyAreasReportedWhileAccumulationLocked

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 95 · function

```
bool FNavigationDirtyAreasController::HadDirtyAreasReportedWhileAccumulationLocked() const
```

AST · строки 95–95

```
95 Возвращает bCanAccumulateDirtyAreas == false && bDirtyAreasReportedWhileAccumulationLocked
```

<a id="sym-1484395"></a>

## FNavigationDirtyAreasController::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/NavigationSystem/Public/NavigationDirtyAreasController.h, строка 98 · prototype

```
FNavigationDirtyAreasController::DECLARE_DELEGATE_RetVal_OneParam(bool,FSkipObjectSignature,const UObject &)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSkipObjectSignature,const UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1484396"></a>

## UNavigationInvokerComponent::UNavigationInvokerComponent

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 39 · prototype

```
UNavigationInvokerComponent::UNavigationInvokerComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1483.md#sym-1482523)

<a id="sym-1484397"></a>

## UNavigationInvokerComponent::RegisterWithNavigationSystem

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 41 · prototype

```
void UNavigationInvokerComponent::RegisterWithNavigationSystem(UNavigationSystemV1 & NavSys)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482527)

<a id="sym-1484398"></a>

## UNavigationInvokerComponent::SetGenerationRadii

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 45 · prototype

```
void UNavigationInvokerComponent::SetGenerationRadii(const float GenerationRadius,const float RemovalRadius)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482528)

Комментарий исходника

```
Sets generation/removal ranges. Doesn't force navigation system's update.
Will get picked up the next time NavigationSystem::UpdateInvokers gets called
```

<a id="sym-1484399"></a>

## UNavigationInvokerComponent::GetGenerationRadius

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 47 · function

```
float UNavigationInvokerComponent::GetGenerationRadius() const
```

AST · строки 47–47

```
47 Возвращает TileGenerationRadius
```

<a id="sym-1484400"></a>

## UNavigationInvokerComponent::GetRemovalRadius

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 48 · function

```
float UNavigationInvokerComponent::GetRemovalRadius() const
```

AST · строки 48–48

```
48 Возвращает TileRemovalRadius
```

<a id="sym-1484401"></a>

## UNavigationInvokerComponent::Activate

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 50 · prototype

```
void UNavigationInvokerComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482524)

<a id="sym-1484402"></a>

## UNavigationInvokerComponent::Deactivate

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 51 · prototype

```
void UNavigationInvokerComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482525)

<a id="sym-1484403"></a>

## UNavigationInvokerComponent::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 52 · prototype

```
void UNavigationInvokerComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482526)

<a id="sym-1484404"></a>

## UNavigationInvokerComponent::OnNavigationInitStart

Source/Runtime/NavigationSystem/Public/NavigationInvokerComponent.h, строка 55 · prototype

```
void UNavigationInvokerComponent::OnNavigationInitStart(const class UNavigationSystemBase & NavSys)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482529)

<a id="sym-1484405"></a>

## LLM_DECLARE_TAG

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 20 · prototype

```
LLM_DECLARE_TAG(NavigationOctree)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1484406"></a>

## FNavigationOctreeElement::FNavigationOctreeElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 27 · function

```
FNavigationOctreeElement::FNavigationOctreeElement(const TSharedRef<const FNavigationElement> & SourceObject)
```

AST · строки 27–31

```
28 Инициализирует — : Bounds(SourceObject.Get().GetBounds()) , Data(MakeShared<FNavigationRelevantData>(SourceObject))
30 Пустое тело функции.
```

<a id="sym-1484407"></a>

## FNavigationOctreeElement::FNavigationOctreeElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 33 · function

```
FNavigationOctreeElement::FNavigationOctreeElement(const FNavigationOctreeElement & Other)
```

AST · строки 33–36

```
34 Инициализирует — : Bounds(Other.Bounds) , Data(Other.Data)
36 Пустое тело функции.
```

<a id="sym-1484408"></a>

## FNavigationOctreeElement::FNavigationOctreeElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 38 · function

```
FNavigationOctreeElement::FNavigationOctreeElement(FNavigationOctreeElement && Other)
```

AST · строки 38–42

```
39 Инициализирует — : Bounds(MoveTemp(Other.Bounds)) , Data(MoveTemp(Other.Data))
41 Пустое тело функции.
```

<a id="sym-1484409"></a>

## FNavigationOctreeElement::operator =

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 44 · function

```
FNavigationOctreeElement & FNavigationOctreeElement::operator =(FNavigationOctreeElement && Other)
```

Границы Ctags · строки 44–52

```
46 Если (this != &Other)
48   Вызывает this->~FNavigationOctreeElement()
49   Операция — new(this) FNavigationOctreeElement(Forward<FNavigationOctreeElement>(Other))
51 Возвращает *this
```

<a id="sym-1484410"></a>

## FNavigationOctreeElement::operator =

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 54 · function

```
FNavigationOctreeElement & FNavigationOctreeElement::operator =(const FNavigationOctreeElement & Other)
```

Границы Ctags · строки 54–62

```
56 Если (this != &Other)
58   Вызывает this->~FNavigationOctreeElement()
59   Операция — new(this) FNavigationOctreeElement(Other)
61 Возвращает *this
```

<a id="sym-1484411"></a>

## FNavigationOctreeElement::IsEmpty

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 64 · function

```
bool FNavigationOctreeElement::IsEmpty() const
```

AST · строки 64–68

```
66 Объявляет — const FBox BBox = Bounds.GetBox();
67 Возвращает Data->IsEmpty() && (BBox.IsValid == 0 || BBox.GetSize().IsNearlyZero())
```

<a id="sym-1484412"></a>

## FNavigationOctreeElement::IsMatchingFilter

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 70 · function

```
bool FNavigationOctreeElement::IsMatchingFilter(const FNavigationOctreeFilter & Filter) const
```

Возвращает результат Data->IsMatchingFilter с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Data->IsMatchingFilter(Filter)
```

<a id="sym-1484413"></a>

## FNavigationOctreeElement::GetModifierForAgent

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 80 · function

```
FCompositeNavModifier FNavigationOctreeElement::GetModifierForAgent(const FNavAgentProperties * NavAgent=nullptr) const
```

Возвращает результат Data->GetModifierForAgent с аргументами NavAgent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Data->GetModifierForAgent(NavAgent)
```

<a id="sym-1484414"></a>

## FNavigationOctreeElement::ShouldUseGeometry

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 85 · function

```
bool FNavigationOctreeElement::ShouldUseGeometry(const FNavDataConfig & NavConfig) const
```

AST · строки 85–88

```
87 Возвращает !Data->ShouldUseGeometryDelegate.IsBound() || Data->ShouldUseGeometryDelegate.Execute(&NavConfig)
```

<a id="sym-1484415"></a>

## FNavigationOctreeElement::GetAllocatedSize

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 90 · function

```
int32 FNavigationOctreeElement::GetAllocatedSize() const
```

AST · строки 90–93

```
92 Возвращает (int32)Data->GetAllocatedSize()
```

<a id="sym-1484416"></a>

## FNavigationOctreeElement::Shrink

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 95 · function

```
void FNavigationOctreeElement::Shrink()
```

Передаёт управление Data->Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Data->Shrink()
```

<a id="sym-1484417"></a>

## FNavigationOctreeElement::ValidateAndShrink

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 100 · function

```
void FNavigationOctreeElement::ValidateAndShrink()
```

Передаёт управление Data->ValidateAndShrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Data->ValidateAndShrink()
```

<a id="sym-1484418"></a>

## FNavigationOctreeElement::GetSourceElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 105 · function

```
const TSharedRef<const FNavigationElement> & FNavigationOctreeElement::GetSourceElement() const
```

Границы Ctags · строки 105–108

```
107 Возвращает Data->SourceElement
```

<a id="sym-1484419"></a>

## FNavigationOctreeSemantics::GetBoundingBox

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 120 · function

```
const FBoxSphereBounds & FNavigationOctreeSemantics::GetBoundingBox(const FNavigationOctreeElement & NavData)
```

Границы Ctags · строки 120–123

```
122 Возвращает NavData.Bounds
```

<a id="sym-1484420"></a>

## FNavigationOctreeSemantics::AreElementsEqual

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 125 · function

```
bool FNavigationOctreeSemantics::AreElementsEqual(const FNavigationOctreeElement & A,const FNavigationOctreeElement & B)
```

AST · строки 125–128

```
127 Возвращает A.Data.Get().SourceElement.Get().GetHandle() == B.Data.Get().SourceElement.Get().GetHandle()
```

<a id="sym-1484421"></a>

## FNavigationOctreeSemantics::ApplyOffset

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 130 · function

```
void FNavigationOctreeSemantics::ApplyOffset(FNavigationOctreeElement & Element,const FVector & InOffset)
```

AST · строки 130–133

```
132 Вызывает ensureMsgf(false, TEXT("Not implemented yet"))
```

<a id="sym-1484422"></a>

## FNavigationOctreeSemantics::SetElementId

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 138 · prototype

```
FORCENOINLINE void FNavigationOctreeSemantics::SetElementId(FOctree & OctreeOwner,const FNavigationOctreeElement & Element,FOctreeElementId2 Id)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482588)

<a id="sym-1484423"></a>

## FNavigationOctree::DECLARE_DELEGATE_TwoParams

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 144 · prototype

```
FNavigationOctree::DECLARE_DELEGATE_TwoParams(FGeometryExportDelegate,const FNavigationElement &,FNavigationRelevantData &)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FGeometryExportDelegate,const FNavigationElement &,FNavigationRelevantData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1484424"></a>

## FNavigationOctree::AddElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 156 · function

```
void FNavigationOctree::AddElement(const FNavigationOctreeElement & Element)
```

AST · строки 156–166

```
158 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
160 Вызывает DEC_MEMORY_STAT_BY(STAT_NavigationMemory, OctreeSizeBytes)
161 Вызывает DEC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, OctreeSizeBytes)
162 Вызывает TOctree2<FNavigationOctreeElement, FNavigationOctreeSemantics>::AddElement(Element)
163 Записывает в OctreeSizeBytes значение GetSizeBytes()
164 Вызывает INC_MEMORY_STAT_BY(STAT_NavigationMemory, OctreeSizeBytes)
165 Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, OctreeSizeBytes)
```

<a id="sym-1484425"></a>

## FNavigationOctree::RemoveElement

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 172 · function

```
void FNavigationOctree::RemoveElement(FOctreeElementId2 ElementId)
```

AST · строки 172–180

```
174 Вызывает DEC_MEMORY_STAT_BY(STAT_NavigationMemory, OctreeSizeBytes)
175 Вызывает DEC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, OctreeSizeBytes)
176 Вызывает TOctree2<FNavigationOctreeElement, FNavigationOctreeSemantics>::RemoveElement(ElementId)
177 Записывает в OctreeSizeBytes значение GetSizeBytes()
178 Вызывает INC_MEMORY_STAT_BY(STAT_NavigationMemory, OctreeSizeBytes)
179 Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, OctreeSizeBytes)
```

<a id="sym-1484426"></a>

## FNavigationOctree::FNavigationOctree

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 182 · prototype

```
FNavigationOctree::FNavigationOctree(const FVector & Origin,FVector::FReal Radius)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482573)

<a id="sym-1484427"></a>

## FNavigationOctree::~FNavigationOctree

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 183 · prototype

```
FNavigationOctree::~FNavigationOctree()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482574)

<a id="sym-1484428"></a>

## FNavigationOctree::AddNode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 186 · prototype

```
void FNavigationOctree::AddNode(const FBox & Bounds,FNavigationOctreeElement & OctreeElement)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482581)

Комментарий исходника

```
Add new node and fill it with navigation export data
```

<a id="sym-1484429"></a>

## FNavigationOctree::AppendToNode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 189 · prototype

```
void FNavigationOctree::AppendToNode(const FOctreeElementId2 & Id,const TSharedRef<const FNavigationElement> & ElementRef,const FBox & Bounds,FNavigationOctreeElement & Data)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482582)

Комментарий исходника

```
Append new data to existing node
```

<a id="sym-1484430"></a>

## FNavigationOctree::UpdateNode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 192 · prototype

```
void FNavigationOctree::UpdateNode(const FOctreeElementId2 & Id,const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482583)

Комментарий исходника

```
Updates element bounds remove/add operation
```

<a id="sym-1484431"></a>

## FNavigationOctree::RemoveNode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 195 · prototype

```
void FNavigationOctree::RemoveNode(const FOctreeElementId2 & Id)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482584)

Комментарий исходника

```
Remove node
```

<a id="sym-1484432"></a>

## FNavigationOctree::SetNavigableGeometryStoringMode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 197 · prototype

```
void FNavigationOctree::SetNavigableGeometryStoringMode(ENavGeometryStoringMode NavGeometryMode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482576)

<a id="sym-1484433"></a>

## FNavigationOctree::GetDataForID

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 199 · prototype

```
const FNavigationRelevantData * FNavigationOctree::GetDataForID(const FOctreeElementId2 & Id) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482585)

<a id="sym-1484434"></a>

## FNavigationOctree::GetMutableDataForID

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 201 · prototype

```
FNavigationRelevantData * FNavigationOctree::GetMutableDataForID(const FOctreeElementId2 & Id)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482586)

<a id="sym-1484435"></a>

## FNavigationOctree::GetNavGeometryStoringMode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 203 · function

```
ENavGeometryStoringMode FNavigationOctree::GetNavGeometryStoringMode() const
```

Выбирает возвращаемое выражение по условию bGatherGeometry. При истинном условии вычисляется StoreNavGeometry, при ложном — SkipNavGeometry.

AST · строки 203–206

```
205 Возвращает bGatherGeometry ? StoreNavGeometry : SkipNavGeometry
```

<a id="sym-1484436"></a>

## FNavigationOctree::SetDataGatheringMode

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 208 · prototype

```
void FNavigationOctree::SetDataGatheringMode(ENavDataGatheringModeConfig Mode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482575)

<a id="sym-1484437"></a>

## FNavigationOctree::IsLazyGathering

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 211 · prototype

```
bool FNavigationOctree::IsLazyGathering(const FNavigationElement & NavigationElement) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482580)

Комментарий исходника

```
Lazy data gathering methods
```

<a id="sym-1484438"></a>

## FNavigationOctree::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 213 · prototype

```
void FNavigationOctree::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482577)

<a id="sym-1484439"></a>

## FNavigationOctree::DemandChildLazyDataGathering

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 215 · prototype

```
void FNavigationOctree::DemandChildLazyDataGathering(FNavigationRelevantData & ElementData,const FNavigationElement & ChildElement) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482578)

<a id="sym-1484440"></a>

## FNavigationOctree::SetGatheringNavModifiersTimeLimitWarning

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 218 · prototype

```
void FNavigationOctree::SetGatheringNavModifiersTimeLimitWarning(const float Threshold)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482579)

<a id="sym-1484441"></a>

## FNavigationOctree::SetElementIdImpl

Source/Runtime/NavigationSystem/Public/NavigationOctree.h, строка 224 · prototype

```
void FNavigationOctree::SetElementIdImpl(FNavigationElementHandle ElementHandle,FOctreeElementId2 Id)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482587)

<a id="sym-1484442"></a>

## FNavigationDirtyElementKeyFunctions::GetSetKey

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 10 · function

```
FNavigationElementHandle FNavigationDirtyElementKeyFunctions::GetSetKey(ElementInitType Element)
```

Возвращает результат Element.NavigationElement->GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Element.NavigationElement->GetHandle()
```

<a id="sym-1484443"></a>

## FNavigationDirtyElementKeyFunctions::Matches

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 15 · function

```
bool FNavigationDirtyElementKeyFunctions::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 15–18

```
17 Возвращает A == B
```

<a id="sym-1484444"></a>

## FNavigationDirtyElementKeyFunctions::GetKeyHash

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 20 · function

```
uint32 FNavigationDirtyElementKeyFunctions::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetTypeHash(Key)
```

<a id="sym-1484445"></a>

## FNavigationOctreeController::SetNavigationOctreeLock

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 43 · prototype

```
void FNavigationOctreeController::SetNavigationOctreeLock(bool bLock)
```

[Разбор связанной реализации](symbols-1485.md#sym-1484471)

<a id="sym-1484446"></a>

## FNavigationOctreeController::HasPendingUpdateForElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 45 · prototype

```
bool FNavigationOctreeController::HasPendingUpdateForElement(FNavigationElementHandle Element) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482590)

<a id="sym-1484447"></a>

## FNavigationOctreeController::RemoveNode

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 47 · prototype

```
void FNavigationOctreeController::RemoveNode(FOctreeElementId2 ElementId,FNavigationElementHandle GetHandle)
```

[Разбор связанной реализации](symbols-1485.md#sym-1484467)

<a id="sym-1484448"></a>

## FNavigationOctreeController::SetNavigableGeometryStoringMode

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 49 · prototype

```
void FNavigationOctreeController::SetNavigableGeometryStoringMode(FNavigationOctree::ENavGeometryStoringMode NavGeometryMode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482591)

<a id="sym-1484449"></a>

## FNavigationOctreeController::Reset

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 51 · prototype

```
void FNavigationOctreeController::Reset()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482589)

<a id="sym-1484450"></a>

## FNavigationOctreeController::GetOctree

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 53 · prototype

```
const FNavigationOctree * FNavigationOctreeController::GetOctree() const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484468)

<a id="sym-1484451"></a>

## FNavigationOctreeController::GetMutableOctree

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 54 · prototype

```
FNavigationOctree * FNavigationOctreeController::GetMutableOctree()
```

[Разбор связанной реализации](symbols-1485.md#sym-1484469)

<a id="sym-1484452"></a>

## FNavigationOctreeController::GetNavOctreeIdForElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 56 · prototype

```
const FOctreeElementId2 * FNavigationOctreeController::GetNavOctreeIdForElement(FNavigationElementHandle Element) const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484465)

<a id="sym-1484453"></a>

## FNavigationOctreeController::GetNavOctreeElementData

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 58 · prototype

```
bool FNavigationOctreeController::GetNavOctreeElementData(FNavigationElementHandle Element,ENavigationDirtyFlag & DirtyFlags,FBox & DirtyBounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482592)

<a id="sym-1484454"></a>

## FNavigationOctreeController::GetDataForElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 60 · prototype

```
const FNavigationRelevantData * FNavigationOctreeController::GetDataForElement(FNavigationElementHandle Element) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482593)

<a id="sym-1484455"></a>

## FNavigationOctreeController::GetMutableDataForElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 62 · prototype

```
FNavigationRelevantData * FNavigationOctreeController::GetMutableDataForElement(FNavigationElementHandle Element)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482594)

<a id="sym-1484456"></a>

## FNavigationOctreeController::HasElementNavOctreeId

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 64 · prototype

```
bool FNavigationOctreeController::HasElementNavOctreeId(const FNavigationElementHandle Element) const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484466)

<a id="sym-1484457"></a>

## FNavigationOctreeController::IsNavigationOctreeLocked

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 66 · prototype

```
bool FNavigationOctreeController::IsNavigationOctreeLocked() const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484470)

<a id="sym-1484458"></a>

## FNavigationOctreeController::IsValid

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 69 · function

```
bool FNavigationOctreeController::IsValid() const
```

Возвращает результат NavOctree.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает NavOctree.IsValid()
```

<a id="sym-1484459"></a>

## FNavigationOctreeController::IsValidElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 71 · prototype

```
bool FNavigationOctreeController::IsValidElement(const FOctreeElementId2 * ElementId) const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484472)

<a id="sym-1484460"></a>

## FNavigationOctreeController::IsValidElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 72 · prototype

```
bool FNavigationOctreeController::IsValidElement(const FOctreeElementId2 & ElementId) const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484473)

<a id="sym-1484461"></a>

## FNavigationOctreeController::IsEmpty

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 74 · function

```
bool FNavigationOctreeController::IsEmpty() const
```

AST · строки 74–77

```
76 Возвращает (IsValid() == false) || NavOctree->GetSizeBytes() == 0
```

<a id="sym-1484462"></a>

## FNavigationOctreeController::AddChild

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 79 · prototype

```
void FNavigationOctreeController::AddChild(FNavigationElementHandle Parent,const TSharedRef<const FNavigationElement> & Child)
```

[Разбор связанной реализации](symbols-1485.md#sym-1484474)

<a id="sym-1484463"></a>

## FNavigationOctreeController::RemoveChild

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 80 · prototype

```
void FNavigationOctreeController::RemoveChild(FNavigationElementHandle Parent,const TSharedRef<const FNavigationElement> & Child)
```

[Разбор связанной реализации](symbols-1485.md#sym-1484475)

<a id="sym-1484464"></a>

## FNavigationOctreeController::GetChildren

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 81 · prototype

```
void FNavigationOctreeController::GetChildren(FNavigationElementHandle Parent,TArray<const TSharedRef<const FNavigationElement>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1485.md#sym-1484476)

<a id="sym-1484465"></a>

## FNavigationOctreeController::GetNavOctreeIdForElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 92 · function

```
const FOctreeElementId2 * FNavigationOctreeController::GetNavOctreeIdForElement(const FNavigationElementHandle Element) const
```

AST · строки 92–97

```
94 Возвращает NavOctree.IsValid() ? NavOctree->ElementToOctreeId.Find(Element) : nullptr
```

<a id="sym-1484466"></a>

## FNavigationOctreeController::HasElementNavOctreeId

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 99 · function

```
bool FNavigationOctreeController::HasElementNavOctreeId(const FNavigationElementHandle Element) const
```

AST · строки 99–102

```
101 Возвращает NavOctree.IsValid() && (NavOctree->ElementToOctreeId.Find(Element) != nullptr)
```

<a id="sym-1484467"></a>

## FNavigationOctreeController::RemoveNode

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 104 · function

```
void FNavigationOctreeController::RemoveNode(const FOctreeElementId2 ElementId,const FNavigationElementHandle ElementHandle)
```

AST · строки 104–111

```
106 Если (NavOctree.IsValid())
108   Вызывает NavOctree->RemoveNode(ElementId)
109   Вызывает NavOctree->ElementToOctreeId.Remove(ElementHandle)
```

<a id="sym-1484468"></a>

## FNavigationOctreeController::GetOctree

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 113 · function

```
const FNavigationOctree * FNavigationOctreeController::GetOctree() const
```

Возвращает результат NavOctree.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает NavOctree.Get()
```

<a id="sym-1484469"></a>

## FNavigationOctreeController::GetMutableOctree

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 118 · function

```
FNavigationOctree * FNavigationOctreeController::GetMutableOctree()
```

Возвращает результат NavOctree.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает NavOctree.Get()
```

<a id="sym-1484470"></a>

## FNavigationOctreeController::IsNavigationOctreeLocked

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 123 · function

```
bool FNavigationOctreeController::IsNavigationOctreeLocked() const
```

AST · строки 123–126

```
125 Возвращает bNavOctreeLock
```

<a id="sym-1484471"></a>

## FNavigationOctreeController::SetNavigationOctreeLock

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 128 · function

```
void FNavigationOctreeController::SetNavigationOctreeLock(bool bLock)
```

Выполняет присваивание bNavOctreeLock из bLock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bNavOctreeLock значение bLock
```

<a id="sym-1484472"></a>

## FNavigationOctreeController::IsValidElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 133 · function

```
bool FNavigationOctreeController::IsValidElement(const FOctreeElementId2 * ElementId) const
```

AST · строки 133–136

```
135 Возвращает ElementId && IsValidElement(*ElementId)
```

<a id="sym-1484473"></a>

## FNavigationOctreeController::IsValidElement

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 138 · function

```
bool FNavigationOctreeController::IsValidElement(const FOctreeElementId2 & ElementId) const
```

AST · строки 138–141

```
140 Возвращает IsValid() && NavOctree->IsValidElementId(ElementId)
```

<a id="sym-1484474"></a>

## FNavigationOctreeController::AddChild

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 143 · function

```
void FNavigationOctreeController::AddChild(const FNavigationElementHandle Parent,const TSharedRef<const FNavigationElement> & Child)
```

Передаёт управление OctreeParentChildNodesMap.AddUnique с аргументами Parent, Child. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OctreeParentChildNodesMap.AddUnique(Parent, Child)
```

<a id="sym-1484475"></a>

## FNavigationOctreeController::RemoveChild

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 148 · function

```
void FNavigationOctreeController::RemoveChild(const FNavigationElementHandle Parent,const TSharedRef<const FNavigationElement> & Child)
```

AST · строки 148–161

```
152 Объявляет — const FNavigationElementHandle ChildHandle = Child->GetHandle();
153 Цикл — for (auto It = OctreeParentChildNodesMap.CreateKeyIterator(Parent); It; ++It)
155   Если (It.Value()->GetHandle() == ChildHandle)
157     Вызывает It.RemoveCurrent()
158     Завершает вызов без значения
```

<a id="sym-1484476"></a>

## FNavigationOctreeController::GetChildren

Source/Runtime/NavigationSystem/Public/NavigationOctreeController.h, строка 163 · function

```
void FNavigationOctreeController::GetChildren(const FNavigationElementHandle Parent,TArray<const TSharedRef<const FNavigationElement>> & OutChildren) const
```

Передаёт управление OctreeParentChildNodesMap.MultiFind с аргументами Parent, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OctreeParentChildNodesMap.MultiFind(Parent, OutChildren)
```

<a id="sym-1484477"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnNavigationPathUpdated,UNavigationPath *,AffectedPath,TEnumAsByte<ENavPathEvent::Type>,PathEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationPathUpdated,UNavigationPath *,AffectedPath,TEnumAsByte<ENavPathEvent::Type>,PathEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1484478"></a>

## UNavigationPath::BeginDestroy

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 50 · prototype

```
void UNavigationPath::BeginDestroy()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482622)

Комментарий исходника

```
UObject begin
```

<a id="sym-1484479"></a>

## UNavigationPath::GetDebugString

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 54 · prototype

```
FString UNavigationPath::GetDebugString() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482624)

<a id="sym-1484480"></a>

## UNavigationPath::EnableDebugDrawing

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 57 · prototype

```
void UNavigationPath::EnableDebugDrawing(bool bShouldDrawDebugData,FLinearColor PathColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482626)

<a id="sym-1484481"></a>

## UNavigationPath::EnableRecalculationOnInvalidation

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 61 · prototype

```
void UNavigationPath::EnableRecalculationOnInvalidation(ENavigationOptionFlag DoRecalculation)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482627)

Комментарий исходника

```
if enabled path will request recalculation if it gets invalidated due to a change to underlying navigation
```

<a id="sym-1484482"></a>

## UNavigationPath::GetPathLength

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 64 · prototype

```
double UNavigationPath::GetPathLength() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482628)

<a id="sym-1484483"></a>

## UNavigationPath::GetLengthFromPosition

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 68 · prototype

```
double UNavigationPath::GetLengthFromPosition(FVector Position,int32 NextPathPointIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482629)

Комментарий исходника

```
returns the remaining length of the path from Position, including the distance from Position to the NextPathPoint
```

<a id="sym-1484484"></a>

## UNavigationPath::GetPathCost

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 71 · prototype

```
double UNavigationPath::GetPathCost() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482630)

<a id="sym-1484485"></a>

## UNavigationPath::IsPartial

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 74 · prototype

```
bool UNavigationPath::IsPartial() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482631)

<a id="sym-1484486"></a>

## UNavigationPath::IsValid

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 77 · prototype

```
bool UNavigationPath::IsValid() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482632)

<a id="sym-1484487"></a>

## UNavigationPath::IsStringPulled

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 80 · prototype

```
bool UNavigationPath::IsStringPulled() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482633)

<a id="sym-1484488"></a>

## UNavigationPath::SetPath

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 82 · prototype

```
void UNavigationPath::SetPath(FNavPathSharedPtr NewSharedPath)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482634)

<a id="sym-1484489"></a>

## UNavigationPath::GetPath

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 83 · function

```
FNavPathSharedPtr UNavigationPath::GetPath()
```

AST · строки 83–83

```
83 Возвращает SharedPath
```

<a id="sym-1484490"></a>

## UNavigationPath::DrawDebug

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 86 · prototype

```
void UNavigationPath::DrawDebug(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482625)

<a id="sym-1484491"></a>

## UNavigationPath::OnPathEvent

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 87 · prototype

```
void UNavigationPath::OnPathEvent(FNavigationPath * Path,ENavPathEvent::Type PathEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482623)

<a id="sym-1484492"></a>

## UNavigationPath::SetPathPointsFromPath

Source/Runtime/NavigationSystem/Public/NavigationPath.h, строка 89 · prototype

```
void UNavigationPath::SetPathPointsFromPath(FNavigationPath & NativePath)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482635)

<a id="sym-1484493"></a>

## INavigationPathGenerator::GENERATED_IINTERFACE_BODY

Source/Runtime/NavigationSystem/Public/NavigationPathGenerator.h, строка 18 · prototype

```
INavigationPathGenerator::GENERATED_IINTERFACE_BODY()
```

Явное объявление · строки 18–18

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1484494"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 53 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNavAreaChanged,const UClass *)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavAreaChanged,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1484495"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 56 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnNavDataGenericEvent,ANavigationData *,NavData)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavDataGenericEvent,ANavigationData *,NavData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1484496"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnNavigationInitDone)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationInitDone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1484497"></a>

## FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 79 · function

```
FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo()
```

AST · строки 79–79

```
79 Инициализирует — : LinkInterface(nullptr)
79 Пустое тело функции.
```

<a id="sym-1484498"></a>

## FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 80 · prototype

```
FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo(INavLinkCustomInterface * Link)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482739)

<a id="sym-1484499"></a>

## FNavigationSystem::FCustomLinkOwnerInfo::IsValid

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 82 · function

```
bool FNavigationSystem::FCustomLinkOwnerInfo::IsValid() const
```

Возвращает результат LinkOwner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает LinkOwner.IsValid()
```

<a id="sym-1484500"></a>

## FNavigationSystem::ShouldLoadNavigationOnClient

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 85 · prototype

```
bool FNavigationSystem::ShouldLoadNavigationOnClient(ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482740)

<a id="sym-1484501"></a>

## FNavigationSystem::MakeAllComponentsNeverAffectNav

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 87 · prototype

```
void FNavigationSystem::MakeAllComponentsNeverAffectNav(AActor & Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482741)

<a id="sym-1484502"></a>

## FNavigationSystemExec::Exec_Runtime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 98 · prototype

```
bool FNavigationSystemExec::Exec_Runtime(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483012)

Комментарий исходника

```
~ Begin FExec Interface
```

<a id="sym-1484503"></a>

## FNavRegenTimeSlicer::SetupTimeSlice

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 128 · prototype

```
void FNavRegenTimeSlicer::SetupTimeSlice(double SliceDuration)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482749)

Комментарий исходника

```
Setup the initial values for a time slice. This can be called on an instance after TestTimeSliceFinished() has returned true and EndTimeSliceAndAdjustDuration() has been called
```

<a id="sym-1484504"></a>

## FNavRegenTimeSlicer::StartTimeSlice

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 134 · prototype

```
void FNavRegenTimeSlicer::StartTimeSlice()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482750)

Комментарий исходника

```
Starts the time slice, this can be called multiple times as long as EndTimeSliceAndAdjustDuration() is called between each call.
 StartTimeSlice should not be called after TestTimeSliceFinished() has returned true
```

<a id="sym-1484505"></a>

## FNavRegenTimeSlicer::EndTimeSliceAndAdjustDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 143 · prototype

```
void FNavRegenTimeSlicer::EndTimeSliceAndAdjustDuration()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482751)

Комментарий исходника

```
Useful when multiple sections of code need to be timesliced per frame using the same time slice duration that do not necessarily occur concurrently.
 This ends the time sliced code section and adjusts the RemainingDuration based on the time used between calls to StartTimeSlice and the last call to TestTimeSliceFinished.
 Note the actual time slice is not tested in this function. Thats done in TestTimeSliceFinished!
 This can be called multiple times as long as StartTimeSlice() is called before EndTimeSliceAndAdjustDuration().
 EndTimeSliceAndAdjustDuration can be called after TestTimeSliceFinished() has returned true in this case the RemainingDuration will just be zero
```

<a id="sym-1484506"></a>

## FNavRegenTimeSlicer::GetStartTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 144 · function

```
double FNavRegenTimeSlicer::GetStartTime() const
```

AST · строки 144–144

```
144 Возвращает StartTime
```

<a id="sym-1484507"></a>

## FNavRegenTimeSlicer::TestTimeSliceFinished

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 145 · prototype

```
bool FNavRegenTimeSlicer::TestTimeSliceFinished() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482754)

<a id="sym-1484508"></a>

## FNavRegenTimeSlicer::IsTimeSliceFinishedCached

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 148 · function

```
bool FNavRegenTimeSlicer::IsTimeSliceFinishedCached() const
```

AST · строки 148–148

```
148 Возвращает bTimeSliceFinishedCached
```

<a id="sym-1484509"></a>

## FNavRegenTimeSlicer::GetRemainingDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 149 · function

```
double FNavRegenTimeSlicer::GetRemainingDuration() const
```

AST · строки 149–149

```
149 Возвращает RemainingDuration
```

<a id="sym-1484510"></a>

## FNavRegenTimeSlicer::GetRemainingDurationFraction

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 150 · function

```
double FNavRegenTimeSlicer::GetRemainingDurationFraction() const
```

AST · строки 150–150

```
150 Возвращает OriginalDuration > 0. ? RemainingDuration / OriginalDuration : 0.
```

<a id="sym-1484511"></a>

## FNavRegenTimeSlicer::DebugSetLongTimeSliceData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 159 · prototype

```
void FNavRegenTimeSlicer::DebugSetLongTimeSliceData(TFunction<void (FName,double)> LongTimeSliceFunction,double LongTimeSliceDuration) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482752)

Комментарий исходника

```
Sets data used for debugging time slices that are taking too long to process.
@param LongTimeSliceFunction function called when a time slice is taking too long to process.
@param LongTimeSliceDuration when a time slice takes longer than this duration LongTimeSliceFunction will be called.
```

<a id="sym-1484512"></a>

## FNavRegenTimeSlicer::DebugResetLongTimeSliceFunction

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 160 · prototype

```
void FNavRegenTimeSlicer::DebugResetLongTimeSliceFunction() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482753)

<a id="sym-1484513"></a>

## FNavRegenTimeSlicer::DebugSetSectionName

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 166 · function

```
void FNavRegenTimeSlicer::DebugSetSectionName(FName InDebugSectionName) const
```

Выполняет присваивание DebugSectionName из InDebugSectionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в DebugSectionName значение InDebugSectionName
```

<a id="sym-1484514"></a>

## FNavRegenTimeSliceManager::FNavRegenTimeSliceManager

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 210 · prototype

```
FNavRegenTimeSliceManager::FNavRegenTimeSliceManager()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482761)

<a id="sym-1484515"></a>

## FNavRegenTimeSliceManager::PushTileRegenTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 212 · function

```
void FNavRegenTimeSliceManager::PushTileRegenTime(double NewTime)
```

Передаёт управление MovingWindowTileRegenTime.PushValue с аргументами NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает MovingWindowTileRegenTime.PushValue(NewTime)
```

<a id="sym-1484516"></a>

## FNavRegenTimeSliceManager::GetAverageTileRegenTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 214 · function

```
double FNavRegenTimeSliceManager::GetAverageTileRegenTime() const
```

Возвращает результат MovingWindowTileRegenTime.GetAverage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает MovingWindowTileRegenTime.GetAverage()
```

<a id="sym-1484517"></a>

## FNavRegenTimeSliceManager::GetAverageDeltaTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 216 · function

```
double FNavRegenTimeSliceManager::GetAverageDeltaTime() const
```

Возвращает результат MovingWindowDeltaTime.GetAverage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает MovingWindowDeltaTime.GetAverage()
```

<a id="sym-1484518"></a>

## FNavRegenTimeSliceManager::ResetTileWaitTimeArrays

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 218 · prototype

```
void FNavRegenTimeSliceManager::ResetTileWaitTimeArrays(const TArray<TObjectPtr<ANavigationData>> & NavDataSet)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482755)

<a id="sym-1484519"></a>

## FNavRegenTimeSliceManager::PushTileWaitTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 219 · prototype

```
void FNavRegenTimeSliceManager::PushTileWaitTime(const int32 NavDataIndex,const double NewTime)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482756)

<a id="sym-1484520"></a>

## FNavRegenTimeSliceManager::ResetTileHistoryData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 222 · prototype

```
void FNavRegenTimeSliceManager::ResetTileHistoryData(const TArray<TObjectPtr<ANavigationData>> & NavDataSet)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482757)

<a id="sym-1484521"></a>

## FNavRegenTimeSliceManager::PushTileHistoryData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 223 · prototype

```
void FNavRegenTimeSliceManager::PushTileHistoryData(const int32 NavDataIndex,const FTileHistoryData & TileData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482758)

<a id="sym-1484522"></a>

## FNavRegenTimeSliceManager::GetAverageTileWaitTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 226 · prototype

```
double FNavRegenTimeSliceManager::GetAverageTileWaitTime(const int32 NavDataIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482759)

<a id="sym-1484523"></a>

## FNavRegenTimeSliceManager::ResetTileWaitTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 227 · prototype

```
void FNavRegenTimeSliceManager::ResetTileWaitTime(const int32 NavDataIndex)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482760)

<a id="sym-1484524"></a>

## FNavRegenTimeSliceManager::DoTimeSlicedUpdate

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 229 · function

```
bool FNavRegenTimeSliceManager::DoTimeSlicedUpdate() const
```

AST · строки 229–229

```
229 Возвращает bDoTimeSlicedUpdate
```

<a id="sym-1484525"></a>

## FNavRegenTimeSliceManager::CalcAverageDeltaTime

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 231 · prototype

```
void FNavRegenTimeSliceManager::CalcAverageDeltaTime(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482762)

<a id="sym-1484526"></a>

## FNavRegenTimeSliceManager::CalcTimeSliceDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 233 · prototype

```
void FNavRegenTimeSliceManager::CalcTimeSliceDuration(const TArray<TObjectPtr<ANavigationData>> & NavDataSet,int32 NumTilesToRegen,const TArray<double> & CurrentTileRegenDurations)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482763)

<a id="sym-1484527"></a>

## FNavRegenTimeSliceManager::SetMinTimeSliceDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 235 · prototype

```
void FNavRegenTimeSliceManager::SetMinTimeSliceDuration(double NewMinTimeSliceDuration)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482764)

<a id="sym-1484528"></a>

## FNavRegenTimeSliceManager::SetMaxTimeSliceDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 237 · prototype

```
void FNavRegenTimeSliceManager::SetMaxTimeSliceDuration(double NewMaxTimeSliceDuration)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482765)

<a id="sym-1484529"></a>

## FNavRegenTimeSliceManager::SetMaxDesiredTileRegenDuration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 239 · prototype

```
void FNavRegenTimeSliceManager::SetMaxDesiredTileRegenDuration(float NewMaxDesiredTileRegenDuration)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482766)

<a id="sym-1484530"></a>

## FNavRegenTimeSliceManager::GetNavDataIdx

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 241 · function

```
int32 FNavRegenTimeSliceManager::GetNavDataIdx() const
```

AST · строки 241–241

```
241 Возвращает NavDataIdx
```

<a id="sym-1484531"></a>

## FNavRegenTimeSliceManager::SetNavDataIdx

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 242 · function

```
void FNavRegenTimeSliceManager::SetNavDataIdx(int32 InNavDataIdx)
```

Выполняет присваивание NavDataIdx из InNavDataIdx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в NavDataIdx значение InNavDataIdx
```

<a id="sym-1484532"></a>

## FNavRegenTimeSliceManager::GetTimeSlicer

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 244 · function

```
FNavRegenTimeSlicer & FNavRegenTimeSliceManager::GetTimeSlicer()
```

Границы Ctags · строки 244–244

```
244 Возвращает TimeSlicer
```

<a id="sym-1484533"></a>

## FNavRegenTimeSliceManager::GetTimeSlicer

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 245 · function

```
const FNavRegenTimeSlicer & FNavRegenTimeSliceManager::GetTimeSlicer() const
```

Границы Ctags · строки 245–245

```
245 Возвращает TimeSlicer
```

<a id="sym-1484534"></a>

## FNavRegenTimeSliceManager::LogTileStatistics

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 248 · prototype

```
void FNavRegenTimeSliceManager::LogTileStatistics(const TArray<TObjectPtr<ANavigationData>> & NavDataSet) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482767)

<a id="sym-1484535"></a>

## UNavigationSystemV1::UNavigationSystemV1

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 298 · prototype

```
UNavigationSystemV1::UNavigationSystemV1(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1483.md#sym-1482770)

<a id="sym-1484536"></a>

## UNavigationSystemV1::~UNavigationSystemV1

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 299 · prototype

```
UNavigationSystemV1::~UNavigationSystemV1()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1484537"></a>

## UNavigationSystemV1::GatherDebugLabels

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 301 · prototype

```
void UNavigationSystemV1::GatherDebugLabels(TArray<FString> & InOutDebugLabels) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482798)

<a id="sym-1484538"></a>

## UNavigationSystemV1::UpdateInvokers

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 466 · prototype

```
void UNavigationSystemV1::UpdateInvokers()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483040)

<a id="sym-1484539"></a>

## UNavigationSystemV1::DebugLogInvokers

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 470 · prototype

```
void UNavigationSystemV1::DebugLogInvokers(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483041)

<a id="sym-1484540"></a>

## UNavigationSystemV1::UpdateNavDataActiveTiles

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 474 · prototype

```
void UNavigationSystemV1::UpdateNavDataActiveTiles()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483042)

<a id="sym-1484541"></a>

## UNavigationSystemV1::DirtyTilesInBuildBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 477 · prototype

```
void UNavigationSystemV1::DirtyTilesInBuildBounds()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483043)

<a id="sym-1484542"></a>

## UNavigationSystemV1::UnregisterInvoker_Internal

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 479 · prototype

```
void UNavigationSystemV1::UnregisterInvoker_Internal(const UObject & Invoker)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483029)

<a id="sym-1484543"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 482 · prototype

```
void UNavigationSystemV1::RegisterToRepositoryDelegates()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483030)

Комментарий исходника

```
Registers to the navigation objects repository subsystem delegates to get notified on object registration
```

<a id="sym-1484544"></a>

## UNavigationSystemV1::UnregisterFromRepositoryDelegates

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 485 · prototype

```
void UNavigationSystemV1::UnregisterFromRepositoryDelegates() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483035)

Комментарий исходника

```
Unregisters from the navigation objects repository subsystem delegates
```

<a id="sym-1484545"></a>

## UNavigationSystemV1::UpdateDelayedUnlockeRegistration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 488 · prototype

```
void UNavigationSystemV1::UpdateDelayedUnlockeRegistration(const TArray<FAssetCompileData> & AssetCompileData)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483036)

<a id="sym-1484546"></a>

## UNavigationSystemV1::RegisterDelayedUnlock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 489 · prototype

```
void UNavigationSystemV1::RegisterDelayedUnlock(float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483037)

<a id="sym-1484547"></a>

## UNavigationSystemV1::UnregisterDelayedUnlock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 490 · prototype

```
void UNavigationSystemV1::UnregisterDelayedUnlock()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483039)

<a id="sym-1484548"></a>

## UNavigationSystemV1::GetNavigationSystem

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 502 · prototype

```
UNavigationSystemV1 * UNavigationSystemV1::GetNavigationSystem(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1483000)

<a id="sym-1484549"></a>

## UNavigationSystemV1::K2_ProjectPointToNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 506 · prototype

```
bool UNavigationSystemV1::K2_ProjectPointToNavigation(UObject * WorldContextObject,const FVector & Point,FVector & ProjectedLocation,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass,const FVector QueryExtent=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483001)

Комментарий исходника

```
Project a point onto the NavigationData
```

<a id="sym-1484550"></a>

## UNavigationSystemV1::K2_GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 511 · prototype

```
bool UNavigationSystemV1::K2_GetRandomReachablePointInRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1484.md#sym-1483002)

Комментарий исходника

```
Generates a random location reachable from given Origin location.
@return Return Value represents if the call was successful
```

<a id="sym-1484551"></a>

## UNavigationSystemV1::K2_GetRandomLocationInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 516 · prototype

```
bool UNavigationSystemV1::K2_GetRandomLocationInNavigableRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1484.md#sym-1483003)

Комментарий исходника

```
Generates a random location in navigable space within given radius of Origin.
@return Return Value represents if the call was successful
```

<a id="sym-1484552"></a>

## UNavigationSystemV1::GetPathCost

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 520 · prototype

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathCost(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,double & PathCost,ANavigationData * NavData=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1484.md#sym-1483004)

Комментарий исходника

```
Potentially expensive. Use with caution. Consider using UPathFollowingComponent::GetRemainingPathCost instead
```

<a id="sym-1484553"></a>

## UNavigationSystemV1::GetPathLength

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 524 · prototype

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLength(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,double & PathLength,ANavigationData * NavData=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1484.md#sym-1483005)

Комментарий исходника

```
Potentially expensive. Use with caution
```

<a id="sym-1484554"></a>

## UNavigationSystemV1::IsNavigationBeingBuilt

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 527 · prototype

```
bool UNavigationSystemV1::IsNavigationBeingBuilt(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483006)

<a id="sym-1484555"></a>

## UNavigationSystemV1::IsNavigationBeingBuiltOrLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 530 · prototype

```
bool UNavigationSystemV1::IsNavigationBeingBuiltOrLocked(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483007)

<a id="sym-1484556"></a>

## UNavigationSystemV1::FindPathToLocationSynchronously

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 535 · prototype

```
UNavigationPath * UNavigationSystemV1::FindPathToLocationSynchronously(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,AActor * PathfindingContext=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1483.md#sym-1482841)

Комментарий исходника

```
Finds path instantly, in a FindPath Synchronously. 
@param PathfindingContext could be one of following: NavigationData (like Navmesh actor), Pawn or Controller. This parameter determines parameters of specific pathfinding query
```

<a id="sym-1484557"></a>

## UNavigationSystemV1::FindPathToActorSynchronously

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 541 · prototype

```
UNavigationPath * UNavigationSystemV1::FindPathToActorSynchronously(UObject * WorldContextObject,const FVector & PathStart,AActor * GoalActor,float TetherDistance=50.f,AActor * PathfindingContext=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1483.md#sym-1482840)

Комментарий исходника

```
Finds path instantly, in a FindPath Synchronously. Main advantage over FindPathToLocationSynchronously is that 
the resulting path will automatically get updated if goal actor moves more than TetherDistance away from last path node
@param PathfindingContext could be one of following: NavigationData (like Navmesh actor), Pawn or Controller. This parameter determines parameters of specific pathfinding query
```

<a id="sym-1484558"></a>

## UNavigationSystemV1::NavigationRaycast

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 548 · prototype

```
bool UNavigationSystemV1::NavigationRaycast(UObject * WorldContextObject,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,TSubclassOf<UNavigationQueryFilter> FilterClass={},AController * Querier=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482842)

Комментарий исходника

```
Performs navigation raycast on NavigationData appropriate for given Querier.
@param Querier if not passed default navigation data will be used
@param HitLocation if line was obstructed this will be set to hit location. Otherwise it contains SegmentEnd
@return true if line from RayStart to RayEnd was obstructed. Also, true when no navigation data present
```

<a id="sym-1484559"></a>

## UNavigationSystemV1::NavigationRaycastWithAdditionalResults

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 555 · prototype

```
bool UNavigationSystemV1::NavigationRaycastWithAdditionalResults(UObject * WorldContextObject,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,TSubclassOf<UNavigationQueryFilter> FilterClass={},AController * Querier=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482843)

Комментарий исходника

```
Performs navigation raycast on NavigationData appropriate for given Querier.
@param Querier if not passed default navigation data will be used
@param HitLocation if line was obstructed this will be set to hit location. Otherwise it contains SegmentEnd
@param AdditionalResults contains more information about the result of the raycast query. See FNavigationRaycastAdditionalResults description for details
@return true if line from RayStart to RayEnd was obstructed. Also, true when no navigation data present
```

<a id="sym-1484560"></a>

## UNavigationSystemV1::SetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 560 · prototype

```
void UNavigationSystemV1::SetMaxSimultaneousTileGenerationJobsCount(int32 MaxNumberOfJobs)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483019)

Комментарий исходника

```
will limit the number of simultaneously running navmesh tile generation jobs to specified number.
@param MaxNumberOfJobs gets trimmed to be at least 1. You cannot use this function to pause navmesh generation
```

<a id="sym-1484561"></a>

## UNavigationSystemV1::ResetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 564 · prototype

```
void UNavigationSystemV1::ResetMaxSimultaneousTileGenerationJobsCount()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483020)

Комментарий исходника

```
Brings limit of simultaneous navmesh tile generation jobs back to Project Setting's default value
```

<a id="sym-1484562"></a>

## UNavigationSystemV1::RegisterNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 572 · prototype

```
void UNavigationSystemV1::RegisterNavigationInvoker(AActor * Invoker,float TileGenerationRadius=3000,float TileRemovalRadius=5000)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483044)

Комментарий исходника

```
Registers given actor as a "navigation enforcer" which means navigation system will
make sure navigation is being generated in specified radius around it.
@note: you need NavigationSystem's GenerateNavigationOnlyAroundNavigationInvokers to be set to true
	to take advantage of this feature
```

<a id="sym-1484563"></a>

## UNavigationSystemV1::UnregisterNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 577 · prototype

```
void UNavigationSystemV1::UnregisterNavigationInvoker(AActor * Invoker)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483045)

Комментарий исходника

```
Removes given actor from the list of active navigation enforcers.
@see RegisterNavigationInvoker for more details
```

<a id="sym-1484564"></a>

## UNavigationSystemV1::SetGeometryGatheringMode

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 580 · prototype

```
void UNavigationSystemV1::SetGeometryGatheringMode(ENavDataGatheringModeConfig NewMode)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483023)

<a id="sym-1484565"></a>

## UNavigationSystemV1::K2_ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 583 · prototype

```
bool UNavigationSystemV1::K2_ReplaceAreaInOctreeData(const UObject * Object,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483008)

<a id="sym-1484566"></a>

## UNavigationSystemV1::IsActiveTilesGenerationEnabled

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 585 · function

```
bool UNavigationSystemV1::IsActiveTilesGenerationEnabled() const
```

AST · строки 585–585

```
585 Возвращает bGenerateNavigationOnlyAroundNavigationInvokers
```

<a id="sym-1484567"></a>

## UNavigationSystemV1::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 588 · prototype

```
UNavigationSystemV1::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNavigationDirty,const FBox &)
```

Явное объявление · строки 588–588

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationDirty,const FBox &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1484568"></a>

## UNavigationSystemV1::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 613 · prototype

```
void UNavigationSystemV1::PostInitProperties()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482806)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1484569"></a>

## UNavigationSystemV1::FinishDestroy

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 614 · prototype

```
void UNavigationSystemV1::FinishDestroy()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482797)

<a id="sym-1484570"></a>

## UNavigationSystemV1::AddReferencedObjects

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 615 · prototype

```
void UNavigationSystemV1::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482821)

<a id="sym-1484571"></a>

## UNavigationSystemV1::PostEditChangeChainProperty

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 617 · prototype

```
void UNavigationSystemV1::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482810)

<a id="sym-1484572"></a>

## UNavigationSystemV1::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 618 · prototype

```
void UNavigationSystemV1::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482811)

<a id="sym-1484573"></a>

## UNavigationSystemV1::Tick

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 622 · prototype

```
void UNavigationSystemV1::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482820)

<a id="sym-1484574"></a>

## UNavigationSystemV1::GetWorld

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 624 · function

```
UWorld * UNavigationSystemV1::GetWorld() const
```

Возвращает результат GetOuterUWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–624

```
624 Возвращает GetOuterUWorld()
```

<a id="sym-1484575"></a>

## UNavigationSystemV1::GetCrowdManager

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 626 · function

```
UCrowdManagerBase * UNavigationSystemV1::GetCrowdManager() const
```

Возвращает результат CrowdManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–626

```
626 Возвращает CrowdManager.Get()
```

<a id="sym-1484576"></a>

## UNavigationSystemV1::CalcTimeSlicedUpdateData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 629 · prototype

```
void UNavigationSystemV1::CalcTimeSlicedUpdateData(TArray<double> & OutCurrentTimeSlicedBuildTaskDurations,TArray<bool> & OutIsTimeSlicingArray,bool & bOutAnyNonTimeSlicedGenerators,TArray<int32,TInlineAllocator<8>> & OutNumTimeSlicedRemainingBuildTasksArray)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482819)

<a id="sym-1484577"></a>

## UNavigationSystemV1::CreateCrowdManager

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 632 · prototype

```
void UNavigationSystemV1::CreateCrowdManager()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482817)

Комментарий исходника

```
spawn new crowd manager
```

<a id="sym-1484578"></a>

## UNavigationSystemV1::SetSupportedAgentsNavigationClass

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 637 · prototype

```
void UNavigationSystemV1::SetSupportedAgentsNavigationClass(int32 AgentIndex,TSubclassOf<ANavigationData> NavigationDataClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482805)

Комментарий исходника

```
Used to properly set navigation class for indicated agent and propagate information to other places
(like project settings) that may need this information
```

<a id="sym-1484579"></a>

## UNavigationSystemV1::FindPathSync

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 650 · prototype

```
FPathFindingResult UNavigationSystemV1::FindPathSync(const FNavAgentProperties & AgentProperties,FPathFindingQuery Query,EPathFindingMode::Type Mode=EPathFindingMode::Regular)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482823)

Комментарий исходника

```
Synchronously looks for a path from @fLocation to @EndLocation for agent with properties @AgentProperties. NavData actor appropriate for specified 
FNavAgentProperties will be found automatically
@param ResultPath results are put here
@param NavData optional navigation data that will be used instead of the one that would be deducted from AgentProperties
 @param Mode switch between normal and hierarchical path finding algorithms
```

<a id="sym-1484580"></a>

## UNavigationSystemV1::FindPathSync

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 658 · prototype

```
FPathFindingResult UNavigationSystemV1::FindPathSync(FPathFindingQuery Query,EPathFindingMode::Type Mode=EPathFindingMode::Regular)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482824)

Комментарий исходника

```
Does a simple path finding from @StartLocation to @EndLocation on specified NavData. If none passed MainNavData will be used
Result gets placed in ResultPath
@param NavData optional navigation data that will be used instead main navigation data
 @param Mode switch between normal and hierarchical path finding algorithms
```

<a id="sym-1484581"></a>

## UNavigationSystemV1::FindPathAsync

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 668 · prototype

```
uint32 UNavigationSystemV1::FindPathAsync(const FNavAgentProperties & AgentProperties,FPathFindingQuery Query,const FNavPathQueryDelegate & ResultDelegate,EPathFindingMode::Type Mode=EPathFindingMode::Regular)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482827)

Комментарий исходника

```
Asynchronously looks for a path from @StartLocation to @EndLocation for agent with properties @AgentProperties. NavData actor appropriate for specified 
FNavAgentProperties will be found automatically
@param AgentProperties optional agent properties used to determine the NavData to use, only when the NavData inside the FPathFindingQuery was left empty.
@param ResultDelegate delegate that will be called once query has been processed and finished. Will be called even if query fails - in such case see comments for delegate's params
 @param Mode switch between normal and hierarchical path finding algorithms
@return request ID
```

<a id="sym-1484582"></a>

## UNavigationSystemV1::AbortAsyncFindPathRequest

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 671 · prototype

```
void UNavigationSystemV1::AbortAsyncFindPathRequest(uint32 AsynPathQueryID)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482828)

Комментарий исходника

```
Removes query indicated by given ID from queue of path finding requests to process.
```

<a id="sym-1484583"></a>

## UNavigationSystemV1::TestPathSync

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 679 · prototype

```
bool UNavigationSystemV1::TestPathSync(FPathFindingQuery Query,EPathFindingMode::Type Mode=EPathFindingMode::Regular,int32 * NumVisitedNodes=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482825)

Комментарий исходника

```
Synchronously check if path between two points exists
 Does not return path object, but will run faster (especially in hierarchical mode)
 @param Mode switch between normal and hierarchical path finding algorithms. @note Hierarchical mode ignores QueryFilter
@return true if path exists
```

<a id="sym-1484584"></a>

## UNavigationSystemV1::GetRandomPoint

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 685 · prototype

```
bool UNavigationSystemV1::GetRandomPoint(FNavLocation & ResultLocation,ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482833)

Комментарий исходника

```
Finds random point in navigable space
@param ResultLocation Found point is put here
@param NavData If NavData == NULL then MainNavData is used.
@return true if any location found, false otherwise
```

<a id="sym-1484585"></a>

## UNavigationSystemV1::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 691 · prototype

```
bool UNavigationSystemV1::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & ResultLocation,ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482834)

Комментарий исходника

```
Finds random, reachable point in navigable space restricted to Radius around Origin
@param ResultLocation Found point is put here
@param NavData If NavData == NULL then MainNavData is used.
@return true if any location found, false otherwise
```

<a id="sym-1484586"></a>

## UNavigationSystemV1::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 697 · prototype

```
bool UNavigationSystemV1::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & ResultLocation,ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482835)

Комментарий исходника

```
Finds random, point in navigable space restricted to Radius around Origin. Resulting location is not tested for reachability from the Origin
@param ResultLocation Found point is put here
@param NavData If NavData == NULL then MainNavData is used.
@return true if any location found, false otherwise
```

<a id="sym-1484587"></a>

## UNavigationSystemV1::GetPathCost

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 701 · prototype

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & PathCost,const ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482836)

Комментарий исходника

```
Calculates a path from PathStart to PathEnd and retrieves its cost.
@NOTE potentially expensive, so use it with caution
```

<a id="sym-1484588"></a>

## UNavigationSystemV1::GetPathLength

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 705 · prototype

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & PathLength,const ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482837)

Комментарий исходника

```
Calculates a path from PathStart to PathEnd and retrieves its overestimated length.
@NOTE potentially expensive, so use it with caution
```

<a id="sym-1484589"></a>

## UNavigationSystemV1::GetPathLengthAndCost

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 709 · prototype

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & PathLength,FVector::FReal & PathCost,const ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482838)

Комментарий исходника

```
Calculates a path from PathStart to PathEnd and retrieves its overestimated length and cost.
@NOTE potentially expensive, so use it with caution
```

<a id="sym-1484590"></a>

## UNavigationSystemV1::ProjectPointToNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 712 · function

```
bool UNavigationSystemV1::ProjectPointToNavigation(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent=INVALID_NAVEXTENT,const FNavAgentProperties * AgentProperties=NULL,FSharedConstNavQueryFilter QueryFilter=NULL)
```

AST · строки 712–715

```
714 Возвращает ProjectPointToNavigation(Point, OutLocation, Extent, AgentProperties != NULL ? GetNavDataForProps(*AgentProperties, Point) : GetDefaultNavDataInstance(FNavigationSystem::DontCreate), QueryFilter)
```

<a id="sym-1484591"></a>

## UNavigationSystemV1::ProjectPointToNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 718 · prototype

```
bool UNavigationSystemV1::ProjectPointToNavigation(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent=INVALID_NAVEXTENT,const ANavigationData * NavData=NULL,FSharedConstNavQueryFilter QueryFilter=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482839)

Комментарий исходника

```
@todo document
```

<a id="sym-1484592"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 723 · prototype

```
ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482846)

Комментарий исходника

```
Looks for NavData generated for specified movement properties and returns it. NULL if not found;
```

<a id="sym-1484593"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 728 · prototype

```
const ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482847)

Комментарий исходника

```
Looks for NavData generated for specified movement properties and returns it. NULL if not found; Const version.
```

<a id="sym-1484594"></a>

## UNavigationSystemV1::GetNavDataForAgentName

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 732 · prototype

```
ANavigationData * UNavigationSystemV1::GetNavDataForAgentName(const FName AgentName) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482848)

Комментарий исходника

```
Goes through all registered NavigationData instances and retrieves the one 
supporting agent named AgentName
```

<a id="sym-1484595"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 740 · prototype

```
ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties,const FVector & AgentLocation,const FVector & Extent=INVALID_NAVEXTENT) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482845)

Комментарий исходника

```
Looks up NavData appropriate for specified movement properties and returns it. NULL if not found;
This is the encouraged way of querying for the appropriate NavData. It makes no difference for NavigationSystemV1
(AgentLocation and Extent parameters not being used) but NaV2 will take advantage of it and all engine-level
AI navigation code is going to use call this flavor.
```

<a id="sym-1484596"></a>

## UNavigationSystemV1::GetDefaultNavDataInstance

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 743 · prototype

```
ANavigationData * UNavigationSystemV1::GetDefaultNavDataInstance(FNavigationSystem::ECreateIfMissing CreateNewIfNoneFound)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482856)

Комментарий исходника

```
Returns the world default navigation data instance. Creates one if it doesn't exist.
```

<a id="sym-1484597"></a>

## UNavigationSystemV1::GetMainNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 745 · function

```
INavigationDataInterface * UNavigationSystemV1::GetMainNavData() const
```

AST · строки 745–745

```
745 Возвращает Cast<INavigationDataInterface>(GetDefaultNavDataInstance())
```

<a id="sym-1484598"></a>

## UNavigationSystemV1::GetMainNavDataChecked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 746 · function

```
ANavigationData & UNavigationSystemV1::GetMainNavDataChecked() const
```

Границы Ctags · строки 746–746

```
746 Вызывает check(MainNavData)
746 Возвращает *MainNavData
```

<a id="sym-1484599"></a>

## UNavigationSystemV1::SetBuildBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 749 · prototype

```
void UNavigationSystemV1::SetBuildBounds(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482850)

Комментарий исходника

```
Set limiting bounds to be used when building navigation data.
```

<a id="sym-1484600"></a>

## UNavigationSystemV1::GetNavigableWorldBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 751 · prototype

```
FBox UNavigationSystemV1::GetNavigableWorldBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482849)

<a id="sym-1484601"></a>

## UNavigationSystemV1::ContainsNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 753 · prototype

```
bool UNavigationSystemV1::ContainsNavData(const FBox & Bounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482851)

<a id="sym-1484602"></a>

## UNavigationSystemV1::ComputeNavDataBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 754 · prototype

```
FBox UNavigationSystemV1::ComputeNavDataBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482852)

<a id="sym-1484603"></a>

## UNavigationSystemV1::AddNavigationDataChunk

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 755 · prototype

```
void UNavigationSystemV1::AddNavigationDataChunk(class ANavigationDataChunkActor & DataChunkActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482853)

<a id="sym-1484604"></a>

## UNavigationSystemV1::RemoveNavigationDataChunk

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 756 · prototype

```
void UNavigationSystemV1::RemoveNavigationDataChunk(class ANavigationDataChunkActor & DataChunkActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482854)

<a id="sym-1484605"></a>

## UNavigationSystemV1::FillNavigationDataChunkActor

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 757 · prototype

```
void UNavigationSystemV1::FillNavigationDataChunkActor(const FBox & QueryBounds,class ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482855)

<a id="sym-1484606"></a>

## UNavigationSystemV1::GetDefaultNavDataInstance

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 759 · function

```
ANavigationData * UNavigationSystemV1::GetDefaultNavDataInstance() const
```

AST · строки 759–759

```
759 Возвращает MainNavData
```

<a id="sym-1484607"></a>

## UNavigationSystemV1::GetAbstractNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 761 · function

```
ANavigationData * UNavigationSystemV1::GetAbstractNavData() const
```

AST · строки 761–761

```
761 Возвращает AbstractNavData
```

<a id="sym-1484608"></a>

## UNavigationSystemV1::CreateNavigationDataInstanceInLevel

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 767 · prototype

```
ANavigationData * UNavigationSystemV1::CreateNavigationDataInstanceInLevel(const FNavDataConfig & NavConfig,ULevel * SpawnLevel)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482968)

Комментарий исходника

```
constructs a navigation data instance of specified NavDataClass, in passed Level
for supplied NavConfig. If Level == null and bSpawnNavDataInNavBoundsLevel == true
then the first volume actor in RegisteredNavBounds will be used to source the level. 
Otherwise the navdata instance will be spawned in NavigationSystem's world
```

<a id="sym-1484609"></a>

## UNavigationSystemV1::CreateDefaultQueryFilterCopy

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 769 · prototype

```
FSharedNavQueryFilter UNavigationSystemV1::CreateDefaultQueryFilterCopy() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482857)

<a id="sym-1484610"></a>

## UNavigationSystemV1::ShouldGeneratorRun

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 773 · prototype

```
bool UNavigationSystemV1::ShouldGeneratorRun(const FNavDataGenerator * Generator) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483009)

Комментарий исходника

```
Super-hacky safety feature for threaded navmesh building. Will be gone once figure out why keeping TSharedPointer to Navigation Generator doesn't 
guarantee its existence
```

<a id="sym-1484611"></a>

## UNavigationSystemV1::IsNavigationBuilt

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 775 · prototype

```
bool UNavigationSystemV1::IsNavigationBuilt(const AWorldSettings * Settings) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482858)

<a id="sym-1484612"></a>

## UNavigationSystemV1::IsThereAnywhereToBuildNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 777 · prototype

```
bool UNavigationSystemV1::IsThereAnywhereToBuildNavigation() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482859)

<a id="sym-1484613"></a>

## UNavigationSystemV1::ShouldGenerateNavigationEverywhere

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 779 · function

```
bool UNavigationSystemV1::ShouldGenerateNavigationEverywhere() const
```

AST · строки 779–779

```
779 Возвращает bWholeWorldNavigable
```

<a id="sym-1484614"></a>

## UNavigationSystemV1::ShouldAllowClientSideNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 781 · function

```
bool UNavigationSystemV1::ShouldAllowClientSideNavigation() const
```

AST · строки 781–781

```
781 Возвращает bAllowClientSideNavigation
```

<a id="sym-1484615"></a>

## UNavigationSystemV1::ShouldLoadNavigationOnClient

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 782 · function

```
bool UNavigationSystemV1::ShouldLoadNavigationOnClient(ANavigationData * NavData=nullptr) const
```

AST · строки 782–782

```
782 Возвращает bAllowClientSideNavigation
```

<a id="sym-1484616"></a>

## UNavigationSystemV1::ShouldDiscardSubLevelNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 783 · function

```
bool UNavigationSystemV1::ShouldDiscardSubLevelNavData(ANavigationData * NavData=nullptr) const
```

AST · строки 783–783

```
783 Возвращает bShouldDiscardSubLevelNavData
```

<a id="sym-1484617"></a>

## UNavigationSystemV1::GetWorldBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 785 · prototype

```
FBox UNavigationSystemV1::GetWorldBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482861)

<a id="sym-1484618"></a>

## UNavigationSystemV1::GetLevelBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 787 · prototype

```
FBox UNavigationSystemV1::GetLevelBounds(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482862)

<a id="sym-1484619"></a>

## UNavigationSystemV1::IsNavigationRelevant

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 789 · prototype

```
bool UNavigationSystemV1::IsNavigationRelevant(const AActor * TestActor) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482860)

<a id="sym-1484620"></a>

## UNavigationSystemV1::GetNavigationBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 791 · prototype

```
const TSet<FNavigationBounds> & UNavigationSystemV1::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482863)

<a id="sym-1484621"></a>

## UNavigationSystemV1::GetDefaultSupportedAgent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 793 · prototype

```
const FNavDataConfig & UNavigationSystemV1::GetDefaultSupportedAgent()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483051)

<a id="sym-1484622"></a>

## UNavigationSystemV1::GetBiggestSupportedAgent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 794 · prototype

```
const FNavDataConfig & UNavigationSystemV1::GetBiggestSupportedAgent(const UWorld * World)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483052)

<a id="sym-1484623"></a>

## UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 797 · prototype

```
double UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap(const UWorld & World)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483053)

<a id="sym-1484624"></a>

## UNavigationSystemV1::GetDefaultSupportedAgentConfig

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 800 · prototype

```
const FNavDataConfig & UNavigationSystemV1::GetDefaultSupportedAgentConfig() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483054)

<a id="sym-1484625"></a>

## UNavigationSystemV1::GetSupportedAgents

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 801 · function

```
const TArray<FNavDataConfig> & UNavigationSystemV1::GetSupportedAgents() const
```

Границы Ctags · строки 801–801

```
801 Возвращает SupportedAgents
```

<a id="sym-1484626"></a>

## UNavigationSystemV1::OverrideSupportedAgents

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 802 · prototype

```
void UNavigationSystemV1::OverrideSupportedAgents(const TArray<FNavDataConfig> & NewSupportedAgents)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483055)

<a id="sym-1484627"></a>

## UNavigationSystemV1::SetSupportedAgentsMask

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 803 · prototype

```
void UNavigationSystemV1::SetSupportedAgentsMask(const FNavAgentSelector & InSupportedAgentsMask)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483058)

<a id="sym-1484628"></a>

## UNavigationSystemV1::GetSupportedAgentsMask

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 804 · function

```
FNavAgentSelector UNavigationSystemV1::GetSupportedAgentsMask() const
```

AST · строки 804–804

```
804 Возвращает SupportedAgentsMask
```

<a id="sym-1484629"></a>

## UNavigationSystemV1::ApplyWorldOffset

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 806 · prototype

```
void UNavigationSystemV1::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482864)

<a id="sym-1484630"></a>

## UNavigationSystemV1::IsNavigationDirty

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 809 · prototype

```
bool UNavigationSystemV1::IsNavigationDirty() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483014)

Комментарий исходника

```
checks if navigation/navmesh is dirty and needs to be rebuilt
```

<a id="sym-1484631"></a>

## UNavigationSystemV1::CanRebuildDirtyNavigation

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 812 · prototype

```
bool UNavigationSystemV1::CanRebuildDirtyNavigation() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483015)

Комментарий исходника

```
checks if dirty navigation data can rebuild itself
```

<a id="sym-1484632"></a>

## UNavigationSystemV1::SupportsNavigationGeneration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 814 · function

```
bool UNavigationSystemV1::SupportsNavigationGeneration() const
```

AST · строки 814–814

```
814 Возвращает bSupportRebuilding
```

<a id="sym-1484633"></a>

## UNavigationSystemV1::DirtyNavDataPackageOnNavigationGenerationFinished

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 816 · prototype

```
bool UNavigationSystemV1::DirtyNavDataPackageOnNavigationGenerationFinished() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483016)

<a id="sym-1484634"></a>

## UNavigationSystemV1::DoesPathIntersectBox

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 818 · prototype

```
bool UNavigationSystemV1::DoesPathIntersectBox(const FNavigationPath * Path,const FBox & Box,uint32 StartingIndex=0,FVector * AgentExtent=NULL)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483017)

<a id="sym-1484635"></a>

## UNavigationSystemV1::DoesPathIntersectBox

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 819 · prototype

```
bool UNavigationSystemV1::DoesPathIntersectBox(const FNavigationPath * Path,const FBox & Box,const FVector & AgentLocation,uint32 StartingIndex=0,FVector * AgentExtent=NULL)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483018)

<a id="sym-1484636"></a>

## UNavigationSystemV1::RegisterInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 824 · prototype

```
void UNavigationSystemV1::RegisterInvoker(AActor & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents,ENavigationInvokerPriority InPriority)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483025)

Комментарий исходника

```
----------------------------------------------------------------------//
Active tiles
----------------------------------------------------------------------//
```

<a id="sym-1484637"></a>

## UNavigationSystemV1::RegisterInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 826 · prototype

```
void UNavigationSystemV1::RegisterInvoker(const TWeakInterfacePtr<INavigationInvokerInterface> & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents,ENavigationInvokerPriority InPriority)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483026)

<a id="sym-1484638"></a>

## UNavigationSystemV1::UnregisterInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 828 · prototype

```
void UNavigationSystemV1::UnregisterInvoker(AActor & Invoker)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483027)

<a id="sym-1484639"></a>

## UNavigationSystemV1::UnregisterInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 830 · prototype

```
void UNavigationSystemV1::UnregisterInvoker(const TWeakInterfacePtr<INavigationInvokerInterface> & Invoker)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483028)

<a id="sym-1484640"></a>

## UNavigationSystemV1::RegisterNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 832 · prototype

```
void UNavigationSystemV1::RegisterNavigationInvoker(AActor & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents=FNavAgentSelector (),ENavigationInvokerPriority Priority=ENavigationInvokerPriority::Default)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483021)

<a id="sym-1484641"></a>

## UNavigationSystemV1::UnregisterNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 834 · prototype

```
void UNavigationSystemV1::UnregisterNavigationInvoker(AActor & Invoker)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483022)

<a id="sym-1484642"></a>

## UNavigationSystemV1::GetInvokerLocations

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 836 · function

```
const TArray<FNavigationInvokerRaw> & UNavigationSystemV1::GetInvokerLocations() const
```

Границы Ctags · строки 836–836

```
836 Возвращает InvokerLocations
```

<a id="sym-1484643"></a>

## UNavigationSystemV1::GetInvokersSeedBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 837 · function

```
const TArray<FBox> & UNavigationSystemV1::GetInvokersSeedBounds() const
```

Границы Ctags · строки 837–837

```
837 Возвращает InvokersSeedBounds
```

<a id="sym-1484644"></a>

## UNavigationSystemV1::UnregisterNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 844 · prototype

```
void UNavigationSystemV1::UnregisterNavData(ANavigationData * NavData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482869)

Комментарий исходника

```
@todo document
```

<a id="sym-1484645"></a>

## UNavigationSystemV1::UnregisterUnusedNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 849 · prototype

```
void UNavigationSystemV1::UnregisterUnusedNavData()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483057)

Комментарий исходника

```
Traverses SupportedAgents and for all agents not supported (i.e. filtered
out by SupportedAgentsMask) checks if there's a currently registered
NavigationData instance for that agent, and if so it unregisters that agent
```

<a id="sym-1484646"></a>

## UNavigationSystemV1::RequestRegistrationDeferred

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 852 · prototype

```
void UNavigationSystemV1::RequestRegistrationDeferred(ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482865)

Комментарий исходника

```
Adds NavData to registration candidates queue - NavDataRegistrationQueue
```

<a id="sym-1484647"></a>

## UNavigationSystemV1::ApplySupportedAgentsFilter

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 855 · prototype

```
void UNavigationSystemV1::ApplySupportedAgentsFilter()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483056)

<a id="sym-1484648"></a>

## UNavigationSystemV1::RegisterNavigationDataInstances

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 859 · prototype

```
void UNavigationSystemV1::RegisterNavigationDataInstances()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482816)

Комментарий исходника

```
Processes all NavigationData instances in UWorld owning navigation system instance, and registers
all previously unregistered
```

<a id="sym-1484649"></a>

## UNavigationSystemV1::ConditionalPopulateNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 864 · prototype

```
bool UNavigationSystemV1::ConditionalPopulateNavOctree()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482808)

Комментарий исходника

```
called in places where we need to spawn the NavOctree, but is checking additional conditions if we really want to do that
depending on navigation data setup among others 
@return true if NavOctree instance has been created, or if one is already present
```

<a id="sym-1484650"></a>

## UNavigationSystemV1::ConstructNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 867 · prototype

```
void UNavigationSystemV1::ConstructNavOctree()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482807)

Комментарий исходника

```
called to instantiate NavigationSystem's NavOctree instance
```

<a id="sym-1484651"></a>

## UNavigationSystemV1::ProcessRegistrationCandidates

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 870 · prototype

```
void UNavigationSystemV1::ProcessRegistrationCandidates()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482866)

Комментарий исходника

```
Processes registration of candidates queues via RequestRegistration and stored in NavDataRegistrationQueue
```

<a id="sym-1484652"></a>

## UNavigationSystemV1::ProcessCustomLinkPendingRegistration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 873 · prototype

```
void UNavigationSystemV1::ProcessCustomLinkPendingRegistration()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482867)

Комментарий исходника

```
Registers custom navigation links awaiting registration in the navigation object repository
```

<a id="sym-1484653"></a>

## UNavigationSystemV1::PerformNavigationBoundsUpdate

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 876 · prototype

```
void UNavigationSystemV1::PerformNavigationBoundsUpdate(const TArray<FNavigationBoundsUpdateRequest> & UpdateRequests)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482957)

Комментарий исходника

```
used to apply updates of nav volumes in navigation system's tick
```

<a id="sym-1484654"></a>

## UNavigationSystemV1::AddNavigationBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 879 · prototype

```
void UNavigationSystemV1::AddNavigationBounds(const FNavigationBounds & NewBounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482958)

Комментарий исходника

```
adds data to RegisteredNavBounds
```

<a id="sym-1484655"></a>

## UNavigationSystemV1::GatherNavigationBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 882 · prototype

```
void UNavigationSystemV1::GatherNavigationBounds()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482959)

Комментарий исходника

```
Searches for all valid navigation bounds in the world and stores them
```

<a id="sym-1484656"></a>

## UNavigationSystemV1::GetInvokerSeedLocations

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 886 · prototype

```
void UNavigationSystemV1::GetInvokerSeedLocations(const UWorld & InWorld,TArray<FVector,TInlineAllocator<32>> & OutSeedLocations)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482960)

Комментарий исходника

```
Get seed locations for invokers, @see InvokersMaximumDistanceFromSeed 
By default these are the player pawn locations. If a player controller has no pawn assigned, the player's camera location will be used instead.
```

<a id="sym-1484657"></a>

## UNavigationSystemV1::GetNavDataWithID

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 889 · prototype

```
ANavigationData * UNavigationSystemV1::GetNavDataWithID(const uint16 NavDataID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482891)

Комментарий исходника

```
@return pointer to ANavigationData instance of given ID, or NULL if it was not found. Note it looks only through registered navigation data
```

<a id="sym-1484658"></a>

## UNavigationSystemV1::GetNavigationElementForUObject

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 892 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationSystemV1::GetNavigationElementForUObject(const UObject *) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482893)

Комментарий исходника

```
@return Valid shared pointer on a FNavigationElement if the provided UObject is registered in the navigation system, an invalid one otherwise.
```

<a id="sym-1484659"></a>

## UNavigationSystemV1::GetNavigationElementHandleForUObject

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 895 · prototype

```
FNavigationElementHandle UNavigationSystemV1::GetNavigationElementHandleForUObject(const UObject *) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482892)

Комментарий исходника

```
@return Valid handle if the provided UObject is registered in the navigation system, FNavigationElementHandle::Invalid otherwise.
```

<a id="sym-1484660"></a>

## UNavigationSystemV1::RegisterComponentToNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 897 · prototype

```
void UNavigationSystemV1::RegisterComponentToNavOctree(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482895)

<a id="sym-1484661"></a>

## UNavigationSystemV1::UnregisterComponentToNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 898 · prototype

```
void UNavigationSystemV1::UnregisterComponentToNavOctree(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482900)

<a id="sym-1484662"></a>

## UNavigationSystemV1::ReleaseInitialBuildingLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 901 · prototype

```
void UNavigationSystemV1::ReleaseInitialBuildingLock()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482948)

<a id="sym-1484663"></a>

## UNavigationSystemV1::SupportsDynamicChanges

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 906 · prototype

```
bool UNavigationSystemV1::SupportsDynamicChanges(UWorld * World)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482896)

Комментарий исходника

```
----------------------------------------------------------------------//
navigation octree related functions
----------------------------------------------------------------------//
```

<a id="sym-1484664"></a>

## UNavigationSystemV1::AddNavigationElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 907 · prototype

```
FNavigationElementHandle UNavigationSystemV1::AddNavigationElement(UWorld * World,FNavigationElement && Element)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482897)

<a id="sym-1484665"></a>

## UNavigationSystemV1::RemoveNavigationElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 908 · prototype

```
void UNavigationSystemV1::RemoveNavigationElement(UWorld * World,FNavigationElementHandle ElementHandle)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482898)

<a id="sym-1484666"></a>

## UNavigationSystemV1::OnNavigationElementUpdated

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 909 · prototype

```
void UNavigationSystemV1::OnNavigationElementUpdated(UWorld * World,FNavigationElementHandle ElementHandle,FNavigationElement && Element)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482924)

<a id="sym-1484667"></a>

## UNavigationSystemV1::OnNavRelevantObjectRegistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 911 · prototype

```
void UNavigationSystemV1::OnNavRelevantObjectRegistered(UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482894)

<a id="sym-1484668"></a>

## UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 912 · prototype

```
void UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree(UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482922)

<a id="sym-1484669"></a>

## UNavigationSystemV1::OnNavRelevantObjectUnregistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 913 · prototype

```
void UNavigationSystemV1::OnNavRelevantObjectUnregistered(UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482899)

<a id="sym-1484670"></a>

## UNavigationSystemV1::OnComponentRegistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 915 · prototype

```
void UNavigationSystemV1::OnComponentRegistered(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482941)

<a id="sym-1484671"></a>

## UNavigationSystemV1::OnComponentUnregistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 916 · prototype

```
void UNavigationSystemV1::OnComponentUnregistered(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482942)

<a id="sym-1484672"></a>

## UNavigationSystemV1::RegisterComponent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 917 · prototype

```
void UNavigationSystemV1::RegisterComponent(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482943)

<a id="sym-1484673"></a>

## UNavigationSystemV1::UnregisterComponent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 918 · prototype

```
void UNavigationSystemV1::UnregisterComponent(UActorComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482944)

<a id="sym-1484674"></a>

## UNavigationSystemV1::OnActorRegistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 919 · prototype

```
void UNavigationSystemV1::OnActorRegistered(AActor * Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482945)

<a id="sym-1484675"></a>

## UNavigationSystemV1::OnActorUnregistered

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 920 · prototype

```
void UNavigationSystemV1::OnActorUnregistered(AActor * Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482946)

<a id="sym-1484676"></a>

## UNavigationSystemV1::UpdateActorInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 923 · prototype

```
void UNavigationSystemV1::UpdateActorInNavOctree(AActor & Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482925)

Комментарий исходника

```
update navoctree entry for specified actor/component
```

<a id="sym-1484677"></a>

## UNavigationSystemV1::UpdateComponentInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 924 · prototype

```
void UNavigationSystemV1::UpdateComponentInNavOctree(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482926)

<a id="sym-1484678"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 926 · prototype

```
void UNavigationSystemV1::UpdateActorAndComponentsInNavOctree(AActor & Actor,bool bUpdateAttachedActors=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482928)

Комментарий исходника

```
update all navoctree entries for actor and its components
```

<a id="sym-1484679"></a>

## UNavigationSystemV1::UpdateNavOctreeAfterMove

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 928 · prototype

```
void UNavigationSystemV1::UpdateNavOctreeAfterMove(USceneComponent * Comp)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482933)

Комментарий исходника

```
update all navoctree entries for actor and its non scene components after root movement
```

<a id="sym-1484680"></a>

## UNavigationSystemV1::RegisterNavRelevantObjectStatic

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 932 · prototype

```
void UNavigationSystemV1::RegisterNavRelevantObjectStatic(const INavRelevantInterface & NavRelevantObject,const UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482917)

Комментарий исходника

```
Fetches the repository from the provided object and registers the object with it.
```

<a id="sym-1484681"></a>

## UNavigationSystemV1::RegisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 935 · prototype

```
void UNavigationSystemV1::RegisterNavRelevantObjectInternal(const INavRelevantInterface & NavRelevantObject,const UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482918)

Комментарий исходника

```
Similar to UnregisterNavRelevantObjectStatic but uses the cached repository.
```

<a id="sym-1484682"></a>

## UNavigationSystemV1::UnregisterNavRelevantObjectStatic

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 938 · prototype

```
void UNavigationSystemV1::UnregisterNavRelevantObjectStatic(const UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482919)

Комментарий исходника

```
Fetches the repository from the provided object and unregisters the object with it.
```

<a id="sym-1484683"></a>

## UNavigationSystemV1::UnregisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 941 · prototype

```
void UNavigationSystemV1::UnregisterNavRelevantObjectInternal(const UObject & Object)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482920)

Комментарий исходника

```
Similar to UnregisterNavRelevantObjectStatic but uses the cached repository.
```

<a id="sym-1484684"></a>

## UNavigationSystemV1::UpdateNavRelevantObjectInNavOctreeStatic

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 948 · prototype

```
void UNavigationSystemV1::UpdateNavRelevantObjectInNavOctreeStatic(const INavRelevantInterface & InNavRelevantObject,const UObject & InObject,UNavigationSystemV1 * InNavigationSystem,TFunctionRef<void (UNavigationSystemV1 &,const TSharedRef<const FNavigationElement> &)> InCallback)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482921)

Комментарий исходника

```
In actor/component code paths it is possible that updates get called without a previous call to register (wasn't relevant at that time).
In those cases we create a new, or an updated, navigation element if needed.
@note Method expects only navigation relevant objects and will ensure otherwise.
```

<a id="sym-1484685"></a>

## UNavigationSystemV1::GetAllAttachedActors

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 961 · prototype

```
int32 UNavigationSystemV1::GetAllAttachedActors(const AActor & RootActor,TArray<AActor * > & OutAttachedActors)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482934)

Комментарий исходника

```
A helper function that gathers all actors attached to RootActor and fetches 
them back. The function does consider multi-level attachments.
@param RootActor The reference actor to get the attached actors from.
@param OutAttachedActors is getting reset at the beginning of the function. 
	When done it is guaranteed to contain unique, non-null ptrs. It 
	will not include RootActor.
@return the number of unique attached actors
```

<a id="sym-1484686"></a>

## UNavigationSystemV1::UpdateAttachedActorsInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 964 · prototype

```
void UNavigationSystemV1::UpdateAttachedActorsInNavOctree(AActor & RootActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482935)

Комментарий исходника

```
updates navoctree information on actors attached to RootActor
```

<a id="sym-1484687"></a>

## UNavigationSystemV1::ClearNavOctreeAll

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 968 · prototype

```
void UNavigationSystemV1::ClearNavOctreeAll(AActor * Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482937)

Комментарий исходника

```
removes all navoctree entries for actor and its components
```

<a id="sym-1484688"></a>

## UNavigationSystemV1::UpdateNavOctreeBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 971 · prototype

```
void UNavigationSystemV1::UpdateNavOctreeBounds(AActor * Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482936)

Комментарий исходника

```
updates bounds of all components implementing INavRelevantInterface
```

<a id="sym-1484689"></a>

## UNavigationSystemV1::AddDirtyArea

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 973 · prototype

```
void UNavigationSystemV1::AddDirtyArea(const FBox & NewArea,ENavigationDirtyFlag Flags,const FName & DebugReason=NAME_None)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482901)

<a id="sym-1484690"></a>

## UNavigationSystemV1::AddDirtyArea

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 974 · prototype

```
void UNavigationSystemV1::AddDirtyArea(const FBox & NewArea,ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc,const FName & DebugReason=NAME_None)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482902)

<a id="sym-1484691"></a>

## UNavigationSystemV1::AddDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 975 · prototype

```
void UNavigationSystemV1::AddDirtyAreas(const TArray<FBox> & NewAreas,ENavigationDirtyFlag Flags,const FName & DebugReason=NAME_None)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482903)

<a id="sym-1484692"></a>

## UNavigationSystemV1::HasDirtyAreasQueued

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 976 · prototype

```
bool UNavigationSystemV1::HasDirtyAreasQueued() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482906)

<a id="sym-1484693"></a>

## UNavigationSystemV1::GetNumDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 977 · prototype

```
int32 UNavigationSystemV1::GetNumDirtyAreas() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482904)

<a id="sym-1484694"></a>

## UNavigationSystemV1::GetDirtyAreaWarningSizeThreshold

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 978 · function

```
float UNavigationSystemV1::GetDirtyAreaWarningSizeThreshold() const
```

AST · строки 978–978

```
978 Возвращает DirtyAreaWarningSizeThreshold
```

<a id="sym-1484695"></a>

## UNavigationSystemV1::GetNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 980 · function

```
const FNavigationOctree * UNavigationSystemV1::GetNavOctree() const
```

Возвращает результат DefaultOctreeController.GetOctree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–980

```
980 Возвращает DefaultOctreeController.GetOctree()
```

<a id="sym-1484696"></a>

## UNavigationSystemV1::GetMutableNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 981 · function

```
FNavigationOctree * UNavigationSystemV1::GetMutableNavOctree()
```

Возвращает результат DefaultOctreeController.GetMutableOctree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–981

```
981 Возвращает DefaultOctreeController.GetMutableOctree()
```

<a id="sym-1484697"></a>

## UNavigationSystemV1::GetNavOctreeIdForElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 983 · function

```
const FOctreeElementId2 * UNavigationSystemV1::GetNavOctreeIdForElement(FNavigationElementHandle Element) const
```

Возвращает результат DefaultOctreeController.GetNavOctreeIdForElement с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает DefaultOctreeController.GetNavOctreeIdForElement(Element)
```

<a id="sym-1484698"></a>

## UNavigationSystemV1::HasPendingUpdateForElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 988 · function

```
bool UNavigationSystemV1::HasPendingUpdateForElement(FNavigationElementHandle Element) const
```

Возвращает результат DefaultOctreeController.HasPendingUpdateForElement с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает DefaultOctreeController.HasPendingUpdateForElement(Element)
```

<a id="sym-1484699"></a>

## UNavigationSystemV1::FlushPendingOperations

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 993 · prototype

```
void UNavigationSystemV1::FlushPendingOperations()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482913)

<a id="sym-1484700"></a>

## UNavigationSystemV1::ProcessPendingOctreeUpdates

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 996 · prototype

```
void UNavigationSystemV1::ProcessPendingOctreeUpdates()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482912)

Комментарий исходника

```
Update any pending FNavigationDirtyElement in the navigation system default navigation octree.
```

<a id="sym-1484701"></a>

## UNavigationSystemV1::ResetDefaultDirtyAreasController

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 999 · prototype

```
void UNavigationSystemV1::ResetDefaultDirtyAreasController()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482905)

<a id="sym-1484702"></a>

## UNavigationSystemV1::RemoveFromNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1001 · prototype

```
void UNavigationSystemV1::RemoveFromNavOctree(const FOctreeElementId2 & ElementId,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482911)

<a id="sym-1484703"></a>

## UNavigationSystemV1::GetDataForElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1004 · prototype

```
const FNavigationRelevantData * UNavigationSystemV1::GetDataForElement(FNavigationElementHandle Element) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482915)

<a id="sym-1484704"></a>

## UNavigationSystemV1::GetMutableDataForElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1006 · prototype

```
FNavigationRelevantData * UNavigationSystemV1::GetMutableDataForElement(FNavigationElementHandle Element)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482916)

<a id="sym-1484705"></a>

## UNavigationSystemV1::FindElementsInNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1009 · prototype

```
void UNavigationSystemV1::FindElementsInNavOctree(const FBox & QueryBox,const FNavigationOctreeFilter & Filter,TArray<FNavigationOctreeElement> & Elements)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482947)

Комментарий исходника

```
find all elements in navigation octree within given box (intersection)
```

<a id="sym-1484706"></a>

## UNavigationSystemV1::UpdateNavOctreeElement

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1012 · prototype

```
void UNavigationSystemV1::UpdateNavOctreeElement(FNavigationElementHandle Handle,const TSharedRef<const FNavigationElement> & Element,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482938)

Комментарий исходника

```
update single element in navoctree
```

<a id="sym-1484707"></a>

## UNavigationSystemV1::UpdateNavOctreeElementBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1015 · prototype

```
bool UNavigationSystemV1::UpdateNavOctreeElementBounds(FNavigationElementHandle Handle,const FBox & NewBounds,TConstArrayView<FBox> DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482939)

Комментарий исходника

```
update element's bounds in navigation octree and mark only specified area as dirty, doesn't re-export geometry
```

<a id="sym-1484708"></a>

## UNavigationSystemV1::ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1018 · prototype

```
bool UNavigationSystemV1::ReplaceAreaInOctreeData(FNavigationElementHandle Handle,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool bReplaceChildClasses=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482940)

Комментарий исходника

```
fetched element's data from the octree and replaces occurrences of OldArea with NewArea
```

<a id="sym-1484709"></a>

## UNavigationSystemV1::RegisterCustomLink

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1023 · prototype

```
void UNavigationSystemV1::RegisterCustomLink(INavLinkCustomInterface & CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482870)

Комментарий исходника

```
----------------------------------------------------------------------//
Custom navigation links
----------------------------------------------------------------------//
```

<a id="sym-1484710"></a>

## UNavigationSystemV1::UnregisterCustomLink

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1024 · prototype

```
void UNavigationSystemV1::UnregisterCustomLink(INavLinkCustomInterface & CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482871)

<a id="sym-1484711"></a>

## UNavigationSystemV1::GetNumCustomLinks

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1025 · function

```
int32 UNavigationSystemV1::GetNumCustomLinks() const
```

Возвращает результат CustomNavLinksMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1025

```
1025 Возвращает CustomNavLinksMap.Num()
```

<a id="sym-1484712"></a>

## UNavigationSystemV1::RequestCustomLinkRegistering

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1027 · prototype

```
void UNavigationSystemV1::RequestCustomLinkRegistering(INavLinkCustomInterface & CustomLink,UObject * OwnerOb)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482874)

<a id="sym-1484713"></a>

## UNavigationSystemV1::RequestCustomLinkUnregistering

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1028 · prototype

```
void UNavigationSystemV1::RequestCustomLinkUnregistering(INavLinkCustomInterface & CustomLink,UObject * ObjectOb)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482875)

<a id="sym-1484714"></a>

## UNavigationSystemV1::GetCustomLink

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1031 · function

```
INavLinkCustomInterface * UNavigationSystemV1::GetCustomLink(uint32 UniqueLinkId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1031–1031

```
1031 Возвращает nullptr
```

<a id="sym-1484715"></a>

## UNavigationSystemV1::GetCustomLink

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1034 · prototype

```
INavLinkCustomInterface * UNavigationSystemV1::GetCustomLink(FNavLinkId UniqueLinkId) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482872)

Комментарий исходника

```
find custom link by unique ID
```

<a id="sym-1484716"></a>

## UNavigationSystemV1::UpdateCustomLink

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1037 · prototype

```
void UNavigationSystemV1::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482873)

Комментарий исходника

```
updates custom link for all active navigation data instances
```

<a id="sym-1484717"></a>

## UNavigationSystemV1::ComputeCustomLinkBounds

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1040 · prototype

```
FBox UNavigationSystemV1::ComputeCustomLinkBounds(const INavLinkCustomInterface & CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482876)

Комментарий исходника

```
Return a Bounding Box containing the navlink points
```

<a id="sym-1484718"></a>

## UNavigationSystemV1::RequestAreaRegistering

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1045 · prototype

```
void UNavigationSystemV1::RequestAreaRegistering(UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482879)

Комментарий исходника

```
----------------------------------------------------------------------//
Areas
----------------------------------------------------------------------//
```

<a id="sym-1484719"></a>

## UNavigationSystemV1::RequestAreaUnregistering

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1046 · prototype

```
void UNavigationSystemV1::RequestAreaUnregistering(UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482877)

<a id="sym-1484720"></a>

## UNavigationSystemV1::GetSupportedAgentIndex

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1049 · prototype

```
int32 UNavigationSystemV1::GetSupportedAgentIndex(const ANavigationData * NavData) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482882)

Комментарий исходника

```
find index in SupportedAgents array for given navigation data
```

<a id="sym-1484721"></a>

## UNavigationSystemV1::GetSupportedAgentIndex

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1052 · prototype

```
int32 UNavigationSystemV1::GetSupportedAgentIndex(const FNavAgentProperties & NavAgent) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482883)

Комментарий исходника

```
find index in SupportedAgents array for agent type
```

<a id="sym-1484722"></a>

## UNavigationSystemV1::DescribeFilterFlags

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1059 · prototype

```
void UNavigationSystemV1::DescribeFilterFlags(UEnum * FlagsEnum) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482884)

Комментарий исходника

```
prepare descriptions of navigation flags in UNavigationQueryFilter class: using enum
```

<a id="sym-1484723"></a>

## UNavigationSystemV1::DescribeFilterFlags

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1062 · prototype

```
void UNavigationSystemV1::DescribeFilterFlags(const TArray<FString> & FlagsDesc) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482885)

Комментарий исходника

```
prepare descriptions of navigation flags in UNavigationQueryFilter class: using array
```

<a id="sym-1484724"></a>

## UNavigationSystemV1::ResetCachedFilter

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1065 · prototype

```
void UNavigationSystemV1::ResetCachedFilter(TSubclassOf<UNavigationQueryFilter> FilterClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482886)

Комментарий исходника

```
removes cached filters from currently registered navigation data
```

<a id="sym-1484725"></a>

## UNavigationSystemV1::Build

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1072 · prototype

```
void UNavigationSystemV1::Build()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482961)

Комментарий исходника

```
Triggers navigation building on all eligible navigation data.
```

<a id="sym-1484726"></a>

## UNavigationSystemV1::CancelBuild

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1075 · prototype

```
void UNavigationSystemV1::CancelBuild()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482962)

Комментарий исходника

```
Cancels all currently running navigation builds
```

<a id="sym-1484727"></a>

## UNavigationSystemV1::OnPIEStart

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1078 · prototype

```
void UNavigationSystemV1::OnPIEStart()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482969)

Комментарий исходника

```
@todo document
```

<a id="sym-1484728"></a>

## UNavigationSystemV1::OnPIEEnd

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1080 · prototype

```
void UNavigationSystemV1::OnPIEEnd()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482970)

Комментарий исходника

```
@todo document
```

<a id="sym-1484729"></a>

## UNavigationSystemV1::IsNavigationBuildingLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1083 · function

```
bool UNavigationSystemV1::IsNavigationBuildingLocked(uint8 Flags=~0) const
```

AST · строки 1083–1083

```
1083 Возвращает (NavBuildingLockFlags & Flags) != 0
```

<a id="sym-1484730"></a>

## UNavigationSystemV1::IsNavigationBuildingPermanentlyLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1086 · function

```
bool UNavigationSystemV1::IsNavigationBuildingPermanentlyLocked() const
```

AST · строки 1086–1089

```
1088 Возвращает (NavBuildingLockFlags & ~ENavigationBuildLock::InitialLock) != 0
```

<a id="sym-1484731"></a>

## UNavigationSystemV1::IsNavigationOctreeLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1092 · function

```
bool UNavigationSystemV1::IsNavigationOctreeLocked() const
```

Возвращает результат DefaultOctreeController.IsNavigationOctreeLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1092

```
1092 Возвращает DefaultOctreeController.IsNavigationOctreeLocked()
```

<a id="sym-1484732"></a>

## UNavigationSystemV1::OnNavigationBoundsUpdated

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1096 · prototype

```
void UNavigationSystemV1::OnNavigationBoundsUpdated(ANavMeshBoundsVolume * NavVolume)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482951)

Комментарий исходника

```
@todo document
```

<a id="sym-1484733"></a>

## UNavigationSystemV1::OnNavigationBoundsAdded

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1097 · prototype

```
void UNavigationSystemV1::OnNavigationBoundsAdded(ANavMeshBoundsVolume * NavVolume)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482952)

<a id="sym-1484734"></a>

## UNavigationSystemV1::OnNavigationBoundsRemoved

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1098 · prototype

```
void UNavigationSystemV1::OnNavigationBoundsRemoved(ANavMeshBoundsVolume * NavVolume)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482953)

<a id="sym-1484735"></a>

## UNavigationSystemV1::IsNavigationBuildInProgress

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1101 · prototype

```
bool UNavigationSystemV1::IsNavigationBuildInProgress()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482976)

Комментарий исходника

```
determines whether any generator is performing navigation building actions at the moment, dirty areas are also checked
```

<a id="sym-1484736"></a>

## UNavigationSystemV1::OnNavigationGenerationFinished

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1103 · prototype

```
void UNavigationSystemV1::OnNavigationGenerationFinished(ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482977)

<a id="sym-1484737"></a>

## UNavigationSystemV1::GetNumRemainingBuildTasks

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1106 · prototype

```
int32 UNavigationSystemV1::GetNumRemainingBuildTasks() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482978)

Комментарий исходника

```
Used to display "navigation building in progress" counter
```

<a id="sym-1484738"></a>

## UNavigationSystemV1::GetNumRunningBuildTasks

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1109 · prototype

```
int32 UNavigationSystemV1::GetNumRunningBuildTasks() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482979)

Комментарий исходника

```
Number of currently running tasks
```

<a id="sym-1484739"></a>

## UNavigationSystemV1::DoInitialSetup

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1113 · prototype

```
void UNavigationSystemV1::DoInitialSetup()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482803)

Комментарий исходника

```
Sets up SuportedAgents and NavigationDataCreators. Override it to add additional setup, but make sure to call Super implementation
```

<a id="sym-1484740"></a>

## UNavigationSystemV1::UpdateAbstractNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1116 · prototype

```
void UNavigationSystemV1::UpdateAbstractNavData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482804)

Комментарий исходника

```
Find or create abstract nav data
```

<a id="sym-1484741"></a>

## UNavigationSystemV1::AddLevelToOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1120 · prototype

```
void UNavigationSystemV1::AddLevelToOctree(ULevel & Level)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482982)

Комментарий исходника

```
Called during ConditionalPopulateNavOctree and gives subclassess a chance
to influence what gets added
```

<a id="sym-1484742"></a>

## UNavigationSystemV1::OnBeginTearingDown

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1123 · prototype

```
void UNavigationSystemV1::OnBeginTearingDown(UWorld * World)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482813)

Комментарий исходника

```
Called as part of UWorld::BeginTearingDown
```

<a id="sym-1484743"></a>

## UNavigationSystemV1::CleanUp

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1127 · prototype

```
void UNavigationSystemV1::CleanUp(const FNavigationSystem::ECleanupMode Mode=FNavigationSystem::ECleanupMode::CleanupUnsafe)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482990)

Комментарий исходника

```
Called upon UWorld destruction to release what needs to be released
```

<a id="sym-1484744"></a>

## UNavigationSystemV1::OnInitializeActors

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1132 · prototype

```
void UNavigationSystemV1::OnInitializeActors()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482812)

Комментарий исходника

```
Called when owner-UWorld initializes actors
```

<a id="sym-1484745"></a>

## UNavigationSystemV1::OnWorldInitDone

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1135 · prototype

```
void UNavigationSystemV1::OnWorldInitDone(FNavigationSystemRunMode Mode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482814)

<a id="sym-1484746"></a>

## UNavigationSystemV1::IsWorldInitDone

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1138 · function

```
bool UNavigationSystemV1::IsWorldInitDone() const
```

AST · строки 1138–1138

```
1138 Возвращает bWorldInitDone
```

<a id="sym-1484747"></a>

## UNavigationSystemV1::IsInitialized

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1139 · function

```
bool UNavigationSystemV1::IsInitialized() const
```

AST · строки 1139–1139

```
1139 Возвращает bWorldInitDone
```

<a id="sym-1484748"></a>

## UNavigationSystemV1::GetRunMode

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1141 · function

```
FNavigationSystemRunMode UNavigationSystemV1::GetRunMode() const
```

AST · строки 1141–1141

```
1141 Возвращает OperationMode
```

<a id="sym-1484749"></a>

## UNavigationSystemV1::InitializeLevelCollisions

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1144 · prototype

```
void UNavigationSystemV1::InitializeLevelCollisions()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482949)

Комментарий исходника

```
adds BSP collisions of currently streamed in levels to octree
```

<a id="sym-1484750"></a>

## UNavigationSystemV1::AddNavigationBuildLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1152 · prototype

```
void UNavigationSystemV1::AddNavigationBuildLock(uint8 Flags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482971)

<a id="sym-1484751"></a>

## UNavigationSystemV1::RemoveNavigationBuildLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1153 · prototype

```
void UNavigationSystemV1::RemoveNavigationBuildLock(uint8 Flags,const ELockRemovalRebuildAction RebuildAction=ELockRemovalRebuildAction::Rebuild)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482972)

<a id="sym-1484752"></a>

## UNavigationSystemV1::SetNavigationOctreeLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1155 · prototype

```
void UNavigationSystemV1::SetNavigationOctreeLock(bool bLock)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482973)

<a id="sym-1484753"></a>

## UNavigationSystemV1::GetIsAutoUpdateEnabled

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1159 · function

```
bool UNavigationSystemV1::GetIsAutoUpdateEnabled() const
```

AST · строки 1159–1159

```
1159 Возвращает bNavigationAutoUpdateEnabled
```

<a id="sym-1484754"></a>

## UNavigationSystemV1::SetNavigationAutoUpdateEnabled

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1163 · prototype

```
void UNavigationSystemV1::SetNavigationAutoUpdateEnabled(bool bNewEnable,UNavigationSystemBase * InNavigationSystem)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482822)

Комментарий исходника

```
allow editor to toggle whether seamless navigation building is enabled
```

<a id="sym-1484755"></a>

## UNavigationSystemV1::IsNavigationRegisterLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1165 · function

```
bool UNavigationSystemV1::IsNavigationRegisterLocked() const
```

Результат определяет оператор != для левого операнда NavUpdateLockFlags и правого операнда 0.

AST · строки 1165–1165

```
1165 Возвращает NavUpdateLockFlags != 0
```

<a id="sym-1484756"></a>

## UNavigationSystemV1::IsNavigationUnregisterLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1166 · function

```
bool UNavigationSystemV1::IsNavigationUnregisterLocked() const
```

AST · строки 1166–1166

```
1166 Возвращает NavUpdateLockFlags && !(NavUpdateLockFlags & ENavigationLockReason::AllowUnregister)
```

<a id="sym-1484757"></a>

## UNavigationSystemV1::IsNavigationUpdateLocked

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1167 · function

```
bool UNavigationSystemV1::IsNavigationUpdateLocked() const
```

Возвращает результат IsNavigationRegisterLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1167

```
1167 Возвращает IsNavigationRegisterLocked()
```

<a id="sym-1484758"></a>

## UNavigationSystemV1::AddNavigationUpdateLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1168 · function

```
void UNavigationSystemV1::AddNavigationUpdateLock(uint8 Flags)
```

AST · строки 1168–1168

```
1168 Обновляет NavUpdateLockFlags операцией |= с Flags
```

<a id="sym-1484759"></a>

## UNavigationSystemV1::RemoveNavigationUpdateLock

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1169 · function

```
void UNavigationSystemV1::RemoveNavigationUpdateLock(uint8 Flags)
```

AST · строки 1169–1169

```
1169 Обновляет NavUpdateLockFlags операцией &= с ~Flags
```

<a id="sym-1484760"></a>

## UNavigationSystemV1::UpdateLevelCollision

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1171 · prototype

```
void UNavigationSystemV1::UpdateLevelCollision(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482950)

<a id="sym-1484761"></a>

## UNavigationSystemV1::IsSetUpForLazyGeometryExporting

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1175 · function

```
bool UNavigationSystemV1::IsSetUpForLazyGeometryExporting() const
```

AST · строки 1175–1175

```
1175 Возвращает bGenerateNavigationOnlyAroundNavigationInvokers
```

<a id="sym-1484762"></a>

## UNavigationSystemV1::GetCurrent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1177 · prototype

```
UNavigationSystemV1 * UNavigationSystemV1::GetCurrent(UWorld * World)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482889)

<a id="sym-1484763"></a>

## UNavigationSystemV1::GetCurrent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1178 · prototype

```
UNavigationSystemV1 * UNavigationSystemV1::GetCurrent(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482890)

<a id="sym-1484764"></a>

## UNavigationSystemV1::InitializeForWorld

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1180 · prototype

```
void UNavigationSystemV1::InitializeForWorld(UWorld & World,FNavigationSystemRunMode Mode)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482888)

<a id="sym-1484765"></a>

## UNavigationSystemV1::GetNavAgentPropertiesArray

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1183 · prototype

```
void UNavigationSystemV1::GetNavAgentPropertiesArray(TArray<FNavAgentProperties> & OutNavAgentProperties) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482844)

Комментарий исходника

```
Fetch the array of all nav-agent properties.
```

<a id="sym-1484766"></a>

## UNavigationSystemV1::ShouldUpdateNavOctreeOnComponentChange

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1185 · function

```
bool UNavigationSystemV1::ShouldUpdateNavOctreeOnComponentChange()
```

AST с фрагментами · строки 1185–1192

```
1187 Возвращает (bUpdateNavOctreeOnComponentChange && !bStaticRuntimeNavigation) #if WITH_EDITOR || (GIsEditor && !GIsPlayInEditorWorld) #endif
```

<a id="sym-1484767"></a>

## UNavigationSystemV1::ShouldCreateNavigationSystemInstance

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1199 · prototype

```
bool UNavigationSystemV1::ShouldCreateNavigationSystemInstance(const UWorld * World) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482887)

Комментарий исходника

```
Indicates whether navigation is allowed for a given world.
@param World The world in which the navigation would be used
@return whether the navigation system can be used in the specified world or not
```

<a id="sym-1484768"></a>

## UNavigationSystemV1::IsNavigationSystemStatic

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1201 · function

```
bool UNavigationSystemV1::IsNavigationSystemStatic()
```

AST · строки 1201–1209

```
1203 Ветка препроцессора — #if WITH_EDITOR
1204   Возвращает (bStaticRuntimeNavigation && !(GIsEditor && !GIsPlayInEditorWorld)) || IsRunningCookCommandlet()
1206   Ветка препроцессора — #else
1207     Возвращает bStaticRuntimeNavigation
```

<a id="sym-1484769"></a>

## UNavigationSystemV1::ConfigureAsStatic

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1218 · prototype

```
void UNavigationSystemV1::ConfigureAsStatic(bool bEnableStatic=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482801)

Комментарий исходника

```
call with bEnableStatic == true to signal the NavigationSystem it doesn't need to store
any navigation-generation-related data at game runtime, because 
nothing is going to use it anyway. This will short-circuit all code related 
to navmesh rebuilding, so use it only if you have fully static navigation in 
your game. bEnableStatic = false will reset the mechanism.
Note: this is not a runtime switch. It's highly advisable not to call it manually and 
use UNavigationSystemModuleConfig.bStrictlyStatic instead
```

<a id="sym-1484770"></a>

## UNavigationSystemV1::SetUpdateNavOctreeOnComponentChange

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1220 · prototype

```
void UNavigationSystemV1::SetUpdateNavOctreeOnComponentChange(bool bNewUpdateOnComponentChange)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482802)

<a id="sym-1484771"></a>

## UNavigationSystemV1::HandleCycleNavDrawnCommand

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1225 · prototype

```
bool UNavigationSystemV1::HandleCycleNavDrawnCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483010)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1484772"></a>

## UNavigationSystemV1::HandleCountNavMemCommand

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1226 · prototype

```
bool UNavigationSystemV1::HandleCountNavMemCommand()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483011)

<a id="sym-1484773"></a>

## UNavigationSystemV1::CycleNavigationDataDrawn

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1231 · prototype

```
void UNavigationSystemV1::CycleNavigationDataDrawn()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483013)

Комментарий исходника

```
----------------------------------------------------------------------//
debug
----------------------------------------------------------------------//
```

<a id="sym-1484774"></a>

## UNavigationSystemV1::GetMutableNavRegenTimeSliceManager

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1233 · function

```
FNavRegenTimeSliceManager & UNavigationSystemV1::GetMutableNavRegenTimeSliceManager()
```

Границы Ctags · строки 1233–1233

```
1233 Возвращает NavRegenTimeSliceManager
```

<a id="sym-1484775"></a>

## UNavigationSystemV1::GetOperationMode

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1235 · function

```
FNavigationSystemRunMode UNavigationSystemV1::GetOperationMode() const
```

AST · строки 1235–1235

```
1235 Возвращает OperationMode
```

<a id="sym-1484776"></a>

## UNavigationSystemV1::OnPostLoadMap

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1310 · prototype

```
void UNavigationSystemV1::OnPostLoadMap(UWorld * LoadedWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482985)

Комментарий исходника

```
delegate handler for PostLoadMap event
```

<a id="sym-1484777"></a>

## UNavigationSystemV1::OnMapOpened

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1313 · prototype

```
void UNavigationSystemV1::OnMapOpened(const FString & Filename,bool bAsTemplate)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482986)

<a id="sym-1484778"></a>

## UNavigationSystemV1::OnActorMoved

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1316 · prototype

```
void UNavigationSystemV1::OnActorMoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482987)

Комментарий исходника

```
delegate handler for ActorMoved events
```

<a id="sym-1484779"></a>

## UNavigationSystemV1::OnNavigationDirtied

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1320 · prototype

```
void UNavigationSystemV1::OnNavigationDirtied(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482988)

Комментарий исходника

```
delegate handler called when navigation is dirtied
```

<a id="sym-1484780"></a>

## UNavigationSystemV1::OnReloadComplete

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1325 · prototype

```
void UNavigationSystemV1::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482989)

Комментарий исходника

```
called to notify NavigationSystem about finished reload
```

<a id="sym-1484781"></a>

## UNavigationSystemV1::RegisterNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1331 · prototype

```
ERegistrationResult UNavigationSystemV1::RegisterNavData(ANavigationData * NavData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482868)

Комментарий исходника

```
Registers given navigation data with this Navigation System.
@return RegistrationSuccessful if registration was successful, other results mean it failed
@see ERegistrationResult
```

<a id="sym-1484782"></a>

## UNavigationSystemV1::RegisterNavAreaClass

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1334 · prototype

```
void UNavigationSystemV1::RegisterNavAreaClass(UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482880)

Комментарий исходника

```
tries to register navigation area
```

<a id="sym-1484783"></a>

## UNavigationSystemV1::UnregisterNavAreaClass

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1337 · prototype

```
void UNavigationSystemV1::UnregisterNavAreaClass(UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482878)

Комментарий исходника

```
tries to unregister navigation area
```

<a id="sym-1484784"></a>

## UNavigationSystemV1::OnNavigationAreaEvent

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1339 · prototype

```
void UNavigationSystemV1::OnNavigationAreaEvent(UClass * AreaClass,ENavAreaEvent::Type Event)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482881)

<a id="sym-1484785"></a>

## UNavigationSystemV1::RegisterNavigationElementWithNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1341 · prototype

```
FSetElementId UNavigationSystemV1::RegisterNavigationElementWithNavOctree(const TSharedRef<const FNavigationElement> & Element,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482907)

<a id="sym-1484786"></a>

## UNavigationSystemV1::UnregisterNavigationElementWithOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1343 · prototype

```
void UNavigationSystemV1::UnregisterNavigationElementWithOctree(const TSharedRef<const FNavigationElement> & Element,int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482910)

<a id="sym-1484787"></a>

## UNavigationSystemV1::GetNavOctreeElementData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1346 · prototype

```
bool UNavigationSystemV1::GetNavOctreeElementData(FNavigationElementHandle Element,ENavigationDirtyFlag & OutDirtyFlags,FBox & OutDirtyBounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482909)

Комментарий исходника

```
read element data from navigation octree
```

<a id="sym-1484788"></a>

## UNavigationSystemV1::AddElementToNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1351 · prototype

```
void UNavigationSystemV1::AddElementToNavOctree(const FNavigationDirtyElement & DirtyElement)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482908)

Комментарий исходника

```
Adds given element to NavOctree. No check for owner's validity are performed, 
nor its presence in NavOctree - function assumes callee responsibility 
in this regard *
```

<a id="sym-1484789"></a>

## UNavigationSystemV1::SetCrowdManager

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1353 · prototype

```
void UNavigationSystemV1::SetCrowdManager(UCrowdManagerBase * NewCrowdManager)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482818)

<a id="sym-1484790"></a>

## UNavigationSystemV1::AddLevelCollisionToOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1356 · prototype

```
void UNavigationSystemV1::AddLevelCollisionToOctree(ULevel * Level)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482983)

Комментарий исходника

```
Add BSP collision data to navigation octree
```

<a id="sym-1484791"></a>

## UNavigationSystemV1::RemoveLevelCollisionFromOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1359 · prototype

```
void UNavigationSystemV1::RemoveLevelCollisionFromOctree(ULevel * Level)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482984)

Комментарий исходника

```
Remove BSP collision data from navigation octree
```

<a id="sym-1484792"></a>

## UNavigationSystemV1::SpawnMissingNavigationData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1361 · prototype

```
void UNavigationSystemV1::SpawnMissingNavigationData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482963)

<a id="sym-1484793"></a>

## UNavigationSystemV1::FillInstantiatedDataMask

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1369 · prototype

```
uint8 UNavigationSystemV1::FillInstantiatedDataMask(TBitArray<> & OutInstantiatedMask,ULevel * InLevel=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482964)

Комментарий исходника

```
Fills a mask indicating which navigation data associated to the supported agent mask are already instantiated.
@param OutInstantiatedMask The mask that will represent already instantiated navigation data.
@param InLevel If specified will be used to search for navigation data; will use the owning world otherwise.
@return Number of instantiated navigation data.
```

<a id="sym-1484794"></a>

## UNavigationSystemV1::SpawnMissingNavigationDataInLevel

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1376 · prototype

```
void UNavigationSystemV1::SpawnMissingNavigationDataInLevel(const TBitArray<> & InInstantiatedMask,ULevel * InLevel=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482966)

Комментарий исходника

```
Spawns missing navigation data.
@param InInstantiatedMask The mask representing already instantiated navigation data.
@param InLevel Level in which the new data must be added. See CreateNavigationDataInstanceInLevel doc.
```

<a id="sym-1484795"></a>

## UNavigationSystemV1::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1379 · prototype

```
void UNavigationSystemV1::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482914)

<a id="sym-1484796"></a>

## UNavigationSystemV1::CheckToLimitNavigationBoundsToLoadedRegions

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1383 · prototype

```
void UNavigationSystemV1::CheckToLimitNavigationBoundsToLoadedRegions(FNavigationBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482954)

Комментарий исходника

```
Reduces a nav bounds only to regions overlapping loaded world partition regions (if any exist)
```

<a id="sym-1484797"></a>

## UNavigationSystemV1::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1386 · prototype

```
void UNavigationSystemV1::RebuildDirtyAreas(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482975)

<a id="sym-1484798"></a>

## UNavigationSystemV1::AddNavigationBoundsUpdateRequest

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1389 · prototype

```
void UNavigationSystemV1::AddNavigationBoundsUpdateRequest(const FNavigationBoundsUpdateRequest & UpdateRequest)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482955)

Комментарий исходника

```
adds navigation bounds update request to a pending list
```

<a id="sym-1484799"></a>

## UNavigationSystemV1::RebuildAll

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1392 · prototype

```
void UNavigationSystemV1::RebuildAll(bool bIsLoadTime=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482974)

Комментарий исходника

```
Triggers navigation building on all eligible navigation data.
```

<a id="sym-1484800"></a>

## UNavigationSystemV1::OnLevelAddedToWorld

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1395 · prototype

```
void UNavigationSystemV1::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482980)

Комментарий исходника

```
Handler for FWorldDelegates::LevelAddedToWorld event
```

<a id="sym-1484801"></a>

## UNavigationSystemV1::OnLevelRemovedFromWorld

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1398 · prototype

```
void UNavigationSystemV1::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482981)

Комментарий исходника

```
Handler for FWorldDelegates::LevelRemovedFromWorld event
```

<a id="sym-1484802"></a>

## UNavigationSystemV1::OnWorldPostActorTick

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1401 · function

```
void UNavigationSystemV1::OnWorldPostActorTick(UWorld * World,ELevelTick TickType,float DeltaTime)
```

AST с фрагментами · строки 1401–1405

```
1403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNavigationSystemV1::OnWorldPostActorTick)
1404 Вызывает PostponeAsyncQueries()
```

<a id="sym-1484803"></a>

## UNavigationSystemV1::AddAsyncQuery

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1408 · prototype

```
void UNavigationSystemV1::AddAsyncQuery(const FAsyncPathFindingQuery & Query)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482826)

Комментарий исходника

```
Adds given request to requests queue. Note it's to be called only on game thread only
```

<a id="sym-1484804"></a>

## UNavigationSystemV1::TriggerAsyncQueries

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1412 · prototype

```
void UNavigationSystemV1::TriggerAsyncQueries(TArray<FAsyncPathFindingQuery> & PathFindingQueries)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482829)

Комментарий исходника

```
spawns a non-game-thread task to process requests given in PathFindingQueries.
In the process PathFindingQueries gets copied.
```

<a id="sym-1484805"></a>

## UNavigationSystemV1::PerformAsyncQueries

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1415 · prototype

```
void UNavigationSystemV1::PerformAsyncQueries(TArray<FAsyncPathFindingQuery> PathFindingQueries)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482832)

Комментарий исходника

```
Processes pathfinding requests given in PathFindingQueries.
```

<a id="sym-1484806"></a>

## UNavigationSystemV1::DispatchAsyncQueriesResults

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1418 · prototype

```
void UNavigationSystemV1::DispatchAsyncQueriesResults(const TArray<FAsyncPathFindingQuery> & PathFindingQueries) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482831)

Комментарий исходника

```
Broadcasts completion delegate for all completed async pathfinding requests.
```

<a id="sym-1484807"></a>

## UNavigationSystemV1::PostponeAsyncQueries

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1424 · prototype

```
void UNavigationSystemV1::PostponeAsyncQueries()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482830)

Комментарий исходника

```
Requests the async pathfinding task to abort and waits for it to complete
before resuming the main thread. Pathfind task will postpone remaining queries to next frame.
```

<a id="sym-1484808"></a>

## UNavigationSystemV1::DestroyNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1427 · prototype

```
void UNavigationSystemV1::DestroyNavOctree()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482991)

<a id="sym-1484809"></a>

## UNavigationSystemV1::RequiresNavOctree

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1432 · prototype

```
bool UNavigationSystemV1::RequiresNavOctree() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482992)

Комментарий исходника

```
Whether Navigation system needs to populate nav octree. 
 Depends on runtime generation settings of each navigation data, always true in the editor
```

<a id="sym-1484810"></a>

## UNavigationSystemV1::GetRuntimeGenerationType

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1437 · prototype

```
ERuntimeGenerationType UNavigationSystemV1::GetRuntimeGenerationType() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482993)

Комментарий исходника

```
Return "Strongest" runtime generation type required by registered navigation data objects
 Depends on runtime generation settings of each navigation data, always ERuntimeGenerationType::Dynamic in the editor world
```

<a id="sym-1484811"></a>

## UNavigationSystemV1::DoesAnyNavDataSupportRuntimeGeneration

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1442 · prototype

```
bool UNavigationSystemV1::DoesAnyNavDataSupportRuntimeGeneration() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482994)

Комментарий исходника

```
Returns true if any registered navigation data supports runtime generation.
 Unlike GetRuntimeGenerationType which returns the raw config enum,
 this also accounts for nav data that was spawned at runtime and needs rebuilding.
```

<a id="sym-1484812"></a>

## UNavigationSystemV1::DoesAnyNavDataRequireGeometryStorage

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1447 · prototype

```
bool UNavigationSystemV1::DoesAnyNavDataRequireGeometryStorage() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482995)

Комментарий исходника

```
Returns true if any registered navigation data requires geometry to be stored in the nav octree.
 This is true for Dynamic nav data, or nav data that was spawned at runtime (which needs a full rebuild).
 DynamicModifiersOnly does NOT require geometry storage.
```

<a id="sym-1484813"></a>

## UNavigationSystemV1::LogNavDataRegistrationResult

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1450 · prototype

```
void UNavigationSystemV1::LogNavDataRegistrationResult(ERegistrationResult)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482996)

<a id="sym-1484814"></a>

## UNavigationSystemV1::LogNavDataRegistrationResult

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1452 · prototype

```
void UNavigationSystemV1::LogNavDataRegistrationResult(ERegistrationResult,const ANavigationData * NavigationData) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482997)

<a id="sym-1484815"></a>

## UNavigationSystemV1::IsAllowedToRebuild

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1457 · prototype

```
bool UNavigationSystemV1::IsAllowedToRebuild() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482998)

Комментарий исходника

```
Whether Navigation System is allowed to rebuild the navmesh
 Depends on runtime generation settings of each navigation data, always true in the editor
```

<a id="sym-1484816"></a>

## UNavigationSystemV1::OnGenerateNavigationOnlyAroundNavigationInvokersChanged

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1460 · prototype

```
void UNavigationSystemV1::OnGenerateNavigationOnlyAroundNavigationInvokersChanged()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482999)

Комментарий исходника

```
Handle forwarding the information where needed when the setting is changed
```

<a id="sym-1484817"></a>

## UNavigationSystemV1::VerifyNavigationRenderingComponents

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1466 · prototype

```
void UNavigationSystemV1::VerifyNavigationRenderingComponents(const bool bShow)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483047)

<a id="sym-1484818"></a>

## UNavigationSystemV1::GetNavigationBoundsForNavData

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1468 · prototype

```
int UNavigationSystemV1::GetNavigationBoundsForNavData(const ANavigationData & NavData,TArray<FBox> & OutBounds,ULevel * InLevel=nullptr) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483050)

Комментарий исходника

```
@param InLevel Optional parameter to limit the navigation bounds to consider to the ones from that level
```

<a id="sym-1484819"></a>

## UNavigationSystemV1::GetNavDataForActor

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1469 · prototype

```
INavigationDataInterface * UNavigationSystemV1::GetNavDataForActor(const AActor & Actor)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483049)

<a id="sym-1484820"></a>

## UNavigationSystemV1::Configure

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1470 · prototype

```
void UNavigationSystemV1::Configure(const UNavigationSystemConfig & Config)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483059)

<a id="sym-1484821"></a>

## UNavigationSystemV1::AppendConfig

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1471 · prototype

```
void UNavigationSystemV1::AppendConfig(const UNavigationSystemConfig & NewConfig)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483060)

<a id="sym-1484822"></a>

## UNavigationSystemV1::GetOnScreenMessages

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1474 · prototype

```
void UNavigationSystemV1::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483048)

<a id="sym-1484823"></a>

## UNavigationSystemV1::K2_GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1485 · prototype

```
bool UNavigationSystemV1::K2_GetRandomPointInNavigableRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData=NULL,TSubclassOf<UNavigationQueryFilter> FilterClass={})
```

[Разбор связанной реализации](symbols-1484.md#sym-1483046)

Комментарий исходника

```
Note that this function was only deprecated for blueprint in 5.1
Note2: originally deprecated as 4.22, bumped up to 5.1 as per comment above.
```

<a id="sym-1484824"></a>

## UNavigationSystemModuleConfig::UNavigationSystemModuleConfig

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1515 · prototype

```
UNavigationSystemModuleConfig::UNavigationSystemModuleConfig(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1484.md#sym-1483061)

<a id="sym-1484825"></a>

## UNavigationSystemModuleConfig::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1517 · prototype

```
void UNavigationSystemModuleConfig::PostInitProperties()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483062)

<a id="sym-1484826"></a>

## UNavigationSystemModuleConfig::CreateAndConfigureNavigationSystem

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1519 · prototype

```
UNavigationSystemBase * UNavigationSystemModuleConfig::CreateAndConfigureNavigationSystem(UWorld & World) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483064)

<a id="sym-1484827"></a>

## UNavigationSystemModuleConfig::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1522 · prototype

```
void UNavigationSystemModuleConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483065)

<a id="sym-1484828"></a>

## UNavigationSystemModuleConfig::UpdateWithNavSysCDO

Source/Runtime/NavigationSystem/Public/NavigationSystem.h, строка 1529 · prototype

```
void UNavigationSystemModuleConfig::UpdateWithNavSysCDO(const UNavigationSystemV1 & NavSysCDO)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483063)

<a id="sym-1484829"></a>

## INavSysModule::Get

Source/Runtime/NavigationSystem/Public/NavigationSystemModule.h, строка 25 · function

```
INavSysModule & INavSysModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<INavSysModule>("NavigationSystem")
```

<a id="sym-1484830"></a>

## INavSysModule::IsAvailable

Source/Runtime/NavigationSystem/Public/NavigationSystemModule.h, строка 35 · function

```
bool INavSysModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded("NavigationSystem")
```

<a id="sym-1484831"></a>

## FPathFindingQueryData::FPathFindingQueryData

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 47 · function

```
FPathFindingQueryData::FPathFindingQueryData()
```

AST · строки 47–47

```
47 Инициализирует — : StartLocation(FNavigationSystem::InvalidLocation), EndLocation(FNavigationSystem::InvalidLocation), CostLimit(TNumericLimits<FVector::FReal>::Max()), NavDataFlags(0), bAllowPartialPaths(true), bRequireNavigableEndLocation(true)
47 Пустое тело функции.
```

<a id="sym-1484832"></a>

## FPathFindingQueryData::FPathFindingQueryData

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 49 · function

```
FPathFindingQueryData::FPathFindingQueryData(const UObject * InOwner,const FVector & InStartLocation,const FVector & InEndLocation,FSharedConstNavQueryFilter InQueryFilter=nullptr,int32 InNavDataFlags=0,bool bInAllowPartialPaths=true,const FVector::FReal InCostLimit=TNumericLimits<FVector::FReal>::Max (),const bool bInRequireNavigableEndLocation=true)
```

AST · строки 49–50

```
49 Инициализирует — : Owner(InOwner), StartLocation(InStartLocation), EndLocation(InEndLocation), QueryFilter(InQueryFilter), CostLimit(InCostLimit), NavDataFlags(InNavDataFlags), bAllowPartialPaths(bInAllowPartialPaths), bRequireNavigableEndLocation(bInRequireNavigableEndLocation)
50 Пустое тело функции.
```

<a id="sym-1484833"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 59 · function

```
FPathFindingQuery::FPathFindingQuery()
```

AST · строки 59–59

```
59 Инициализирует — : FPathFindingQueryData()
59 Пустое тело функции.
```

<a id="sym-1484834"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 60 · prototype

```
FPathFindingQuery::FPathFindingQuery(const UObject * InOwner,const ANavigationData & InNavData,const FVector & Start,const FVector & End,FSharedConstNavQueryFilter SourceQueryFilter=NULL,FNavPathSharedPtr InPathInstanceToFill=NULL,const FVector::FReal CostLimit=TNumericLimits<FVector::FReal>::Max (),const bool bInRequireNavigableEndLocation=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482422)

<a id="sym-1484835"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 61 · prototype

```
FPathFindingQuery::FPathFindingQuery(const INavAgentInterface & InNavAgent,const ANavigationData & InNavData,const FVector & Start,const FVector & End,FSharedConstNavQueryFilter SourceQueryFilter=NULL,FNavPathSharedPtr InPathInstanceToFill=NULL,const FVector::FReal CostLimit=TNumericLimits<FVector::FReal>::Max (),const bool bInRequireNavigableEndLocation=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482423)

<a id="sym-1484836"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 63 · prototype

```
FPathFindingQuery::FPathFindingQuery(FNavPathSharedRef PathToRecalculate,const ANavigationData * NavDataOverride=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482424)

<a id="sym-1484837"></a>

## FPathFindingQuery::SetPathInstanceToUpdate

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 65 · function

```
FPathFindingQuery & FPathFindingQuery::SetPathInstanceToUpdate(FNavPathSharedPtr InPathInstanceToFill)
```

Границы Ctags · строки 65–65

```
65 Записывает в PathInstanceToFill значение InPathInstanceToFill
65 Возвращает *this
```

<a id="sym-1484838"></a>

## FPathFindingQuery::SetAllowPartialPaths

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 66 · function

```
FPathFindingQuery & FPathFindingQuery::SetAllowPartialPaths(const bool bAllow)
```

Границы Ctags · строки 66–66

```
66 Записывает в bAllowPartialPaths значение bAllow
66 Возвращает *this
```

<a id="sym-1484839"></a>

## FPathFindingQuery::SetRequireNavigableEndLocation

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 67 · function

```
FPathFindingQuery & FPathFindingQuery::SetRequireNavigableEndLocation(const bool bRequire)
```

Границы Ctags · строки 67–67

```
67 Записывает в bRequireNavigableEndLocation значение bRequire
67 Возвращает *this
```

<a id="sym-1484840"></a>

## FPathFindingQuery::SetNavAgentProperties

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 68 · function

```
FPathFindingQuery & FPathFindingQuery::SetNavAgentProperties(const FNavAgentProperties & InNavAgentProperties)
```

Границы Ctags · строки 68–68

```
68 Записывает в NavAgentProperties значение InNavAgentProperties
68 Возвращает *this
```

<a id="sym-1484841"></a>

## FPathFindingQuery::ComputeCostLimitFromHeuristic

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 73 · prototype

```
FVector::FReal FPathFindingQuery::ComputeCostLimitFromHeuristic(const FVector & StartPos,const FVector & EndPos,const FVector::FReal HeuristicScale,const FVector::FReal CostLimitFactor,const FVector::FReal MinimumCostLimit)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482425)

Комментарий исходника

```
utility function to compute a cost limit using an Euclidean heuristic, an heuristic scale and a cost limit factor
CostLimitFactor: multiplier used to compute the cost limit value from the initial heuristic
MinimumCostLimit: minimum clamping value used to prevent low cost limit for short path query
```

<a id="sym-1484842"></a>

## FNavigationInvokerRaw::FNavigationInvokerRaw

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 107 · prototype

```
FNavigationInvokerRaw::FNavigationInvokerRaw(const FVector & InLocation,float Min,float Max,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482742)

<a id="sym-1484843"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 131 · prototype

```
FNavigationInvoker::FNavigationInvoker()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482743)

<a id="sym-1484844"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 132 · prototype

```
FNavigationInvoker::FNavigationInvoker(AActor & InActor,float InGenerationRadius,float InRemovalRadius,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482744)

<a id="sym-1484845"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 133 · prototype

```
FNavigationInvoker::FNavigationInvoker(INavigationInvokerInterface & InObject,float InGenerationRadius,float InRemovalRadius,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482745)

<a id="sym-1484846"></a>

## FNavigationInvoker::GetName

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 135 · prototype

```
FString FNavigationInvoker::GetName() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482746)

<a id="sym-1484847"></a>

## FNavigationInvoker::GetLocation

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 136 · prototype

```
bool FNavigationInvoker::GetLocation(FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482747)

<a id="sym-1484848"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 141 · prototype

```
void NavigationHelper::GatherCollision(UBodySetup * RigidBody,TNavStatArray<FVector> & OutVertexBuffer,TNavStatArray<int32> & OutIndexBuffer,const FTransform & ComponentToWorld=FTransform::Identity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 270](symbols-1482.md#sym-1481535)

<a id="sym-1484849"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 142 · prototype

```
void NavigationHelper::GatherCollision(UBodySetup * RigidBody,UNavCollision * NavCollision)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483074)

<a id="sym-1484850"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 145 · prototype

```
void NavigationHelper::GatherCollision(const FKAggregateGeom & AggGeom,UNavCollision & NavCollision)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483075)

Комментарий исходника

```
gather collisions from aggregated geom, convex and tri mesh elements are not supported - use override with full UBodySetup param instead
```

<a id="sym-1484851"></a>

## NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 171 · function

```
NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData()
```

AST · строки 171–171

```
171 Инициализирует — : Actor(nullptr)
171 Пустое тело функции.
```

<a id="sym-1484852"></a>

## NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 172 · prototype

```
NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483076)

<a id="sym-1484853"></a>

## NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 173 · prototype

```
NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData(const USceneComponent & InComponent)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483077)

<a id="sym-1484854"></a>

## NavigationHelper::DECLARE_DELEGATE_ThreeParams

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 176 · prototype

```
NavigationHelper::DECLARE_DELEGATE_ThreeParams(FNavLinkProcessorDelegate,FCompositeNavModifier *,const AActor *,const TArray<FNavigationLink> &)
```

Явное объявление · строки 176–176

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavLinkProcessorDelegate,FCompositeNavModifier *,const AActor *,const TArray<FNavigationLink> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1484855"></a>

## NavigationHelper::DECLARE_DELEGATE_ThreeParams

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 177 · prototype

```
NavigationHelper::DECLARE_DELEGATE_ThreeParams(FNavLinkSegmentProcessorDelegate,FCompositeNavModifier *,const AActor *,const TArray<FNavigationSegmentLink> &)
```

Явное объявление · строки 177–177

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavLinkSegmentProcessorDelegate,FCompositeNavModifier *,const AActor *,const TArray<FNavigationSegmentLink> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1484856"></a>

## NavigationHelper::DECLARE_DELEGATE_ThreeParams

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 179 · prototype

```
NavigationHelper::DECLARE_DELEGATE_ThreeParams(FNavLinkProcessorDataDelegate,FCompositeNavModifier *,const FNavLinkOwnerData &,const TArray<FNavigationLink> &)
```

Явное объявление · строки 179–179

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavLinkProcessorDataDelegate,FCompositeNavModifier *,const FNavLinkOwnerData &,const TArray<FNavigationLink> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1484857"></a>

## NavigationHelper::DECLARE_DELEGATE_ThreeParams

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 180 · prototype

```
NavigationHelper::DECLARE_DELEGATE_ThreeParams(FNavLinkSegmentProcessorDataDelegate,FCompositeNavModifier *,const FNavLinkOwnerData &,const TArray<FNavigationSegmentLink> &)
```

Явное объявление · строки 180–180

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavLinkSegmentProcessorDataDelegate,FCompositeNavModifier *,const FNavLinkOwnerData &,const TArray<FNavigationSegmentLink> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1484858"></a>

## NavigationHelper::SetNavLinkProcessorDelegate

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 186 · prototype

```
void NavigationHelper::SetNavLinkProcessorDelegate(const FNavLinkProcessorDataDelegate & NewDelegate)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483084)

Комментарий исходника

```
Set new implementation of nav link processor, a function that will be
be used to process/transform links before adding them to CompositeModifier.
This function is supposed to be called once during the engine/game
setup phase. Not intended to be toggled at runtime
```

<a id="sym-1484859"></a>

## NavigationHelper::SetNavLinkSegmentProcessorDelegate

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 187 · prototype

```
void NavigationHelper::SetNavLinkSegmentProcessorDelegate(const FNavLinkSegmentProcessorDataDelegate & NewDelegate)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483085)

<a id="sym-1484860"></a>

## NavigationHelper::ProcessNavLinkAndAppend

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 190 · prototype

```
void NavigationHelper::ProcessNavLinkAndAppend(FCompositeNavModifier * OUT CompositeModifier,const AActor * Actor,const TArray<FNavigationLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483080)

Комментарий исходника

```
called to do any necessary processing on NavLinks and put results in CompositeModifier
```

<a id="sym-1484861"></a>

## NavigationHelper::ProcessNavLinkAndAppend

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 191 · prototype

```
void NavigationHelper::ProcessNavLinkAndAppend(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483081)

<a id="sym-1484862"></a>

## NavigationHelper::ProcessNavLinkSegmentAndAppend

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 194 · prototype

```
void NavigationHelper::ProcessNavLinkSegmentAndAppend(FCompositeNavModifier * OUT CompositeModifier,const AActor * Actor,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483082)

Комментарий исходника

```
called to do any necessary processing on NavLinks and put results in CompositeModifier
```

<a id="sym-1484863"></a>

## NavigationHelper::ProcessNavLinkSegmentAndAppend

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 195 · prototype

```
void NavigationHelper::ProcessNavLinkSegmentAndAppend(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483083)

<a id="sym-1484864"></a>

## NavigationHelper::DefaultNavLinkProcessorImpl

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 197 · prototype

```
void NavigationHelper::DefaultNavLinkProcessorImpl(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483078)

<a id="sym-1484865"></a>

## NavigationHelper::DefaultNavLinkSegmentProcessorImpl

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 198 · prototype

```
void NavigationHelper::DefaultNavLinkSegmentProcessorImpl(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483079)

<a id="sym-1484866"></a>

## NavigationHelper::IsBodyNavigationRelevant

Source/Runtime/NavigationSystem/Public/NavigationSystemTypes.h, строка 200 · prototype

```
bool NavigationHelper::IsBodyNavigationRelevant(const UBodySetup & IN BodySetup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1484867"></a>

## FNavTestTickHelper::FNavTestTickHelper

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 23 · function

```
FNavTestTickHelper::FNavTestTickHelper()
```

AST · строки 23–23

```
23 Инициализирует — : Owner(NULL)
23 Пустое тело функции.
```

<a id="sym-1484868"></a>

## FNavTestTickHelper::Tick

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 24 · prototype

```
void FNavTestTickHelper::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483096)

<a id="sym-1484869"></a>

## FNavTestTickHelper::IsTickable

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 25 · function

```
bool FNavTestTickHelper::IsTickable() const
```

Возвращает результат Owner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Owner.IsValid()
```

<a id="sym-1484870"></a>

## FNavTestTickHelper::IsTickableInEditor

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 26 · function

```
bool FNavTestTickHelper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1484871"></a>

## FNavTestTickHelper::GetStatId

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 27 · prototype

```
TStatId FNavTestTickHelper::GetStatId() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483097)

<a id="sym-1484872"></a>

## ANavigationTestingActor::~ANavigationTestingActor

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 211 · prototype

```
ANavigationTestingActor::~ANavigationTestingActor()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483099)

Комментарий исходника

```
Dtor
```

<a id="sym-1484873"></a>

## ANavigationTestingActor::BeginDestroy

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 213 · prototype

```
void ANavigationTestingActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483100)

<a id="sym-1484874"></a>

## ANavigationTestingActor::PreEditChange

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 216 · prototype

```
void ANavigationTestingActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483101)

<a id="sym-1484875"></a>

## ANavigationTestingActor::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 217 · prototype

```
void ANavigationTestingActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483102)

<a id="sym-1484876"></a>

## ANavigationTestingActor::PostEditMove

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 218 · prototype

```
void ANavigationTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483103)

<a id="sym-1484877"></a>

## ANavigationTestingActor::PostLoad

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 220 · prototype

```
void ANavigationTestingActor::PostLoad()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483104)

<a id="sym-1484878"></a>

## ANavigationTestingActor::TickMe

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 221 · prototype

```
void ANavigationTestingActor::TickMe()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483105)

<a id="sym-1484879"></a>

## ANavigationTestingActor::GetNavAgentPropertiesRef

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 225 · function

```
const FNavAgentProperties & ANavigationTestingActor::GetNavAgentPropertiesRef() const
```

Границы Ctags · строки 225–225

```
225 Возвращает NavAgentProps
```

<a id="sym-1484880"></a>

## ANavigationTestingActor::GetNavAgentLocation

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 226 · prototype

```
FVector ANavigationTestingActor::GetNavAgentLocation() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483106)

<a id="sym-1484881"></a>

## ANavigationTestingActor::GetMoveGoalReachTest

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 227 · function

```
void ANavigationTestingActor::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1484882"></a>

## ANavigationTestingActor::OnPathUpdated

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 231 · function

```
void ANavigationTestingActor::OnPathUpdated(class INavigationPathGenerator * PathGenerator)
```

Границы Ctags · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1484883"></a>

## ANavigationTestingActor::OnPathInvalid

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 232 · function

```
void ANavigationTestingActor::OnPathInvalid(class INavigationPathGenerator * PathGenerator)
```

Границы Ctags · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1484884"></a>

## ANavigationTestingActor::OnPathFailed

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 233 · function

```
void ANavigationTestingActor::OnPathFailed(class INavigationPathGenerator * PathGenerator)
```

Границы Ctags · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1484885"></a>

## ANavigationTestingActor::UpdateNavData

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 236 · prototype

```
void ANavigationTestingActor::UpdateNavData()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483107)

<a id="sym-1484886"></a>

## ANavigationTestingActor::UpdatePathfinding

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 237 · prototype

```
void ANavigationTestingActor::UpdatePathfinding()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483108)

<a id="sym-1484887"></a>

## ANavigationTestingActor::SearchPathTo

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 238 · prototype

```
void ANavigationTestingActor::SearchPathTo(ANavigationTestingActor * Goal)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483116)

<a id="sym-1484888"></a>

## ANavigationTestingActor::OnPathEvent

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 243 · prototype

```
void ANavigationTestingActor::OnPathEvent(FNavigationPath * InvalidatedPath,ENavPathEvent::Type Event)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483117)

Комментарий исходника

```
Called when given path becomes invalid (via @see PathObserverDelegate)
NOTE: InvalidatedPath doesn't have to be instance's current Path
```

<a id="sym-1484889"></a>

## ANavigationTestingActor::BuildPathFindingQuery

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 248 · prototype

```
FPathFindingQuery ANavigationTestingActor::BuildPathFindingQuery(const ANavigationTestingActor * Goal) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483118)

Комментарий исходника

```
Virtual method to override if you want to customize the query being
constructed for the path find (e.g. change the filter or add
constraints/goal evaluators).
```

<a id="sym-1484890"></a>

## ANavigationTestingActor::GetCapsuleComponent

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 251 · function

```
class:UCapsuleComponent * ANavigationTestingActor::GetCapsuleComponent() const
```

AST · строки 251–251

```
251 Возвращает CapsuleComponent
```

<a id="sym-1484891"></a>

## ANavigationTestingActor::GetEdRenderComp

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 254 · function

```
class:UNavTestRenderingComponent * ANavigationTestingActor::GetEdRenderComp() const
```

AST · строки 254–254

```
254 Возвращает EdRenderComp
```

<a id="sym-1484892"></a>

## ANavigationTestingActor::UpdateLocalQueries

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 258 · prototype

```
void ANavigationTestingActor::UpdateLocalQueries()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483109)

<a id="sym-1484893"></a>

## ANavigationTestingActor::UpdateTargetActorQueries

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 259 · prototype

```
void ANavigationTestingActor::UpdateTargetActorQueries()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483110)

<a id="sym-1484894"></a>

## ANavigationTestingActor::FindClosestWallLocation

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 261 · prototype

```
FVector ANavigationTestingActor::FindClosestWallLocation() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483111)

<a id="sym-1484895"></a>

## ANavigationTestingActor::CheckIfNavDataIsReadyInRadius

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 262 · prototype

```
bool ANavigationTestingActor::CheckIfNavDataIsReadyInRadius()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483112)

<a id="sym-1484896"></a>

## ANavigationTestingActor::CheckIfNavDataIsReadyToActor

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 263 · prototype

```
bool ANavigationTestingActor::CheckIfNavDataIsReadyToActor(const AActor * TargetActor)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483113)

<a id="sym-1484897"></a>

## ANavigationTestingActor::CheckRaycastToActor

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 264 · prototype

```
bool ANavigationTestingActor::CheckRaycastToActor(const AActor * TargetActor,FVector & OutHitLocation,bool & bOutIsRaycastEndInCorridor)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483114)

<a id="sym-1484898"></a>

## ANavigationTestingActor::OnQueryTargetActorTransformUpdated

Source/Runtime/NavigationSystem/Public/NavigationTestingActor.h, строка 265 · prototype

```
void ANavigationTestingActor::OnQueryTargetActorTransformUpdated(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483115)

<a id="sym-1484899"></a>

## USplineNavModifierComponent::USplineNavModifierComponent

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 53 · prototype

```
USplineNavModifierComponent::USplineNavModifierComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483122)

<a id="sym-1484900"></a>

## USplineNavModifierComponent::UpdateNavigationWithComponentData

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 62 · prototype

```
void USplineNavModifierComponent::UpdateNavigationWithComponentData()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483123)

Комментарий исходника

```
Recalculates bounds, then re-computes the NavModifierVolumes and re-marks the nav mesh.
Disable UpdateNavDataOnSplineChange and use this to manually update when either the spline or nav mesh is too large to handle rapid updates.

Does nothing in non-editor builds
```

<a id="sym-1484901"></a>

## USplineNavModifierComponent::TickComponent

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 66 · prototype

```
void USplineNavModifierComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483125)

<a id="sym-1484902"></a>

## USplineNavModifierComponent::IsComponentTickEnabled

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 67 · prototype

```
bool USplineNavModifierComponent::IsComponentTickEnabled() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483124)

<a id="sym-1484903"></a>

## USplineNavModifierComponent::CalculateBounds

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 70 · prototype

```
void USplineNavModifierComponent::CalculateBounds() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483120)

<a id="sym-1484904"></a>

## USplineNavModifierComponent::GetNavigationData

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 71 · prototype

```
void USplineNavModifierComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483121)

<a id="sym-1484905"></a>

## USplineNavModifierComponent::GetSubdivisionThreshold

Source/Runtime/NavigationSystem/Public/SplineNavModifierComponent.h, строка 73 · prototype

```
float USplineNavModifierComponent::GetSubdivisionThreshold() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483126)

<a id="sym-1484906"></a>

## duDebugDraw::~duDebugDraw

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 27 · function

```
duDebugDraw::~duDebugDraw()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-1484907"></a>

## bit

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 33 · function

```
int bit(int a,int b)
```

AST · строки 33–36

```
35 Возвращает (a & (1 << b)) >> b
```

<a id="sym-1484908"></a>

## duIntToCol

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 38 · function

```
unsigned int duIntToCol(int i,int a)
```

AST · строки 38–44

```
40 Объявляет — int r = bit(i, 1) + bit(i, 3) * 2 + 1;
41 Объявляет — int g = bit(i, 2) + bit(i, 4) * 2 + 1;
42 Объявляет — int b = bit(i, 0) + bit(i, 5) * 2 + 1;
43 Возвращает duRGBA(r*63,g*63,b*63,a)
```

<a id="sym-1484909"></a>

## duIntToCol

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 46 · function

```
void duIntToCol(int i,float * col)
```

AST · строки 46–54

```
48 Объявляет — int r = bit(i, 0) + bit(i, 3) * 2 + 1;
49 Объявляет — int g = bit(i, 1) + bit(i, 4) * 2 + 1;
50 Объявляет — int b = bit(i, 2) + bit(i, 5) * 2 + 1;
51 Записывает в col[0] значение 1 - r*63.0f/255.0f
52 Записывает в col[1] значение 1 - g*63.0f/255.0f
53 Записывает в col[2] значение 1 - b*63.0f/255.0f
```

<a id="sym-1484910"></a>

## duCalcBoxColors

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 83 · function

```
void duCalcBoxColors(unsigned int * colors,unsigned int colTop,unsigned int colSide)
```

AST · строки 83–93

```
85 Если (!colors)
85   Завершает вызов без значения
87 Записывает в colors[0] значение duMultCol(colTop, 250)
88 Записывает в colors[1] значение duMultCol(colSide, 140)
89 Записывает в colors[2] значение duMultCol(colSide, 165)
90 Записывает в colors[3] значение duMultCol(colSide, 217)
91 Записывает в colors[4] значение duMultCol(colSide, 165)
92 Записывает в colors[5] значение duMultCol(colSide, 217)
```

<a id="sym-1484911"></a>

## duDebugDrawCylinderWire

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 95 · function

```
void duDebugDrawCylinderWire(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col,const float lineWidth)
```

AST · строки 95–103

```
98 Если (!dd)
98   Завершает вызов без значения
100 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
101 Вызывает duAppendCylinderWire(dd, minx,miny,minz, maxx,maxy,maxz, col)
102 Вызывает dd->end()
```

<a id="sym-1484912"></a>

## duDebugDrawBoxWire

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 105 · function

```
void duDebugDrawBoxWire(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col,const float lineWidth)
```

AST · строки 105–113

```
108 Если (!dd)
108   Завершает вызов без значения
110 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
111 Вызывает duAppendBoxWire(dd, minx,miny,minz, maxx,maxy,maxz, col)
112 Вызывает dd->end()
```

<a id="sym-1484913"></a>

## duDebugDrawArc

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 115 · function

```
void duDebugDrawArc(struct duDebugDraw * dd,const duReal x0,const duReal y0,const duReal z0,const duReal x1,const duReal y1,const duReal z1,const duReal h,const duReal as0,const duReal as1,unsigned int col,const float lineWidth)
```

AST · строки 115–124

```
119 Если (!dd)
119   Завершает вызов без значения
121 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
122 Вызывает duAppendArc(dd, x0,y0,z0, x1,y1,z1, h, as0, as1, col)
123 Вызывает dd->end()
```

<a id="sym-1484914"></a>

## duDebugDrawArrow

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 126 · function

```
void duDebugDrawArrow(struct duDebugDraw * dd,const duReal x0,const duReal y0,const duReal z0,const duReal x1,const duReal y1,const duReal z1,const duReal as0,const duReal as1,unsigned int col,const float lineWidth)
```

AST · строки 126–135

```
130 Если (!dd)
130   Завершает вызов без значения
132 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
133 Вызывает duAppendArrow(dd, x0,y0,z0, x1,y1,z1, as0, as1, col)
134 Вызывает dd->end()
```

<a id="sym-1484915"></a>

## duDebugDrawCircle

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 137 · function

```
void duDebugDrawCircle(struct duDebugDraw * dd,const duReal x,const duReal y,const duReal z,const duReal r,unsigned int col,const float lineWidth)
```

AST · строки 137–145

```
140 Если (!dd)
140   Завершает вызов без значения
142 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
143 Вызывает duAppendCircle(dd, x,y,z, r, col)
144 Вызывает dd->end()
```

<a id="sym-1484916"></a>

## duDebugDrawCross

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 147 · function

```
void duDebugDrawCross(struct duDebugDraw * dd,const duReal x,const duReal y,const duReal z,const duReal size,unsigned int col,const float lineWidth)
```

AST · строки 147–155

```
150 Если (!dd)
150   Завершает вызов без значения
152 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
153 Вызывает duAppendCross(dd, x,y,z, size, col)
154 Вызывает dd->end()
```

<a id="sym-1484917"></a>

## duDebugDrawBox

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 157 · function

```
void duDebugDrawBox(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,const unsigned int * fcol)
```

AST · строки 157–165

```
160 Если (!dd)
160   Завершает вызов без значения
162 Вызывает dd->begin(DU_DRAW_QUADS)
163 Вызывает duAppendBox(dd, minx,miny,minz, maxx,maxy,maxz, fcol)
164 Вызывает dd->end()
```

<a id="sym-1484918"></a>

## duDebugDrawCylinder

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 167 · function

```
void duDebugDrawCylinder(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col)
```

AST · строки 167–175

```
170 Если (!dd)
170   Завершает вызов без значения
172 Вызывает dd->begin(DU_DRAW_TRIS)
173 Вызывает duAppendCylinder(dd, minx,miny,minz, maxx,maxy,maxz, col)
174 Вызывает dd->end()
```

<a id="sym-1484919"></a>

## duDebugDrawGridXZ

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 177 · function

```
void duDebugDrawGridXZ(struct duDebugDraw * dd,const duReal ox,const duReal oy,const duReal oz,const int w,const int h,const duReal size,const unsigned int col,const float lineWidth)
```

AST · строки 177–195

```
181 Если (!dd)
181   Завершает вызов без значения
183 Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
184 Цикл — for (int i = 0; i <= h; ++i)
186   Вызывает dd->vertex(ox,oy,oz+i*size, col)
187   Вызывает dd->vertex(ox+w*size,oy,oz+i*size, col)
189 Цикл — for (int i = 0; i <= w; ++i)
191   Вызывает dd->vertex(ox+i*size,oy,oz, col)
192   Вызывает dd->vertex(ox+i*size,oy,oz+h*size, col)
194 Вызывает dd->end()
```

<a id="sym-1484920"></a>

## duAppendCylinderWire

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 198 · function

```
void duAppendCylinderWire(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col)
```

AST · строки 198–234

```
201 Если (!dd)
201   Завершает вызов без значения
203 Объявляет — static const int NUM_SEG = 16;
204 Объявляет — static duReal dir[NUM_SEG*2];
205 Объявляет — static bool init = false;
206 Если (!init)
208   Записывает в init значение true
209   Цикл — for (int i = 0; i < NUM_SEG; ++i)
211     Объявляет — const duReal a = (duReal)i/(duReal)NUM_SEG*DU_PI*2;
212     Записывает в dir[i*2] значение duCos(a)
213     Записывает в dir[i*2+1] значение duSin(a)
217 Объявляет — const duReal cx = (maxx + minx)/2;
218 Объявляет — const duReal cz = (maxz + minz)/2;
219 Объявляет — const duReal rx = (maxx - minx)/2;
220 Объявляет — const duReal rz = (maxz - minz)/2;
222 Цикл — for (int i = 0, j = NUM_SEG-1; i < NUM_SEG; j = i++)
224   Вызывает dd->vertex(cx+dir[j*2+0]*rx, miny, cz+dir[j*2+1]*rz, col)
225   Вызывает dd->vertex(cx+dir[i*2+0]*rx, miny, cz+dir[i*2+1]*rz, col)
226   Вызывает dd->vertex(cx+dir[j*2+0]*rx, maxy, cz+dir[j*2+1]*rz, col)
227   Вызывает dd->vertex(cx+dir[i*2+0]*rx, maxy, cz+dir[i*2+1]*rz, col)
229 Цикл — for (int i = 0; i < NUM_SEG; i += NUM_SEG/4)
231   Вызывает dd->vertex(cx+dir[i*2+0]*rx, miny, cz+dir[i*2+1]*rz, col)
232   Вызывает dd->vertex(cx+dir[i*2+0]*rx, maxy, cz+dir[i*2+1]*rz, col)
```

<a id="sym-1484921"></a>

## duAppendBoxWire

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 236 · function

```
void duAppendBoxWire(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col)
```

AST · строки 236–269

```
239 Если (!dd)
239   Завершает вызов без значения
241 Вызывает dd->vertex(minx, miny, minz, col)
242 Вызывает dd->vertex(maxx, miny, minz, col)
243 Вызывает dd->vertex(maxx, miny, minz, col)
244 Вызывает dd->vertex(maxx, miny, maxz, col)
245 Вызывает dd->vertex(maxx, miny, maxz, col)
246 Вызывает dd->vertex(minx, miny, maxz, col)
247 Вызывает dd->vertex(minx, miny, maxz, col)
248 Вызывает dd->vertex(minx, miny, minz, col)
251 Вызывает dd->vertex(minx, maxy, minz, col)
252 Вызывает dd->vertex(maxx, maxy, minz, col)
253 Вызывает dd->vertex(maxx, maxy, minz, col)
254 Вызывает dd->vertex(maxx, maxy, maxz, col)
255 Вызывает dd->vertex(maxx, maxy, maxz, col)
256 Вызывает dd->vertex(minx, maxy, maxz, col)
257 Вызывает dd->vertex(minx, maxy, maxz, col)
258 Вызывает dd->vertex(minx, maxy, minz, col)
261 Вызывает dd->vertex(minx, miny, minz, col)
262 Вызывает dd->vertex(minx, maxy, minz, col)
263 Вызывает dd->vertex(maxx, miny, minz, col)
264 Вызывает dd->vertex(maxx, maxy, minz, col)
265 Вызывает dd->vertex(maxx, miny, maxz, col)
266 Вызывает dd->vertex(maxx, maxy, maxz, col)
267 Вызывает dd->vertex(minx, miny, maxz, col)
268 Вызывает dd->vertex(minx, maxy, maxz, col)
```

<a id="sym-1484922"></a>

## duAppendBoxPoints

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 271 · function

```
void duAppendBoxPoints(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col)
```

AST · строки 271–294

```
274 Если (!dd)
274   Завершает вызов без значения
276 Вызывает dd->vertex(minx, miny, minz, col)
277 Вызывает dd->vertex(maxx, miny, minz, col)
278 Вызывает dd->vertex(maxx, miny, minz, col)
279 Вызывает dd->vertex(maxx, miny, maxz, col)
280 Вызывает dd->vertex(maxx, miny, maxz, col)
281 Вызывает dd->vertex(minx, miny, maxz, col)
282 Вызывает dd->vertex(minx, miny, maxz, col)
283 Вызывает dd->vertex(minx, miny, minz, col)
286 Вызывает dd->vertex(minx, maxy, minz, col)
287 Вызывает dd->vertex(maxx, maxy, minz, col)
288 Вызывает dd->vertex(maxx, maxy, minz, col)
289 Вызывает dd->vertex(maxx, maxy, maxz, col)
290 Вызывает dd->vertex(maxx, maxy, maxz, col)
291 Вызывает dd->vertex(minx, maxy, maxz, col)
292 Вызывает dd->vertex(minx, maxy, maxz, col)
293 Вызывает dd->vertex(minx, maxy, minz, col)
```

<a id="sym-1484923"></a>

## duAppendBox

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 296 · function

```
void duAppendBox(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,const unsigned int * fcol)
```

AST · строки 296–329

```
299 Если (!dd)
299   Завершает вызов без значения
300 Объявляет — const duReal verts[8*3] = { minx, miny, minz, maxx, miny, minz, maxx, miny, maxz, minx, miny, maxz, minx, maxy, minz, maxx, maxy, minz, maxx, maxy, maxz, minx, maxy, maxz, };
311 Объявляет — static const unsigned char inds[6*4] = { 7, 6, 5, 4, 0, 1, 2, 3, 1, 5, 6, 2, 3, 7, 4, 0, 2, 6, 7, 3, 0, 4, 5, 1, };
321 Объявляет — const unsigned char* in = inds;
322 Цикл — for (int i = 0; i < 6; ++i)
324   Вызывает dd->vertex(&verts[*in*3], fcol[i])
324   Операция — in++
325   Вызывает dd->vertex(&verts[*in*3], fcol[i])
325   Операция — in++
326   Вызывает dd->vertex(&verts[*in*3], fcol[i])
326   Операция — in++
327   Вызывает dd->vertex(&verts[*in*3], fcol[i])
327   Операция — in++
```

<a id="sym-1484924"></a>

## duAppendCylinder

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 331 · function

```
void duAppendCylinder(struct duDebugDraw * dd,duReal minx,duReal miny,duReal minz,duReal maxx,duReal maxy,duReal maxz,unsigned int col)
```

AST · строки 331–381

```
334 Если (!dd)
334   Завершает вызов без значения
336 Объявляет — static const int NUM_SEG = 16;
337 Объявляет — static duReal dir[NUM_SEG*2];
338 Объявляет — static bool init = false;
339 Если (!init)
341   Записывает в init значение true
342   Цикл — for (int i = 0; i < NUM_SEG; ++i)
344     Объявляет — const duReal a = (duReal)i/(duReal)NUM_SEG*DU_PI*2;
345     Записывает в dir[i*2] значение duCos(a)
346     Записывает в dir[i*2+1] значение duSin(a)
350 Объявляет — unsigned int col2 = duMultCol(col, 160);
352 Объявляет — const duReal cx = (maxx + minx)/2;
353 Объявляет — const duReal cz = (maxz + minz)/2;
354 Объявляет — const duReal rx = (maxx - minx)/2;
355 Объявляет — const duReal rz = (maxz - minz)/2;
357 Цикл — for (int i = 2; i < NUM_SEG; ++i)
359   Объявляет — const int a = 0, b = i-1, c = i;
360   Вызывает dd->vertex(cx+dir[a*2+0]*rx, miny, cz+dir[a*2+1]*rz, col2)
361   Вызывает dd->vertex(cx+dir[b*2+0]*rx, miny, cz+dir[b*2+1]*rz, col2)
362   Вызывает dd->vertex(cx+dir[c*2+0]*rx, miny, cz+dir[c*2+1]*rz, col2)
364 Цикл — for (int i = 2; i < NUM_SEG; ++i)
366   Объявляет — const int a = 0, b = i, c = i-1;
367   Вызывает dd->vertex(cx+dir[a*2+0]*rx, maxy, cz+dir[a*2+1]*rz, col)
368   Вызывает dd->vertex(cx+dir[b*2+0]*rx, maxy, cz+dir[b*2+1]*rz, col)
369   Вызывает dd->vertex(cx+dir[c*2+0]*rx, maxy, cz+dir[c*2+1]*rz, col)
371 Цикл — for (int i = 0, j = NUM_SEG-1; i < NUM_SEG; j = i++)
373   Вызывает dd->vertex(cx+dir[i*2+0]*rx, miny, cz+dir[i*2+1]*rz, col2)
374   Вызывает dd->vertex(cx+dir[j*2+0]*rx, miny, cz+dir[j*2+1]*rz, col2)
375   Вызывает dd->vertex(cx+dir[j*2+0]*rx, maxy, cz+dir[j*2+1]*rz, col)
377   Вызывает dd->vertex(cx+dir[i*2+0]*rx, miny, cz+dir[i*2+1]*rz, col2)
378   Вызывает dd->vertex(cx+dir[j*2+0]*rx, maxy, cz+dir[j*2+1]*rz, col)
379   Вызывает dd->vertex(cx+dir[i*2+0]*rx, maxy, cz+dir[i*2+1]*rz, col)
```

<a id="sym-1484925"></a>

## evalArc

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 384 · function

```
void evalArc(const duReal x0,const duReal y0,const duReal z0,const duReal dx,const duReal dy,const duReal dz,const duReal h,const duReal u,duReal * res)
```

AST · строки 384–391

```
388 Записывает в res[0] значение x0 + dx * u
389 Записывает в res[1] значение y0 + dy * u + h * (1-(u*2-1)*(u*2-1))
390 Записывает в res[2] значение z0 + dz * u
```

<a id="sym-1484926"></a>

## vcross

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 394 · function

```
void vcross(duReal * dest,const duReal * v1,const duReal * v2)
```

AST · строки 394–399

```
396 Записывает в dest[0] значение v1[1]*v2[2] - v1[2]*v2[1]
397 Записывает в dest[1] значение v1[2]*v2[0] - v1[0]*v2[2]
398 Записывает в dest[2] значение v1[0]*v2[1] - v1[1]*v2[0]
```

<a id="sym-1484927"></a>

## vnormalize

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 401 · function

```
void vnormalize(duReal * v)
```

AST · строки 401–407

```
403 Объявляет — duReal d = 1.0f / duSqrt(v[0]*v[0] + v[1]*v[1] + v[2]*v[2]);
404 Обновляет v[0] операцией *= с d
405 Обновляет v[1] операцией *= с d
406 Обновляет v[2] операцией *= с d
```

<a id="sym-1484928"></a>

## vsub

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 409 · function

```
void vsub(duReal * dest,const duReal * v1,const duReal * v2)
```

AST · строки 409–414

```
411 Записывает в dest[0] значение v1[0]-v2[0]
412 Записывает в dest[1] значение v1[1]-v2[1]
413 Записывает в dest[2] значение v1[2]-v2[2]
```

<a id="sym-1484929"></a>

## vdistSqr

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 416 · function

```
duReal vdistSqr(const duReal * v1,const duReal * v2)
```

AST · строки 416–422

```
418 Объявляет — const duReal x = v1[0]-v2[0];
419 Объявляет — const duReal y = v1[1]-v2[1];
420 Объявляет — const duReal z = v1[2]-v2[2];
421 Возвращает x*x + y*y + z*z
```

<a id="sym-1484930"></a>

## appendArrowHead

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 425 · function

```
void appendArrowHead(struct duDebugDraw * dd,const duReal * p,const duReal * q,const duReal s,unsigned int col)
```

AST · строки 425–446

```
428 Объявляет — const duReal eps = 0.001f;
429 Если (!dd)
429   Завершает вызов без значения
430 Если (vdistSqr(p,q) < eps*eps)
430   Завершает вызов без значения
431 Объявляет — duReal ax[3], ay[3] = {0,1,0}, az[3];
432 Вызывает vsub(az, q, p)
433 Вызывает vnormalize(az)
434 Вызывает vcross(ax, ay, az)
435 Вызывает vcross(ay, az, ax)
436 Вызывает vnormalize(ay)
438 Вызывает dd->vertex(p, col)
440 Вызывает dd->vertex(p[0]+az[0]*s+ax[0]*s/3, p[1]+az[1]*s+ax[1]*s/3, p[2]+az[2]*s+ax[2]*s/3, col)
442 Вызывает dd->vertex(p, col)
444 Вызывает dd->vertex(p[0]+az[0]*s-ax[0]*s/3, p[1]+az[1]*s-ax[1]*s/3, p[2]+az[2]*s-ax[2]*s/3, col)
```

<a id="sym-1484931"></a>

## duAppendArc

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 448 · function

```
void duAppendArc(struct duDebugDraw * dd,const duReal x0,const duReal y0,const duReal z0,const duReal x1,const duReal y1,const duReal z1,const duReal h,const duReal as0,const duReal as1,unsigned int col)
```

AST · строки 448–488

```
452 Если (!dd)
452   Завершает вызов без значения
453 Объявляет — static const int NUM_ARC_PTS = 8;
454 Объявляет — static const duReal PAD = 0.05f;
455 Объявляет — static const duReal ARC_PTS_SCALE = (1.0f-PAD*2) / (duReal)NUM_ARC_PTS;
456 Объявляет — const duReal dx = x1 - x0;
457 Объявляет — const duReal dy = y1 - y0;
458 Объявляет — const duReal dz = z1 - z0;
459 Объявляет — const duReal len = duSqrt(dx*dx + dy*dy + dz*dz);
460 Объявляет — duReal prev[3];
461 Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, PAD, prev)
462 Цикл — for (int i = 1; i <= NUM_ARC_PTS; ++i)
464   Объявляет — const duReal u = PAD + i * ARC_PTS_SCALE;
465   Объявляет — duReal pt[3];
466   Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, u, pt)
467   Вызывает dd->vertex(prev[0],prev[1],prev[2], col)
468   Вызывает dd->vertex(pt[0],pt[1],pt[2], col)
469   Записывает в prev[0] значение pt[0]
469   Записывает в prev[1] значение pt[1]
469   Записывает в prev[2] значение pt[2]
473 Если (as0 > 0.001f)
475   Объявляет — duReal p[3], q[3];
476   Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, PAD, p)
477   Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, PAD+0.05f, q)
478   Вызывает appendArrowHead(dd, p, q, as0, col)
481 Если (as1 > 0.001f)
483   Объявляет — duReal p[3], q[3];
484   Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, 1-PAD, p)
485   Вызывает evalArc(x0,y0,z0, dx,dy,dz, len*h, 1-(PAD+0.05f), q)
486   Вызывает appendArrowHead(dd, p, q, as1, col)
```

<a id="sym-1484932"></a>

## duAppendArcSegment

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 490 · function

```
void duAppendArcSegment(struct duDebugDraw * dd,const duReal xA0,const duReal yA0,const duReal zA0,const duReal xA1,const duReal yA1,const duReal zA1,const duReal xB0,const duReal yB0,const duReal zB0,const duReal xB1,const duReal yB1,const duReal zB1,const duReal h,unsigned int col)
```

AST · строки 490–533

```
496 Если (!dd)
496   Завершает вызов без значения
497 Объявляет — static const int NUM_ARC_PTS = 8;
498 Объявляет — static const duReal PAD = 0.05f;
499 Объявляет — static const duReal ARC_PTS_SCALE = (1.0f-PAD*2) / (duReal)NUM_ARC_PTS;
500 Объявляет — const duReal dx0 = xB0 - xA0;
501 Объявляет — const duReal dy0 = yB0 - yA0;
502 Объявляет — const duReal dz0 = zB0 - zA0;
503 Объявляет — const duReal dx1 = xB1 - xA1;
504 Объявляет — const duReal dy1 = yB1 - yA1;
505 Объявляет — const duReal dz1 = zB1 - zA1;
506 Объявляет — const duReal len0 = duSqrt(dx0*dx0 + dy0*dy0 + dz0*dz0);
507 Объявляет — const duReal len1 = duSqrt(dx1*dx1 + dy1*dy1 + dz1*dz1);
508 Объявляет — duReal prev0[3];
509 Объявляет — duReal prev1[3];
510 Вызывает evalArc(xA0,yA0,zA0, dx0,dy0,dz0, len0*h, PAD, prev0)
511 Вызывает evalArc(xA1,yA1,zA1, dx1,dy1,dz1, len1*h, PAD, prev1)
512 Цикл — for (int i = 1; i <= NUM_ARC_PTS; ++i)
514   Объявляет — const duReal u = PAD + i * ARC_PTS_SCALE;
515   Объявляет — duReal pt0[3];
516   Объявляет — duReal pt1[3];
517   Вызывает evalArc(xA0,yA0,zA0, dx0,dy0,dz0, len0*h, u, pt0)
518   Вызывает evalArc(xA1,yA1,zA1, dx1,dy1,dz1, len1*h, u, pt1)
520   Вызывает dd->vertex(pt0[0],pt0[1],pt0[2], col)
521   Вызывает dd->vertex(pt1[0],pt1[1],pt1[2], col)
522   Вызывает dd->vertex(prev1[0],prev1[1],prev1[2], col)
523   Вызывает dd->vertex(prev0[0],prev0[1],prev0[2], col)
525   Вызывает dd->vertex(prev0[0],prev0[1],prev0[2], col)
526   Вызывает dd->vertex(prev1[0],prev1[1],prev1[2], col)
527   Вызывает dd->vertex(pt1[0],pt1[1],pt1[2], col)
528   Вызывает dd->vertex(pt0[0],pt0[1],pt0[2], col)
530   Записывает в prev0[0] значение pt0[0]
530   Записывает в prev0[1] значение pt0[1]
530   Записывает в prev0[2] значение pt0[2]
531   Записывает в prev1[0] значение pt1[0]
531   Записывает в prev1[1] значение pt1[1]
531   Записывает в prev1[2] значение pt1[2]
```

<a id="sym-1484933"></a>

## duAppendArrow

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 535 · function

```
void duAppendArrow(struct duDebugDraw * dd,const duReal x0,const duReal y0,const duReal z0,const duReal x1,const duReal y1,const duReal z1,const duReal as0,const duReal as1,unsigned int col)
```

AST · строки 535–550

```
539 Если (!dd)
539   Завершает вызов без значения
541 Вызывает dd->vertex(x0,y0,z0, col)
542 Вызывает dd->vertex(x1,y1,z1, col)
545 Объявляет — const duReal p[3] = {x0,y0,z0}, q[3] = {x1,y1,z1};
546 Если (as0 > 0.001f)
547   Вызывает appendArrowHead(dd, p, q, as0, col)
548 Если (as1 > 0.001f)
549   Вызывает appendArrowHead(dd, q, p, as1, col)
```

<a id="sym-1484934"></a>

## duAppendCircle

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 552 · function

```
void duAppendCircle(struct duDebugDraw * dd,const duReal x,const duReal y,const duReal z,const duReal r,unsigned int col)
```

AST · строки 552–575

```
555 Если (!dd)
555   Завершает вызов без значения
556 Объявляет — static const int NUM_SEG = 40;
557 Объявляет — static duReal dir[40*2];
558 Объявляет — static bool init = false;
559 Если (!init)
561   Записывает в init значение true
562   Цикл — for (int i = 0; i < NUM_SEG; ++i)
564     Объявляет — const duReal a = (duReal)i/(duReal)NUM_SEG*DU_PI*2;
565     Записывает в dir[i*2] значение duCos(a)
566     Записывает в dir[i*2+1] значение duSin(a)
570 Цикл — for (int i = 0, j = NUM_SEG-1; i < NUM_SEG; j = i++)
572   Вызывает dd->vertex(x+dir[j*2+0]*r, y, z+dir[j*2+1]*r, col)
573   Вызывает dd->vertex(x+dir[i*2+0]*r, y, z+dir[i*2+1]*r, col)
```

<a id="sym-1484935"></a>

## duAppendCross

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 577 · function

```
void duAppendCross(struct duDebugDraw * dd,const duReal x,const duReal y,const duReal z,const duReal s,unsigned int col)
```

AST · строки 577–587

```
580 Если (!dd)
580   Завершает вызов без значения
581 Вызывает dd->vertex(x-s,y,z, col)
582 Вызывает dd->vertex(x+s,y,z, col)
583 Вызывает dd->vertex(x,y-s,z, col)
584 Вызывает dd->vertex(x,y+s,z, col)
585 Вызывает dd->vertex(x,y,z-s, col)
586 Вызывает dd->vertex(x,y,z+s, col)
```

<a id="sym-1484936"></a>

## duDisplayList::duDisplayList

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 589 · function

```
duDisplayList::duDisplayList(int cap)
```

AST · строки 589–601

```
589 Инициализирует — : m_pos(0), m_color(0), m_size(0), m_cap(0), m_depthMask(true), m_prim(DU_DRAW_LINES), m_primSize(1.0f)
598 Если (cap < 8)
599   Записывает в cap значение 8
600 Вызывает resize(cap)
```

<a id="sym-1484937"></a>

## duDisplayList::~duDisplayList

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 603 · function

```
duDisplayList::~duDisplayList()
```

AST · строки 603–607

```
605 Вызывает rcFree(m_pos)
606 Вызывает rcFree(m_color)
```

<a id="sym-1484938"></a>

## duDisplayList::resize

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 609 · function

```
void duDisplayList::resize(int cap)
```

AST · строки 609–624

```
611 Объявляет — duReal* newPos = (duReal*)rcAlloc(sizeof(duReal)*3*cap, RC_ALLOC_PERM);
612 Если (m_size)
613   Вызывает memcpy(newPos, m_pos, sizeof(duReal)*3*m_size)
614 Вызывает rcFree(m_pos)
615 Записывает в m_pos значение newPos
617 Объявляет — unsigned int* newColor = (unsigned int*)rcAlloc(sizeof(unsigned int)*cap, RC_ALLOC_PERM);
618 Если (m_size)
619   Вызывает memcpy(newColor, m_color, sizeof(unsigned int)*m_size)
620 Вызывает rcFree(m_color)
621 Записывает в m_color значение newColor
623 Записывает в m_cap значение cap
```

<a id="sym-1484939"></a>

## duDisplayList::clear

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 626 · function

```
void duDisplayList::clear()
```

Выполняет присваивание m_size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–629

```
628 Записывает в m_size значение 0
```

<a id="sym-1484940"></a>

## duDisplayList::depthMask

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 631 · function

```
void duDisplayList::depthMask(bool state)
```

Выполняет присваивание m_depthMask из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 631–634

```
633 Записывает в m_depthMask значение state
```

<a id="sym-1484941"></a>

## duDisplayList::begin

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 636 · function

```
void duDisplayList::begin(duDebugDrawPrimitives prim,float size)
```

AST · строки 636–641

```
638 Вызывает clear()
639 Записывает в m_prim значение prim
640 Записывает в m_primSize значение size
```

<a id="sym-1484942"></a>

## duDisplayList::vertex

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 643 · function

```
void duDisplayList::vertex(const duReal x,const duReal y,const duReal z,unsigned int color)
```

AST · строки 643–653

```
645 Если (m_size+1 >= m_cap)
646   Вызывает resize(m_cap*2)
647 Объявляет — duReal* p = &m_pos[m_size*3];
648 Записывает в p[0] значение x
649 Записывает в p[1] значение y
650 Записывает в p[2] значение z
651 Записывает в m_color[m_size] значение color
652 Операция — m_size++
```

<a id="sym-1484943"></a>

## duDisplayList::vertex

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 655 · function

```
void duDisplayList::vertex(const duReal * pos,unsigned int color)
```

Передаёт управление vertex с аргументами pos[0],pos[1],pos[2],color. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает vertex(pos[0],pos[1],pos[2],color)
```

<a id="sym-1484944"></a>

## duDisplayList::end

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 660 · function

```
void duDisplayList::end()
```

AST · строки 660–662

```
661 Пустое тело функции.
```

<a id="sym-1484945"></a>

## duDisplayList::draw

Source/Runtime/Navmesh/Private/DebugUtils/DebugDraw.cpp, строка 664 · function

```
void duDisplayList::draw(struct duDebugDraw * dd)
```

AST · строки 664–673

```
666 Если (!dd)
666   Завершает вызов без значения
667 Если (!m_size)
667   Завершает вызов без значения
668 Вызывает dd->depthMask(m_depthMask)
669 Вызывает dd->begin(m_prim, m_primSize)
670 Цикл — for (int i = 0; i < m_size; ++i)
671   Вызывает dd->vertex(&m_pos[i*3], m_color[i])
672 Вызывает dd->end()
```

<a id="sym-1484946"></a>

## getLinkHelper

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 28 · function

```
const dtLink & getLinkHelper(const dtMeshTile * tile,unsigned int link)
```

Границы Ctags · строки 28–31

```
30 Возвращает (link < (unsigned int)tile->header->maxLinkCount) ? tile->links[link] : tile->dynamicLinks[link - tile->header->maxLinkCount]
```

<a id="sym-1484947"></a>

## distancePtLine2d

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 33 · function

```
dtReal distancePtLine2d(const dtReal * pt,const dtReal * p,const dtReal * q)
```

AST · строки 33–45

```
35 Объявляет — dtReal pqx = q[0] - p[0];
36 Объявляет — dtReal pqz = q[2] - p[2];
37 Объявляет — dtReal dx = pt[0] - p[0];
38 Объявляет — dtReal dz = pt[2] - p[2];
39 Объявляет — dtReal d = pqx*pqx + pqz*pqz;
40 Объявляет — dtReal t = pqx*dx + pqz*dz;
41 Если (d != 0)
41   Обновляет t операцией /= с d
42 Записывает в dx значение p[0] + t*pqx - pt[0]
43 Записывает в dz значение p[2] + t*pqz - pt[2]
44 Возвращает dx*dx + dz*dz
```

<a id="sym-1484948"></a>

## drawPolyBoundaries

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 47 · function

```
void drawPolyBoundaries(duDebugDraw * dd,const dtMeshTile * tile,const unsigned int col,const float linew,bool inner)
```

AST · строки 47–132

```
51 Объявляет — static const dtReal thr = 0.01f*0.01f;
53 Вызывает dd->begin(DU_DRAW_LINES, linew)
55 Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
57   Объявляет — const dtPoly* p = &tile->polys[i];
59   Если (p->getType() != DT_POLYTYPE_GROUND)
59     Переходит к следующей итерации — continue;
61   Объявляет — const dtPolyDetail* pd = &tile->detailMeshes[i];
63   Цикл — for (int j = 0, nj = (int)p->vertCount; j < nj; ++j)
65     Объявляет — unsigned int c = col;
66     Если (inner)
68       Если (p->neis[j] == 0)
68         Переходит к следующей итерации — continue;
69       Если (p->neis[j] & DT_EXT_LINK)
71         Объявляет — bool con = false;
72         Объявляет — unsigned int k = p->firstLink;
73         Цикл с условием — while (k != DT_NULL_LINK)
75           Объявляет — const dtLink& testLink = getLinkHelper(tile, k);
76           Если (testLink.edge == j)
78             Записывает в con значение true
79             Выходит из ближайшего цикла или switch — break;
82           Записывает в k значение testLink.next
85         Если (con)
86           Записывает в c значение duRGBA(255,255,255,48)
87         Иначе
88           Записывает в c значение duRGBA(0,0,0,48)
90       Иначе
91         Записывает в c значение duRGBA(0,48,64,32)
93     Иначе
95       Если (p->neis[j] != 0)
95         Переходит к следующей итерации — continue;
98     Объявляет — dtReal v0[3], v1[3];
99     Вызывает tile->verts[p->verts[j]].toWorld(tile->header->bmin, v0)
100     Вызывает tile->verts[p->verts[(j+1) % nj]].toWorld(tile->header->bmin, v1)
104     Цикл — for (int k = 0; k < pd->triCount; ++k)
106       Объявляет — const unsigned char* t = &tile->detailTris[(pd->triBase+k)*4];
107       Объявляет — dtReal tvBuf[3][3];
108       Объявляет — const dtReal* tv[3];
109       Цикл — for (int m = 0; m < 3; ++m)
111         Если (t[m] < p->vertCount)
112           Вызывает tile->verts[p->verts[t[m]]].toWorld(tile->header->bmin, tvBuf[m])
113         Иначе
114           Вызывает tile->detailVerts[pd->vertBase+(t[m]-p->vertCount)].toWorld(tile->header->bmin, tvBuf[m])
116         Записывает в tv[m] значение tvBuf[m]
118       Цикл — for (int m = 0, n = 2; m < 3; n=m++)
120         Если (((t[3] >> (n*2)) & 0x3) == 0)
120           Переходит к следующей итерации — continue;
121         Если (distancePtLine2d(tv[n],v0,v1) < thr && distancePtLine2d(tv[m],v0,v1) < thr)
124           Вызывает dd->vertex(tv[n], c)
125           Вызывает dd->vertex(tv[m], c)
131 Вызывает dd->end()
```

<a id="sym-1484949"></a>

## drawMeshTile

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 134 · function

```
void drawMeshTile(duDebugDraw * dd,const dtNavMesh & mesh,const dtNavMeshQuery * query,const dtMeshTile * tile,unsigned char flags)
```

AST · строки 134–311

```
137 Объявляет — dtPolyRef base = mesh.getPolyRefBase(tile);
139 Объявляет — int tileNum = mesh.decodePolyIdTile(base);
141 Вызывает dd->depthMask(false)
143 Вызывает dd->begin(DU_DRAW_TRIS)
144 Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
146   Объявляет — const dtPoly* p = &tile->polys[i];
147   Если (p->getType() != DT_POLYTYPE_GROUND)
148     Переходит к следующей итерации — continue;
150   Объявляет — const dtPolyDetail* pd = &tile->detailMeshes[i];
152   Объявляет — unsigned int col;
153   Если (query && query->isInClosedList(base | (dtPolyRef)i))
154     Записывает в col значение duRGBA(255,196,0,64)
155   Иначе
157     Если (flags & DU_DRAWNAVMESH_COLOR_TILES)
159       Записывает в col значение duIntToCol(tileNum, 128)
161     Иначе
163       Если (p->getArea() == 0)
164         Записывает в col значение duRGBA(0,192,255,64)
165       Иначе
166         Записывает в col значение duIntToCol(p->getArea(), 64)
170   Цикл — for (int j = 0; j < pd->triCount; ++j)
172     Объявляет — const unsigned char* t = &tile->detailTris[(pd->triBase+j)*4];
173     Цикл — for (int k = 0; k < 3; ++k)
175       Объявляет — dtReal tv[3];
176       Если (t[k] < p->vertCount)
177         Вызывает tile->verts[p->verts[t[k]]].toWorld(tile->header->bmin, tv)
178       Иначе
179         Вызывает tile->detailVerts[pd->vertBase+t[k]-p->vertCount].toWorld(tile->header->bmin, tv)
181       Вызывает dd->vertex(tv, col)
185 Вызывает dd->end()
188 Вызывает drawPolyBoundaries(dd, tile, duRGBA(0,48,64,32), 1.5f, true)
191 Вызывает drawPolyBoundaries(dd, tile, duRGBA(0,48,64,220), 2.5f, false)
193 Если (flags & DU_DRAWNAVMESH_OFFMESHCONS)
195   Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
196   Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
198     Объявляет — const dtPoly* p = &tile->polys[i];
201     Если (p->getType() != DT_POLYTYPE_OFFMESH_POINT)
202       Переходит к следующей итерации — continue;
204     Объявляет — unsigned int col, col2;
205     Если (query && query->isInClosedList(base | (dtPolyRef)i))
206       Записывает в col значение duRGBA(255,196,0,220)
207     Иначе
208       Записывает в col значение duDarkenCol(duIntToCol(p->getArea(), 220))
210     Объявляет — const dtOffMeshConnection* con = &tile->offMeshCons[i - tile->header->offMeshBase];
211     Объявляет — dtReal va[3], vb[3];
212     Вызывает tile->verts[p->verts[0]].toWorld(tile->header->bmin, va)
213     Вызывает tile->verts[p->verts[1]].toWorld(tile->header->bmin, vb)
216     Объявляет — bool startSet = false;
217     Объявляет — bool endSet = false;
218     Объявляет — unsigned int k = p->firstLink;
219     Цикл с условием — while (k != DT_NULL_LINK)
221       Объявляет — const dtLink& testLink = getLinkHelper(tile, k);
222       Если (testLink.edge == 0)
223         Записывает в startSet значение true
224       Если (testLink.edge == 1)
225         Записывает в endSet значение true
227       Записывает в k значение testLink.next
231     Вызывает dd->vertex(va[0],va[1],va[2], col)
232     Вызывает dd->vertex(con->pos[0],con->pos[1],con->pos[2], col)
233     Записывает в col2 значение startSet ? col : duRGBA(220,32,16,196)
234     Вызывает duAppendCircle(dd, con->pos[0],con->pos[1]+0.1f,con->pos[2], con->rad, col2)
236     Вызывает dd->vertex(vb[0],vb[1],vb[2], col)
237     Вызывает dd->vertex(con->pos[3],con->pos[4],con->pos[5], col)
238     Записывает в col2 значение endSet ? col : duRGBA(220,32,16,196)
239     Вызывает duAppendCircle(dd, con->pos[3],con->pos[4]+0.1f,con->pos[5], con->rad, col2)
242     Вызывает dd->vertex(con->pos[0],con->pos[1],con->pos[2], duRGBA(0,48,64,196))
243     Вызывает dd->vertex(con->pos[0],con->pos[1]+0.2f,con->pos[2], duRGBA(0,48,64,196))
245     Вызывает dd->vertex(con->pos[3],con->pos[4],con->pos[5], duRGBA(0,48,64,196))
246     Вызывает dd->vertex(con->pos[3],con->pos[4]+0.2f,con->pos[5], duRGBA(0,48,64,196))
249     Вызывает duAppendArc(dd, con->pos[0],con->pos[1],con->pos[2], con->pos[3],con->pos[4],con->pos[5], 0.25f, con->getBiDirectional() ? 0.6f : 0, 0.6f, col)
252   Вызывает dd->end()
255   Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
256     Вызывает dd->begin(DU_DRAW_LINES, 4.0f)
257     Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
259       Объявляет — const dtPoly* p = &tile->polys[i];
260       Если (p->getType() == DT_POLYTYPE_OFFMESH_SEGMENT)
262         Объявляет — dtReal vA0[3], vA1[3], vB0[3], vB1[3];
263         Вызывает tile->verts[p->verts[0]].toWorld(tile->header->bmin, vA0)
264         Вызывает tile->verts[p->verts[1]].toWorld(tile->header->bmin, vA1)
265         Вызывает tile->verts[p->verts[2]].toWorld(tile->header->bmin, vB0)
266         Вызывает tile->verts[p->verts[3]].toWorld(tile->header->bmin, vB1)
268         Объявляет — unsigned int col = duDarkenCol(duIntToCol(p->getArea(), 220));
269         Вызывает duAppendArc(dd, vA0[0], vA0[1], vA0[2], vB0[0], vB0[1], vB0[2], 0.25f, 0.0f, 0.0f, col)
270         Вызывает duAppendArc(dd, vA1[0], vA1[1], vA1[2], vB1[0], vB1[1], vB1[2], 0.25f, 0.0f, 0.0f, col)
273     Вызывает dd->end()
275     Вызывает dd->begin(DU_DRAW_QUADS)
276     Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
278       Объявляет — const dtPoly* p = &tile->polys[i];
279       Если (p->getType() != DT_POLYTYPE_OFFMESH_SEGMENT)
280         Переходит к следующей итерации — continue;
282       Объявляет — unsigned int col;
283       Если (query && query->isInClosedList(base | (dtPolyRef)i))
284         Записывает в col значение duRGBA(255,196,0,220)
285       Иначе
286         Записывает в col значение duDarkenCol(duIntToCol(p->getArea(), 220))
288       Объявляет — dtReal vA0[3], vA1[3], vB0[3], vB1[3];
289       Вызывает tile->verts[p->verts[0]].toWorld(tile->header->bmin, vA0)
290       Вызывает tile->verts[p->verts[1]].toWorld(tile->header->bmin, vA1)
291       Вызывает tile->verts[p->verts[2]].toWorld(tile->header->bmin, vB0)
292       Вызывает tile->verts[p->verts[3]].toWorld(tile->header->bmin, vB1)
293       Вызывает duAppendArcSegment(dd, vA0[0], vA0[1], vA0[2], vA1[0], vA1[1], vA1[2], vB0[0], vB0[1], vB0[2], vB1[0], vB1[1], vB1[2], 0.25f, col)
295     Вызывает dd->end()
300 Объявляет — const unsigned int vcol = duRGBA(0,0,0,196);
301 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
302 Цикл — for (int i = 0; i < tile->header->vertCount; ++i)
304   Объявляет — dtReal v[3];
305   Вызывает tile->verts[i].toWorld(tile->header->bmin, v)
306   Вызывает dd->vertex(v[0], v[1], v[2], vcol)
308 Вызывает dd->end()
310 Вызывает dd->depthMask(true)
```

<a id="sym-1484950"></a>

## duDebugDrawNavMesh

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 313 · function

```
void duDebugDrawNavMesh(duDebugDraw * dd,const dtNavMesh & mesh,unsigned char flags)
```

AST · строки 313–323

```
315 Если (!dd)
315   Завершает вызов без значения
317 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
319   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
320   Если (!tile->header)
320     Переходит к следующей итерации — continue;
321   Вызывает drawMeshTile(dd, mesh, 0, tile, flags)
```

<a id="sym-1484951"></a>

## duDebugDrawNavMeshWithClosedList

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 325 · function

```
void duDebugDrawNavMeshWithClosedList(struct duDebugDraw * dd,const dtNavMesh & mesh,const dtNavMeshQuery & query,unsigned char flags)
```

AST · строки 325–337

```
327 Если (!dd)
327   Завершает вызов без значения
329 Объявляет — const dtNavMeshQuery* q = (flags & DU_DRAWNAVMESH_CLOSEDLIST) ? &query : 0;
331 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
333   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
334   Если (!tile->header)
334     Переходит к следующей итерации — continue;
335   Вызывает drawMeshTile(dd, mesh, q, tile, flags)
```

<a id="sym-1484952"></a>

## duDebugDrawNavMeshNodes

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 339 · function

```
void duDebugDrawNavMeshNodes(struct duDebugDraw * dd,const dtNavMeshQuery & query)
```

AST · строки 339–375

```
341 Если (!dd)
341   Завершает вызов без значения
343 Объявляет — const dtNodePool* pool = query.getNodePool();
344 Если (pool)
346   Объявляет — const dtReal off = 0.5f;
347   Вызывает dd->begin(DU_DRAW_POINTS, 4.0f)
348   Цикл — for (int i = 0; i < pool->getHashSize(); ++i)
350     Цикл — for (dtNodeIndex j = pool->getFirst(i); j != DT_NULL_IDX; j = pool->getNext(j))
352       Объявляет — const dtNode* node = pool->getNodeAtIdx(j+1);
353       Если (!node)
353         Переходит к следующей итерации — continue;
354       Вызывает dd->vertex(node->pos[0],node->pos[1]+off,node->pos[2], duRGBA(255,192,0,255))
357   Вызывает dd->end()
359   Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
360   Цикл — for (int i = 0; i < pool->getHashSize(); ++i)
362     Цикл — for (dtNodeIndex j = pool->getFirst(i); j != DT_NULL_IDX; j = pool->getNext(j))
364       Объявляет — const dtNode* node = pool->getNodeAtIdx(j+1);
365       Если (!node)
365         Переходит к следующей итерации — continue;
366       Если (!node->pidx)
366         Переходит к следующей итерации — continue;
367       Объявляет — const dtNode* parent = pool->getNodeAtIdx(node->pidx);
368       Если (!parent)
368         Переходит к следующей итерации — continue;
369       Вызывает dd->vertex(node->pos[0],node->pos[1]+off,node->pos[2], duRGBA(255,192,0,128))
370       Вызывает dd->vertex(parent->pos[0],parent->pos[1]+off,parent->pos[2], duRGBA(255,192,0,128))
373   Вызывает dd->end()
```

<a id="sym-1484953"></a>

## drawMeshTileBVTree

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 378 · function

```
void drawMeshTileBVTree(duDebugDraw * dd,const dtMeshTile * tile,const dtReal bvQuantFactor)
```

AST · строки 378–397

```
381 Объявляет — const dtReal cs = 1.0f / bvQuantFactor;
382 Вызывает dd->begin(DU_DRAW_LINES, 1.0f)
383 Цикл — for (int i = 0; i < tile->header->bvNodeCount; ++i)
385   Объявляет — const dtBVNode* n = &tile->bvTree[i];
386   Если (n->i < 0)
387     Переходит к следующей итерации — continue;
388   Вызывает duAppendBoxWire(dd, tile->header->bmin[0] + n->bmin[0]*cs, tile->header->bmin[1] + n->bmin[1]*cs, tile->header->bmin[2] + n->bmin[2]*cs, tile->header->bmin[0] + n->bmax[0]*cs, tile->header->bmin[1] + n->bmax[1]*cs, tile->header->bmin[2] + n->bmax[2]*cs, duRGBA(255,255,255,128))
396 Вызывает dd->end()
```

<a id="sym-1484954"></a>

## duDebugDrawNavMeshBVTree

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 399 · function

```
void duDebugDrawNavMeshBVTree(duDebugDraw * dd,const dtNavMesh & mesh)
```

AST · строки 399–411

```
401 Если (!dd)
401   Завершает вызов без значения
403 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
405   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
406   Если (!tile->header)
406     Переходит к следующей итерации — continue;
408   Объявляет — const dtReal bvQuantFactor = mesh.getBVQuantFactor(tile->header->resolution);
409   Вызывает drawMeshTileBVTree(dd, tile, bvQuantFactor)
```

<a id="sym-1484955"></a>

## drawMeshTilePortal

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 413 · function

```
void drawMeshTilePortal(duDebugDraw * dd,const dtMeshTile * tile,const dtNavMesh & mesh)
```

AST · строки 413–484

```
416 Объявляет — const dtReal padx = 0.04f;
417 Объявляет — const dtReal pady = mesh.getWalkableClimb();
419 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
421 Цикл — for (int side = 0; side < 8; ++side)
423   Объявляет — unsigned short m = DT_EXT_LINK | (unsigned short)side;
425   Цикл — for (int i = 0; i < tile->header->polyCount; ++i)
427     Объявляет — dtPoly* poly = &tile->polys[i];
430     Объявляет — const int nv = poly->vertCount;
431     Цикл — for (int j = 0; j < nv; ++j)
434       Если (poly->neis[j] != m)
435         Переходит к следующей итерации — continue;
438       Объявляет — dtReal va[3], vb[3];
439       Вызывает tile->verts[poly->verts[j]].toWorld(tile->header->bmin, va)
440       Вызывает tile->verts[poly->verts[(j+1) % nv]].toWorld(tile->header->bmin, vb)
442       Если (side == 0 || side == 4)
444         Объявляет — unsigned int col = side == 0 ? duRGBA(128,0,0,128) : duRGBA(128,0,128,128);
446         Объявляет — const dtReal x = va[0] + ((side == 0) ? -padx : padx);
448         Вызывает dd->vertex(x,va[1]-pady,va[2], col)
449         Вызывает dd->vertex(x,va[1]+pady,va[2], col)
451         Вызывает dd->vertex(x,va[1]+pady,va[2], col)
452         Вызывает dd->vertex(x,vb[1]+pady,vb[2], col)
454         Вызывает dd->vertex(x,vb[1]+pady,vb[2], col)
455         Вызывает dd->vertex(x,vb[1]-pady,vb[2], col)
457         Вызывает dd->vertex(x,vb[1]-pady,vb[2], col)
458         Вызывает dd->vertex(x,va[1]-pady,va[2], col)
460       Иначе
460         Если (side == 2 || side == 6)
462           Объявляет — unsigned int col = side == 2 ? duRGBA(0,128,0,128) : duRGBA(0,128,128,128);
464           Объявляет — const dtReal z = va[2] + ((side == 2) ? -padx : padx);
466           Вызывает dd->vertex(va[0],va[1]-pady,z, col)
467           Вызывает dd->vertex(va[0],va[1]+pady,z, col)
469           Вызывает dd->vertex(va[0],va[1]+pady,z, col)
470           Вызывает dd->vertex(vb[0],vb[1]+pady,z, col)
472           Вызывает dd->vertex(vb[0],vb[1]+pady,z, col)
473           Вызывает dd->vertex(vb[0],vb[1]-pady,z, col)
475           Вызывает dd->vertex(vb[0],vb[1]-pady,z, col)
476           Вызывает dd->vertex(va[0],va[1]-pady,z, col)
483 Вызывает dd->end()
```

<a id="sym-1484956"></a>

## duDebugDrawNavMeshPortals

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 486 · function

```
void duDebugDrawNavMeshPortals(duDebugDraw * dd,const dtNavMesh & mesh)
```

AST · строки 486–496

```
488 Если (!dd)
488   Завершает вызов без значения
490 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
492   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
493   Если (!tile->header)
493     Переходит к следующей итерации — continue;
494   Вызывает drawMeshTilePortal(dd, tile, mesh)
```

<a id="sym-1484957"></a>

## duDebugDrawNavMeshPolysWithFlags

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 498 · function

```
void duDebugDrawNavMeshPolysWithFlags(struct duDebugDraw * dd,const dtNavMesh & mesh,const unsigned short polyFlags,const unsigned int col)
```

AST · строки 498–516

```
501 Если (!dd)
501   Завершает вызов без значения
503 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
505   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
506   Если (!tile->header)
506     Переходит к следующей итерации — continue;
507   Объявляет — dtPolyRef base = mesh.getPolyRefBase(tile);
509   Цикл — for (int j = 0; j < tile->header->polyCount; ++j)
511     Объявляет — const dtPoly* p = &tile->polys[j];
512     Если ((p->flags & polyFlags) == 0)
512       Переходит к следующей итерации — continue;
513     Вызывает duDebugDrawNavMeshPoly(dd, mesh, base|(dtPolyRef)j, col)
```

<a id="sym-1484958"></a>

## duDebugDrawNavMeshPoly

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 518 · function

```
void duDebugDrawNavMeshPoly(duDebugDraw * dd,const dtNavMesh & mesh,dtPolyRef ref,const unsigned int col)
```

AST с фрагментами · строки 518–582

```
520 Если (!dd)
520   Завершает вызов без значения
522 Объявляет — const dtMeshTile* tile = 0;
523 Объявляет — const dtPoly* poly = 0;
524 Если (dtStatusFailed(mesh.getTileAndPolyByRef(ref, &tile, &poly)))
525   Завершает вызов без значения
527 Вызывает dd->depthMask(false)
529 Объявляет — const unsigned int c = (col & 0x00ffffff) | (64 << 24);
530 Объявляет — const unsigned int ip = (unsigned int)(poly - tile->polys);
532 Если (poly->getType() == DT_POLYTYPE_OFFMESH_POINT)
534   Объявляет — dtOffMeshConnection* con = &tile->offMeshCons[ip - tile->header->offMeshBase];
536   Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
539   Вызывает duAppendArc(dd, con->pos[0],con->pos[1],con->pos[2], con->pos[3],con->pos[4],con->pos[5], 0.25f, con->getBiDirectional() ? 0.6f : 0, 0.6f, c)
542   Вызывает dd->end()
545 Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
546   Объявляет — else if (poly->getType() == DT_POLYTYPE_OFFMESH_SEGMENT)
548   Вызывает dd->begin(DU_DRAW_QUADS)
549   Объявляет — dtReal vA0[3], vA1[3], vB0[3], vB1[3];
550   Вызывает tile->verts[poly->verts[0]].toWorld(tile->header->bmin, vA0)
551   Вызывает tile->verts[poly->verts[1]].toWorld(tile->header->bmin, vA1)
552   Вызывает tile->verts[poly->verts[2]].toWorld(tile->header->bmin, vB0)
553   Вызывает tile->verts[poly->verts[3]].toWorld(tile->header->bmin, vB1)
554   Вызывает duAppendArcSegment(dd, vA0[0], vA0[1], vA0[2], vA1[0], vA1[1], vA1[2], vB0[0], vB0[1], vB0[2], vB1[0], vB1[1], vB1[2], 0.25f, c)
555   Вызывает dd->end()
559 Объявляет — else if (poly->getType() == DT_POLYTYPE_GROUND)
561 Объявляет — const dtPolyDetail* pd = &tile->detailMeshes[ip];
563 Вызывает dd->begin(DU_DRAW_TRIS)
564 Цикл — for (int i = 0; i < pd->triCount; ++i)
566   Объявляет — const unsigned char* t = &tile->detailTris[(pd->triBase+i)*4];
567   Цикл — for (int j = 0; j < 3; ++j)
569     Объявляет — dtReal tv[3];
570     Если (t[j] < poly->vertCount)
571       Вызывает tile->verts[poly->verts[t[j]]].toWorld(tile->header->bmin, tv)
572     Иначе
573       Вызывает tile->detailVerts[pd->vertBase+t[j]-poly->vertCount].toWorld(tile->header->bmin, tv)
574     Вызывает dd->vertex(tv, c)
577 Вызывает dd->end()
580 Вызывает dd->depthMask(true)
```

<a id="sym-1484959"></a>

## duDebugDrawNavMeshClusters

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 586 · function

```
void duDebugDrawNavMeshClusters(struct duDebugDraw * dd,const dtNavMesh & mesh)
```

AST · строки 586–601

```
588 Если (!dd)
588   Завершает вызов без значения
590 Цикл — for (int i = 0; i < mesh.getMaxTiles(); ++i)
592   Объявляет — const dtMeshTile* tile = mesh.getTile(i);
593   Если (!tile->header)
593     Переходит к следующей итерации — continue;
595   Объявляет — dtPolyRef base = mesh.getPolyRefBase(tile);
596   Цикл — for (int ip = 0; ip < tile->header->polyCount; ip++)
598     Вызывает duDebugDrawNavMeshPoly(dd, mesh, base | (dtPolyRef)ip, duIntToCol(tile->polyClusters[ip],255))
```

<a id="sym-1484960"></a>

## duDebugDrawNavMeshCluster

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 603 · function

```
void duDebugDrawNavMeshCluster(struct duDebugDraw * dd,const dtNavMesh & mesh,dtClusterRef ref,const unsigned int col)
```

AST · строки 603–619

```
605 Если (!dd)
605   Завершает вызов без значения
607 Объявляет — const dtMeshTile* tile = mesh.getTileByRef(ref);
608 Объявляет — const unsigned int clusterIdx = mesh.decodeClusterIdCluster(ref);
609 Объявляет — const dtPolyRef base = mesh.getPolyRefBase(tile);
611 Если (tile->header)
613   Цикл — for (int ip = 0; ip < tile->header->polyCount; ip++)
615     Если (tile->polyClusters[ip] == clusterIdx)
616       Вызывает duDebugDrawNavMeshPoly(dd, mesh, base | (dtPolyRef)ip, col)
```

<a id="sym-1484961"></a>

## debugDrawTileCachePortals

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 623 · function

```
void debugDrawTileCachePortals(struct duDebugDraw * dd,const dtTileCacheLayer & layer,const dtReal cs,const dtReal ch)
```

AST · строки 623–662

```
625 Объявляет — const int w = (int)layer.header->width;
626 Объявляет — const int h = (int)layer.header->height;
627 Объявляет — const dtReal* bmin = layer.header->bmin;
630 Объявляет — unsigned int pcol = duRGBA(255,255,255,255);
632 Объявляет — const int segs[4*4] = {0,0,0,1, 0,1,1,1, 1,1,1,0, 1,0,0,0};
635 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
636 Цикл — for (int y = 0; y < h; ++y)
638   Цикл — for (int x = 0; x < w; ++x)
640     Объявляет — const int idx = x+y*w;
641     Объявляет — const int lh = (int)layer.heights[idx];
642     Если (lh == 0xffff)
642       Переходит к следующей итерации — continue;
644     Цикл — for (int dir = 0; dir < 4; ++dir)
646       Если (layer.cons[idx] & (1<<(dir+4)))
648         Объявляет — const int* seg = &segs[dir*4];
649         Объявляет — const dtReal ax = bmin[0] + (x+seg[0])*cs;
650         Объявляет — const dtReal ay = bmin[1] + (lh+2)*ch;
651         Объявляет — const dtReal az = bmin[2] + (y+seg[1])*cs;
652         Объявляет — const dtReal bx = bmin[0] + (x+seg[2])*cs;
653         Объявляет — const dtReal by = bmin[1] + (lh+2)*ch;
654         Объявляет — const dtReal bz = bmin[2] + (y+seg[3])*cs;
655         Вызывает dd->vertex(ax, ay, az, pcol)
656         Вызывает dd->vertex(bx, by, bz, pcol)
661 Вызывает dd->end()
```

<a id="sym-1484962"></a>

## duDebugDrawTileCacheLayerAreas

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 664 · function

```
void duDebugDrawTileCacheLayerAreas(struct duDebugDraw * dd,const dtTileCacheLayer & layer,const dtReal cs,const dtReal ch)
```

AST · строки 664–716

```
666 Объявляет — const int w = (int)layer.header->width;
667 Объявляет — const int h = (int)layer.header->height;
668 Объявляет — const dtReal* bmin = layer.header->bmin;
669 Объявляет — const dtReal* bmax = layer.header->bmax;
670 Объявляет — const int idx = layer.header->tlayer;
672 Объявляет — unsigned int color = duIntToCol(idx+1, 255);
675 Объявляет — dtReal lbmin[3], lbmax[3];
676 Записывает в lbmin[0] значение bmin[0] + layer.header->minx*cs
677 Записывает в lbmin[1] значение bmin[1]
678 Записывает в lbmin[2] значение bmin[2] + layer.header->miny*cs
679 Записывает в lbmax[0] значение bmin[0] + (layer.header->maxx+1)*cs
680 Записывает в lbmax[1] значение bmax[1]
681 Записывает в lbmax[2] значение bmin[2] + (layer.header->maxy+1)*cs
682 Вызывает duDebugDrawBoxWire(dd, lbmin[0],lbmin[1],lbmin[2], lbmax[0],lbmax[1],lbmax[2], duTransCol(color,128), 2.0f)
685 Вызывает dd->begin(DU_DRAW_QUADS)
686 Цикл — for (int y = 0; y < h; ++y)
688   Цикл — for (int x = 0; x < w; ++x)
690     Объявляет — const int lidx = x+y*w;
691     Объявляет — const int lh = (int)layer.heights[lidx];
692     Если (lh == 0xffff)
692       Переходит к следующей итерации — continue;
693     Объявляет — const unsigned char area = layer.areas[lidx];
695     Объявляет — unsigned int col;
696     Если (area == 63)
697       Записывает в col значение duLerpCol(color, duRGBA(0,192,255,64), 32)
698     Иначе
698       Если (area == 0)
699         Записывает в col значение duLerpCol(color, duRGBA(0,0,0,64), 32)
700       Иначе
701         Записывает в col значение duLerpCol(color, duIntToCol(area, 255), 32)
703     Объявляет — const dtReal fx = bmin[0] + x*cs;
704     Объявляет — const dtReal fy = bmin[1] + (lh+1)*ch;
705     Объявляет — const dtReal fz = bmin[2] + y*cs;
707     Вызывает dd->vertex(fx, fy, fz, col)
708     Вызывает dd->vertex(fx, fy, fz+cs, col)
709     Вызывает dd->vertex(fx+cs, fy, fz+cs, col)
710     Вызывает dd->vertex(fx+cs, fy, fz, col)
713 Вызывает dd->end()
715 Вызывает debugDrawTileCachePortals(dd, layer, cs, ch)
```

<a id="sym-1484963"></a>

## duDebugDrawTileCacheLayerDistance

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 718 · function

```
void duDebugDrawTileCacheLayerDistance(struct duDebugDraw * dd,const dtTileCacheLayer & layer,const dtTileCacheDistanceField & dfield,const dtReal cs,const dtReal ch)
```

AST · строки 718–768

```
720 Объявляет — const int w = (int)layer.header->width;
721 Объявляет — const int h = (int)layer.header->height;
722 Объявляет — const dtReal* bmin = layer.header->bmin;
723 Объявляет — const dtReal* bmax = layer.header->bmax;
724 Объявляет — const int idx = layer.header->tlayer;
726 Объявляет — dtReal maxd = dfield.maxDist;
727 Если (maxd < 1.0f)
727   Записывает в maxd значение 1
728 Объявляет — const dtReal dscale = 255.0f / maxd;
730 Объявляет — unsigned int color = duIntToCol(idx+1, 255);
733 Объявляет — dtReal lbmin[3], lbmax[3];
734 Записывает в lbmin[0] значение bmin[0] + layer.header->minx*cs
735 Записывает в lbmin[1] значение bmin[1]
736 Записывает в lbmin[2] значение bmin[2] + layer.header->miny*cs
737 Записывает в lbmax[0] значение bmin[0] + (layer.header->maxx+1)*cs
738 Записывает в lbmax[1] значение bmax[1]
739 Записывает в lbmax[2] значение bmin[2] + (layer.header->maxy+1)*cs
740 Вызывает duDebugDrawBoxWire(dd, lbmin[0],lbmin[1],lbmin[2], lbmax[0],lbmax[1],lbmax[2], duTransCol(color,128), 2.0f)
743 Вызывает dd->begin(DU_DRAW_QUADS)
744 Цикл — for (int y = 0; y < h; ++y)
746   Цикл — for (int x = 0; x < w; ++x)
748     Объявляет — const int lidx = x+y*w;
749     Объявляет — const int lh = (int)layer.heights[lidx];
750     Если (lh == 0xffff)
750       Переходит к следующей итерации — continue;
752     Объявляет — const unsigned char cd = (unsigned char)(dfield.data[lidx] * dscale);
753     Объявляет — const unsigned int col = duRGBA(cd,cd,cd,255);
755     Объявляет — const dtReal fx = bmin[0] + x*cs;
756     Объявляет — const dtReal fy = bmin[1] + (lh+1)*ch;
757     Объявляет — const dtReal fz = bmin[2] + y*cs;
759     Вызывает dd->vertex(fx, fy, fz, col)
760     Вызывает dd->vertex(fx, fy, fz+cs, col)
761     Вызывает dd->vertex(fx+cs, fy, fz+cs, col)
762     Вызывает dd->vertex(fx+cs, fy, fz, col)
765 Вызывает dd->end()
767 Вызывает debugDrawTileCachePortals(dd, layer, cs, ch)
```

<a id="sym-1484964"></a>

## duDebugDrawTileCacheLayerRegions

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 770 · function

```
void duDebugDrawTileCacheLayerRegions(struct duDebugDraw * dd,const dtTileCacheLayer & layer,const dtReal cs,const dtReal ch)
```

AST · строки 770–816

```
772 Объявляет — const int w = (int)layer.header->width;
773 Объявляет — const int h = (int)layer.header->height;
774 Объявляет — const dtReal* bmin = layer.header->bmin;
775 Объявляет — const dtReal* bmax = layer.header->bmax;
776 Объявляет — const int idx = layer.header->tlayer;
778 Объявляет — unsigned int color = duIntToCol(idx+1, 255);
781 Объявляет — dtReal lbmin[3], lbmax[3];
782 Записывает в lbmin[0] значение bmin[0] + layer.header->minx*cs
783 Записывает в lbmin[1] значение bmin[1]
784 Записывает в lbmin[2] значение bmin[2] + layer.header->miny*cs
785 Записывает в lbmax[0] значение bmin[0] + (layer.header->maxx+1)*cs
786 Записывает в lbmax[1] значение bmax[1]
787 Записывает в lbmax[2] значение bmin[2] + (layer.header->maxy+1)*cs
788 Вызывает duDebugDrawBoxWire(dd, lbmin[0],lbmin[1],lbmin[2], lbmax[0],lbmax[1],lbmax[2], duTransCol(color,128), 2.0f)
791 Вызывает dd->begin(DU_DRAW_QUADS)
792 Цикл — for (int y = 0; y < h; ++y)
794   Цикл — for (int x = 0; x < w; ++x)
796     Объявляет — const int lidx = x+y*w;
797     Объявляет — const int lh = (int)layer.heights[lidx];
798     Если (lh == 0xffff)
798       Переходит к следующей итерации — continue;
799     Объявляет — const unsigned short reg = layer.regs[lidx];
801     Объявляет — unsigned int col = duLerpCol(color, duIntToCol(reg, 255), 192);
803     Объявляет — const dtReal fx = bmin[0] + x*cs;
804     Объявляет — const dtReal fy = bmin[1] + (lh+1)*ch;
805     Объявляет — const dtReal fz = bmin[2] + y*cs;
807     Вызывает dd->vertex(fx, fy, fz, col)
808     Вызывает dd->vertex(fx, fy, fz+cs, col)
809     Вызывает dd->vertex(fx+cs, fy, fz+cs, col)
810     Вызывает dd->vertex(fx+cs, fy, fz, col)
813 Вызывает dd->end()
815 Вызывает debugDrawTileCachePortals(dd, layer, cs, ch)
```

<a id="sym-1484965"></a>

## duDebugDrawTileCacheContours

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 835 · function

```
void duDebugDrawTileCacheContours(duDebugDraw * dd,const struct dtTileCacheContourSet & lcset,const int32 layerIdx,const dtReal * orig,const dtReal cs,const dtReal ch)
```

AST · строки 835–922

```
838 Если (!dd)
838   Завершает вызов без значения
840 Объявляет — const unsigned char a = 255;
842 Объявляет — const int offs[2*4] = {-1,0, 0,1, 1,0, 0,-1};
844 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
846 Цикл — for (int i = 0; i < lcset.nconts; ++i)
848   Объявляет — const dtTileCacheContour& c = lcset.conts[i];
849   Объявляет — unsigned int color = 0;
851   Записывает в color значение duIntToCol(i, a)
853   Цикл — for (int j = 0; j < c.nverts; ++j)
855     Объявляет — const int k = (j+1) % c.nverts;
856     Объявляет — const unsigned short* va = &c.verts[j*4];
857     Объявляет — const unsigned short* vb = &c.verts[k*4];
858     Объявляет — const dtReal verticalOffset = 1 + (0.05*i) + (0.3*layerIdx);
859     Объявляет — const dtReal ax = orig[0] + va[0]*cs;
860     Объявляет — const dtReal ay = orig[1] + (va[1]+verticalOffset)*ch;
861     Объявляет — const dtReal az = orig[2] + va[2]*cs;
862     Объявляет — const dtReal bx = orig[0] + vb[0]*cs;
863     Объявляет — const dtReal by = orig[1] + (vb[1]+verticalOffset)*ch;
864     Объявляет — const dtReal bz = orig[2] + vb[2]*cs;
865     Объявляет — unsigned int col = color;
866     Если ((va[3] & 0xf) != 0xf)
869       Записывает в col значение duRGBA(255,255,255,128)
870       Объявляет — int d = va[3] & 0xf;
872       Объявляет — const dtReal cx = (ax+bx)*0.5f;
873       Объявляет — const dtReal cy = (ay+by)*0.5f;
874       Объявляет — const dtReal cz = (az+bz)*0.5f;
876       Вызывает CA_SUPPRESS(6385)
877       Объявляет — const dtReal dx = cx + offs[d*2+0]*2*cs;
878       Объявляет — const dtReal dy = cy;
879       Объявляет — const dtReal dz = cz + offs[d*2+1]*2*cs;
881       Вызывает dd->vertex(cx,cy,cz,duRGBA(255,0,0,255))
882       Вызывает dd->vertex(dx,dy,dz,duRGBA(255,0,0,255))
885     Вызывает duAppendArrow(dd, ax,ay,az, bx,by,bz, 0.0, cs*0.2, col)
888 Вызывает dd->end()
890 Вызывает dd->begin(DU_DRAW_POINTS, 4.0f)
892 Цикл — for (int i = 0; i < lcset.nconts; ++i)
894   Объявляет — const dtTileCacheContour& c = lcset.conts[i];
895   Объявляет — unsigned int color = 0;
897   Цикл — for (int j = 0; j < c.nverts; ++j)
899     Объявляет — const unsigned short* va = &c.verts[j*4];
901     Записывает в color значение duDarkenCol(duIntToCol(i, a))
902     Если (va[3] & 0x80)
905       Записывает в color значение duRGBA(255,0,0,255)
908     Объявляет — dtReal fx = orig[0] + va[0]*cs;
909     Объявляет — const dtReal verticalOffset = 1 + (0.05*i) + (0.3*layerIdx);
910     Объявляет — dtReal fy = orig[1] + (va[1]+verticalOffset)*ch;
911     Объявляет — dtReal fz = orig[2] + va[2]*cs;
912     Вызывает dd->vertex(fx,fy,fz, color)
915     Объявляет — constexpr int bufferSize = 128;
916     Объявляет — char text[bufferSize];
917     Вызывает snprintf(text, bufferSize, "%i (%i:%i) (%u,%u,%u) neiReg:%u r:%u a:%u", layerIdx, i, j, va[0], va[1], va[2], va[3], c.reg, c.area)
918     Вызывает dd->text(fx,fy,fz, text)
921 Вызывает dd->end()
```

<a id="sym-1484966"></a>

## duDebugDrawTileCacheClusters

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 924 · function

```
void duDebugDrawTileCacheClusters(duDebugDraw * dd,const struct dtTileCacheClusterSet & lclusters)
```

AST · строки 924–927

```
925 Пустое тело функции.
```

<a id="sym-1484967"></a>

## duDebugDrawTileCachePolyMesh

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 929 · function

```
void duDebugDrawTileCachePolyMesh(duDebugDraw * dd,const struct dtTileCachePolyMesh & lmesh,const dtReal * orig,const dtReal cs,const dtReal ch)
```

AST · строки 929–1062

```
932 Если (!dd)
932   Завершает вызов без значения
934 Объявляет — const int nvp = lmesh.nvp;
936 Объявляет — const int offs[2*4] = {-1,0, 0,1, 1,0, 0,-1};
938 Вызывает dd->begin(DU_DRAW_TRIS)
940 Цикл — for (int i = 0; i < lmesh.npolys; ++i)
942   Объявляет — const unsigned short* p = &lmesh.polys[i*nvp*2];
944   Объявляет — unsigned int color;
945   Если (lmesh.areas[i] == DT_TILECACHE_WALKABLE_AREA)
946     Записывает в color значение duRGBA(0,192,255,64)
947   Иначе
947     Если (lmesh.areas[i] == DT_TILECACHE_NULL_AREA)
948       Записывает в color значение duRGBA(0,0,0,64)
949     Иначе
950       Записывает в color значение duIntToCol(lmesh.areas[i], 255)
952   Объявляет — unsigned short vi[3];
953   Цикл — for (int j = 2; j < nvp; ++j)
955     Если (p[j] == DT_TILECACHE_NULL_IDX)
955       Выходит из ближайшего цикла или switch — break;
956     Записывает в vi[0] значение p[0]
957     Записывает в vi[1] значение p[j-1]
958     Записывает в vi[2] значение p[j]
959     Цикл — for (int k = 0; k < 3; ++k)
961       Объявляет — const unsigned short* v = &lmesh.verts[vi[k]*3];
962       Объявляет — const dtReal x = orig[0] + v[0]*cs;
963       Объявляет — const dtReal y = orig[1] + (v[1]+1)*ch;
964       Объявляет — const dtReal z = orig[2] + v[2]*cs;
965       Вызывает dd->vertex(x,y,z, color)
969 Вызывает dd->end()
972 Объявляет — const unsigned int coln = duRGBA(0,48,64,32);
973 Вызывает dd->begin(DU_DRAW_LINES, 1.5f)
974 Цикл — for (int i = 0; i < lmesh.npolys; ++i)
976   Объявляет — const unsigned short* p = &lmesh.polys[i*nvp*2];
977   Цикл — for (int j = 0; j < nvp; ++j)
979     Если (p[j] == DT_TILECACHE_NULL_IDX)
979       Выходит из ближайшего цикла или switch — break;
980     Если (p[nvp+j] & 0x8000)
980       Переходит к следующей итерации — continue;
981     Объявляет — const int nj = (j+1 >= nvp || p[j+1] == DT_TILECACHE_NULL_IDX) ? 0 : j+1;
982     Объявляет — int vi[2] = {p[j], p[nj]};
984     Цикл — for (int k = 0; k < 2; ++k)
986       Объявляет — const unsigned short* v = &lmesh.verts[vi[k]*3];
987       Объявляет — const dtReal x = orig[0] + v[0]*cs;
988       Объявляет — const dtReal y = orig[1] + (v[1]+1)*ch + 0.1f;
989       Объявляет — const dtReal z = orig[2] + v[2]*cs;
990       Вызывает dd->vertex(x, y, z, coln)
994 Вызывает dd->end()
997 Объявляет — const unsigned int colb = duRGBA(0,48,64,220);
998 Вызывает dd->begin(DU_DRAW_LINES, 2.5f)
999 Цикл — for (int i = 0; i < lmesh.npolys; ++i)
1001   Объявляет — const unsigned short* p = &lmesh.polys[i*nvp*2];
1002   Цикл — for (int j = 0; j < nvp; ++j)
1004     Если (p[j] == DT_TILECACHE_NULL_IDX)
1004       Выходит из ближайшего цикла или switch — break;
1005     Если ((p[nvp+j] & 0x8000) == 0)
1005       Переходит к следующей итерации — continue;
1006     Объявляет — const int nj = (j+1 >= nvp || p[j+1] == DT_TILECACHE_NULL_IDX) ? 0 : j+1;
1007     Объявляет — int vi[2] = {p[j], p[nj]};
1009     Объявляет — unsigned int col = colb;
1010     Если ((p[nvp+j] & 0xf) != 0xf)
1012       Объявляет — const unsigned short* va = &lmesh.verts[vi[0]*3];
1013       Объявляет — const unsigned short* vb = &lmesh.verts[vi[1]*3];
1015       Объявляет — const dtReal ax = orig[0] + va[0]*cs;
1016       Объявляет — const dtReal ay = orig[1] + (va[1]+1+(i&1))*ch;
1017       Объявляет — const dtReal az = orig[2] + va[2]*cs;
1018       Объявляет — const dtReal bx = orig[0] + vb[0]*cs;
1019       Объявляет — const dtReal by = orig[1] + (vb[1]+1+(i&1))*ch;
1020       Объявляет — const dtReal bz = orig[2] + vb[2]*cs;
1022       Объявляет — const dtReal cx = (ax+bx)*0.5f;
1023       Объявляет — const dtReal cy = (ay+by)*0.5f;
1024       Объявляет — const dtReal cz = (az+bz)*0.5f;
1026       Объявляет — int d = p[nvp+j] & 0xf;
1028       Вызывает CA_SUPPRESS(6385)
1029       Объявляет — const dtReal dx = cx + offs[d*2+0]*2*cs;
1030       Объявляет — const dtReal dy = cy;
1031       Объявляет — const dtReal dz = cz + offs[d*2+1]*2*cs;
1033       Вызывает dd->vertex(cx,cy,cz,duRGBA(255,0,0,255))
1034       Вызывает dd->vertex(dx,dy,dz,duRGBA(255,0,0,255))
1036       Записывает в col значение duRGBA(255,255,255,128)
1039     Цикл — for (int k = 0; k < 2; ++k)
1041       Объявляет — const unsigned short* v = &lmesh.verts[vi[k]*3];
1042       Объявляет — const dtReal x = orig[0] + v[0]*cs;
1043       Объявляет — const dtReal y = orig[1] + (v[1]+1)*ch + 0.1f;
1044       Объявляет — const dtReal z = orig[2] + v[2]*cs;
1045       Вызывает dd->vertex(x, y, z, col)
1049 Вызывает dd->end()
1051 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
1052 Объявляет — const unsigned int colv = duRGBA(0,0,0,220);
1053 Цикл — for (int i = 0; i < lmesh.nverts; ++i)
1055   Объявляет — const unsigned short* v = &lmesh.verts[i*3];
1056   Объявляет — const dtReal x = orig[0] + v[0]*cs;
1057   Объявляет — const dtReal y = orig[1] + (v[1]+1)*ch + 0.1f;
1058   Объявляет — const dtReal z = orig[2] + v[2]*cs;
1059   Вызывает dd->vertex(x,y,z, colv)
1061 Вызывает dd->end()
```

<a id="sym-1484968"></a>

## duDebugDrawTileCacheDetailMesh

Source/Runtime/Navmesh/Private/DebugUtils/DetourDebugDraw.cpp, строка 1064 · function

```
void duDebugDrawTileCacheDetailMesh(duDebugDraw * dd,const struct dtTileCachePolyMeshDetail & dmesh)
```

AST · строки 1064–1163

```
1066 Если (!dd)
1066   Завершает вызов без значения
1068 Вызывает dd->begin(DU_DRAW_TRIS)
1070 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1072   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1073   Объявляет — const unsigned int bverts = m[0];
1074   Объявляет — const unsigned int btris = m[2];
1075   Объявляет — const int ntris = (int)m[3];
1076   Объявляет — const dtReal* verts = &dmesh.verts[bverts*3];
1077   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1079   Объявляет — unsigned int color = duIntToCol(i, 192);
1081   Цикл — for (int j = 0; j < ntris; ++j)
1083     Вызывает dd->vertex(&verts[tris[j*4+0]*3], color)
1084     Вызывает dd->vertex(&verts[tris[j*4+1]*3], color)
1085     Вызывает dd->vertex(&verts[tris[j*4+2]*3], color)
1088 Вызывает dd->end()
1091 Вызывает dd->begin(DU_DRAW_LINES, 1.0f)
1092 Объявляет — const unsigned int coli = duRGBA(0,0,0,64);
1093 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1095   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1096   Объявляет — const unsigned int bverts = m[0];
1097   Объявляет — const unsigned int btris = m[2];
1098   Объявляет — const int ntris = (int)m[3];
1099   Объявляет — const dtReal* verts = &dmesh.verts[bverts*3];
1100   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1102   Цикл — for (int j = 0; j < ntris; ++j)
1104     Объявляет — const unsigned char* t = &tris[j*4];
1105     Цикл — for (int k = 0, kp = 2; k < 3; kp=k++)
1107       Объявляет — unsigned char ef = (t[3] >> (kp*2)) & 0x3;
1108       Если (ef == 0)
1111         Если (t[kp] < t[k])
1113           Вызывает dd->vertex(&verts[t[kp]*3], coli)
1114           Вызывает dd->vertex(&verts[t[k]*3], coli)
1120 Вызывает dd->end()
1123 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
1124 Объявляет — const unsigned int cole = duRGBA(0,0,0,64);
1125 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1127   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1128   Объявляет — const unsigned int bverts = m[0];
1129   Объявляет — const unsigned int btris = m[2];
1130   Объявляет — const int ntris = (int)m[3];
1131   Объявляет — const dtReal* verts = &dmesh.verts[bverts*3];
1132   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1134   Цикл — for (int j = 0; j < ntris; ++j)
1136     Объявляет — const unsigned char* t = &tris[j*4];
1137     Цикл — for (int k = 0, kp = 2; k < 3; kp=k++)
1139       Объявляет — unsigned char ef = (t[3] >> (kp*2)) & 0x3;
1140       Если (ef != 0)
1143         Вызывает dd->vertex(&verts[t[kp]*3], cole)
1144         Вызывает dd->vertex(&verts[t[k]*3], cole)
1149 Вызывает dd->end()
1151 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
1152 Объявляет — const unsigned int colv = duRGBA(0,0,0,64);
1153 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1155   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1156   Объявляет — const unsigned int bverts = m[0];
1157   Объявляет — const int nverts = (int)m[1];
1158   Объявляет — const dtReal* verts = &dmesh.verts[bverts*3];
1159   Цикл — for (int j = 0; j < nverts; ++j)
1160     Вызывает dd->vertex(&verts[j*3], colv)
1162 Вызывает dd->end()
```

<a id="sym-1484969"></a>

## UE::Detour::Private::getPathLen

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 13 · function

```
dtReal UE::Detour::Private::getPathLen(const dtReal * path,int npath)
```

AST · строки 13–27

```
15 Если (npath < 2)
16   Возвращает 0
18 Объявляет — dtReal totd = 0;
19 Цикл — for (int i = 0; i < npath-1; ++i)
21   Объявляет — const dtReal* sp = &path[i*3];
22   Объявляет — const dtReal* sq = &path[(i+1)*3];
23   Обновляет totd операцией += с sqrtf(dtVdistSqr(sp,sq))
26 Возвращает totd
```

<a id="sym-1484970"></a>

## UE::Detour::Private::getPointAlongPath

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 29 · function

```
void UE::Detour::Private::getPointAlongPath(dtReal dist,const dtReal * path,int npath,dtReal * pt,dtReal * dir)
```

AST · строки 29–72

```
31 Если (npath == 0)
32   Завершает вызов без значения
34 Если (npath == 1)
36   Если (dir)
37     Вызывает dtVset(dir,1,0,0)
38   Вызывает dtVcopy(pt, path)
39   Завершает вызов без значения
42 Если (dist <= 0)
44   Если (dir)
45     Вызывает dtVsub(dir, &path[1*3], &path[0*3])
47   Вызывает dtVcopy(pt, path)
48   Завершает вызов без значения
51 Объявляет — float totd = 0;
52 Цикл — for (int i = 0; i < npath-1; ++i)
54   Объявляет — const dtReal* sp = &path[i*3];
55   Объявляет — const dtReal* sq = &path[(i+1)*3];
56   Объявляет — const float sd = sqrtf(dtVdistSqr(sp,sq));
57   Если (dist >= totd && dist <= totd+sd)
59     Вызывает dtVlerp(pt, sp,sq,(dist-totd)/sd)
60     Если (dir)
61       Вызывает dtVsub(dir, sq,sp)
62     Завершает вызов без значения
64   Обновляет totd операцией += с sd
67 Вызывает dtVcopy(pt, &path[(npath-1)*3])
68 Если (dir)
70   Вызывает dtVsub(dir, &path[(npath-1)*3], &path[(npath-2)*3])
```

<a id="sym-1484971"></a>

## UE::Detour::Private::drawTrajectory

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 74 · function

```
void UE::Detour::Private::drawTrajectory(duDebugDraw * dd,const dtReal * pa,const dtReal * pb,const dtNavLinkBuilder::Trajectory2D * trajectory,const unsigned int color)
```

AST · строки 74–105

```
76 Объявляет — const float startx = trajectory->spine[0];
77 Объявляет — const float endx = trajectory->spine[(trajectory->nspine-1)*2];
78 Объявляет — const float deltax = endx - startx;
80 Объявляет — const float starty = trajectory->spine[1];
81 Объявляет — const float endy = trajectory->spine[(trajectory->nspine-1)*2+1];
83 Объявляет — dtReal pts[3*dtNavLinkBuilder::MAX_SPINE];
84 Объявляет — int npts = trajectory->nspine;
85 Цикл — for (int i = 0; i < trajectory->nspine; ++i)
87   Объявляет — const float* spt = &trajectory->spine[i*2];
88   Объявляет — const float u = (spt[0] - startx)/deltax;
89   Объявляет — const float dy = spt[1] - dtLerp(starty, endy, u);
90   Объявляет — dtReal* p = &pts[i*3];
91   Вызывает dtVlerp(p, pa, pb, u)
92   Обновляет p[1] операцией += с dy
95 Объявляет — const float len = getPathLen(pts, npts);
96 Объявляет — const int nsegs = ceilf(len / 0.3f);
98 Цикл — for (int i = 0; i < nsegs*2; ++i)
100   Объявляет — float u = (float)i / (float)(nsegs*2);
101   Объявляет — dtReal pt[3];
102   Вызывает getPointAlongPath(u*len, pts, npts, pt, nullptr)
103   Вызывает dd->vertex(pt, color)
```

<a id="sym-1484972"></a>

## UE::Detour::Private::drawTrajectorySlice

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 107 · function

```
void UE::Detour::Private::drawTrajectorySlice(duDebugDraw * dd,const dtReal * pa,const dtReal * pb,const dtNavLinkBuilder::Trajectory2D * trajectory,const dtReal * trajectoryDir,const unsigned int color)
```

AST · строки 107–181

```
109 Объявляет — dtReal start[3];
110 Объявляет — dtReal end[3];
111 Вызывает dtVcopy(start, pa)
112 Вызывает dtVcopy(end, pb)
115 Вызывает dtVmad(start, pa, trajectoryDir, -trajectory->radiusOverflow)
116 Вызывает dtVmad(end, pb, trajectoryDir, trajectory->radiusOverflow)
118 Объявляет — unsigned int colt = duTransCol(color, 50);
119 Объявляет — unsigned int colb = duTransCol(duLerpCol(color,duColor::black,96), 50);
121 Вызывает dd->begin(DU_DRAW_QUADS)
122 Объявляет — dtReal p0[3], p1[3], p2[3], p3[3];
123 Объявляет — const int nsamples = trajectory->samples.Num();
124 Цикл — for (int i = 0; i < nsamples; ++i)
126   Объявляет — const dtNavLinkBuilder::TrajectorySample& s = trajectory->samples[i];
127   Объявляет — const dtReal u = (float)i / (float)(nsamples-1);
128   Вызывает dtVlerp(p1, start, end, u)
129   Вызывает dtVcopy(p0, p1)
130   Обновляет p0[1] операцией += с s.ymin
131   Обновляет p1[1] операцией += с s.ymax
133   Если (i > 0)
135     Вызывает dd->vertex(p0, colb)
136     Вызывает dd->vertex(p1, colt)
137     Вызывает dd->vertex(p3, colt)
138     Вызывает dd->vertex(p2, colb)
140     Вызывает dd->vertex(p2, colb)
141     Вызывает dd->vertex(p3, colt)
142     Вызывает dd->vertex(p1, colt)
143     Вызывает dd->vertex(p0, colb)
146   Вызывает dtVcopy(p2, p0)
147   Вызывает dtVcopy(p3, p1)
149 Вызывает dd->end()
151 Записывает в colb значение duDarkenCol(colb)
152 Записывает в colt значение duDarkenCol(colt)
154 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
155 Цикл — for (int i = 0; i < nsamples; ++i)
157   Объявляет — const dtNavLinkBuilder::TrajectorySample& s = trajectory->samples[i];
158   Объявляет — const float u = (float)i / (float)(nsamples-1);
159   Вызывает dtVlerp(p1, start, end, u)
160   Вызывает dtVcopy(p0, p1)
161   Обновляет p0[1] операцией += с s.ymin
162   Обновляет p1[1] операцией += с s.ymax
164   Если (i == 0 || i == (nsamples-1))
166     Вызывает dd->vertex(p0, colb)
167     Вызывает dd->vertex(p1, colt)
169   Если (i > 0)
171     Вызывает dd->vertex(p0, colb)
172     Вызывает dd->vertex(p2, colb)
173     Вызывает dd->vertex(p1, colt)
174     Вызывает dd->vertex(p3, colt)
177   Вызывает dtVcopy(p2, p0)
178   Вызывает dtVcopy(p3, p1)
180 Вызывает dd->end()
```

<a id="sym-1484973"></a>

## duDebugDrawTrajectorySamples

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 184 · function

```
void duDebugDrawTrajectorySamples(duDebugDraw * dd,const dtNavLinkBuilder & linkBuilder,const dtReal * pa,const dtReal * pb,const dtNavLinkBuilder::Trajectory2D * trajectory,const dtReal * trajectoryDir)
```

AST · строки 184–229

```
187 Объявляет — dtReal start[3];
188 Объявляет — dtReal end[3];
189 Вызывает dtVcopy(start, pa)
190 Вызывает dtVcopy(end, pb)
193 Вызывает dtVmad(start, pa, trajectoryDir, -trajectory->radiusOverflow)
194 Вызывает dtVmad(end, pb, trajectoryDir, trajectory->radiusOverflow)
196 Объявляет — const int nsamples = trajectory->samples.Num();
197 Объявляет — const float invLastSample = 1.f / (nsamples-1);
198 Цикл — for (int i = 0; i < nsamples; ++i)
200   Объявляет — dtReal p[3];
201   Объявляет — const dtNavLinkBuilder::TrajectorySample& s = trajectory->samples[i];
202   Объявляет — const float u = (float)i * invLastSample;
203   Вызывает dtVlerp(p, start, end, u)
206   Если (s.floorStart)
208     Вызывает dd->begin(DU_DRAW_POINTS, 5.0f)
209     Вызывает dd->vertex(p[0], p[1]+s.ymin, p[2], duColor::black)
210     Вызывает dd->end()
212   Иначе
212     Если (s.floorEnd)
214       Вызывает dd->begin(DU_DRAW_POINTS, 5.0f)
215       Вызывает dd->vertex(p[0], p[1]+s.ymin, p[2], duColor::yellow)
216       Вызывает dd->end()
220   Объявляет — const bool hit = linkBuilder.checkHeightfieldCollision(p[0], p[1] + s.ymin, p[1] + s.ymax, p[2]);
221   Объявляет — unsigned int color = hit ? duColor::orangeRed : duColor::lightGreen;
224   Вызывает dd->begin(DU_DRAW_LINES, 5.0f)
225   Вызывает dd->vertex(p[0], p[1]+s.ymin, p[2], color)
226   Вызывает dd->vertex(p[0], p[1]+s.ymax, p[2], color)
227   Вызывает dd->end()
```

<a id="sym-1484974"></a>

## duDebugDrawNavLinkBuilder

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 231 · function

```
void duDebugDrawNavLinkBuilder(duDebugDraw * dd,const dtNavLinkBuilder & linkBuilder,unsigned int drawFlags,const dtNavLinkBuilder::EdgeSampler * es)
```

AST · строки 231–555

```
233 Если (dd == nullptr)
234   Завершает вызов без значения
236 Если (drawFlags & DRAW_WALKABLE_SURFACE)
238   Если (linkBuilder.m_chf)
240     Вызывает duDebugDrawCompactHeightfieldSolid(dd, *linkBuilder.m_chf)
244 Если (drawFlags & DRAW_BORDERS)
246   Объявляет — const TArray<dtNavLinkBuilder::Edge, TInlineAllocator<32>>& edges = linkBuilder.m_edges;
247   Объявляет — const int nedges = linkBuilder.m_edges.Num();
248   Объявляет — const int selectedEdge = linkBuilder.m_debugSelectedEdge;
250   Если (nedges)
252     Вызывает dd->begin(DU_DRAW_LINES, 3.0f)
253     Цикл — for (int i = 0; i < nedges; ++i)
256       Объявляет — dtReal x = 0.5*(edges[i].sp[0]+edges[i].sq[0]);
257       Объявляет — dtReal y = 0.5*(edges[i].sp[1]+edges[i].sq[1]);
258       Объявляет — dtReal z = 0.5*(edges[i].sp[2]+edges[i].sq[2]);
259       Объявляет — constexpr int bufferSize = 32;
260       Объявляет — char buffer[bufferSize];
261       Вызывает snprintf(buffer, bufferSize, "%i", i)
262       Вызывает dd->text(x, y, z, buffer)
264       Объявляет — unsigned int col = duRGBA(0,96,128,255);
265       Если (i == selectedEdge)
266         Переходит к следующей итерации — continue;
268       Вызывает dd->vertex(edges[i].sp, col)
269       Вызывает dd->vertex(edges[i].sq, col)
271     Вызывает dd->end()
273     Вызывает dd->begin(DU_DRAW_POINTS, 8.0f)
274     Цикл — for (int i = 0; i < nedges; ++i)
276       Объявляет — unsigned int col = duRGBA(0,96,128,255);
277       Если (i == selectedEdge)
278         Переходит к следующей итерации — continue;
280       Вызывает dd->vertex(edges[i].sp, col)
281       Вызывает dd->vertex(edges[i].sq, col)
283     Вызывает dd->end()
285     Если (selectedEdge >= 0 && selectedEdge < nedges)
287       Объявляет — unsigned int col = duRGBA(68,36,36,255);
288       Вызывает dd->begin(DU_DRAW_LINES, 3.0f)
289       Вызывает dd->vertex(edges[selectedEdge].sp, col)
290       Вызывает dd->vertex(edges[selectedEdge].sq, col)
291       Вызывает dd->end()
292       Вызывает dd->begin(DU_DRAW_POINTS, 8.0f)
293       Вызывает dd->vertex(edges[selectedEdge].sp, col)
294       Вызывает dd->vertex(edges[selectedEdge].sq, col)
295       Вызывает dd->end()
298     Вызывает dd->begin(DU_DRAW_POINTS, 4.0f)
299     Цикл — for (int i = 0; i < nedges; ++i)
301       Объявляет — unsigned int col = duColor::lightGrey;
302       Вызывает dd->vertex(edges[i].sp, col)
303       Вызывает dd->vertex(edges[i].sq, col)
305     Вызывает dd->end()
309 Если (drawFlags & DRAW_LINKS)
311   Объявляет — const bool drawFilteredLinks = drawFlags & DRAW_FILTERED_LINKS;
312   Объявляет — constexpr int saturation = 50;
313   Объявляет — unsigned int jumpConfig0Col0 = duLerpCol(duColor::blue, duColor::white, saturation);
314   Объявляет — unsigned int jumpConfig0Col1 = duColor::blue;
315   Объявляет — unsigned int jumpConfig1Col0 = duLerpCol(duColor::lightGrey, duColor::white, saturation);
316   Объявляет — unsigned int jumpConfig1Col1 = duColor::lightGrey;
318   Объявляет — auto selectColors = [&](dtNavLinkBuilder::JumpLinkFlag flag, const uint8 configIndex, unsigned int& col0, unsigned int& col1) { // Predefined "nice" colors for the first two configs. Random colors for the others. if (configIndex == 0) { col0 = jumpConfig0Col0; col1 = jumpConfig0Col1; } else if (configIndex == 1) { col0 = jumpConfig1Col0; col1 = jumpConfig1Col1; } else { col1 = duIntToCol(configIndex, 255); col0 = duLerpCol(col1, duColor::white, saturation); } if (flag == dtNavLinkBuilder::FILTERED) { col0 = duColor::grey; col1 = duColor::darkGrey; } };
344   Объявляет — unsigned int col0 = duColor::black;
345   Объявляет — unsigned int col1 = duColor::black;
347   Объявляет — const int nlinks = linkBuilder.m_links.Num();
348   Если (nlinks)
350     Вызывает dd->begin(DU_DRAW_QUADS)
351     Перебор — for (const dtNavLinkBuilder::JumpLink& link : linkBuilder.m_links)
353       Если (!drawFilteredLinks && link.flags == dtNavLinkBuilder::FILTERED)
354         Переходит к следующей итерации — continue;
356       Вызывает selectColors(link.flags, link.configIndex, col0, col1)
358       Цикл — for (int j = 0; j < link.nspine-1; ++j)
360         Объявляет — int u = (j*255)/link.nspine;
361         Объявляет — unsigned int col = duTransCol(duLerpCol(col0,col1,u),128);
363         Вызывает dd->vertex(&link.spine1[j*3], col)
364         Вызывает dd->vertex(&link.spine1[(j+1)*3], col)
365         Вызывает dd->vertex(&link.spine0[(j+1)*3], col)
366         Вызывает dd->vertex(&link.spine0[j*3], col)
369     Вызывает dd->end()
371     Вызывает dd->begin(DU_DRAW_LINES, 3.0f)
372     Перебор — for (const dtNavLinkBuilder::JumpLink& link : linkBuilder.m_links)
374       Если (!drawFilteredLinks && link.flags == dtNavLinkBuilder::FILTERED)
375         Переходит к следующей итерации — continue;
377       Вызывает selectColors(link.flags, link.configIndex, col0, col1)
379       Цикл — for (int j = 0; j < link.nspine-1; ++j)
381         Объявляет — unsigned int col = duTransCol(duDarkenCol(col1),128);
383         Вызывает dd->vertex(&link.spine0[j*3], col)
384         Вызывает dd->vertex(&link.spine0[(j+1)*3], col)
385         Вызывает dd->vertex(&link.spine1[j*3], col)
386         Вызывает dd->vertex(&link.spine1[(j+1)*3], col)
389       Вызывает dd->vertex(&link.spine0[0], duDarkenCol(col1))
390       Вызывает dd->vertex(&link.spine1[0], duDarkenCol(col1))
392       Вызывает dd->vertex(&link.spine0[(link.nspine-1)*3], duDarkenCol(col1))
393       Вызывает dd->vertex(&link.spine1[(link.nspine-1)*3], duDarkenCol(col1))
395     Вызывает dd->end()
397     Вызывает dd->begin(DU_DRAW_POINTS, 8.0f)
398     Перебор — for (const dtNavLinkBuilder::JumpLink& link : linkBuilder.m_links)
400       Если (link.flags == dtNavLinkBuilder::FILTERED)
401         Переходит к следующей итерации — continue;
403       Вызывает selectColors(link.flags, link.configIndex, col0, col1)
405       Вызывает dd->vertex(&link.spine0[0], duDarkenCol(col1))
406       Вызывает dd->vertex(&link.spine1[0], duDarkenCol(col1))
407       Вызывает dd->vertex(&link.spine0[(link.nspine-1)*3], duDarkenCol(col1))
408       Вызывает dd->vertex(&link.spine1[(link.nspine-1)*3], duDarkenCol(col1))
410     Вызывает dd->end()
412     Вызывает dd->begin(DU_DRAW_POINTS, 4.0f)
413     Перебор — for (const dtNavLinkBuilder::JumpLink& link : linkBuilder.m_links)
415       Если (link.flags == dtNavLinkBuilder::FILTERED)
416         Переходит к следующей итерации — continue;
418       Вызывает dd->vertex(&link.spine0[0], duColor::lightGrey)
419       Вызывает dd->vertex(&link.spine1[0], duColor::lightGrey)
420       Вызывает dd->vertex(&link.spine0[(link.nspine-1)*3], duColor::lightGrey)
421       Вызывает dd->vertex(&link.spine1[(link.nspine-1)*3], duColor::lightGrey)
423     Вызывает dd->end()
427 Если (drawFlags & DRAW_SELECTED_EDGE)
429   Если (es && es->configIndex != dtNavLinkBuilder::INVALID_CONFIG_INDEX)
431     Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
434     Объявляет — constexpr float d = 20.f;
435     Вызывает dd->vertex(es->rigp, duColor::red)
436     Вызывает dd->vertex(es->rigp[0]+es->ax[0]*d, es->rigp[1]+es->ax[1]*d, es->rigp[2]+es->ax[2]*d, duColor::red)
438     Вызывает dd->vertex(es->rigp, duColor::green)
439     Вызывает dd->vertex(es->rigp[0]+es->ay[0]*d, es->rigp[1]+es->ay[1]*d, es->rigp[2]+es->ay[2]*d, duColor::green)
441     Вызывает dd->vertex(es->rigp, duColor::blue)
442     Вызывает dd->vertex(es->rigp[0]+es->az[0]*d, es->rigp[1]+es->az[1]*d, es->rigp[2]+es->az[2]*d, duColor::blue)
444     Вызывает dd->end()
446     Объявляет — const dtNavLinkBuilder::GroundSegment& startSeg = es->start;
447     Объявляет — const dtNavLinkBuilder::GroundSegment& endSeg = es->end;
449     Если (drawFlags & DRAW_TRAJECTORY)
451       Объявляет — const float r = es->groundRange;
453       Объявляет — unsigned int col = duLerpCol(duRGBA(255,192,0,255), duColor::white, 64);
454       Объявляет — unsigned int cola = duTransCol(col,192);
455       Объявляет — unsigned int colb = duColor::white;
458       Вызывает dd->begin(DU_DRAW_LINES, 3.0f)
459       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1],startSeg.p[2], col)
460       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1],startSeg.q[2], col)
461       Вызывает dd->end()
463       Вызывает dd->begin(DU_DRAW_LINES, 1.0f)
464       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1]-r,startSeg.p[2], colb)
465       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1]+r,startSeg.p[2], colb)
466       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1]+r,startSeg.p[2], colb)
467       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1]+r,startSeg.q[2], colb)
468       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1]+r,startSeg.q[2], colb)
469       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1]-r,startSeg.q[2], colb)
470       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1]-r,startSeg.q[2], colb)
471       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1]-r,startSeg.p[2], colb)
472       Вызывает dd->end()
475       Вызывает dd->begin(DU_DRAW_LINES, 3.0f)
476       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1],endSeg.p[2], col)
477       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1],endSeg.q[2], col)
478       Вызывает dd->end()
480       Вызывает dd->begin(DU_DRAW_LINES, 1.0f)
481       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1]-r,endSeg.p[2], colb)
482       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1]+r,endSeg.p[2], colb)
483       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1]+r,endSeg.p[2], colb)
484       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1]+r,endSeg.q[2], colb)
485       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1]+r,endSeg.q[2], colb)
486       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1]-r,endSeg.q[2], colb)
487       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1]-r,endSeg.q[2], colb)
488       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1]-r,endSeg.p[2], colb)
489       Вызывает dd->end()
491       Вызывает dd->begin(DU_DRAW_LINES, 4.0f)
492       Вызывает UE::Detour::Private::drawTrajectory(dd, startSeg.p, endSeg.p, &es->trajectory, cola)
493       Вызывает UE::Detour::Private::drawTrajectory(dd, startSeg.q, endSeg.q, &es->trajectory, cola)
494       Вызывает dd->end()
497       Вызывает dd->begin(DU_DRAW_POINTS, 8.0f)
498       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1],startSeg.p[2], duDarkenCol(col))
499       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1],startSeg.q[2], duDarkenCol(col))
500       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1],endSeg.p[2], duDarkenCol(col))
501       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1],endSeg.q[2], duDarkenCol(col))
502       Вызывает dd->end()
504       Объявляет — unsigned int colm = duColor::white;
505       Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
506       Вызывает dd->vertex(startSeg.p[0],startSeg.p[1],startSeg.p[2], colm)
507       Вызывает dd->vertex(startSeg.q[0],startSeg.q[1],startSeg.q[2], colm)
508       Вызывает dd->vertex(endSeg.p[0],endSeg.p[1],endSeg.p[2], colm)
509       Вызывает dd->vertex(endSeg.q[0],endSeg.q[1],endSeg.q[2], colm)
510       Вызывает dd->end()
513     Если (drawFlags & DRAW_LAND_SAMPLES)
515       Вызывает duDrawGroundSegment(dd, startSeg)
516       Вызывает duDrawGroundSegment(dd, endSeg)
519     Объявляет — const bool drawCollisionSlices = drawFlags & DRAW_COLLISION_SLICES;
520     Объявляет — const bool drawCollisionSamples = drawFlags & DRAW_COLLISION_SAMPLES;
521     Если (drawCollisionSlices || drawCollisionSamples)
523       Если (startSeg.ngsamples && startSeg.ngsamples == endSeg.ngsamples)
525         Объявляет — const int nsamples = startSeg.ngsamples;
526         Цикл — for (int i = 0; i < nsamples; ++i)
528           Объявляет — const dtNavLinkBuilder::GroundSample* ssmp = &startSeg.gsamples[i];
529           Объявляет — const dtNavLinkBuilder::GroundSample* esmp = &endSeg.gsamples[i];
530           Если ((ssmp->flags & dtNavLinkBuilder::HAS_GROUND) == 0 || (esmp->flags & dtNavLinkBuilder::HAS_GROUND) == 0)
531             Переходит к следующей итерации — continue;
533           Объявляет — const float u = (float)i/(float)(nsamples-1);
534           Объявляет — dtReal spt[3], ept[3];
535           Вызывает dtVlerp(spt, startSeg.p, startSeg.q, u)
536           Вызывает dtVlerp(ept, endSeg.p, endSeg.q, u)
538           Если (drawCollisionSlices)
540             Если (ssmp->flags & dtNavLinkBuilder::UNRESTRICTED)
541               Вызывает UE::Detour::Private::drawTrajectorySlice(dd, spt, ept, &es->trajectory, es->az, duColor::green)
542             Иначе
543               Вызывает UE::Detour::Private::drawTrajectorySlice(dd, spt, ept, &es->trajectory, es->az, duColor::orangeRed)
546           Если (drawCollisionSamples)
548             Вызывает duDebugDrawTrajectorySamples(dd, linkBuilder, spt, ept, &es->trajectory, es->az)
```

<a id="sym-1484975"></a>

## duDebugDrawNavLinkBuilder::__anon2df9b3d60102

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 319 · function

```
duDebugDrawNavLinkBuilder::__anon2df9b3d60102(dtNavLinkBuilder::JumpLinkFlag flag, const uint8 configIndex, unsigned int& col0, unsigned int& col1)
```

Лямбда AST · строки 319–342

```
318 Захват лямбды — [&]
321 Если (configIndex == 0)
323   Записывает в col0 значение jumpConfig0Col0
324   Записывает в col1 значение jumpConfig0Col1
326 Иначе
326   Если (configIndex == 1)
328     Записывает в col0 значение jumpConfig1Col0
329     Записывает в col1 значение jumpConfig1Col1
331   Иначе
333     Записывает в col1 значение duIntToCol(configIndex, 255)
334     Записывает в col0 значение duLerpCol(col1, duColor::white, saturation)
337 Если (flag == dtNavLinkBuilder::FILTERED)
339   Записывает в col0 значение duColor::grey
340   Записывает в col1 значение duColor::darkGrey
```

<a id="sym-1484976"></a>

## duDrawGroundSegment

Source/Runtime/Navmesh/Private/DebugUtils/DetourNavLinkDebugDraw.cpp, строка 557 · function

```
void duDrawGroundSegment(duDebugDraw * dd,const dtNavLinkBuilder::GroundSegment & segment)
```

AST · строки 557–589

```
559 Цикл — for (int i = 0; i < segment.ngsamples; ++i)
561   Объявляет — constexpr float pointSize = 4.f;
563   Объявляет — const dtNavLinkBuilder::GroundSample* s = &segment.gsamples[i];
565   Объявляет — const float u = static_cast<float>(i) / static_cast<float>(segment.ngsamples - 1);
566   Объявляет — dtReal spt[3];
567   Вызывает dtVlerp(spt, segment.p, segment.q, u)
569   Если (s->flags & dtNavLinkBuilder::HAS_GROUND)
571     Вызывает dd->begin(DU_DRAW_POINTS, pointSize)
572     Вызывает dd->vertex(spt, duColor::lightGreen)
573     Вызывает dd->vertex(spt[0], s->height, spt[2], duColor::green)
574     Вызывает dd->end()
576     Объявляет — constexpr float lineWidth = 2.f;
577     Вызывает dd->begin(DU_DRAW_LINES, lineWidth)
578     Вызывает dd->vertex(spt, duColor::lightGreen)
579     Вызывает dd->vertex(spt[0], s->height, spt[2], duColor::lightGreen)
580     Вызывает dd->end()
582   Иначе
584     Вызывает dd->begin(DU_DRAW_POINTS, pointSize)
585     Вызывает dd->vertex(spt, duColor::orangeRed)
586     Вызывает dd->end()
```

<a id="sym-1484977"></a>

## duDebugDrawTriMesh

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 27 · function

```
void duDebugDrawTriMesh(duDebugDraw * dd,const duReal * verts,int,const int * tris,const duReal * normals,int ntris,const unsigned char * flags,const duReal texScale)
```

AST · строки 27–80

```
31 Если (!dd)
31   Завершает вызов без значения
32 Если (!verts)
32   Завершает вызов без значения
33 Если (!tris)
33   Завершает вызов без значения
34 Если (!normals)
34   Завершает вызов без значения
36 Объявляет — duReal uva[2];
37 Объявляет — duReal uvb[2];
38 Объявляет — duReal uvc[2];
40 Объявляет — const unsigned int unwalkable = duRGBA(192,128,0,255);
42 Вызывает dd->texture(true)
44 Вызывает dd->begin(DU_DRAW_TRIS)
45 Цикл — for (int i = 0; i < ntris*3; i += 3)
47   Объявляет — const duReal* norm = &normals[i];
48   Объявляет — unsigned int color;
49   Объявляет — unsigned char a = (unsigned char)(220*(2+norm[0]+norm[1])/4);
50   Если (flags && !flags[i/3])
51     Записывает в color значение duLerpCol(duRGBA(a,a,a,255), unwalkable, 64)
52   Иначе
53     Записывает в color значение duRGBA(a,a,a,255)
55   Объявляет — const duReal* va = &verts[tris[i+0]*3];
56   Объявляет — const duReal* vb = &verts[tris[i+1]*3];
57   Объявляет — const duReal* vc = &verts[tris[i+2]*3];
59   Объявляет — int ax = 0, ay = 0;
60   Если (rcAbs(norm[1]) > rcAbs(norm[ax]))
61     Записывает в ax значение 1
62   Если (rcAbs(norm[2]) > rcAbs(norm[ax]))
63     Записывает в ax значение 2
64   Записывает в ax значение (1<<ax)&3
65   Записывает в ay значение (1<<ax)&3
67   Записывает в uva[0] значение va[ax]*texScale
68   Записывает в uva[1] значение va[ay]*texScale
69   Записывает в uvb[0] значение vb[ax]*texScale
70   Записывает в uvb[1] значение vb[ay]*texScale
71   Записывает в uvc[0] значение vc[ax]*texScale
72   Записывает в uvc[1] значение vc[ay]*texScale
74   Вызывает dd->vertex(va, color, uva)
75   Вызывает dd->vertex(vb, color, uvb)
76   Вызывает dd->vertex(vc, color, uvc)
78 Вызывает dd->end()
79 Вызывает dd->texture(false)
```

<a id="sym-1484978"></a>

## duDebugDrawTriMeshSlope

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 82 · function

```
void duDebugDrawTriMeshSlope(duDebugDraw * dd,const duReal * verts,int,const int * tris,const duReal * normals,int ntris,const duReal walkableSlopeAngle,const duReal texScale)
```

AST · строки 82–138

```
86 Если (!dd)
86   Завершает вызов без значения
87 Если (!verts)
87   Завершает вызов без значения
88 Если (!tris)
88   Завершает вызов без значения
89 Если (!normals)
89   Завершает вызов без значения
91 Объявляет — const duReal walkableThr = duCos(walkableSlopeAngle/180.0f*DU_PI);
93 Объявляет — duReal uva[2];
94 Объявляет — duReal uvb[2];
95 Объявляет — duReal uvc[2];
97 Вызывает dd->texture(true)
99 Объявляет — const unsigned int unwalkable = duRGBA(192,128,0,255);
101 Вызывает dd->begin(DU_DRAW_TRIS)
102 Цикл — for (int i = 0; i < ntris*3; i += 3)
104   Объявляет — const duReal* norm = &normals[i];
105   Объявляет — unsigned int color;
106   Объявляет — unsigned char a = (unsigned char)(220*(2+norm[0]+norm[1])/4);
107   Если (norm[1] < walkableThr)
108     Записывает в color значение duLerpCol(duRGBA(a,a,a,255), unwalkable, 64)
109   Иначе
110     Записывает в color значение duRGBA(a,a,a,255)
112   Объявляет — const duReal* va = &verts[tris[i+0]*3];
113   Объявляет — const duReal* vb = &verts[tris[i+1]*3];
114   Объявляет — const duReal* vc = &verts[tris[i+2]*3];
116   Объявляет — int ax = 0, ay = 0;
117   Если (duAbs(norm[1]) > duAbs(norm[ax]))
118     Записывает в ax значение 1
119   Если (duAbs(norm[2]) > duAbs(norm[ax]))
120     Записывает в ax значение 2
121   Записывает в ax значение (1<<ax)&3
122   Записывает в ay значение (1<<ax)&3
124   Записывает в uva[0] значение va[ax]*texScale
125   Записывает в uva[1] значение va[ay]*texScale
126   Записывает в uvb[0] значение vb[ax]*texScale
127   Записывает в uvb[1] значение vb[ay]*texScale
128   Записывает в uvc[0] значение vc[ax]*texScale
129   Записывает в uvc[1] значение vc[ay]*texScale
131   Вызывает dd->vertex(va, color, uva)
132   Вызывает dd->vertex(vb, color, uvb)
133   Вызывает dd->vertex(vc, color, uvc)
135 Вызывает dd->end()
137 Вызывает dd->texture(false)
```

<a id="sym-1484979"></a>

## duDebugDrawHeightfieldSolid

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 140 · function

```
void duDebugDrawHeightfieldSolid(duDebugDraw * dd,const rcHeightfield & hf)
```

AST · строки 140–171

```
142 Если (!dd)
142   Завершает вызов без значения
144 Объявляет — const duReal* orig = hf.bmin;
145 Объявляет — const duReal cs = hf.cs;
146 Объявляет — const duReal ch = hf.ch;
148 Объявляет — const int w = hf.width;
149 Объявляет — const int h = hf.height;
151 Объявляет — unsigned int fcol[6];
152 Вызывает duCalcBoxColors(fcol, duRGBA(255,255,255,255), duRGBA(255,255,255,255))
154 Вызывает dd->begin(DU_DRAW_QUADS)
156 Цикл — for (int y = 0; y < h; ++y)
158   Цикл — for (int x = 0; x < w; ++x)
160     Объявляет — duReal fx = orig[0] + x*cs;
161     Объявляет — duReal fz = orig[2] + y*cs;
162     Объявляет — const rcSpan* s = hf.spans[x + y*w];
163     Цикл с условием — while (s)
165       Вызывает duAppendBox(dd, fx, orig[1]+s->data.smin*ch, fz, fx+cs, orig[1] + s->data.smax*ch, fz+cs, fcol)
166       Записывает в s значение s->next
170 Вызывает dd->end()
```

<a id="sym-1484980"></a>

## duDebugDrawHeightfieldWalkable

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 173 · function

```
void duDebugDrawHeightfieldWalkable(duDebugDraw * dd,const rcHeightfield & hf)
```

AST · строки 173–212

```
175 Если (!dd)
175   Завершает вызов без значения
177 Объявляет — const duReal* orig = hf.bmin;
178 Объявляет — const duReal cs = hf.cs;
179 Объявляет — const duReal ch = hf.ch;
181 Объявляет — const int w = hf.width;
182 Объявляет — const int h = hf.height;
184 Объявляет — unsigned int fcol[6];
185 Вызывает duCalcBoxColors(fcol, duRGBA(255,255,255,255), duRGBA(217,217,217,255))
187 Вызывает dd->begin(DU_DRAW_QUADS)
189 Цикл — for (int y = 0; y < h; ++y)
191   Цикл — for (int x = 0; x < w; ++x)
193     Объявляет — duReal fx = orig[0] + x*cs;
194     Объявляет — duReal fz = orig[2] + y*cs;
195     Объявляет — const rcSpan* s = hf.spans[x + y*w];
196     Цикл с условием — while (s)
198       Если (s->data.area == RC_WALKABLE_AREA)
199         Записывает в fcol[0] значение duRGBA(64,128,160,255)
200       Иначе
200         Если (s->data.area == RC_NULL_AREA)
201           Записывает в fcol[0] значение duRGBA(64,64,64,255)
202         Иначе
203           Записывает в fcol[0] значение duMultCol(duIntToCol(s->data.area, 255), 200)
205       Вызывает duAppendBox(dd, fx, orig[1]+s->data.smin*ch, fz, fx+cs, orig[1] + s->data.smax*ch, fz+cs, fcol)
206       Записывает в s значение s->next
211 Вызывает dd->end()
```

<a id="sym-1484981"></a>

## duDebugDrawHeightfieldBounds

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 214 · function

```
void duDebugDrawHeightfieldBounds(duDebugDraw * dd,const rcHeightfield & hf)
```

AST · строки 214–240

```
216 Если (!dd)
216   Завершает вызов без значения
218 Объявляет — const duReal hfMaxSpawnHeight = hf.bmin[1] + RC_SPAN_MAX_HEIGHT * hf.ch;
220 Объявляет — const unsigned int hfBoundCol = duRGBA(160,160,160,255);
222 Вызывает dd->begin(DU_DRAW_LINES, 2.f)
224 Вызывает duAppendBoxWire(dd, hf.bmin[0], hf.bmin[1], hf.bmin[2], hf.bmax[0], hf.bmax[1], hf.bmax[2], hfBoundCol)
226 Если (hfMaxSpawnHeight < hf.bmax[1])
228   Объявляет — const unsigned int maxSpanBoundCol = duRGBA(255,20,20,255);
229   Вызывает dd->vertex(hf.bmin[0], hfMaxSpawnHeight, hf.bmin[2], maxSpanBoundCol)
230   Вызывает dd->vertex(hf.bmax[0], hfMaxSpawnHeight, hf.bmin[2], maxSpanBoundCol)
231   Вызывает dd->vertex(hf.bmax[0], hfMaxSpawnHeight, hf.bmin[2], maxSpanBoundCol)
232   Вызывает dd->vertex(hf.bmax[0], hfMaxSpawnHeight, hf.bmax[2], maxSpanBoundCol)
233   Вызывает dd->vertex(hf.bmax[0], hfMaxSpawnHeight, hf.bmax[2], maxSpanBoundCol)
234   Вызывает dd->vertex(hf.bmin[0], hfMaxSpawnHeight, hf.bmax[2], maxSpanBoundCol)
235   Вызывает dd->vertex(hf.bmin[0], hfMaxSpawnHeight, hf.bmax[2], maxSpanBoundCol)
236   Вызывает dd->vertex(hf.bmin[0], hfMaxSpawnHeight, hf.bmin[2], maxSpanBoundCol)
239 Вызывает dd->end()
```

<a id="sym-1484982"></a>

## duDebugDrawCompactHeightfieldSolid

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 242 · function

```
void duDebugDrawCompactHeightfieldSolid(duDebugDraw * dd,const rcCompactHeightfield & chf)
```

AST · строки 242–280

```
244 Если (!dd)
244   Завершает вызов без значения
246 Объявляет — const duReal cs = chf.cs;
247 Объявляет — const duReal ch = chf.ch;
249 Вызывает dd->begin(DU_DRAW_QUADS)
251 Цикл — for (int y = 0; y < chf.height; ++y)
253   Цикл — for (int x = 0; x < chf.width; ++x)
255     Объявляет — const duReal fx = chf.bmin[0] + x*cs;
256     Объявляет — const duReal fz = chf.bmin[2] + y*cs;
257     Объявляет — const rcCompactCell& c = chf.cells[x+y*chf.width];
259     Цикл — for (unsigned i = c.index, ni = c.index+c.count; i < ni; ++i)
261       Объявляет — const rcCompactSpan& s = chf.spans[i];
263       Объявляет — unsigned int color;
264       Если (chf.areas[i] == RC_WALKABLE_AREA)
265         Записывает в color значение duRGBA(0,192,255,64)
266       Иначе
266         Если (chf.areas[i] == RC_NULL_AREA)
267           Записывает в color значение duRGBA(0,0,0,64)
268         Иначе
269           Записывает в color значение duIntToCol(chf.areas[i], 255)
271       Объявляет — const duReal fy = chf.bmin[1] + (s.y+1)*ch;
272       Вызывает dd->vertex(fx, fy, fz, color)
273       Вызывает dd->vertex(fx, fy, fz+cs, color)
274       Вызывает dd->vertex(fx+cs, fy, fz+cs, color)
275       Вызывает dd->vertex(fx+cs, fy, fz, color)
279 Вызывает dd->end()
```

<a id="sym-1484983"></a>

## duDebugDrawCompactHeightfieldRegions

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 282 · function

```
void duDebugDrawCompactHeightfieldRegions(duDebugDraw * dd,const rcCompactHeightfield & chf)
```

AST · строки 282–318

```
284 Если (!dd)
284   Завершает вызов без значения
286 Объявляет — const duReal cs = chf.cs;
287 Объявляет — const duReal ch = chf.ch;
289 Вызывает dd->begin(DU_DRAW_QUADS)
291 Цикл — for (int y = 0; y < chf.height; ++y)
293   Цикл — for (int x = 0; x < chf.width; ++x)
295     Объявляет — const duReal fx = chf.bmin[0] + x*cs;
296     Объявляет — const duReal fz = chf.bmin[2] + y*cs;
297     Объявляет — const rcCompactCell& c = chf.cells[x+y*chf.width];
299     Цикл — for (unsigned i = c.index, ni = c.index+c.count; i < ni; ++i)
301       Объявляет — const rcCompactSpan& s = chf.spans[i];
302       Объявляет — const duReal fy = chf.bmin[1] + (s.y)*ch;
303       Объявляет — unsigned int color;
304       Если (s.reg)
305         Записывает в color значение duIntToCol(s.reg, 192)
306       Иначе
307         Записывает в color значение duRGBA(0,0,0,64)
309       Вызывает dd->vertex(fx, fy, fz, color)
310       Вызывает dd->vertex(fx, fy, fz+cs, color)
311       Вызывает dd->vertex(fx+cs, fy, fz+cs, color)
312       Вызывает dd->vertex(fx+cs, fy, fz, color)
317 Вызывает dd->end()
```

<a id="sym-1484984"></a>

## duDebugDrawCompactHeightfieldDistance

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 321 · function

```
void duDebugDrawCompactHeightfieldDistance(duDebugDraw * dd,const rcCompactHeightfield & chf)
```

AST · строки 321–357

```
323 Если (!dd)
323   Завершает вызов без значения
324 Если (!chf.dist)
324   Завершает вызов без значения
326 Объявляет — const duReal cs = chf.cs;
327 Объявляет — const duReal ch = chf.ch;
329 Объявляет — duReal maxd = chf.maxDistance;
330 Если (maxd < 1.0f)
330   Записывает в maxd значение 1
331 Объявляет — const duReal dscale = 255.0f / maxd;
333 Вызывает dd->begin(DU_DRAW_QUADS)
335 Цикл — for (int y = 0; y < chf.height; ++y)
337   Цикл — for (int x = 0; x < chf.width; ++x)
339     Объявляет — const duReal fx = chf.bmin[0] + x*cs;
340     Объявляет — const duReal fz = chf.bmin[2] + y*cs;
341     Объявляет — const rcCompactCell& c = chf.cells[x+y*chf.width];
343     Цикл — for (unsigned i = c.index, ni = c.index+c.count; i < ni; ++i)
345       Объявляет — const rcCompactSpan& s = chf.spans[i];
346       Объявляет — const duReal fy = chf.bmin[1] + (s.y+1)*ch;
347       Объявляет — const unsigned char cd = (unsigned char)(chf.dist[i] * dscale);
348       Объявляет — const unsigned int color = duRGBA(cd,cd,cd,255);
349       Вызывает dd->vertex(fx, fy, fz, color)
350       Вызывает dd->vertex(fx, fy, fz+cs, color)
351       Вызывает dd->vertex(fx+cs, fy, fz+cs, color)
352       Вызывает dd->vertex(fx+cs, fy, fz, color)
356 Вызывает dd->end()
```

<a id="sym-1484985"></a>

## drawLayerPortals

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 359 · function

```
void drawLayerPortals(duDebugDraw * dd,const rcHeightfieldLayer * layer)
```

AST · строки 359–398

```
361 Объявляет — const duReal cs = layer->cs;
362 Объявляет — const duReal ch = layer->ch;
363 Объявляет — const int w = layer->width;
364 Объявляет — const int h = layer->height;
366 Объявляет — unsigned int pcol = duRGBA(255,255,255,255);
368 Объявляет — const int segs[4*4] = {0,0,0,1, 0,1,1,1, 1,1,1,0, 1,0,0,0};
371 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
372 Цикл — for (int y = 0; y < h; ++y)
374   Цикл — for (int x = 0; x < w; ++x)
376     Объявляет — const int idx = x+y*w;
377     Объявляет — const int lh = (int)layer->heights[idx];
378     Если (lh == 0xffff)
378       Переходит к следующей итерации — continue;
380     Цикл — for (int dir = 0; dir < 4; ++dir)
382       Если (layer->cons[idx] & (1<<(dir+4)))
384         Объявляет — const int* seg = &segs[dir*4];
385         Объявляет — const duReal ax = layer->bmin[0] + (x+seg[0])*cs;
386         Объявляет — const duReal ay = layer->bmin[1] + (lh+2)*ch;
387         Объявляет — const duReal az = layer->bmin[2] + (y+seg[1])*cs;
388         Объявляет — const duReal bx = layer->bmin[0] + (x+seg[2])*cs;
389         Объявляет — const duReal by = layer->bmin[1] + (lh+2)*ch;
390         Объявляет — const duReal bz = layer->bmin[2] + (y+seg[3])*cs;
391         Вызывает dd->vertex(ax, ay, az, pcol)
392         Вызывает dd->vertex(bx, by, bz, pcol)
397 Вызывает dd->end()
```

<a id="sym-1484986"></a>

## duDebugDrawHeightfieldLayer

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 400 · function

```
void duDebugDrawHeightfieldLayer(duDebugDraw * dd,const struct rcHeightfieldLayer & layer,const int idx)
```

AST · строки 400–452

```
402 Объявляет — const duReal cs = layer.cs;
403 Объявляет — const duReal ch = layer.ch;
404 Объявляет — const int w = layer.width;
405 Объявляет — const int h = layer.height;
407 Объявляет — unsigned int color = duIntToCol(idx+1, 255);
410 Объявляет — duReal bmin[3], bmax[3];
411 Записывает в bmin[0] значение layer.bmin[0] + layer.minx*cs
412 Записывает в bmin[1] значение layer.bmin[1]
413 Записывает в bmin[2] значение layer.bmin[2] + layer.miny*cs
414 Записывает в bmax[0] значение layer.bmin[0] + (layer.maxx+1)*cs
415 Записывает в bmax[1] значение layer.bmax[1]
416 Записывает в bmax[2] значение layer.bmin[2] + (layer.maxy+1)*cs
417 Вызывает duDebugDrawBoxWire(dd, bmin[0],bmin[1],bmin[2], bmax[0],bmax[1],bmax[2], duTransCol(color,128), 2.0f)
420 Вызывает dd->begin(DU_DRAW_QUADS)
421 Цикл — for (int y = 0; y < h; ++y)
423   Цикл — for (int x = 0; x < w; ++x)
425     Объявляет — const int lidx = x+y*w;
426     Объявляет — const int lh = (int)layer.heights[lidx];
427     Если (lh == 0xffff)
427       Переходит к следующей итерации — continue;
428     Объявляет — const unsigned char area = layer.areas[lidx];
430     Объявляет — unsigned int col;
431     Если (area == RC_WALKABLE_AREA)
432       Записывает в col значение duLerpCol(color, duRGBA(0,192,255,64), 32)
433     Иначе
433       Если (area == RC_NULL_AREA)
434         Записывает в col значение duLerpCol(color, duRGBA(0,0,0,64), 32)
435       Иначе
436         Записывает в col значение duLerpCol(color, duIntToCol(area, 255), 32)
438     Объявляет — const duReal fx = layer.bmin[0] + x*cs;
439     Объявляет — const duReal fy = layer.bmin[1] + (lh+1)*ch;
440     Объявляет — const duReal fz = layer.bmin[2] + y*cs;
442     Вызывает dd->vertex(fx, fy, fz, col)
443     Вызывает dd->vertex(fx, fy, fz+cs, col)
444     Вызывает dd->vertex(fx+cs, fy, fz+cs, col)
445     Вызывает dd->vertex(fx+cs, fy, fz, col)
448 Вызывает dd->end()
451 Вызывает drawLayerPortals(dd, &layer)
```

<a id="sym-1484987"></a>

## duDebugDrawHeightfieldLayers

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 454 · function

```
void duDebugDrawHeightfieldLayers(duDebugDraw * dd,const struct rcHeightfieldLayerSet & lset)
```

AST · строки 454–459

```
456 Если (!dd)
456   Завершает вызов без значения
457 Цикл — for (int i = 0; i < lset.nlayers; ++i)
458   Вызывает duDebugDrawHeightfieldLayer(dd, lset.layers[i], i)
```

<a id="sym-1484988"></a>

## RecastDrawFunc::getContourCenter

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 680 · function

```
void RecastDrawFunc::getContourCenter(const rcContour * cont,const duReal * orig,duReal cs,duReal ch,duReal * center)
```

AST · строки 680–701

```
682 Записывает в center[0] значение 0
683 Записывает в center[1] значение 0
684 Записывает в center[2] значение 0
685 Если (!cont->nverts)
686   Завершает вызов без значения
687 Цикл — for (int i = 0; i < cont->nverts; ++i)
689   Объявляет — const int* v = &cont->verts[i * 4];
690   Обновляет center[0] операцией += с (duReal)v[0]
691   Обновляет center[1] операцией += с (duReal)v[1]
692   Обновляет center[2] операцией += с (duReal)v[2]
694 Объявляет — const duReal s = duReal(1.) / cont->nverts;
695 Обновляет center[0] операцией *= с s * cs
696 Обновляет center[1] операцией *= с s * ch
697 Обновляет center[2] операцией *= с s * cs
698 Обновляет center[0] операцией += с orig[0]
699 Обновляет center[1] операцией += с orig[1] + 4 * ch
700 Обновляет center[2] операцией += с orig[2]
```

<a id="sym-1484989"></a>

## RecastDrawFunc::findContourFromSet

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 703 · function

```
const rcContour * RecastDrawFunc::findContourFromSet(const rcContourSet & cset,unsigned short reg)
```

AST · строки 703–711

```
705 Цикл — for (int i = 0; i < cset.nconts; ++i)
707   Если (cset.conts[i].reg == reg)
708     Возвращает &cset.conts[i]
710 Возвращает 0
```

<a id="sym-1484990"></a>

## duDebugDrawRegionConnections

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 714 · function

```
void duDebugDrawRegionConnections(duDebugDraw * dd,const rcContourSet & cset,const float alpha)
```

AST · строки 714–760

```
716 Если (!dd)
716   Завершает вызов без значения
718 Объявляет — const duReal* orig = cset.bmin;
719 Объявляет — const duReal cs = cset.cs;
720 Объявляет — const duReal ch = cset.ch;
723 Объявляет — duReal pos[3], pos2[3];
725 Объявляет — unsigned int color = duRGBA(0,0,0,196);
727 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
729 Цикл — for (int i = 0; i < cset.nconts; ++i)
731   Объявляет — const rcContour* cont = &cset.conts[i];
732   Вызывает RecastDrawFunc::getContourCenter(cont, orig, cs, ch, pos)
733   Цикл — for (int j = 0; j < cont->nverts; ++j)
735     Объявляет — const int* v = &cont->verts[j*4];
736     Если (v[3] == 0 || (unsigned short)v[3] < cont->reg)
736       Переходит к следующей итерации — continue;
737     Объявляет — const rcContour* cont2 = RecastDrawFunc::findContourFromSet(cset, (unsigned short)v[3]);
738     Если (cont2)
740       Вызывает RecastDrawFunc::getContourCenter(cont2, orig, cs, ch, pos2)
741       Вызывает duAppendArc(dd, pos[0],pos[1],pos[2], pos2[0],pos2[1],pos2[2], 0.25f, 0.6f, 0.6f, color)
746 Вызывает dd->end()
748 Объявляет — unsigned char a = (unsigned char)(alpha * 255.0f);
750 Вызывает dd->begin(DU_DRAW_POINTS, 7.0f)
752 Цикл — for (int i = 0; i < cset.nconts; ++i)
754   Объявляет — const rcContour* cont = &cset.conts[i];
755   Объявляет — unsigned int col = duDarkenCol(duIntToCol(cont->reg,a));
756   Вызывает RecastDrawFunc::getContourCenter(cont, orig, cs, ch, pos)
757   Вызывает dd->vertex(pos, col)
759 Вызывает dd->end()
```

<a id="sym-1484991"></a>

## duDebugDrawRawContours

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 762 · function

```
void duDebugDrawRawContours(duDebugDraw * dd,const rcContourSet & cset,const float alpha)
```

AST · строки 762–823

```
764 Если (!dd)
764   Завершает вызов без значения
766 Объявляет — const duReal* orig = cset.bmin;
767 Объявляет — const duReal cs = cset.cs;
768 Объявляет — const duReal ch = cset.ch;
770 Объявляет — const unsigned char a = (unsigned char)(alpha*255.0f);
772 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
774 Цикл — for (int i = 0; i < cset.nconts; ++i)
776   Объявляет — const rcContour& c = cset.conts[i];
777   Объявляет — unsigned int color = duIntToCol(c.reg, a);
779   Цикл — for (int j = 0; j < c.nrverts; ++j)
781     Объявляет — const int* v = &c.rverts[j*4];
782     Объявляет — duReal fx = orig[0] + v[0]*cs;
783     Объявляет — duReal fy = orig[1] + (v[1]+1+(i&1))*ch;
784     Объявляет — duReal fz = orig[2] + v[2]*cs;
785     Вызывает dd->vertex(fx,fy,fz,color)
786     Если (j > 0)
787       Вызывает dd->vertex(fx,fy,fz,color)
790   Объявляет — const int* v = &c.rverts[0];
791   Объявляет — duReal fx = orig[0] + v[0]*cs;
792   Объявляет — duReal fy = orig[1] + (v[1]+1+(i&1))*ch;
793   Объявляет — duReal fz = orig[2] + v[2]*cs;
794   Вызывает dd->vertex(fx,fy,fz,color)
796 Вызывает dd->end()
798 Вызывает dd->begin(DU_DRAW_POINTS, 2.0f)
800 Цикл — for (int i = 0; i < cset.nconts; ++i)
802   Объявляет — const rcContour& c = cset.conts[i];
803   Объявляет — unsigned int color = duDarkenCol(duIntToCol(c.reg, a));
805   Цикл — for (int j = 0; j < c.nrverts; ++j)
807     Объявляет — const int* v = &c.rverts[j*4];
808     Объявляет — duReal off = 0;
809     Объявляет — unsigned int colv = color;
810     Если (v[3] & RC_BORDER_VERTEX)
812       Записывает в colv значение duRGBA(255,255,255,a)
813       Записывает в off значение ch*2
816     Объявляет — duReal fx = orig[0] + v[0]*cs;
817     Объявляет — duReal fy = orig[1] + (v[1]+1+(i&1))*ch + off;
818     Объявляет — duReal fz = orig[2] + v[2]*cs;
819     Вызывает dd->vertex(fx,fy,fz, colv)
822 Вызывает dd->end()
```

<a id="sym-1484992"></a>

## duDebugDrawContours

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 825 · function

```
void duDebugDrawContours(duDebugDraw * dd,const rcContourSet & cset,const float alpha)
```

AST · строки 825–886

```
827 Если (!dd)
827   Завершает вызов без значения
829 Объявляет — const duReal* orig = cset.bmin;
830 Объявляет — const duReal cs = cset.cs;
831 Объявляет — const duReal ch = cset.ch;
833 Объявляет — const unsigned char a = (unsigned char)(alpha*255.0f);
835 Вызывает dd->begin(DU_DRAW_LINES, 2.5f)
837 Цикл — for (int i = 0; i < cset.nconts; ++i)
839   Объявляет — const rcContour& c = cset.conts[i];
840   Если (!c.nverts)
841     Переходит к следующей итерации — continue;
842   Объявляет — const unsigned int color = duIntToCol(c.reg, a);
843   Объявляет — const unsigned int bcolor = duLerpCol(color,duRGBA(255,255,255,a),128);
844   Цикл — for (int j = 0, k = c.nverts-1; j < c.nverts; k=j++)
846     Объявляет — const int* va = &c.verts[k*4];
847     Объявляет — const int* vb = &c.verts[j*4];
848     Объявляет — unsigned int col = (va[3] & RC_AREA_BORDER) ? bcolor : color;
849     Объявляет — duReal fx,fy,fz;
850     Записывает в fx значение orig[0] + va[0]*cs
851     Записывает в fy значение orig[1] + (va[1]+1+(i&1))*ch
852     Записывает в fz значение orig[2] + va[2]*cs
853     Вызывает dd->vertex(fx,fy,fz, col)
854     Записывает в fx значение orig[0] + vb[0]*cs
855     Записывает в fy значение orig[1] + (vb[1]+1+(i&1))*ch
856     Записывает в fz значение orig[2] + vb[2]*cs
857     Вызывает dd->vertex(fx,fy,fz, col)
860 Вызывает dd->end()
862 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
864 Цикл — for (int i = 0; i < cset.nconts; ++i)
866   Объявляет — const rcContour& c = cset.conts[i];
867   Объявляет — unsigned int color = duDarkenCol(duIntToCol(c.reg, a));
868   Цикл — for (int j = 0; j < c.nverts; ++j)
870     Объявляет — const int* v = &c.verts[j*4];
871     Объявляет — duReal off = 0;
872     Объявляет — unsigned int colv = color;
873     Если (v[3] & RC_BORDER_VERTEX)
875       Записывает в colv значение duRGBA(255,255,255,a)
876       Записывает в off значение ch*2
879     Объявляет — duReal fx = orig[0] + v[0]*cs;
880     Объявляет — duReal fy = orig[1] + (v[1]+1+(i&1))*ch + off;
881     Объявляет — duReal fz = orig[2] + v[2]*cs;
882     Вызывает dd->vertex(fx,fy,fz, colv)
885 Вызывает dd->end()
```

<a id="sym-1484993"></a>

## duDebugDrawPolyMesh

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 888 · function

```
void duDebugDrawPolyMesh(duDebugDraw * dd,const struct rcPolyMesh & mesh)
```

AST · строки 888–994

```
890 Если (!dd)
890   Завершает вызов без значения
892 Объявляет — const int nvp = mesh.nvp;
893 Объявляет — const duReal cs = mesh.cs;
894 Объявляет — const duReal ch = mesh.ch;
895 Объявляет — const duReal* orig = mesh.bmin;
897 Вызывает dd->begin(DU_DRAW_TRIS)
899 Цикл — for (int i = 0; i < mesh.npolys; ++i)
901   Объявляет — const unsigned short* p = &mesh.polys[i*nvp*2];
903   Объявляет — unsigned int color;
904   Если (mesh.areas[i] == RC_WALKABLE_AREA)
905     Записывает в color значение duRGBA(0,192,255,64)
906   Иначе
906     Если (mesh.areas[i] == RC_NULL_AREA)
907       Записывает в color значение duRGBA(0,0,0,64)
908     Иначе
909       Записывает в color значение duIntToCol(mesh.areas[i], 255)
911   Объявляет — unsigned short vi[3];
912   Цикл — for (int j = 2; j < nvp; ++j)
914     Если (p[j] == RC_MESH_NULL_IDX)
914       Выходит из ближайшего цикла или switch — break;
915     Записывает в vi[0] значение p[0]
916     Записывает в vi[1] значение p[j-1]
917     Записывает в vi[2] значение p[j]
918     Цикл — for (int k = 0; k < 3; ++k)
920       Объявляет — const unsigned short* v = &mesh.verts[vi[k]*3];
921       Объявляет — const duReal x = orig[0] + v[0]*cs;
922       Объявляет — const duReal y = orig[1] + (v[1]+1)*ch;
923       Объявляет — const duReal z = orig[2] + v[2]*cs;
924       Вызывает dd->vertex(x,y,z, color)
928 Вызывает dd->end()
931 Объявляет — const unsigned int coln = duRGBA(0,48,64,32);
932 Вызывает dd->begin(DU_DRAW_LINES, 1.5f)
933 Цикл — for (int i = 0; i < mesh.npolys; ++i)
935   Объявляет — const unsigned short* p = &mesh.polys[i*nvp*2];
936   Цикл — for (int j = 0; j < nvp; ++j)
938     Если (p[j] == RC_MESH_NULL_IDX)
938       Выходит из ближайшего цикла или switch — break;
939     Если (p[nvp+j] & 0x8000)
939       Переходит к следующей итерации — continue;
940     Объявляет — const int nj = (j+1 >= nvp || p[j+1] == RC_MESH_NULL_IDX) ? 0 : j+1;
941     Объявляет — const int vi[2] = {p[j], p[nj]};
943     Цикл — for (int k = 0; k < 2; ++k)
945       Объявляет — const unsigned short* v = &mesh.verts[vi[k]*3];
946       Объявляет — const duReal x = orig[0] + v[0]*cs;
947       Объявляет — const duReal y = orig[1] + (v[1]+1)*ch + 0.1f;
948       Объявляет — const duReal z = orig[2] + v[2]*cs;
949       Вызывает dd->vertex(x, y, z, coln)
953 Вызывает dd->end()
956 Объявляет — const unsigned int colb = duRGBA(0,48,64,220);
957 Вызывает dd->begin(DU_DRAW_LINES, 2.5f)
958 Цикл — for (int i = 0; i < mesh.npolys; ++i)
960   Объявляет — const unsigned short* p = &mesh.polys[i*nvp*2];
961   Цикл — for (int j = 0; j < nvp; ++j)
963     Если (p[j] == RC_MESH_NULL_IDX)
963       Выходит из ближайшего цикла или switch — break;
964     Если ((p[nvp+j] & 0x8000) == 0)
964       Переходит к следующей итерации — continue;
965     Объявляет — const int nj = (j+1 >= nvp || p[j+1] == RC_MESH_NULL_IDX) ? 0 : j+1;
966     Объявляет — const int vi[2] = {p[j], p[nj]};
968     Объявляет — unsigned int col = colb;
969     Если ((p[nvp+j] & 0xf) != 0xf)
970       Записывает в col значение duRGBA(255,255,255,128)
971     Цикл — for (int k = 0; k < 2; ++k)
973       Объявляет — const unsigned short* v = &mesh.verts[vi[k]*3];
974       Объявляет — const duReal x = orig[0] + v[0]*cs;
975       Объявляет — const duReal y = orig[1] + (v[1]+1)*ch + 0.1f;
976       Объявляет — const duReal z = orig[2] + v[2]*cs;
977       Вызывает dd->vertex(x, y, z, col)
981 Вызывает dd->end()
983 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
984 Объявляет — const unsigned int colv = duRGBA(0,0,0,220);
985 Цикл — for (int i = 0; i < mesh.nverts; ++i)
987   Объявляет — const unsigned short* v = &mesh.verts[i*3];
988   Объявляет — const duReal x = orig[0] + v[0]*cs;
989   Объявляет — const duReal y = orig[1] + (v[1]+1)*ch + 0.1f;
990   Объявляет — const duReal z = orig[2] + v[2]*cs;
991   Вызывает dd->vertex(x,y,z, colv)
993 Вызывает dd->end()
```

<a id="sym-1484994"></a>

## duDebugDrawPolyMeshDetail

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 996 · function

```
void duDebugDrawPolyMeshDetail(duDebugDraw * dd,const struct rcPolyMeshDetail & dmesh)
```

AST · строки 996–1095

```
998 Если (!dd)
998   Завершает вызов без значения
1000 Вызывает dd->begin(DU_DRAW_TRIS)
1002 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1004   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1005   Объявляет — const unsigned int bverts = m[0];
1006   Объявляет — const unsigned int btris = m[2];
1007   Объявляет — const int ntris = (int)m[3];
1008   Объявляет — const duReal* verts = &dmesh.verts[bverts*3];
1009   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1011   Объявляет — unsigned int color = duIntToCol(i, 192);
1013   Цикл — for (int j = 0; j < ntris; ++j)
1015     Вызывает dd->vertex(&verts[tris[j*4+0]*3], color)
1016     Вызывает dd->vertex(&verts[tris[j*4+1]*3], color)
1017     Вызывает dd->vertex(&verts[tris[j*4+2]*3], color)
1020 Вызывает dd->end()
1023 Вызывает dd->begin(DU_DRAW_LINES, 1.0f)
1024 Объявляет — const unsigned int coli = duRGBA(0,0,0,64);
1025 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1027   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1028   Объявляет — const unsigned int bverts = m[0];
1029   Объявляет — const unsigned int btris = m[2];
1030   Объявляет — const int ntris = (int)m[3];
1031   Объявляет — const duReal* verts = &dmesh.verts[bverts*3];
1032   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1034   Цикл — for (int j = 0; j < ntris; ++j)
1036     Объявляет — const unsigned char* t = &tris[j*4];
1037     Цикл — for (int k = 0, kp = 2; k < 3; kp=k++)
1039       Объявляет — unsigned char ef = (t[3] >> (kp*2)) & 0x3;
1040       Если (ef == 0)
1043         Если (t[kp] < t[k])
1045           Вызывает dd->vertex(&verts[t[kp]*3], coli)
1046           Вызывает dd->vertex(&verts[t[k]*3], coli)
1052 Вызывает dd->end()
1055 Вызывает dd->begin(DU_DRAW_LINES, 2.0f)
1056 Объявляет — const unsigned int cole = duRGBA(0,0,0,64);
1057 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1059   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1060   Объявляет — const unsigned int bverts = m[0];
1061   Объявляет — const unsigned int btris = m[2];
1062   Объявляет — const int ntris = (int)m[3];
1063   Объявляет — const duReal* verts = &dmesh.verts[bverts*3];
1064   Объявляет — const unsigned char* tris = &dmesh.tris[btris*4];
1066   Цикл — for (int j = 0; j < ntris; ++j)
1068     Объявляет — const unsigned char* t = &tris[j*4];
1069     Цикл — for (int k = 0, kp = 2; k < 3; kp=k++)
1071       Объявляет — unsigned char ef = (t[3] >> (kp*2)) & 0x3;
1072       Если (ef != 0)
1075         Вызывает dd->vertex(&verts[t[kp]*3], cole)
1076         Вызывает dd->vertex(&verts[t[k]*3], cole)
1081 Вызывает dd->end()
1083 Вызывает dd->begin(DU_DRAW_POINTS, 3.0f)
1084 Объявляет — const unsigned int colv = duRGBA(0,0,0,64);
1085 Цикл — for (int i = 0; i < dmesh.nmeshes; ++i)
1087   Объявляет — const unsigned int* m = &dmesh.meshes[i*4];
1088   Объявляет — const unsigned int bverts = m[0];
1089   Объявляет — const int nverts = (int)m[1];
1090   Объявляет — const duReal* verts = &dmesh.verts[bverts*3];
1091   Цикл — for (int j = 0; j < nverts; ++j)
1092     Вызывает dd->vertex(&verts[j*3], colv)
1094 Вызывает dd->end()
```

<a id="sym-1484995"></a>

## duDrawCylinderArea

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 1097 · function

```
void duDrawCylinderArea(duDebugDraw * dd,const duReal * pos,const duReal radius,const duReal height,const unsigned int areaRGBAColor)
```

AST · строки 1097–1100

```
1099 Вызывает duDebugDrawCylinderWire(dd, pos[0] - radius, pos[1], pos[2] - radius, pos[0] + radius, pos[1] + height, pos[2] + radius, duRGBA(areaRGBAColor), 4.f)
```

<a id="sym-1484996"></a>

## duDrawBoxArea

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 1102 · function

```
void duDrawBoxArea(duDebugDraw * dd,const duReal * pos,const duReal * extent,const unsigned int areaRGBAColor)
```

AST · строки 1102–1105

```
1104 Вызывает duDebugDrawBoxWire(dd, pos[0] - extent[0], pos[1] - extent[1], pos[2] - extent[2], pos[0] + extent[0], pos[1] + extent[1], pos[2] + extent[2], duRGBA(areaRGBAColor), 4.f)
```

<a id="sym-1484997"></a>

## duDrawConvexArea

Source/Runtime/Navmesh/Private/DebugUtils/RecastDebugDraw.cpp, строка 1107 · function

```
void duDrawConvexArea(duDebugDraw * dd,const duReal * verts,const int nverts,const duReal hmin,const duReal hmax,const unsigned int areaRGBAColor)
```

AST · строки 1107–1129

```
1109 Вызывает dd->begin(DU_DRAW_LINES, 4.0f)
1111 Объявляет — const unsigned int areaColor = duRGBA(areaRGBAColor);
1112 Цикл — for (int i = 0; i < nverts; ++i)
1114   Объявляет — const duReal* vert = &verts[i*3];
1117   Вызывает dd->vertex(vert[0], hmin, vert[2], areaColor)
1118   Вызывает dd->vertex(vert[0], hmax, vert[2], areaColor)
1121   Объявляет — int ni = (i+1)%nverts;
1122   Объявляет — const duReal* nextVert = &verts[ni*3];
1123   Вызывает dd->vertex(vert[0], hmin, vert[2], areaColor)
1124   Вызывает dd->vertex(nextVert[0], hmin, nextVert[2], areaColor)
1125   Вызывает dd->vertex(vert[0], hmax, vert[2], areaColor)
1126   Вызывает dd->vertex(nextVert[0], hmax, nextVert[2], areaColor)
1128 Вызывает dd->end()
```

<a id="sym-1484998"></a>

## duFileIO::~duFileIO

Source/Runtime/Navmesh/Private/DebugUtils/RecastDump.cpp, строка 28 · function

```
duFileIO::~duFileIO()
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1484999"></a>

## ioprintf

Source/Runtime/Navmesh/Private/DebugUtils/RecastDump.cpp, строка 33 · function

```
void ioprintf(duFileIO * io,const char * format,...)
```

AST · строки 33–42

```
35 Объявляет — char line[256];
36 Объявляет — va_list ap;
37 Вызывает va_start(ap, format)
38 Объявляет — const int n = FCStringAnsi::GetVarArgs(line, UE_ARRAY_COUNT(line), format, ap);
39 Вызывает va_end(ap)
40 Если (n > 0)
41   Вызывает io->write(line, sizeof(char)*n)
```

<a id="sym-1485000"></a>

## duDumpPolyMeshToObj

Source/Runtime/Navmesh/Private/DebugUtils/RecastDump.cpp, строка 44 · function

```
bool duDumpPolyMeshToObj(rcPolyMesh & pmesh,duFileIO * io)
```

AST · строки 44–89

```
46 Если (!io)
48   Вызывает printf("duDumpPolyMeshToObj: input IO is null.\n")
49   Возвращает false
51 Если (!io->isWriting())
53   Вызывает printf("duDumpPolyMeshToObj: input IO not writing.\n")
54   Возвращает false
57 Объявляет — const int nvp = pmesh.nvp;
58 Объявляет — const duReal cs = pmesh.cs;
59 Объявляет — const duReal ch = pmesh.ch;
60 Объявляет — const duReal* orig = pmesh.bmin;
62 Вызывает ioprintf(io, "# Recast Navmesh\n")
63 Вызывает ioprintf(io, "o NavMesh\n")
65 Вызывает ioprintf(io, "\n")
67 Цикл — for (int i = 0; i < pmesh.nverts; ++i)
69   Объявляет — const unsigned short* v = &pmesh.verts[i*3];
70   Объявляет — const duReal x = orig[0] + v[0]*cs;
71   Объявляет — const duReal y = orig[1] + (v[1]+1)*ch + 0.1f;
72   Объявляет — const duReal z = orig[2] + v[2]*cs;
73   Вызывает ioprintf(io, "v %f %f %f\n", x,y,z)
76 Вызывает ioprintf(io, "\n")
78 Цикл — for (int i = 0; i < pmesh.npolys; ++i)
80   Объявляет — const unsigned short* p = &pmesh.polys[i*nvp*2];
81   Цикл — for (int j = 2; j < nvp; ++j)
83     Если (p[j] == RC_MESH_NULL_IDX)
83       Выходит из ближайшего цикла или switch — break;
84     Вызывает ioprintf(io, "f %d %d %d\n", p[0]+1, p[j-1]+1, p[j]+1)
88 Возвращает true
```

