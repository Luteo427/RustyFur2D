# Записи 1393001–1394000

[По модулям](README.md) · [Предыдущий том](symbols-1393.md) · [Следующий том](symbols-1395.md)

<a id="sym-1393001"></a>

## UWorldPartitionRuntimeCell::MergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 430 · function

```
void UWorldPartitionRuntimeCell::MergeStreamingSourceInfo() const
```

Передаёт управление RuntimeCellData->MergeStreamingSourceInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–430

```
430 Вызывает RuntimeCellData->MergeStreamingSourceInfo()
```

<a id="sym-1393002"></a>

## UWorldPartitionRuntimeCell::SortCompare

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 431 · prototype

```
int32 UWorldPartitionRuntimeCell::SortCompare(const UWorldPartitionRuntimeCell * Other) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363517)

<a id="sym-1393003"></a>

## UWorldPartitionRuntimeCell::GetContentBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 434 · function

```
const FBox & UWorldPartitionRuntimeCell::GetContentBounds() const
```

Возвращает результат RuntimeCellData->GetContentBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 434–434

```
434 Возвращает RuntimeCellData->GetContentBounds()
```

<a id="sym-1393004"></a>

## UWorldPartitionRuntimeCell::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 437 · function

```
FBox UWorldPartitionRuntimeCell::GetCellBounds() const
```

Возвращает результат RuntimeCellData->GetCellBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает RuntimeCellData->GetCellBounds()
```

<a id="sym-1393005"></a>

## UWorldPartitionRuntimeCell::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 440 · function

```
FBox UWorldPartitionRuntimeCell::GetStreamingBounds() const
```

AST · строки 440–440

```
440 Возвращает bIsCustomHLODPlaceholderCell ? RuntimeCellData->GetCellBounds() : RuntimeCellData->GetStreamingBounds()
```

<a id="sym-1393006"></a>

## UWorldPartitionRuntimeCell::IsDebugShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 442 · prototype

```
bool UWorldPartitionRuntimeCell::IsDebugShown() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363518)

<a id="sym-1393007"></a>

## operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 452 · function

```
bool operator ==(EWorldPartitionRuntimeCellState a,EDataLayerRuntimeState b)
```

AST · строки 452–455

```
454 Возвращает static_cast<uint8>(a) == static_cast<uint8>(b)
```

<a id="sym-1393008"></a>

## operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 457 · function

```
bool operator ==(EDataLayerRuntimeState a,EWorldPartitionRuntimeCellState b)
```

AST · строки 457–460

```
459 Возвращает static_cast<uint8>(a) == static_cast<uint8>(b)
```

<a id="sym-1393009"></a>

## operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 462 · function

```
bool operator !=(EWorldPartitionRuntimeCellState a,EDataLayerRuntimeState b)
```

AST · строки 462–465

```
464 Возвращает !(a == b)
```

<a id="sym-1393010"></a>

## operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 467 · function

```
bool operator !=(EDataLayerRuntimeState a,EWorldPartitionRuntimeCellState b)
```

AST · строки 467–470

```
469 Возвращает !(a == b)
```

<a id="sym-1393011"></a>

## operator <

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 472 · function

```
bool operator <(EWorldPartitionRuntimeCellState a,EDataLayerRuntimeState b)
```

AST · строки 472–475

```
474 Возвращает static_cast<uint8>(a) < static_cast<uint8>(b)
```

<a id="sym-1393012"></a>

## operator <

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 477 · function

```
bool operator <(EDataLayerRuntimeState a,EWorldPartitionRuntimeCellState b)
```

AST · строки 477–480

```
479 Возвращает static_cast<uint8>(a) < static_cast<uint8>(b)
```

<a id="sym-1393013"></a>

## operator >

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 482 · function

```
bool operator >(EWorldPartitionRuntimeCellState a,EDataLayerRuntimeState b)
```

AST · строки 482–485

```
484 Возвращает static_cast<uint8>(a) > static_cast<uint8>(b)
```

<a id="sym-1393014"></a>

## operator >

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 487 · function

```
bool operator >(EDataLayerRuntimeState a,EWorldPartitionRuntimeCellState b)
```

AST · строки 487–490

```
489 Возвращает static_cast<uint8>(a) > static_cast<uint8>(b)
```

<a id="sym-1393015"></a>

## UWorldPartitionRuntimeCellData::~UWorldPartitionRuntimeCellData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 19 · prototype

```
UWorldPartitionRuntimeCellData::~UWorldPartitionRuntimeCellData()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393016"></a>

## UWorldPartitionRuntimeCellData::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 22 · prototype

```
void UWorldPartitionRuntimeCellData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363531)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-1393017"></a>

## UWorldPartitionRuntimeCellData::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 26 · prototype

```
void UWorldPartitionRuntimeCellData::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363532)

<a id="sym-1393018"></a>

## UWorldPartitionRuntimeCellData::ResetStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 29 · prototype

```
void UWorldPartitionRuntimeCellData::ResetStreamingSourceInfo(const FWorldPartitionStreamingContext & Context) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363533)

<a id="sym-1393019"></a>

## UWorldPartitionRuntimeCellData::AppendStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 30 · prototype

```
void UWorldPartitionRuntimeCellData::AppendStreamingSourceInfo(const FWorldPartitionStreamingSource & Source,const FSphericalSector & SourceShape,const FWorldPartitionStreamingContext & Context,bool bBlockOnSlowLoading) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363534)

<a id="sym-1393020"></a>

## UWorldPartitionRuntimeCellData::MergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 31 · function

```
void UWorldPartitionRuntimeCellData::MergeStreamingSourceInfo() const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1393021"></a>

## UWorldPartitionRuntimeCellData::SortCompare

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 32 · prototype

```
int32 UWorldPartitionRuntimeCellData::SortCompare(const UWorldPartitionRuntimeCellData * InOther) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363535)

<a id="sym-1393022"></a>

## UWorldPartitionRuntimeCellData::GetContentBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 35 · prototype

```
const FBox & UWorldPartitionRuntimeCellData::GetContentBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363536)

Комментарий исходника

```
Returns the cell's content bounds, which is the sum of all actor bounds inside the cell.
```

<a id="sym-1393023"></a>

## UWorldPartitionRuntimeCellData::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 38 · prototype

```
FBox UWorldPartitionRuntimeCellData::GetCellBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363537)

Комментарий исходника

```
Returns the cell's bounds, which is the uniform size of the cell.
```

<a id="sym-1393024"></a>

## UWorldPartitionRuntimeCellData::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 41 · prototype

```
FBox UWorldPartitionRuntimeCellData::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363538)

Комментарий исходника

```
Returns the cell's streaming bounds, which is what the underlying runtime hash uses to intersect cells.
```

<a id="sym-1393025"></a>

## UWorldPartitionRuntimeCellData::IsDebugShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 43 · function

```
bool UWorldPartitionRuntimeCellData::IsDebugShown() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1393026"></a>

## UWorldPartitionRuntimeCellData::GetDebugName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellData.h, строка 44 · prototype

```
FString UWorldPartitionRuntimeCellData::GetDebugName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363539)

<a id="sym-1393027"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::ResetStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 17 · prototype

```
void UWorldPartitionRuntimeCellDataSpatialHash::ResetStreamingSourceInfo(const FWorldPartitionStreamingContext & Context) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363541)

Комментарий исходника

```
~Begin UWorldPartitionRuntimeCellData
```

<a id="sym-1393028"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::AppendStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 18 · prototype

```
void UWorldPartitionRuntimeCellDataSpatialHash::AppendStreamingSourceInfo(const FWorldPartitionStreamingSource & Source,const FSphericalSector & SourceShape,const FWorldPartitionStreamingContext & Context,bool bBlockOnSlowLoading) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363543)

<a id="sym-1393029"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::MergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 19 · prototype

```
void UWorldPartitionRuntimeCellDataSpatialHash::MergeStreamingSourceInfo() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363544)

<a id="sym-1393030"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::SortCompare

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 20 · prototype

```
int32 UWorldPartitionRuntimeCellDataSpatialHash::SortCompare(const UWorldPartitionRuntimeCellData * InOther) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363545)

<a id="sym-1393031"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 21 · prototype

```
FBox UWorldPartitionRuntimeCellDataSpatialHash::GetCellBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363546)

<a id="sym-1393032"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 22 · prototype

```
FBox UWorldPartitionRuntimeCellDataSpatialHash::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363547)

<a id="sym-1393033"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::IsDebugShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 23 · prototype

```
bool UWorldPartitionRuntimeCellDataSpatialHash::IsDebugShown() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363548)

<a id="sym-1393034"></a>

## UWorldPartitionRuntimeCellDataSpatialHash::ComputeSourceToCellAngleFactor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellDataSpatialHash.h, строка 33 · prototype

```
float UWorldPartitionRuntimeCellDataSpatialHash::ComputeSourceToCellAngleFactor(const FSphericalSector & SourceShape) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363542)

<a id="sym-1393035"></a>

## IWorldPartitionCell::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 24 · prototype

```
TArray<const UDataLayerInstance * > IWorldPartitionCell::GetDataLayerInstances() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393036"></a>

## IWorldPartitionCell::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 26 · prototype

```
const UExternalDataLayerInstance * IWorldPartitionCell::GetExternalDataLayerInstance() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393037"></a>

## IWorldPartitionCell::ContainsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 28 · prototype

```
bool IWorldPartitionCell::ContainsDataLayer(const UDataLayerAsset * DataLayerAsset) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393038"></a>

## IWorldPartitionCell::ContainsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 30 · prototype

```
bool IWorldPartitionCell::ContainsDataLayer(const UDataLayerInstance * DataLayerInstance) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393039"></a>

## IWorldPartitionCell::HasContentBundle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 32 · prototype

```
bool IWorldPartitionCell::HasContentBundle() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393040"></a>

## IWorldPartitionCell::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 34 · prototype

```
const TArray<FName> & IWorldPartitionCell::GetDataLayers() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393041"></a>

## IWorldPartitionCell::GetExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 36 · prototype

```
FName IWorldPartitionCell::GetExternalDataLayer() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393042"></a>

## IWorldPartitionCell::HasAnyDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 38 · prototype

```
bool IWorldPartitionCell::HasAnyDataLayer(const TSet<FName> & InDataLayers) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393043"></a>

## IWorldPartitionCell::GetContentBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 40 · prototype

```
const FBox & IWorldPartitionCell::GetContentBounds() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393044"></a>

## IWorldPartitionCell::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 42 · prototype

```
FBox IWorldPartitionCell::GetCellBounds() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393045"></a>

## IWorldPartitionCell::GetLevelPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 44 · prototype

```
FName IWorldPartitionCell::GetLevelPackageName() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393046"></a>

## IWorldPartitionCell::GetDebugName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 46 · prototype

```
FString IWorldPartitionCell::GetDebugName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393047"></a>

## IWorldPartitionCell::GetOwningWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 48 · prototype

```
UWorld * IWorldPartitionCell::GetOwningWorld() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393048"></a>

## IWorldPartitionCell::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 50 · prototype

```
UWorld * IWorldPartitionCell::GetOuterWorld() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393049"></a>

## IWorldPartitionCell::GetActorPackageNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellInterface.h, строка 54 · prototype

```
TSet<FName> IWorldPartitionCell::GetActorPackageNames() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393050"></a>

## UWorldPartitionRuntimeCellTransformer::PostLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 34 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::PostLoad()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363551)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1393051"></a>

## UWorldPartitionRuntimeCellTransformer::IsLevelTransformable

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 39 · prototype

```
UE_API bool UWorldPartitionRuntimeCellTransformer::IsLevelTransformable(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363552)

Комментарий исходника

```
Whether the level can be processed by the transformer.
```

<a id="sym-1393052"></a>

## UWorldPartitionRuntimeCellTransformer::PreTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 40 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::PreTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363553)

<a id="sym-1393053"></a>

## UWorldPartitionRuntimeCellTransformer::Transform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 41 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::Transform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363554)

<a id="sym-1393054"></a>

## UWorldPartitionRuntimeCellTransformer::PostTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 42 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::PostTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363555)

<a id="sym-1393055"></a>

## UWorldPartitionRuntimeCellTransformer::IsCellTransformable

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 45 · prototype

```
UE_API bool UWorldPartitionRuntimeCellTransformer::IsCellTransformable(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363556)

Комментарий исходника

```
Whether the cell can be process by the transformer.
```

<a id="sym-1393056"></a>

## UWorldPartitionRuntimeCellTransformer::ShouldStripRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 56 · prototype

```
UE_API bool UWorldPartitionRuntimeCellTransformer::ShouldStripRuntimeCell(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363557)

Комментарий исходника

```
Vote to strip this runtime cell from the grid entirely. If any transformer returns true, the cell
is dropped before its packages are generated. Default implementation returns false (retain).

Called during streaming generation, before the cell has been populated with actors — at this point
the cell's grid/data-layer/guid metadata is set, but its ULevel has not been built and no actors
have been loaded into it. Implementations must make the strip decision purely from cell metadata
(data layers, bounds, grid, etc.), not from actor content.
```

<a id="sym-1393057"></a>

## UWorldPartitionRuntimeCellTransformer::TransformRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 62 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::TransformRuntimeCell(UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363558)

Комментарий исходника

```
Hook to transform the runtime cell structure itself.
Note: Modification of the cell contents must be done in the ULevel* hook.
```

<a id="sym-1393058"></a>

## UWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 64 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363559)

<a id="sym-1393059"></a>

## UWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 65 · prototype

```
UE_API void UWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363560)

<a id="sym-1393060"></a>

## UWorldPartitionRuntimeCellTransformer::IsEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 68 · function

```
bool UWorldPartitionRuntimeCellTransformer::IsEnabled() const
```

AST · строки 68–68

```
68 Возвращает bEnabled
```

<a id="sym-1393061"></a>

## UWorldPartitionRuntimeCellTransformer::CanIgnoreComponent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 72 · prototype

```
UE_API bool UWorldPartitionRuntimeCellTransformer::CanIgnoreComponent(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363561)

<a id="sym-1393062"></a>

## UWorldPartitionRuntimeCellTransformer::IsBlueprintActorWithLogic

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformer.h, строка 73 · prototype

```
UE_API bool UWorldPartitionRuntimeCellTransformer::IsBlueprintActorWithLogic(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363564)

<a id="sym-1393063"></a>

## UWorldPartitionRuntimeCellTransformerISM::Transform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 17 · prototype

```
void UWorldPartitionRuntimeCellTransformerISM::Transform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363567)

<a id="sym-1393064"></a>

## UWorldPartitionRuntimeCellTransformerISM::IsActorTransformable

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 21 · function

```
bool UWorldPartitionRuntimeCellTransformerISM::IsActorTransformable(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1393065"></a>

## UWorldPartitionRuntimeCellTransformerISM::IsComponentTransformable

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 23 · function

```
bool UWorldPartitionRuntimeCellTransformerISM::IsComponentTransformable(UActorComponent * InComponent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1393066"></a>

## UWorldPartitionRuntimeCellTransformerISM::CanIgnoreComponent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 25 · prototype

```
bool UWorldPartitionRuntimeCellTransformerISM::CanIgnoreComponent(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363571)

<a id="sym-1393067"></a>

## UWorldPartitionRuntimeCellTransformerISM::CanAutoInstanceActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 26 · prototype

```
bool UWorldPartitionRuntimeCellTransformerISM::CanAutoInstanceActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363570)

<a id="sym-1393068"></a>

## UWorldPartitionRuntimeCellTransformerISM::CanRemoveActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerISM.h, строка 27 · prototype

```
bool UWorldPartitionRuntimeCellTransformerISM::CanRemoveActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363572)

<a id="sym-1393069"></a>

## UWorldPartitionRuntimeCellTransformerLog::PreTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerLog.h, строка 15 · prototype

```
void UWorldPartitionRuntimeCellTransformerLog::PreTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363575)

<a id="sym-1393070"></a>

## UWorldPartitionRuntimeCellTransformerLog::PostTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerLog.h, строка 16 · prototype

```
void UWorldPartitionRuntimeCellTransformerLog::PostTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363576)

<a id="sym-1393071"></a>

## UWorldPartitionRuntimeCellTransformerLog::GatherLevelContentStats

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerLog.h, строка 19 · prototype

```
void UWorldPartitionRuntimeCellTransformerLog::GatherLevelContentStats(ULevel * InLevel,TMap<UClass *,int32> & OutClassNumInstances)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363577)

<a id="sym-1393072"></a>

## UWorldPartitionRuntimeCellTransformerLog::DumpLevelContentStats

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCellTransformerLog.h, строка 20 · prototype

```
void UWorldPartitionRuntimeCellTransformerLog::DumpLevelContentStats(ULevel * InLevel,const TMap<UClass *,int32> & InClassNumInstances)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363578)

<a id="sym-1393073"></a>

## FWorldPartitionRuntimeContainerInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 16 · function

```
FWorldPartitionRuntimeContainerInstance::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 16–19

```
19 Пустое тело функции.
```

<a id="sym-1393074"></a>

## FWorldPartitionRuntimeContainerInstance::FWorldPartitionRuntimeContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 21 · function

```
FWorldPartitionRuntimeContainerInstance::FWorldPartitionRuntimeContainerInstance(const FGuid & InActorGuid,FName InContainerPackage)
```

AST · строки 21–23

```
22 Инициализирует — : ActorGuid(InActorGuid), ContainerPackage(InContainerPackage)
23 Пустое тело функции.
```

<a id="sym-1393075"></a>

## FWorldPartitionRuntimeContainer::AddContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 41 · function

```
void FWorldPartitionRuntimeContainer::AddContainerInstance(FName InActorName,const FWorldPartitionRuntimeContainerInstance & InContainerInstance)
```

AST · строки 41–45

```
43 Вызывает check(!ContainerInstances.Contains(InActorName))
44 Вызывает ContainerInstances.Add(InActorName, InContainerInstance)
```

<a id="sym-1393076"></a>

## FWorldPartitionRuntimeContainer::GetAllocatedSize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 47 · prototype

```
SIZE_T FWorldPartitionRuntimeContainer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363580)

<a id="sym-1393077"></a>

## FWorldPartitionRuntimeContainerResolver::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 68 · function

```
bool FWorldPartitionRuntimeContainerResolver::IsValid() const
```

AST · строки 68–68

```
68 Возвращает !MainContainerPackage.IsNone()
```

<a id="sym-1393078"></a>

## FWorldPartitionRuntimeContainerResolver::ResolveContainerPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 69 · prototype

```
bool FWorldPartitionRuntimeContainerResolver::ResolveContainerPath(const FString & InSubObjectString,FString & OutSubObjectString) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363579)

<a id="sym-1393079"></a>

## FWorldPartitionRuntimeContainerResolver::GetAllocatedSize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 70 · prototype

```
SIZE_T FWorldPartitionRuntimeContainerResolver::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363581)

<a id="sym-1393080"></a>

## FWorldPartitionRuntimeContainerResolver::SetMainContainerPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 73 · function

```
void FWorldPartitionRuntimeContainerResolver::SetMainContainerPackage(FName InContainerPackage)
```

AST · строки 73–77

```
75 Вызывает check(MainContainerPackage.IsNone())
76 Записывает в MainContainerPackage значение InContainerPackage
```

<a id="sym-1393081"></a>

## FWorldPartitionRuntimeContainerResolver::AddContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 79 · function

```
FWorldPartitionRuntimeContainer & FWorldPartitionRuntimeContainerResolver::AddContainer(FName InContainerPackage)
```

Границы Ctags · строки 79–83

```
81 Вызывает check(!Containers.Contains(InContainerPackage))
82 Возвращает Containers.Add(InContainerPackage)
```

<a id="sym-1393082"></a>

## FWorldPartitionRuntimeContainerResolver::ContainsContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 85 · function

```
bool FWorldPartitionRuntimeContainerResolver::ContainsContainer(FName InContainerPackage)
```

Возвращает результат Containers.Contains с аргументами InContainerPackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Containers.Contains(InContainerPackage)
```

<a id="sym-1393083"></a>

## FWorldPartitionRuntimeContainerResolver::BuildContainerIDToEditorPathMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 90 · prototype

```
void FWorldPartitionRuntimeContainerResolver::BuildContainerIDToEditorPathMap()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363582)

<a id="sym-1393084"></a>

## FWorldPartitionRuntimeContainerResolver::FindContainerEditorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeContainerResolving.h, строка 91 · function

```
const FString * FWorldPartitionRuntimeContainerResolver::FindContainerEditorPath(const FActorContainerID & InContainerID) const
```

Возвращает результат ContainerIDToEditorPath.Find с аргументами InContainerID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает ContainerIDToEditorPath.Find(InContainerID)
```

<a id="sym-1393085"></a>

## EnumToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 46 · prototype

```
const TCHAR * EnumToString(EWorldPartitionStreamingPerformance InState)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363584)

<a id="sym-1393086"></a>

## URuntimeHashExternalStreamingObjectBase::GetWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 69 · function

```
class:UWorld * URuntimeHashExternalStreamingObjectBase::GetWorld() const
```

Возвращает результат GetOwningWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает GetOwningWorld()
```

<a id="sym-1393087"></a>

## URuntimeHashExternalStreamingObjectBase::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 71 · prototype

```
void URuntimeHashExternalStreamingObjectBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363585)

<a id="sym-1393088"></a>

## URuntimeHashExternalStreamingObjectBase::GetOwningWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 75 · prototype

```
UWorld * URuntimeHashExternalStreamingObjectBase::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363589)

<a id="sym-1393089"></a>

## URuntimeHashExternalStreamingObjectBase::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 76 · function

```
UWorld * URuntimeHashExternalStreamingObjectBase::GetOuterWorld() const
```

Возвращает результат OuterWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает OuterWorld.Get()
```

<a id="sym-1393090"></a>

## URuntimeHashExternalStreamingObjectBase::ForEachStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 78 · prototype

```
void URuntimeHashExternalStreamingObjectBase::ForEachStreamingCells(TFunctionRef<void (UWorldPartitionRuntimeCell &)> Func)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363586)

<a id="sym-1393091"></a>

## URuntimeHashExternalStreamingObjectBase::OnStreamingObjectLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 80 · prototype

```
void URuntimeHashExternalStreamingObjectBase::OnStreamingObjectLoaded(UWorld * InjectedWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363590)

<a id="sym-1393092"></a>

## URuntimeHashExternalStreamingObjectBase::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 83 · prototype

```
TSet<TObjectPtr<UDataLayerInstance>> & URuntimeHashExternalStreamingObjectBase::GetDataLayerInstances()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363587)

Комментарий исходника

```
~Being IDataLayerInstanceProvider
```

<a id="sym-1393093"></a>

## URuntimeHashExternalStreamingObjectBase::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 84 · function

```
const TSet<TObjectPtr<UDataLayerInstance>> & URuntimeHashExternalStreamingObjectBase::GetDataLayerInstances() const
```

Границы Ctags · строки 84–84

```
84 Возвращает const_cast<URuntimeHashExternalStreamingObjectBase*>(this)->GetDataLayerInstances()
```

<a id="sym-1393094"></a>

## URuntimeHashExternalStreamingObjectBase::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 85 · function

```
const UExternalDataLayerInstance * URuntimeHashExternalStreamingObjectBase::GetRootExternalDataLayerInstance() const
```

AST · строки 85–85

```
85 Возвращает RootExternalDataLayerInstance
```

<a id="sym-1393095"></a>

## URuntimeHashExternalStreamingObjectBase::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 87 · function

```
UExternalDataLayerInstance * URuntimeHashExternalStreamingObjectBase::GetRootExternalDataLayerInstance()
```

AST · строки 87–87

```
87 Возвращает const_cast<UExternalDataLayerInstance*>(RootExternalDataLayerInstance.Get())
```

<a id="sym-1393096"></a>

## URuntimeHashExternalStreamingObjectBase::GetLevelMountPointContextObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 88 · prototype

```
const UObject * URuntimeHashExternalStreamingObjectBase::GetLevelMountPointContextObject() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363588)

<a id="sym-1393097"></a>

## URuntimeHashExternalStreamingObjectBase::IsLevelPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 92 · function

```
bool URuntimeHashExternalStreamingObjectBase::IsLevelPackage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1393098"></a>

## URuntimeHashExternalStreamingObjectBase::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 93 · function

```
const UExternalDataLayerAsset * URuntimeHashExternalStreamingObjectBase::GetExternalDataLayerAsset() const
```

AST · строки 93–93

```
93 Возвращает ExternalDataLayerAsset
```

<a id="sym-1393099"></a>

## URuntimeHashExternalStreamingObjectBase::GetPackageNameToCreate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 94 · prototype

```
FString URuntimeHashExternalStreamingObjectBase::GetPackageNameToCreate() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363593)

<a id="sym-1393100"></a>

## URuntimeHashExternalStreamingObjectBase::OnPrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 95 · function

```
bool URuntimeHashExternalStreamingObjectBase::OnPrepareGeneratorPackageForCook(TArray<UPackage * > & OutModifiedPackages)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1393101"></a>

## URuntimeHashExternalStreamingObjectBase::OnPopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 96 · prototype

```
bool URuntimeHashExternalStreamingObjectBase::OnPopulateGeneratorPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363598)

<a id="sym-1393102"></a>

## URuntimeHashExternalStreamingObjectBase::OnPopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 97 · prototype

```
bool URuntimeHashExternalStreamingObjectBase::OnPopulateGeneratedPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363599)

<a id="sym-1393103"></a>

## URuntimeHashExternalStreamingObjectBase::GetGenerationHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 98 · prototype

```
FWorldPartitionPackageHash URuntimeHashExternalStreamingObjectBase::GetGenerationHash() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363641)

<a id="sym-1393104"></a>

## URuntimeHashExternalStreamingObjectBase::GetCookedExternalStreamingObjectName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 101 · function

```
const TCHAR * URuntimeHashExternalStreamingObjectBase::GetCookedExternalStreamingObjectName()
```

Возвращает результат TEXT с аргументами "RuntimeHashExternalStreamingObjectBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает TEXT("RuntimeHashExternalStreamingObjectBase")
```

<a id="sym-1393105"></a>

## URuntimeHashExternalStreamingObjectBase::GetPackagePathToCreate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 102 · prototype

```
const FString & URuntimeHashExternalStreamingObjectBase::GetPackagePathToCreate() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363595)

<a id="sym-1393106"></a>

## URuntimeHashExternalStreamingObjectBase::SetPackagePathToCreate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 103 · prototype

```
void URuntimeHashExternalStreamingObjectBase::SetPackagePathToCreate(const FString & InPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363594)

<a id="sym-1393107"></a>

## URuntimeHashExternalStreamingObjectBase::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 106 · prototype

```
void URuntimeHashExternalStreamingObjectBase::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363600)

<a id="sym-1393108"></a>

## URuntimeHashExternalStreamingObjectBase::GetCellForCookPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 107 · prototype

```
UWorldPartitionRuntimeCell * URuntimeHashExternalStreamingObjectBase::GetCellForCookPackage(const FString & InCookPackageName) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363592)

<a id="sym-1393109"></a>

## URuntimeHashExternalStreamingObjectBase::PrepareForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 108 · prototype

```
bool URuntimeHashExternalStreamingObjectBase::PrepareForCook(const IWorldPartitionCookPackageContext & InCookContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363596)

<a id="sym-1393110"></a>

## FWorldPartitionQueryCache::AddCellInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 156 · prototype

```
void FWorldPartitionQueryCache::AddCellInfo(const UWorldPartitionRuntimeCell * Cell,const FSphericalSector & SourceShape)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363632)

<a id="sym-1393111"></a>

## FWorldPartitionQueryCache::GetCellMinSquareDist

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 157 · prototype

```
double FWorldPartitionQueryCache::GetCellMinSquareDist(const UWorldPartitionRuntimeCell * Cell) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363633)

<a id="sym-1393112"></a>

## FWorldPartitionStreamingContext::Create

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 166 · prototype

```
FWorldPartitionStreamingContext FWorldPartitionStreamingContext::Create(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363634)

<a id="sym-1393113"></a>

## FWorldPartitionStreamingContext::FWorldPartitionStreamingContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 167 · prototype

```
FWorldPartitionStreamingContext::FWorldPartitionStreamingContext()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363635)

<a id="sym-1393114"></a>

## FWorldPartitionStreamingContext::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 168 · function

```
bool FWorldPartitionStreamingContext::IsValid() const
```

AST · строки 168–168

```
168 Возвращает bIsValid
```

<a id="sym-1393115"></a>

## FWorldPartitionStreamingContext::GetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 169 · prototype

```
EDataLayerRuntimeState FWorldPartitionStreamingContext::GetDataLayerEffectiveRuntimeState(FName DataLayerName) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363639)

<a id="sym-1393116"></a>

## FWorldPartitionStreamingContext::GetDynamicLoadingRangeScales

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 171 · function

```
const FDynamicLoadingRangeScales & FWorldPartitionStreamingContext::GetDynamicLoadingRangeScales() const
```

Границы Ctags · строки 171–171

```
171 Возвращает DynamicLoadingRangeScales
```

<a id="sym-1393117"></a>

## FWorldPartitionStreamingContext::FWorldPartitionStreamingContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 175 · prototype

```
FWorldPartitionStreamingContext::FWorldPartitionStreamingContext(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363637)

<a id="sym-1393118"></a>

## FWorldPartitionStreamingContext::FWorldPartitionStreamingContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 176 · prototype

```
FWorldPartitionStreamingContext::FWorldPartitionStreamingContext(EWorldPartitionDataLayersLogicOperator InDataLayersLogicOperator,const FWorldDataLayersEffectiveStates & InDataLayerEffectiveStates,int32 InUpdateStreamingStateEpoch,const FDynamicLoadingRangeScales & InDynamicLoadingRangeScales={} )
```

[Разбор связанной реализации](symbols-1364.md#sym-1363638)

<a id="sym-1393119"></a>

## FWorldPartitionStreamingContext::GetResolvingDataLayersRuntimeStateEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 182 · function

```
int32 FWorldPartitionStreamingContext::GetResolvingDataLayersRuntimeStateEpoch() const
```

AST · строки 182–182

```
182 Вызывает check(IsValid())
182 Возвращает DataLayerEffectiveStates->GetUpdateEpoch()
```

<a id="sym-1393120"></a>

## FWorldPartitionStreamingContext::GetUpdateStreamingStateEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 183 · function

```
int32 FWorldPartitionStreamingContext::GetUpdateStreamingStateEpoch() const
```

AST · строки 183–183

```
183 Вызывает check(IsValid())
183 Возвращает UpdateStreamingStateEpoch
```

<a id="sym-1393121"></a>

## FWorldPartitionStreamingContext::ResolveDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 184 · prototype

```
EDataLayerRuntimeState FWorldPartitionStreamingContext::ResolveDataLayerRuntimeState(const FDataLayerInstanceNames & InDataLayerNames) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363640)

<a id="sym-1393122"></a>

## UWorldPartitionRuntimeHash::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 218 · function

```
void UWorldPartitionRuntimeHash::SetDefaultValues()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1393123"></a>

## UWorldPartitionRuntimeHash::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 219 · function

```
bool UWorldPartitionRuntimeHash::SupportsHLODs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-1393124"></a>

## UWorldPartitionRuntimeHash::GetAlwaysLoadedCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 220 · prototype

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartitionRuntimeHash::GetAlwaysLoadedCells() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363616)

<a id="sym-1393125"></a>

## UWorldPartitionRuntimeHash::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 221 · prototype

```
bool UWorldPartitionRuntimeHash::GenerateStreaming(class UWorldPartitionStreamingPolicy * StreamingPolicy,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FString> * OutPackagesToGenerate)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363608)

<a id="sym-1393126"></a>

## UWorldPartitionRuntimeHash::SetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 222 · function

```
bool UWorldPartitionRuntimeHash::SetupHLODActors(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–222

```
222 Возвращает false
```

<a id="sym-1393127"></a>

## UWorldPartitionRuntimeHash::GetDefaultGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 223 · function

```
FName UWorldPartitionRuntimeHash::GetDefaultGrid() const
```

AST · строки 223–223

```
223 Возвращает NAME_None
```

<a id="sym-1393128"></a>

## UWorldPartitionRuntimeHash::IsValidGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 224 · function

```
bool UWorldPartitionRuntimeHash::IsValidGrid(FName GridName,const UClass * ActorClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–224

```
224 Возвращает false
```

<a id="sym-1393129"></a>

## UWorldPartitionRuntimeHash::IsValidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 225 · function

```
bool UWorldPartitionRuntimeHash::IsValidHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–225

```
225 Возвращает false
```

<a id="sym-1393130"></a>

## UWorldPartitionRuntimeHash::GetFixedGridInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 226 · function

```
TOptional<FFixedGridInfo> UWorldPartitionRuntimeHash::GetFixedGridInfo(FName InGridName) const
```

AST · строки 226–226

```
226 Возвращает {}
```

<a id="sym-1393131"></a>

## UWorldPartitionRuntimeHash::ForEachHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 227 · function

```
void UWorldPartitionRuntimeHash::ForEachHLODLayer(TFunctionRef<bool (FName,FName,int32)> Func) const
```

Границы Ctags · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1393132"></a>

## UWorldPartitionRuntimeHash::ComputeHLODHierarchyDepth

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 228 · function

```
int32 UWorldPartitionRuntimeHash::ComputeHLODHierarchyDepth() const
```

AST · строки 228–228

```
228 Возвращает 0
```

<a id="sym-1393133"></a>

## UWorldPartitionRuntimeHash::ResolveRuntimeGridNameForHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 229 · function

```
FName UWorldPartitionRuntimeHash::ResolveRuntimeGridNameForHLODLayer(FName RuntimeGrid,const FSoftObjectPath & HLODLayerPath) const
```

AST · строки 229–229

```
229 Возвращает NAME_None
```

<a id="sym-1393134"></a>

## UWorldPartitionRuntimeHash::CopyGridSetupFrom

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 230 · function

```
bool UWorldPartitionRuntimeHash::CopyGridSetupFrom(const UWorldPartitionRuntimeHash * Other)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1393135"></a>

## UWorldPartitionRuntimeHash::DrawPreview

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 231 · function

```
void UWorldPartitionRuntimeHash::DrawPreview() const
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1393136"></a>

## UWorldPartitionRuntimeHash::HasStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 233 · function

```
bool UWorldPartitionRuntimeHash::HasStreamingContent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-1393137"></a>

## UWorldPartitionRuntimeHash::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 234 · prototype

```
URuntimeHashExternalStreamingObjectBase * UWorldPartitionRuntimeHash::StoreStreamingContentToExternalStreamingObject()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363614)

<a id="sym-1393138"></a>

## UWorldPartitionRuntimeHash::FlushStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 236 · prototype

```
void UWorldPartitionRuntimeHash::FlushStreamingContent()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363609)

<a id="sym-1393139"></a>

## UWorldPartitionRuntimeHash::GetExternalStreamingObjectClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 237 · prototype

```
TSubclassOf<URuntimeHashExternalStreamingObjectBase> UWorldPartitionRuntimeHash::GetExternalStreamingObjectClass() const
```

Явное объявление · строки 237–237

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1393140"></a>

## UWorldPartitionRuntimeHash::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 238 · prototype

```
void UWorldPartitionRuntimeHash::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363618)

<a id="sym-1393141"></a>

## UWorldPartitionRuntimeHash::OnBeginPlay

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 241 · function

```
void UWorldPartitionRuntimeHash::OnBeginPlay()
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1393142"></a>

## UWorldPartitionRuntimeHash::PrepareEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 245 · prototype

```
void UWorldPartitionRuntimeHash::PrepareEditorGameWorld()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363606)

Комментарий исходника

```
PIE/Game methods
```

<a id="sym-1393143"></a>

## UWorldPartitionRuntimeHash::ShutdownEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 246 · prototype

```
void UWorldPartitionRuntimeHash::ShutdownEditorGameWorld()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363607)

<a id="sym-1393144"></a>

## UWorldPartitionRuntimeHash::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 249 · prototype

```
void UWorldPartitionRuntimeHash::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * OutExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363615)

<a id="sym-1393145"></a>

## UWorldPartitionRuntimeHash::PopulateCellActorInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 250 · prototype

```
bool UWorldPartitionRuntimeHash::PopulateCellActorInstances(const TArray<const IStreamingGenerationContext::FActorSetInstance * > & ActorSetInstances,bool bIsMainWorldPartition,bool bIsCellAlwaysLoaded,TArray<IStreamingGenerationContext::FActorInstance> & OutCellActorInstances)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363610)

<a id="sym-1393146"></a>

## UWorldPartitionRuntimeHash::PopulateRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 251 · prototype

```
void UWorldPartitionRuntimeHash::PopulateRuntimeCell(UWorldPartitionRuntimeCell * RuntimeCell,const TArray<IStreamingGenerationContext::FActorInstance> & ActorInstances,TArray<FString> * OutPackagesToGenerate)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363612)

<a id="sym-1393147"></a>

## UWorldPartitionRuntimeHash::FStreamingSourceCells::AddCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 258 · prototype

```
void UWorldPartitionRuntimeHash::FStreamingSourceCells::AddCell(const UWorldPartitionRuntimeCell * Cell,const FWorldPartitionStreamingSource & Source,const FSphericalSector & SourceShape,const FWorldPartitionStreamingContext & Context)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363631)

<a id="sym-1393148"></a>

## UWorldPartitionRuntimeHash::FStreamingSourceCells::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 259 · function

```
void UWorldPartitionRuntimeHash::FStreamingSourceCells::Reset()
```

Передаёт управление Cells.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает Cells.Reset()
```

<a id="sym-1393149"></a>

## UWorldPartitionRuntimeHash::FStreamingSourceCells::Num

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 260 · function

```
int32 UWorldPartitionRuntimeHash::FStreamingSourceCells::Num() const
```

Возвращает результат Cells.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает Cells.Num()
```

<a id="sym-1393150"></a>

## UWorldPartitionRuntimeHash::FStreamingSourceCells::GetCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 261 · function

```
TSet<const UWorldPartitionRuntimeCell * > & UWorldPartitionRuntimeHash::FStreamingSourceCells::GetCells()
```

Границы Ctags · строки 261–261

```
261 Возвращает Cells
```

<a id="sym-1393151"></a>

## UWorldPartitionRuntimeHash::ForEachStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 268 · function

```
void UWorldPartitionRuntimeHash::ForEachStreamingCells(TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func) const
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1393152"></a>

## UWorldPartitionRuntimeHash::ForEachStreamingCellsQuery

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 269 · function

```
void UWorldPartitionRuntimeHash::ForEachStreamingCellsQuery(const FWorldPartitionStreamingQuerySource & QuerySource,TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func,FWorldPartitionQueryCache * QueryCache=nullptr) const
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1393153"></a>

## UWorldPartitionRuntimeHash::ForEachStreamingCellsSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 270 · function

```
void UWorldPartitionRuntimeHash::ForEachStreamingCellsSources(const TArray<FWorldPartitionStreamingSource> & Sources,TFunctionRef<bool (const UWorldPartitionRuntimeCell *,EStreamingSourceTargetState)> Func,const FWorldPartitionStreamingContext & Context=FWorldPartitionStreamingContext ()) const
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1393154"></a>

## UWorldPartitionRuntimeHash::ComputeUpdateStreamingHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 272 · function

```
uint32 UWorldPartitionRuntimeHash::ComputeUpdateStreamingHash() const
```

AST · строки 272–272

```
272 Возвращает 0
```

<a id="sym-1393155"></a>

## UWorldPartitionRuntimeHash::IsCellRelevantFor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 274 · prototype

```
bool UWorldPartitionRuntimeHash::IsCellRelevantFor(bool bClientOnlyVisible) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363622)

<a id="sym-1393156"></a>

## UWorldPartitionRuntimeHash::GetStreamingPerformance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 276 · prototype

```
EWorldPartitionStreamingPerformance UWorldPartitionRuntimeHash::GetStreamingPerformance(const TSet<const UWorldPartitionRuntimeCell * > & CellsToActivate,bool & bOutShouldBlock) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363623)

<a id="sym-1393157"></a>

## UWorldPartitionRuntimeHash::IsExternalStreamingObjectInjected

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 278 · prototype

```
bool UWorldPartitionRuntimeHash::IsExternalStreamingObjectInjected(URuntimeHashExternalStreamingObjectBase * InExternalStreamingObject) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363624)

<a id="sym-1393158"></a>

## UWorldPartitionRuntimeHash::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 279 · prototype

```
bool UWorldPartitionRuntimeHash::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363625)

<a id="sym-1393159"></a>

## UWorldPartitionRuntimeHash::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 280 · prototype

```
bool UWorldPartitionRuntimeHash::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363626)

<a id="sym-1393160"></a>

## UWorldPartitionRuntimeHash::Draw2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 282 · function

```
bool UWorldPartitionRuntimeHash::Draw2D(FWorldPartitionDraw2DContext & DrawContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–282

```
282 Возвращает false
```

<a id="sym-1393161"></a>

## UWorldPartitionRuntimeHash::Draw3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 283 · function

```
void UWorldPartitionRuntimeHash::Draw3D(const TArray<FWorldPartitionStreamingSource> & Sources) const
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1393162"></a>

## UWorldPartitionRuntimeHash::ContainsRuntimeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 284 · function

```
bool UWorldPartitionRuntimeHash::ContainsRuntimeHash(const FString & Name) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–284

```
284 Возвращает false
```

<a id="sym-1393163"></a>

## UWorldPartitionRuntimeHash::IsStreaming3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 285 · function

```
bool UWorldPartitionRuntimeHash::IsStreaming3D() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–285

```
285 Возвращает true
```

<a id="sym-1393164"></a>

## UWorldPartitionRuntimeHash::GetShouldMergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 286 · function

```
bool UWorldPartitionRuntimeHash::GetShouldMergeStreamingSourceInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–286

```
286 Возвращает false
```

<a id="sym-1393165"></a>

## UWorldPartitionRuntimeHash::GetStandaloneHLODActorSourceCellOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 287 · function

```
const FGuid * UWorldPartitionRuntimeHash::GetStandaloneHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 287–287

```
287 Возвращает nullptr
```

<a id="sym-1393166"></a>

## UWorldPartitionRuntimeHash::GetCustomHLODActorSourceCellOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 288 · function

```
const FGuid * UWorldPartitionRuntimeHash::GetCustomHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 288–288

```
288 Возвращает nullptr
```

<a id="sym-1393167"></a>

## UWorldPartitionRuntimeHash::CreateExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 290 · prototype

```
URuntimeHashExternalStreamingObjectBase * UWorldPartitionRuntimeHash::CreateExternalStreamingObject(TSubclassOf<URuntimeHashExternalStreamingObjectBase> InClass,UObject * InOuter,UWorld * InOuterWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363605)

<a id="sym-1393168"></a>

## UWorldPartitionRuntimeHash::CreateRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 291 · prototype

```
UWorldPartitionRuntimeCell * UWorldPartitionRuntimeHash::CreateRuntimeCell(UClass * CellClass,UClass * CellDataClass,const FString & CellName,const FString & CellInstanceSuffix,UObject * InOuter=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363602)

<a id="sym-1393169"></a>

## UWorldPartitionRuntimeHash::GetStreamingPerformanceForCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 294 · prototype

```
EWorldPartitionStreamingPerformance UWorldPartitionRuntimeHash::GetStreamingPerformanceForCell(const UWorldPartitionRuntimeCell * Cell,bool & bOutShouldBlock) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363604)

<a id="sym-1393170"></a>

## UWorldPartitionRuntimeHash::FEditorAlwaysLoadedActor::FEditorAlwaysLoadedActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 299 · function

```
UWorldPartitionRuntimeHash::FEditorAlwaysLoadedActor::FEditorAlwaysLoadedActor(const FWorldPartitionReference & InReference,AActor * InActor)
```

AST · строки 299–302

```
300 Инициализирует — : Reference(InReference) , Actor(InActor)
302 Пустое тело функции.
```

<a id="sym-1393171"></a>

## UWorldPartitionRuntimeHash::ForceExternalActorLevelReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 315 · prototype

```
void UWorldPartitionRuntimeHash::ForceExternalActorLevelReference(bool bForceExternalActorLevelReference)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363619)

<a id="sym-1393172"></a>

## UWorldPartitionRuntimeHash::ResolveBlockOnSlowStreamingForCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 316 · prototype

```
bool UWorldPartitionRuntimeHash::ResolveBlockOnSlowStreamingForCell(bool bInOwnerBlockOnSlowStreaming,bool bInIsHLODCell,const TArray<const UDataLayerInstance * > & InCellDataLayerInstances) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363620)

<a id="sym-1393173"></a>

## UWorldPartitionRuntimeHash::GetDataLayersStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 317 · prototype

```
int32 UWorldPartitionRuntimeHash::GetDataLayersStreamingPriority(const TArray<const UDataLayerInstance * > & InCellDataLayerInstances) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363621)

<a id="sym-1393174"></a>

## UWorldPartitionRuntimeHash::SupportsWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 325 · function

```
bool UWorldPartitionRuntimeHash::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–325

```
325 Возвращает false
```

<a id="sym-1393175"></a>

## UWorldPartitionRuntimeHash::RegisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 326 · function

```
FGuid UWorldPartitionRuntimeHash::RegisterWorldAssetStreaming(const UWorldPartition::FRegisterWorldAssetStreamingParams & InParams)
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает FGuid()
```

<a id="sym-1393176"></a>

## UWorldPartitionRuntimeHash::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 327 · function

```
bool UWorldPartitionRuntimeHash::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 327–327

```
327 Возвращает false
```

<a id="sym-1393177"></a>

## UWorldPartitionRuntimeHash::GetWorldAssetStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 328 · function

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartitionRuntimeHash::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

AST · строки 328–328

```
328 Возвращает {}
```

<a id="sym-1393178"></a>

## UWorldPartitionRuntimeHash::GetCellForCookPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 332 · prototype

```
UWorldPartitionRuntimeCell * UWorldPartitionRuntimeHash::GetCellForCookPackage(const FString & InCookPackageName) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363613)

<a id="sym-1393179"></a>

## UWorldPartitionRuntimeHash::RegisterWorldPartitionRuntimeHashConverter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 339 · prototype

```
void UWorldPartitionRuntimeHash::RegisterWorldPartitionRuntimeHashConverter(const UClass * InSrcClass,const UClass * InDstClass,FRuntimeHashConvertFunc && InConverter)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363627)

<a id="sym-1393180"></a>

## UWorldPartitionRuntimeHash::ConvertWorldPartitionHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 340 · prototype

```
UWorldPartitionRuntimeHash * UWorldPartitionRuntimeHash::ConvertWorldPartitionHash(const UWorldPartitionRuntimeHash * InSrcHash,const UClass * InDstClass)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363628)

<a id="sym-1393181"></a>

## UWorldPartitionRuntimeHash::ExecutePreSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 342 · prototype

```
void UWorldPartitionRuntimeHash::ExecutePreSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363629)

<a id="sym-1393182"></a>

## UWorldPartitionRuntimeHash::ExecutePostSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 343 · prototype

```
void UWorldPartitionRuntimeHash::ExecutePostSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363630)

<a id="sym-1393183"></a>

## UWorldPartitionRuntimeHash::PreSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 344 · function

```
void UWorldPartitionRuntimeHash::PreSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

AST · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-1393184"></a>

## UWorldPartitionRuntimeHash::PostSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeHash.h, строка 345 · function

```
void UWorldPartitionRuntimeHash::PostSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1393185"></a>

## UWorldPartitionRuntimeLevelStreamingCell::Load

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 21 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::Load() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363675)

Комментарий исходника

```
~Begin UWorldPartitionRuntimeCell interface
```

<a id="sym-1393186"></a>

## UWorldPartitionRuntimeLevelStreamingCell::Unload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 22 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::Unload() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363680)

<a id="sym-1393187"></a>

## UWorldPartitionRuntimeLevelStreamingCell::CanUnload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 23 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::CanUnload() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363679)

<a id="sym-1393188"></a>

## UWorldPartitionRuntimeLevelStreamingCell::Activate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 24 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::Activate() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363676)

<a id="sym-1393189"></a>

## UWorldPartitionRuntimeLevelStreamingCell::Deactivate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 25 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::Deactivate() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363681)

<a id="sym-1393190"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 26 · prototype

```
ULevel * UWorldPartitionRuntimeLevelStreamingCell::GetLevel() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363678)

<a id="sym-1393191"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetCurrentState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 27 · prototype

```
EWorldPartitionRuntimeCellState UWorldPartitionRuntimeLevelStreamingCell::GetCurrentState() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363643)

<a id="sym-1393192"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 28 · prototype

```
FLinearColor UWorldPartitionRuntimeLevelStreamingCell::GetDebugColor(EWorldPartitionRuntimeCellVisualizeMode VisualizeMode) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363656)

<a id="sym-1393193"></a>

## UWorldPartitionRuntimeLevelStreamingCell::SetIsAlwaysLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 29 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::SetIsAlwaysLoaded(bool bInIsAlwaysLoaded)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363657)

<a id="sym-1393194"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetStreamingStatus

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 30 · prototype

```
EStreamingStatus UWorldPartitionRuntimeLevelStreamingCell::GetStreamingStatus() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363654)

<a id="sym-1393195"></a>

## UWorldPartitionRuntimeLevelStreamingCell::IsVisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 31 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::IsVisible() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363655)

<a id="sym-1393196"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetLevelPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 35 · prototype

```
FName UWorldPartitionRuntimeLevelStreamingCell::GetLevelPackageName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363648)

Комментарий исходника

```
~Begin IWorldPartitionCell interface
```

<a id="sym-1393197"></a>

## UWorldPartitionRuntimeLevelStreamingCell::SetStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 38 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::SetStreamingPriority(int32 InStreamingPriority) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363677)

<a id="sym-1393198"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetLevelStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 39 · prototype

```
class:UWorldPartitionLevelStreamingDynamic * UWorldPartitionRuntimeLevelStreamingCell::GetLevelStreaming() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363644)

<a id="sym-1393199"></a>

## UWorldPartitionRuntimeLevelStreamingCell::HasActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 41 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::HasActors() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363645)

<a id="sym-1393200"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 42 · prototype

```
TArray<FName> UWorldPartitionRuntimeLevelStreamingCell::GetActors() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363649)

<a id="sym-1393201"></a>

## UWorldPartitionRuntimeLevelStreamingCell::CreateAndSetLevelStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 44 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::CreateAndSetLevelStreaming(const FString & InPackageName,const FSoftObjectPath & InWorldAsset=FSoftObjectPath ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363650)

<a id="sym-1393202"></a>

## UWorldPartitionRuntimeLevelStreamingCell::CreateAndSetLevelStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 45 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::CreateAndSetLevelStreaming(const TSoftObjectPtr<UWorld> & InWorldAsset,const FTransform & InInstanceTransform) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363651)

<a id="sym-1393203"></a>

## UWorldPartitionRuntimeLevelStreamingCell::CreateLevelStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 46 · prototype

```
class:UWorldPartitionLevelStreamingDynamic * UWorldPartitionRuntimeLevelStreamingCell::CreateLevelStreaming(const FString & InPackageName=FString (),const FSoftObjectPath & InWorldAsset=FSoftObjectPath ()) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363652)

<a id="sym-1393204"></a>

## UWorldPartitionRuntimeLevelStreamingCell::AddActorToCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 51 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::AddActorToCell(const FStreamingGenerationActorDescView & ActorDescView)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363658)

Комментарий исходника

```
~Begin UWorldPartitionRuntimeCell interface
```

<a id="sym-1393205"></a>

## UWorldPartitionRuntimeLevelStreamingCell::Fixup

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 52 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::Fixup()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363659)

<a id="sym-1393206"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetActorCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 53 · prototype

```
int32 UWorldPartitionRuntimeLevelStreamingCell::GetActorCount() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363671)

<a id="sym-1393207"></a>

## UWorldPartitionRuntimeLevelStreamingCell::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 54 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363672)

<a id="sym-1393208"></a>

## UWorldPartitionRuntimeLevelStreamingCell::PrepareCellForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 55 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::PrepareCellForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InGeneratedPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363664)

<a id="sym-1393209"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetCookPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 56 · prototype

```
FName UWorldPartitionRuntimeLevelStreamingCell::GetCookPackageName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363646)

<a id="sym-1393210"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnCookEvent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 59 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363668)

<a id="sym-1393211"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetPackageNameToCreate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 62 · prototype

```
FString UWorldPartitionRuntimeLevelStreamingCell::GetPackageNameToCreate() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363661)

Комментарий исходника

```
~Begin IWorldPartitionCookPackageObject interface
```

<a id="sym-1393212"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnPrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 63 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::OnPrepareGeneratorPackageForCook(TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363662)

<a id="sym-1393213"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnPopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 64 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::OnPopulateGeneratorPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363665)

<a id="sym-1393214"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnPopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 65 · prototype

```
bool UWorldPartitionRuntimeLevelStreamingCell::OnPopulateGeneratedPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363669)

<a id="sym-1393215"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetGenerationHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 66 · prototype

```
FWorldPartitionPackageHash UWorldPartitionRuntimeLevelStreamingCell::GetGenerationHash() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363660)

<a id="sym-1393216"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetActorPackageNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 70 · prototype

```
TSet<FName> UWorldPartitionRuntimeLevelStreamingCell::GetActorPackageNames() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363647)

Комментарий исходника

```
~Begin IWorldPartitionCell Interface
```

<a id="sym-1393217"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetPackages

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 73 · function

```
const TArray<FWorldPartitionRuntimeCellObjectMapping> & UWorldPartitionRuntimeLevelStreamingCell::GetPackages() const
```

Границы Ctags · строки 73–73

```
73 Возвращает Packages
```

<a id="sym-1393218"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnCellShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 78 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::OnCellShown() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363683)

Комментарий исходника

```
Called when cell is shown
```

<a id="sym-1393219"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnCellHidden

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 80 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::OnCellHidden() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363685)

Комментарий исходника

```
Called when cell is hidden
```

<a id="sym-1393220"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnLevelShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 84 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::OnLevelShown()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363682)

<a id="sym-1393221"></a>

## UWorldPartitionRuntimeLevelStreamingCell::OnLevelHidden

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 87 · prototype

```
void UWorldPartitionRuntimeLevelStreamingCell::OnLevelHidden()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363684)

<a id="sym-1393222"></a>

## UWorldPartitionRuntimeLevelStreamingCell::GetOrCreateLevelStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeLevelStreamingCell.h, строка 89 · prototype

```
class:UWorldPartitionLevelStreamingDynamic * UWorldPartitionRuntimeLevelStreamingCell::GetOrCreateLevelStreaming() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363674)

<a id="sym-1393223"></a>

## FSpatialHashSettings::FSpatialHashSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 40 · function

```
GENERATED_USTRUCT_BODY () FSpatialHashSettings::FSpatialHashSettings()
```

AST · строки 40–47

```
41 Инициализирует — : bUseAlignedGridLevels(true) , bSnapNonAlignedGridLevelsToLowerLevels(true) #if WITH_EDITORONLY_DATA , bPlaceSmallActorsUsingLocation(false) , bPlacePartitionActorsUsingLocation(true)
47 Пустое тело функции.
```

<a id="sym-1393224"></a>

## FSpatialHashSettings::UpdateSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 52 · prototype

```
void FSpatialHashSettings::UpdateSettings(const UWorldPartitionRuntimeSpatialHash & RuntimeSpatialHash)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363753)

<a id="sym-1393225"></a>

## FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 74 · prototype

```
GENERATED_USTRUCT_BODY () FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393226"></a>

## FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 77 · prototype

```
FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell(const FSpatialHashStreamingGridLayerCell & Other)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1393227"></a>

## FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 78 · prototype

```
FSpatialHashStreamingGridLayerCell::FSpatialHashStreamingGridLayerCell(FSpatialHashStreamingGridLayerCell && Other)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393228"></a>

## FSpatialHashStreamingGridLayerCell::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 81 · prototype

```
FSpatialHashStreamingGridLayerCell & FSpatialHashStreamingGridLayerCell::operator =(const FSpatialHashStreamingGridLayerCell & Other)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1393229"></a>

## FSpatialHashStreamingGridLayerCell::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 82 · prototype

```
FSpatialHashStreamingGridLayerCell & FSpatialHashStreamingGridLayerCell::operator =(FSpatialHashStreamingGridLayerCell && Other)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1393230"></a>

## FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 99 · prototype

```
GENERATED_USTRUCT_BODY () FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393231"></a>

## FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 102 · prototype

```
FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel(const FSpatialHashStreamingGridLevel & Other)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1393232"></a>

## FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 103 · prototype

```
FSpatialHashStreamingGridLevel::FSpatialHashStreamingGridLevel(FSpatialHashStreamingGridLevel && Other)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393233"></a>

## FSpatialHashStreamingGridLevel::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 106 · prototype

```
FSpatialHashStreamingGridLevel & FSpatialHashStreamingGridLevel::operator =(const FSpatialHashStreamingGridLevel & Other)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1393234"></a>

## FSpatialHashStreamingGridLevel::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 107 · prototype

```
FSpatialHashStreamingGridLevel & FSpatialHashStreamingGridLevel::operator =(FSpatialHashStreamingGridLevel && Other)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1393235"></a>

## FSpatialHashStreamingGrid::FSpatialHashStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 135 · prototype

```
GENERATED_USTRUCT_BODY () FSpatialHashStreamingGrid::FSpatialHashStreamingGrid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1393236"></a>

## FSpatialHashStreamingGrid::~FSpatialHashStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 136 · prototype

```
FSpatialHashStreamingGrid::~FSpatialHashStreamingGrid()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363688)

<a id="sym-1393237"></a>

## FSpatialHashStreamingGrid::FSpatialHashStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 139 · prototype

```
FSpatialHashStreamingGrid::FSpatialHashStreamingGrid(const FSpatialHashStreamingGrid & Other)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1393238"></a>

## FSpatialHashStreamingGrid::FSpatialHashStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 140 · prototype

```
FSpatialHashStreamingGrid::FSpatialHashStreamingGrid(FSpatialHashStreamingGrid && Other)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393239"></a>

## FSpatialHashStreamingGrid::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 143 · prototype

```
FSpatialHashStreamingGrid & FSpatialHashStreamingGrid::operator =(const FSpatialHashStreamingGrid & Other)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1393240"></a>

## FSpatialHashStreamingGrid::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 144 · prototype

```
FSpatialHashStreamingGrid & FSpatialHashStreamingGrid::operator =(FSpatialHashStreamingGrid && Other)
```

Явное объявление · строки 144–144

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1393241"></a>

## FSpatialHashStreamingGrid::InjectExternalStreamingObjectGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 179 · prototype

```
void FSpatialHashStreamingGrid::InjectExternalStreamingObjectGrid(const FSpatialHashStreamingGrid & InExternalObjectStreamingGrid) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363712)

<a id="sym-1393242"></a>

## FSpatialHashStreamingGrid::RemoveExternalStreamingObjectGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 180 · prototype

```
void FSpatialHashStreamingGrid::RemoveExternalStreamingObjectGrid(const FSpatialHashStreamingGrid & InExternalObjectStreamingGrid) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363713)

<a id="sym-1393243"></a>

## FSpatialHashStreamingGrid::InsertGridCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 182 · prototype

```
bool FSpatialHashStreamingGrid::InsertGridCell(UWorldPartitionRuntimeCell * InGridCell,const FGridCellCoord & InGridCellCoords)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363711)

<a id="sym-1393244"></a>

## FSpatialHashStreamingGrid::GetCellSize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 185 · prototype

```
int64 FSpatialHashStreamingGrid::GetCellSize(int32 Level) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363693)

Комментарий исходника

```
Used by PIE/Game
```

<a id="sym-1393245"></a>

## FSpatialHashStreamingGrid::GetCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 186 · prototype

```
void FSpatialHashStreamingGrid::GetCells(const FWorldPartitionStreamingQuerySource & QuerySource,TSet<const UWorldPartitionRuntimeCell * > & OutCells,bool bEnableZCulling,FWorldPartitionQueryCache * QueryCache=nullptr,bool bQueryNonSpatialCells=true) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363696)

<a id="sym-1393246"></a>

## FSpatialHashStreamingGrid::GetCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 187 · prototype

```
void FSpatialHashStreamingGrid::GetCells(const TArray<FWorldPartitionStreamingSource> & Sources,UWorldPartitionRuntimeHash::FStreamingSourceCells & OutActivateCells,UWorldPartitionRuntimeHash::FStreamingSourceCells & OutLoadCells,bool bEnableZCulling,const FWorldPartitionStreamingContext & Context,float LoadingRangeScale=1.f) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363703)

<a id="sym-1393247"></a>

## FSpatialHashStreamingGrid::GetNonSpatiallyLoadedCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 188 · prototype

```
void FSpatialHashStreamingGrid::GetNonSpatiallyLoadedCells(TSet<const UWorldPartitionRuntimeCell * > & OutActivateCells,TSet<const UWorldPartitionRuntimeCell * > & OutLoadCells,const FWorldPartitionStreamingContext & Context) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363719)

<a id="sym-1393248"></a>

## FSpatialHashStreamingGrid::Draw2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 189 · prototype

```
void FSpatialHashStreamingGrid::Draw2D(const class UWorldPartitionRuntimeSpatialHash * Owner,const FBox2D & Region2D,const FBox2D & GridScreenBounds,TFunctionRef<FVector2D (const FVector2D &,bool)> WorldToScreen,FWorldPartitionDraw2DContext & DrawContext) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363731)

<a id="sym-1393249"></a>

## FSpatialHashStreamingGrid::Draw3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 190 · prototype

```
void FSpatialHashStreamingGrid::Draw3D(const class UWorldPartitionRuntimeSpatialHash * Owner,const TArray<FWorldPartitionStreamingSource> & Sources,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363726)

<a id="sym-1393250"></a>

## FSpatialHashStreamingGrid::ForEachRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 191 · prototype

```
void FSpatialHashStreamingGrid::ForEachRuntimeCell(TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363717)

<a id="sym-1393251"></a>

## FSpatialHashStreamingGrid::GetGridHelper

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 192 · prototype

```
const FSquare2DGridHelper & FSpatialHashStreamingGrid::GetGridHelper() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363689)

<a id="sym-1393252"></a>

## FSpatialHashStreamingGrid::GetLoadingRange

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 193 · prototype

```
float FSpatialHashStreamingGrid::GetLoadingRange() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363692)

<a id="sym-1393253"></a>

## FSpatialHashStreamingGrid::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 196 · prototype

```
void FSpatialHashStreamingGrid::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363694)

<a id="sym-1393254"></a>

## FSpatialHashStreamingGrid::ForEachRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 200 · prototype

```
void FSpatialHashStreamingGrid::ForEachRuntimeCell(const FGridCellCoord & Coords,TFunctionRef<void (const UWorldPartitionRuntimeCell *)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363715)

<a id="sym-1393255"></a>

## FSpatialHashStreamingGrid::ForEachLayerCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 201 · prototype

```
void FSpatialHashStreamingGrid::ForEachLayerCell(const FGridCellCoord & Coords,TFunctionRef<void (const FSpatialHashStreamingGridLayerCell *)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363714)

<a id="sym-1393256"></a>

## FSpatialHashStreamingGrid::DrawStreamingSource2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 202 · prototype

```
void FSpatialHashStreamingGrid::DrawStreamingSource2D(const FBox2D & GridScreenBounds,const FSphericalSector & Shape,TFunctionRef<FVector2D (const FVector2D &)> WorldToScreen,const FColor & Color,FWorldPartitionDraw2DContext & DrawContext,float LoadingRangeScale=1.f) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363736)

<a id="sym-1393257"></a>

## FSpatialHashStreamingGrid::DrawStreamingSource3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 203 · prototype

```
void FSpatialHashStreamingGrid::DrawStreamingSource3D(UWorld * World,const FSphericalSector & Shape,const FTransform & Transform,const FColor & Color) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363730)

<a id="sym-1393258"></a>

## FSpatialHashStreamingGrid::GetFilteredCellsForDebugDraw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 204 · prototype

```
void FSpatialHashStreamingGrid::GetFilteredCellsForDebugDraw(const FSpatialHashStreamingGridLayerCell * LayerCell,TArray<const UWorldPartitionRuntimeCell * > & FilteredCells) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363721)

<a id="sym-1393259"></a>

## FSpatialHashStreamingGrid::GetStreamingCellVisualizeMode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 205 · prototype

```
EWorldPartitionRuntimeCellVisualizeMode FSpatialHashStreamingGrid::GetStreamingCellVisualizeMode() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363723)

<a id="sym-1393260"></a>

## FSpatialHashRuntimeGrid::FSpatialHashRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 229 · function

```
GENERATED_USTRUCT_BODY () FSpatialHashRuntimeGrid::FSpatialHashRuntimeGrid()
```

Границы Ctags · строки 229–240

```
240 Пустое тело функции.
```

<a id="sym-1393261"></a>

## FSpatialHashRuntimeGrid::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 271 · prototype

```
bool FSpatialHashRuntimeGrid::operator ==(const FSpatialHashRuntimeGrid & Other) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363737)

<a id="sym-1393262"></a>

## FSpatialHashRuntimeGrid::operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 272 · prototype

```
bool FSpatialHashRuntimeGrid::operator !=(const FSpatialHashRuntimeGrid & Other) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363738)

<a id="sym-1393263"></a>

## ASpatialHashRuntimeGridInfo::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 284 · prototype

```
void ASpatialHashRuntimeGridInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363740)

<a id="sym-1393264"></a>

## URuntimeSpatialHashExternalStreamingObject::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 297 · prototype

```
void URuntimeSpatialHashExternalStreamingObject::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363812)

<a id="sym-1393265"></a>

## UWorldPartitionRuntimeSpatialHash::PreSave

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 311 · prototype

```
void UWorldPartitionRuntimeSpatialHash::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363743)

<a id="sym-1393266"></a>

## UWorldPartitionRuntimeSpatialHash::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 313 · prototype

```
void UWorldPartitionRuntimeSpatialHash::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363749)

<a id="sym-1393267"></a>

## UWorldPartitionRuntimeSpatialHash::PostLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 314 · prototype

```
void UWorldPartitionRuntimeSpatialHash::PostLoad()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363750)

<a id="sym-1393268"></a>

## UWorldPartitionRuntimeSpatialHash::PostEditChangeProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 317 · prototype

```
void UWorldPartitionRuntimeSpatialHash::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363751)

<a id="sym-1393269"></a>

## UWorldPartitionRuntimeSpatialHash::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 319 · prototype

```
void UWorldPartitionRuntimeSpatialHash::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363752)

<a id="sym-1393270"></a>

## UWorldPartitionRuntimeSpatialHash::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 320 · function

```
bool UWorldPartitionRuntimeSpatialHash::SupportsHLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–320

```
320 Возвращает true
```

<a id="sym-1393271"></a>

## UWorldPartitionRuntimeSpatialHash::PreSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 321 · prototype

```
void UWorldPartitionRuntimeSpatialHash::PreSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362810)

<a id="sym-1393272"></a>

## UWorldPartitionRuntimeSpatialHash::PostSetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 322 · prototype

```
void UWorldPartitionRuntimeSpatialHash::PostSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362811)

<a id="sym-1393273"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 323 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::SetupHLODActors(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362803)

<a id="sym-1393274"></a>

## UWorldPartitionRuntimeSpatialHash::GetDefaultGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 324 · prototype

```
FName UWorldPartitionRuntimeSpatialHash::GetDefaultGrid() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363771)

<a id="sym-1393275"></a>

## UWorldPartitionRuntimeSpatialHash::IsValidGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 325 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::IsValidGrid(FName GridName,const UClass * ActorClass) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363772)

<a id="sym-1393276"></a>

## UWorldPartitionRuntimeSpatialHash::IsValidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 326 · function

```
bool UWorldPartitionRuntimeSpatialHash::IsValidHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–326

```
326 Возвращает true
```

<a id="sym-1393277"></a>

## UWorldPartitionRuntimeSpatialHash::GetFixedGridInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 327 · prototype

```
TOptional<FFixedGridInfo> UWorldPartitionRuntimeSpatialHash::GetFixedGridInfo(FName InGridName) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363773)

<a id="sym-1393278"></a>

## UWorldPartitionRuntimeSpatialHash::DrawPreview

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 328 · prototype

```
void UWorldPartitionRuntimeSpatialHash::DrawPreview() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363745)

<a id="sym-1393279"></a>

## UWorldPartitionRuntimeSpatialHash::GetExternalStreamingObjectClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 330 · function

```
TSubclassOf<URuntimeHashExternalStreamingObjectBase> UWorldPartitionRuntimeSpatialHash::GetExternalStreamingObjectClass() const
```

Возвращает результат URuntimeSpatialHashExternalStreamingObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает URuntimeSpatialHashExternalStreamingObject::StaticClass()
```

<a id="sym-1393280"></a>

## UWorldPartitionRuntimeSpatialHash::GetHLODGridName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 332 · prototype

```
FString UWorldPartitionRuntimeSpatialHash::GetHLODGridName(uint32 InLODLevel,int32 InCellSize,double InLoadingRange)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363761)

<a id="sym-1393281"></a>

## UWorldPartitionRuntimeSpatialHash::GetCellNameString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 333 · prototype

```
FString UWorldPartitionRuntimeSpatialHash::GetCellNameString(UWorld * InOuterWorld,FName InGridName,const FGridCellCoord & InCellGlobalCoord,const FDataLayersID & InDataLayerID,const FGuid & InContentBundleID,FString * OutInstanceSuffix=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363762)

<a id="sym-1393282"></a>

## UWorldPartitionRuntimeSpatialHash::GetCellGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 334 · prototype

```
FGuid UWorldPartitionRuntimeSpatialHash::GetCellGuid(FName InGridName,int32 InCellSize,const FGridCellCoord & InCellGlobalCoord,const FDataLayersID & InDataLayerID,const FGuid & InContentBundleID)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363763)

<a id="sym-1393283"></a>

## UWorldPartitionRuntimeSpatialHash::GetPreviewGrids

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 336 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::GetPreviewGrids() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363764)

<a id="sym-1393284"></a>

## UWorldPartitionRuntimeSpatialHash::SetPreviewGrids

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 337 · prototype

```
void UWorldPartitionRuntimeSpatialHash::SetPreviewGrids(bool bInPreviewGrids)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363765)

<a id="sym-1393285"></a>

## UWorldPartitionRuntimeSpatialHash::GetPreviewGridLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 339 · prototype

```
int32 UWorldPartitionRuntimeSpatialHash::GetPreviewGridLevel() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363766)

<a id="sym-1393286"></a>

## UWorldPartitionRuntimeSpatialHash::SetPreviewGridLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 340 · prototype

```
void UWorldPartitionRuntimeSpatialHash::SetPreviewGridLevel(int32 InPreviewGridLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363767)

<a id="sym-1393287"></a>

## UWorldPartitionRuntimeSpatialHash::GetUseAlignedGridLevels

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 342 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::GetUseAlignedGridLevels() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363769)

<a id="sym-1393288"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 346 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingCells(TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363774)

Комментарий исходника

```
streaming interface
```

<a id="sym-1393289"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingCellsQuery

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 347 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingCellsQuery(const FWorldPartitionStreamingQuerySource & QuerySource,TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func,FWorldPartitionQueryCache * QueryCache=nullptr) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363776)

<a id="sym-1393290"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingCellsSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 348 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingCellsSources(const TArray<FWorldPartitionStreamingSource> & Sources,TFunctionRef<bool (const UWorldPartitionRuntimeCell *,EStreamingSourceTargetState)> Func,const FWorldPartitionStreamingContext & Context=FWorldPartitionStreamingContext ()) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363780)

<a id="sym-1393291"></a>

## UWorldPartitionRuntimeSpatialHash::ComputeUpdateStreamingHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 349 · prototype

```
uint32 UWorldPartitionRuntimeSpatialHash::ComputeUpdateStreamingHash() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363778)

<a id="sym-1393292"></a>

## UWorldPartitionRuntimeSpatialHash::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 351 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363783)

<a id="sym-1393293"></a>

## UWorldPartitionRuntimeSpatialHash::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 352 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363784)

<a id="sym-1393294"></a>

## UWorldPartitionRuntimeSpatialHash::GetNumGrids

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 354 · prototype

```
uint32 UWorldPartitionRuntimeSpatialHash::GetNumGrids() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363785)

<a id="sym-1393295"></a>

## UWorldPartitionRuntimeSpatialHash::GetCellCoordString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 356 · prototype

```
FString UWorldPartitionRuntimeSpatialHash::GetCellCoordString(const FGridCellCoord & InCellGlobalCoord)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363744)

<a id="sym-1393296"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 358 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingGrid(TFunctionRef<void (const FSpatialHashStreamingGrid &)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363788)

<a id="sym-1393297"></a>

## UWorldPartitionRuntimeSpatialHash::GetStreamingGridByName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 360 · prototype

```
const FSpatialHashStreamingGrid * UWorldPartitionRuntimeSpatialHash::GetStreamingGridByName(FName InGridName) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363791)

<a id="sym-1393298"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 363 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingGrid(TFunctionRef<void (FSpatialHashStreamingGrid &)> Func)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363786)

<a id="sym-1393299"></a>

## UWorldPartitionRuntimeSpatialHash::ForEachStreamingGridBreakable

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 364 · prototype

```
void UWorldPartitionRuntimeSpatialHash::ForEachStreamingGridBreakable(TFunctionRef<bool (const FSpatialHashStreamingGrid &)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363787)

<a id="sym-1393300"></a>

## UWorldPartitionRuntimeSpatialHash::GetStreamingPerformanceForCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 366 · prototype

```
EWorldPartitionStreamingPerformance UWorldPartitionRuntimeSpatialHash::GetStreamingPerformanceForCell(const UWorldPartitionRuntimeCell * Cell,bool & bOutShouldBlock) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363792)

<a id="sym-1393301"></a>

## UWorldPartitionRuntimeSpatialHash::HasStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 369 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::HasStreamingContent() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363746)

<a id="sym-1393302"></a>

## UWorldPartitionRuntimeSpatialHash::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 370 · prototype

```
void UWorldPartitionRuntimeSpatialHash::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * OutExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363748)

<a id="sym-1393303"></a>

## UWorldPartitionRuntimeSpatialHash::FlushStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 371 · prototype

```
void UWorldPartitionRuntimeSpatialHash::FlushStreamingContent()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363770)

<a id="sym-1393304"></a>

## UWorldPartitionRuntimeSpatialHash::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 372 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::GenerateStreaming(class UWorldPartitionStreamingPolicy * StreamingPolicy,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FString> * OutPackagesToGenerate=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363754)

<a id="sym-1393305"></a>

## UWorldPartitionRuntimeSpatialHash::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 373 · prototype

```
void UWorldPartitionRuntimeSpatialHash::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363758)

<a id="sym-1393306"></a>

## UWorldPartitionRuntimeSpatialHash::CreateFrom

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 378 · prototype

```
UWorldPartitionRuntimeSpatialHash * UWorldPartitionRuntimeSpatialHash::CreateFrom(const UWorldPartitionRuntimeHash * SrcHash)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363760)

<a id="sym-1393307"></a>

## UWorldPartitionRuntimeSpatialHash::SupportsWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 430 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363793)

<a id="sym-1393308"></a>

## UWorldPartitionRuntimeSpatialHash::RegisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 431 · prototype

```
FGuid UWorldPartitionRuntimeSpatialHash::RegisterWorldAssetStreaming(const UWorldPartition::FRegisterWorldAssetStreamingParams & InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363794)

<a id="sym-1393309"></a>

## UWorldPartitionRuntimeSpatialHash::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 432 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363797)

<a id="sym-1393310"></a>

## UWorldPartitionRuntimeSpatialHash::GetWorldAssetStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 433 · prototype

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartitionRuntimeSpatialHash::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363800)

<a id="sym-1393311"></a>

## UWorldPartitionRuntimeSpatialHash::Draw2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 439 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::Draw2D(FWorldPartitionDraw2DContext & DrawContext) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363802)

<a id="sym-1393312"></a>

## UWorldPartitionRuntimeSpatialHash::Draw3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 440 · prototype

```
void UWorldPartitionRuntimeSpatialHash::Draw3D(const TArray<FWorldPartitionStreamingSource> & Sources) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363806)

<a id="sym-1393313"></a>

## UWorldPartitionRuntimeSpatialHash::ContainsRuntimeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 441 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::ContainsRuntimeHash(const FString & Name) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363807)

<a id="sym-1393314"></a>

## UWorldPartitionRuntimeSpatialHash::IsStreaming3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 442 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::IsStreaming3D() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363809)

<a id="sym-1393315"></a>

## UWorldPartitionRuntimeSpatialHash::GetShouldMergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 443 · function

```
bool UWorldPartitionRuntimeSpatialHash::GetShouldMergeStreamingSourceInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 443–443

```
443 Возвращает true
```

<a id="sym-1393316"></a>

## UWorldPartitionRuntimeSpatialHash::GetAlwaysLoadedStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 445 · prototype

```
void UWorldPartitionRuntimeSpatialHash::GetAlwaysLoadedStreamingCells(const FSpatialHashStreamingGrid & StreamingGrid,TSet<const UWorldPartitionRuntimeCell * > & Cells) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1393317"></a>

## UWorldPartitionRuntimeSpatialHash::GetNameToGridMapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 446 · prototype

```
const TMap<FName,const FSpatialHashStreamingGrid * > & UWorldPartitionRuntimeSpatialHash::GetNameToGridMapping() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363789)

<a id="sym-1393318"></a>

## UWorldPartitionRuntimeSpatialHash::CreateStreamingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 448 · prototype

```
bool UWorldPartitionRuntimeSpatialHash::CreateStreamingGrid(const FSpatialHashRuntimeGrid & RuntimeGrid,const FSquare2DGridHelper & PartitionedActors,UWorldPartitionStreamingPolicy * StreamingPolicy,TArray<FString> * OutPackagesToGenerate=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363768)

<a id="sym-1393319"></a>

## UWorldPartitionRuntimeSpatialHash::GetFilteredStreamingGrids

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHash.h, строка 450 · prototype

```
TArray<const FSpatialHashStreamingGrid * > UWorldPartitionRuntimeSpatialHash::GetFilteredStreamingGrids() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363810)

<a id="sym-1393320"></a>

## FWorldPartitionRuntimeSpatialHashGridPreviewer::FWorldPartitionRuntimeSpatialHashGridPreviewer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHashGridPreviewer.h, строка 17 · prototype

```
GENERATED_USTRUCT_BODY () FWorldPartitionRuntimeSpatialHashGridPreviewer::FWorldPartitionRuntimeSpatialHashGridPreviewer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1393321"></a>

## FWorldPartitionRuntimeSpatialHashGridPreviewer::Draw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHashGridPreviewer.h, строка 20 · prototype

```
void FWorldPartitionRuntimeSpatialHashGridPreviewer::Draw(UWorld * World,const TArray<FSpatialHashRuntimeGrid> & Grids,bool bEnabled,int32 PreviewGridLevel,bool bUseAlignedGridLevels=true)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363814)

<a id="sym-1393322"></a>

## FWorldPartitionRuntimeSpatialHashGridPreviewer::FGridParametersCache::FGridParametersCache

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeSpatialHashGridPreviewer.h, строка 37 · function

```
FWorldPartitionRuntimeSpatialHashGridPreviewer::FGridParametersCache::FGridParametersCache()
```

AST · строки 37–43

```
38 Инициализирует — : bEnabled(false) , CellSize(0) , LoadingRange(0.f) , GridColor(0.f, 0.f, 0.f, 0.f) , GridOffset(FVector::ZeroVector)
43 Пустое тело функции.
```

<a id="sym-1393323"></a>

## UWorldPartitionSettings::UWorldPartitionSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 28 · prototype

```
UE_API UWorldPartitionSettings::UWorldPartitionSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363815)

<a id="sym-1393324"></a>

## UWorldPartitionSettings::Get

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 30 · function

```
UWorldPartitionSettings * UWorldPartitionSettings::Get()
```

AST · строки 30–30

```
30 Возвращает CastChecked<UWorldPartitionSettings>(UWorldPartitionSettings::StaticClass()->GetDefaultObject())
```

<a id="sym-1393325"></a>

## UWorldPartitionSettings::GetNewMapsDataLayersLogicOperator

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 32 · function

```
EWorldPartitionDataLayersLogicOperator UWorldPartitionSettings::GetNewMapsDataLayersLogicOperator() const
```

AST · строки 32–32

```
32 Возвращает NewMapsDataLayersLogicOperator
```

<a id="sym-1393326"></a>

## UWorldPartitionSettings::GetNewMapsEnableWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 33 · function

```
bool UWorldPartitionSettings::GetNewMapsEnableWorldPartition() const
```

AST · строки 33–33

```
33 Возвращает bNewMapsEnableWorldPartition
```

<a id="sym-1393327"></a>

## UWorldPartitionSettings::GetNewMapsEnableWorldPartitionStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 34 · function

```
bool UWorldPartitionSettings::GetNewMapsEnableWorldPartitionStreaming() const
```

AST · строки 34–34

```
34 Возвращает bNewMapsEnableWorldPartitionStreaming
```

<a id="sym-1393328"></a>

## UWorldPartitionSettings::GetEditorHashDefaultClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 36 · function

```
TSubclassOf<UWorldPartitionEditorHash> UWorldPartitionSettings::GetEditorHashDefaultClass() const
```

AST · строки 36–36

```
36 Возвращает EditorHashDefaultClass
```

<a id="sym-1393329"></a>

## UWorldPartitionSettings::GetRuntimeHashDefaultClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 37 · function

```
TSubclassOf<UWorldPartitionRuntimeHash> UWorldPartitionSettings::GetRuntimeHashDefaultClass() const
```

AST · строки 37–37

```
37 Возвращает RuntimeHashDefaultClass
```

<a id="sym-1393330"></a>

## UWorldPartitionSettings::GetPropertyOverridePolicy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 39 · function

```
UWorldPartitionPropertyOverridePolicy * UWorldPartitionSettings::GetPropertyOverridePolicy() const
```

AST · строки 39–42

```
41 Возвращает PropertyOverridePolicy
```

<a id="sym-1393331"></a>

## UWorldPartitionSettings::GetUnsupportedActorClassesPerHLODLayerType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 44 · function

```
const TMap<EHLODLayerType,FHLODLayerTypeUnsupportedActorClasses> & UWorldPartitionSettings::GetUnsupportedActorClassesPerHLODLayerType() const
```

Границы Ctags · строки 44–47

```
46 Возвращает UnsupportedActorClassesPerHLODLayerType
```

<a id="sym-1393332"></a>

## UWorldPartitionSettings::ShouldEDLPackagesInheritWorldChunkAssignmentsDuringCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 50 · function

```
bool UWorldPartitionSettings::ShouldEDLPackagesInheritWorldChunkAssignmentsDuringCook() const
```

AST · строки 50–50

```
50 Возвращает bShouldEDLPackagesInheritWorldChunkAssignmentsDuringCook
```

<a id="sym-1393333"></a>

## UWorldPartitionSettings::GetEDLCookFilters

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 58 · prototype

```
const TSet<FTopLevelAssetPath> & UWorldPartitionSettings::GetEDLCookFilters()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363818)

Комментарий исходника

```
EDL Filters
Multi product build optimization, where it is advantageous to cook EDLs on other machines for example, and where producing the map more than once is a waste and can lead to duplication in game packages.
If this list is empty, EDLs are not filtered and we have a full cook.
If there are paths in the list however, only these EDLs are cooked, excluding other EDLs not in the list, and most importantly excluding the base map
```

<a id="sym-1393334"></a>

## UWorldPartitionSettings::ShouldCookEDLGenerator

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 59 · prototype

```
const bool UWorldPartitionSettings::ShouldCookEDLGenerator(const UPackage * Generator)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363819)

<a id="sym-1393335"></a>

## UWorldPartitionSettings::SetPropertyOverridePolicy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 64 · function

```
void UWorldPartitionSettings::SetPropertyOverridePolicy(UWorldPartitionPropertyOverridePolicy * InPropertyOverridePolicy)
```

Выполняет присваивание PropertyOverridePolicy из InPropertyOverridePolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в PropertyOverridePolicy значение InPropertyOverridePolicy
```

<a id="sym-1393336"></a>

## UWorldPartitionSettings::CookFilterCommandLineLoader::CookFilterCommandLineLoader

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 106 · prototype

```
UWorldPartitionSettings::CookFilterCommandLineLoader::CookFilterCommandLineLoader()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363816)

<a id="sym-1393337"></a>

## UWorldPartitionSettings::GetCookFilterCommandLineLoader

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSettings.h, строка 112 · prototype

```
const CookFilterCommandLineLoader & UWorldPartitionSettings::GetCookFilterCommandLineLoader()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-1364.md#sym-1363818)

<a id="sym-1393338"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::FStreamingActor::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 41 · prototype

```
void UE::Private::WorldPartition::FStreamingDescriptor::FStreamingActor::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363821)

<a id="sym-1393339"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::FStreamingCell::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 65 · prototype

```
void UE::Private::WorldPartition::FStreamingDescriptor::FStreamingCell::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363822)

<a id="sym-1393340"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::FStreamingGrid::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 89 · prototype

```
void UE::Private::WorldPartition::FStreamingDescriptor::FStreamingGrid::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363823)

<a id="sym-1393341"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 100 · prototype

```
void UE::Private::WorldPartition::FStreamingDescriptor::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363824)

<a id="sym-1393342"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::GenerateStreamingDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 101 · prototype

```
bool UE::Private::WorldPartition::FStreamingDescriptor::GenerateStreamingDescriptor(UWorld * InWorld,FStreamingDescriptor & OutStreamingDescriptor,const FStreamingDescriptorParams & Params=FStreamingDescriptorParams ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363825)

<a id="sym-1393343"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::FGeneratedPackage::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 108 · prototype

```
bool UE::Private::WorldPartition::FStreamingDescriptor::FGeneratedPackage::operator ==(const FGeneratedPackage &) const
```

Явное объявление · строки 108–108

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1393344"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::FGeneratedPackage::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 109 · function

```
FString UE::Private::WorldPartition::FStreamingDescriptor::FGeneratedPackage::ToString()
```

Возвращает результат PackagePathName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает PackagePathName.ToString()
```

<a id="sym-1393345"></a>

## UE::Private::WorldPartition::FStreamingDescriptor::GenerateWorldPluginPackagesList

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingDescriptor.h, строка 112 · prototype

```
TMap<FName,TArray<FGeneratedPackage>> UE::Private::WorldPartition::FStreamingDescriptor::GenerateWorldPluginPackagesList(UWorld * InWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1393346"></a>

## FStreamingGenerationActorDescView::FStreamingGenerationActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 26 · function

```
FStreamingGenerationActorDescView::FStreamingGenerationActorDescView(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 26–36

```
27 Инициализирует — : FWorldPartitionActorDescInstanceView(InActorDescInstance) , ActorDescViewMap(nullptr) , ParentView(nullptr) , bIsForcedNonSpatiallyLoaded(false) , bIsForcedNoRuntimeGrid(false) , bIsForcedNoDataLayers(false) , bIsForceNoHLODLayer(false) , bIsForcedHLODIrrelevant(false) , bIsUnsaved(false)
36 Пустое тело функции.
```

<a id="sym-1393347"></a>

## FStreamingGenerationActorDescView::FStreamingGenerationActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 53 · function

```
FStreamingGenerationActorDescView::FStreamingGenerationActorDescView(const FStreamingGenerationActorDescViewMap & InActorDescViewMap,const FWorldPartitionActorDescInstance * InActorDescInstance,bool bInUnsaved=false)
```

AST · строки 53–58

```
54 Инициализирует — : FStreamingGenerationActorDescView(InActorDescInstance)
56 Записывает в ActorDescViewMap значение &InActorDescViewMap
57 Записывает в bIsUnsaved значение bInUnsaved
```

<a id="sym-1393348"></a>

## FStreamingGenerationActorDescView::~FStreamingGenerationActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 60 · prototype

```
FStreamingGenerationActorDescView::~FStreamingGenerationActorDescView()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393349"></a>

## FStreamingGenerationActorDescView::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 63 · prototype

```
FName FStreamingGenerationActorDescView::GetRuntimeGrid() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363845)

Комментарий исходника

```
~ Begin FWorldPartitionActorDescInstanceView interface
```

<a id="sym-1393350"></a>

## FStreamingGenerationActorDescView::GetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 64 · prototype

```
bool FStreamingGenerationActorDescView::GetIsSpatiallyLoaded() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363846)

<a id="sym-1393351"></a>

## FStreamingGenerationActorDescView::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 65 · prototype

```
FSoftObjectPath FStreamingGenerationActorDescView::GetHLODLayer() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363847)

<a id="sym-1393352"></a>

## FStreamingGenerationActorDescView::GetActorIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 66 · prototype

```
bool FStreamingGenerationActorDescView::GetActorIsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363848)

<a id="sym-1393353"></a>

## FStreamingGenerationActorDescView::GetReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 67 · prototype

```
const TArray<FGuid> & FStreamingGenerationActorDescView::GetReferences() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363850)

<a id="sym-1393354"></a>

## FStreamingGenerationActorDescView::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 68 · prototype

```
const FDataLayerInstanceNames & FStreamingGenerationActorDescView::GetDataLayerInstanceNames() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363849)

<a id="sym-1393355"></a>

## FStreamingGenerationActorDescView::IsEditorOnlyReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 69 · prototype

```
bool FStreamingGenerationActorDescView::IsEditorOnlyReference(const FGuid & ReferenceGuid) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363851)

<a id="sym-1393356"></a>

## FStreamingGenerationActorDescView::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 70 · prototype

```
FString FStreamingGenerationActorDescView::ToString(FWorldPartitionActorDesc::EToStringMode Mode) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363852)

<a id="sym-1393357"></a>

## FStreamingGenerationActorDescView::IsUnsaved

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 73 · function

```
bool FStreamingGenerationActorDescView::IsUnsaved() const
```

AST · строки 73–73

```
73 Возвращает bIsUnsaved
```

<a id="sym-1393358"></a>

## FStreamingGenerationActorDescView::GetActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 74 · function

```
const FStreamingGenerationActorDescViewMap & FStreamingGenerationActorDescView::GetActorDescViewMap() const
```

Границы Ctags · строки 74–74

```
74 Возвращает *ActorDescViewMap
```

<a id="sym-1393359"></a>

## FStreamingGenerationActorDescView::GetEditorReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 76 · prototype

```
const TArray<FGuid> & FStreamingGenerationActorDescView::GetEditorReferences() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363857)

<a id="sym-1393360"></a>

## FStreamingGenerationActorDescView::GetRuntimeDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 77 · prototype

```
const FDataLayerInstanceNames & FStreamingGenerationActorDescView::GetRuntimeDataLayerInstanceNames() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363875)

<a id="sym-1393361"></a>

## FStreamingGenerationActorDescView::AddForcedInvalidReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 79 · prototype

```
void FStreamingGenerationActorDescView::AddForcedInvalidReference(const FStreamingGenerationActorDescView * ReferenceView)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363862)

<a id="sym-1393362"></a>

## FStreamingGenerationActorDescView::GetInvalidReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 80 · prototype

```
const FInvalidReference * FStreamingGenerationActorDescView::GetInvalidReference(const FGuid & InGuid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1393363"></a>

## FStreamingGenerationActorDescView::SetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 81 · prototype

```
void FStreamingGenerationActorDescView::SetIsSpatiallyLoaded(bool bValue)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363863)

<a id="sym-1393364"></a>

## FStreamingGenerationActorDescView::SetForcedNonSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 82 · prototype

```
void FStreamingGenerationActorDescView::SetForcedNonSpatiallyLoaded()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363864)

<a id="sym-1393365"></a>

## FStreamingGenerationActorDescView::SetForcedNoRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 83 · prototype

```
void FStreamingGenerationActorDescView::SetForcedNoRuntimeGrid()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363865)

<a id="sym-1393366"></a>

## FStreamingGenerationActorDescView::SetForcedNoDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 84 · prototype

```
void FStreamingGenerationActorDescView::SetForcedNoDataLayers()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363866)

<a id="sym-1393367"></a>

## FStreamingGenerationActorDescView::SetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 85 · prototype

```
void FStreamingGenerationActorDescView::SetRuntimeGrid(FName InRuntimeGrid)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363868)

<a id="sym-1393368"></a>

## FStreamingGenerationActorDescView::SetRuntimeDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 86 · prototype

```
void FStreamingGenerationActorDescView::SetRuntimeDataLayerInstanceNames(const FDataLayerInstanceNames & InRuntimeDataLayerInstanceNames)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363867)

<a id="sym-1393369"></a>

## FStreamingGenerationActorDescView::SetRuntimeReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 87 · prototype

```
void FStreamingGenerationActorDescView::SetRuntimeReferences(const TArray<FGuid> & InRuntimeReferences)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363869)

<a id="sym-1393370"></a>

## FStreamingGenerationActorDescView::SetEditorReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 88 · prototype

```
void FStreamingGenerationActorDescView::SetEditorReferences(const TArray<FGuid> & InEditorReferences)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363870)

<a id="sym-1393371"></a>

## FStreamingGenerationActorDescView::SetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 89 · prototype

```
void FStreamingGenerationActorDescView::SetDataLayerInstanceNames(const FDataLayerInstanceNames & InDataLayerInstanceNames)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363860)

<a id="sym-1393372"></a>

## FStreamingGenerationActorDescView::SetParentView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 90 · prototype

```
void FStreamingGenerationActorDescView::SetParentView(const FStreamingGenerationActorDescView * InParentView)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363858)

<a id="sym-1393373"></a>

## FStreamingGenerationActorDescView::SetEditorOnlyParentTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 91 · prototype

```
void FStreamingGenerationActorDescView::SetEditorOnlyParentTransform(const FTransform & InEditorOnlyParentTransform)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363859)

<a id="sym-1393374"></a>

## FStreamingGenerationActorDescView::GetEditorOnlyParentTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 92 · function

```
FTransform FStreamingGenerationActorDescView::GetEditorOnlyParentTransform() const
```

AST · строки 92–92

```
92 Возвращает EditorOnlyParentTransform.IsSet() ? EditorOnlyParentTransform.GetValue() : FTransform::Identity
```

<a id="sym-1393375"></a>

## FStreamingGenerationActorDescView::SetForcedNoHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 94 · prototype

```
void FStreamingGenerationActorDescView::SetForcedNoHLODLayer()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363871)

<a id="sym-1393376"></a>

## FStreamingGenerationActorDescView::SetRuntimeHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 95 · prototype

```
void FStreamingGenerationActorDescView::SetRuntimeHLODLayer(const FSoftObjectPath & InHLODLayer)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363872)

<a id="sym-1393377"></a>

## FStreamingGenerationActorDescView::SetIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 96 · prototype

```
void FStreamingGenerationActorDescView::SetIsHLODRelevant(bool bValue)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363874)

<a id="sym-1393378"></a>

## FStreamingGenerationActorDescView::SetForcedHLODIrrelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 97 · prototype

```
void FStreamingGenerationActorDescView::SetForcedHLODIrrelevant()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363873)

<a id="sym-1393379"></a>

## FStreamingGenerationActorDescView::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 99 · function

```
bool FStreamingGenerationActorDescView::operator ==(const FStreamingGenerationActorDescView & Other) const
```

AST · строки 99–102

```
101 Возвращает GetGuid() == Other.GetGuid()
```

<a id="sym-1393380"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 104 · function

```
uint32 GetTypeHash(const FStreamingGenerationActorDescView & Key)
```

AST · строки 104–107

```
106 Возвращает GetTypeHash(Key.GetGuid())
```

<a id="sym-1393381"></a>

## FStreamingGenerationActorDescView::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 110 · prototype

```
FString FStreamingGenerationActorDescView::ToString(EToStringMode ActorDescViewMode,FWorldPartitionActorDesc::EToStringMode ActorDescMode,TFunctionRef<bool (const TArray<FName> &,TArray<const UDataLayerInstance * > &)> GetRuntimeDataLayerInstancesFromNamesFunc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1393382"></a>

## FStreamingGenerationActorDescViewMap::ForEachActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 145 · function

```
void FStreamingGenerationActorDescViewMap::ForEachActorDescView(Func InFunc)
```

AST · строки 145–156

```
147 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
149 Перебор — for (TUniquePtr<FStreamingGenerationActorDescView>& ActorDescView : ActorDescViewList)
151   Если (!Invoker(*ActorDescView))
153     Завершает вызов без значения
```

<a id="sym-1393383"></a>

## FStreamingGenerationActorDescViewMap::FindByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 158 · function

```
FStreamingGenerationActorDescView * FStreamingGenerationActorDescViewMap::FindByGuid(const FGuid & InGuid)
```

AST · строки 158–165

```
160 Если (FStreamingGenerationActorDescView** ActorDescViewPtr = ActorDescViewsByGuid.Find(InGuid))
162   Возвращает *ActorDescViewPtr
164 Возвращает nullptr
```

<a id="sym-1393384"></a>

## FStreamingGenerationActorDescViewMap::FindByGuidChecked

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 167 · function

```
FStreamingGenerationActorDescView & FStreamingGenerationActorDescViewMap::FindByGuidChecked(const FGuid & InGuid)
```

Границы Ctags · строки 167–170

```
169 Возвращает *ActorDescViewsByGuid.FindChecked(InGuid)
```

<a id="sym-1393385"></a>

## FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 173 · prototype

```
FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363876)

<a id="sym-1393386"></a>

## FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 176 · prototype

```
FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap(const FStreamingGenerationActorDescViewMap &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1393387"></a>

## FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 177 · prototype

```
FStreamingGenerationActorDescViewMap::FStreamingGenerationActorDescViewMap(FStreamingGenerationActorDescViewMap &&)
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393388"></a>

## FStreamingGenerationActorDescViewMap::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 179 · prototype

```
FStreamingGenerationActorDescViewMap & FStreamingGenerationActorDescViewMap::operator =(const FStreamingGenerationActorDescViewMap &)
```

Явное объявление · строки 179–179

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1393389"></a>

## FStreamingGenerationActorDescViewMap::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 180 · prototype

```
FStreamingGenerationActorDescViewMap & FStreamingGenerationActorDescViewMap::operator =(FStreamingGenerationActorDescViewMap &&)
```

Явное объявление · строки 180–180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1393390"></a>

## FStreamingGenerationActorDescViewMap::Emplace

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 182 · prototype

```
FStreamingGenerationActorDescView * FStreamingGenerationActorDescViewMap::Emplace(const FGuid & InActorGuid,FStreamingGenerationActorDescView && InActorDescView)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363878)

<a id="sym-1393391"></a>

## FStreamingGenerationActorDescViewMap::Emplace

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 183 · prototype

```
FStreamingGenerationActorDescView * FStreamingGenerationActorDescViewMap::Emplace(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363879)

<a id="sym-1393392"></a>

## FStreamingGenerationActorDescViewMap::Num

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 185 · function

```
int32 FStreamingGenerationActorDescViewMap::Num() const
```

Возвращает результат ActorDescViewList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает ActorDescViewList.Num()
```

<a id="sym-1393393"></a>

## FStreamingGenerationActorDescViewMap::ForEachActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 191 · function

```
void FStreamingGenerationActorDescViewMap::ForEachActorDescView(Func InFunc) const
```

AST · строки 191–202

```
193 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
195 Перебор — for (const TUniquePtr<FStreamingGenerationActorDescView>& ActorDescView : ActorDescViewList)
197   Если (!Invoker(*ActorDescView))
199     Завершает вызов без значения
```

<a id="sym-1393394"></a>

## FStreamingGenerationActorDescViewMap::FindByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 204 · function

```
const FStreamingGenerationActorDescView * FStreamingGenerationActorDescViewMap::FindByGuid(const FGuid & InGuid) const
```

AST · строки 204–211

```
206 Если (const FStreamingGenerationActorDescView* const* ActorDescViewPtr = ActorDescViewsByGuid.Find(InGuid))
208   Возвращает *ActorDescViewPtr
210 Возвращает nullptr
```

<a id="sym-1393395"></a>

## FStreamingGenerationActorDescViewMap::FindByGuidChecked

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 213 · function

```
const FStreamingGenerationActorDescView & FStreamingGenerationActorDescViewMap::FindByGuidChecked(const FGuid & InGuid) const
```

Границы Ctags · строки 213–216

```
215 Возвращает *ActorDescViewsByGuid.FindChecked(InGuid)
```

<a id="sym-1393396"></a>

## FStreamingGenerationActorDescViewMap::FindByExactNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 219 · function

```
TArray<const FStreamingGenerationActorDescView * > FStreamingGenerationActorDescViewMap::FindByExactNativeClass() const
```

AST · строки 219–222

```
221 Возвращает FindByExactNativeClass(ClassType::StaticClass())
```

<a id="sym-1393397"></a>

## FStreamingGenerationActorDescViewMap::FindByExactNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 224 · prototype

```
TArray<const FStreamingGenerationActorDescView * > FStreamingGenerationActorDescViewMap::FindByExactNativeClass(UClass * InExactNativeClass) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363877)

<a id="sym-1393398"></a>

## FStreamingGenerationActorDescViewMap::GetActorDescViewsByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 226 · function

```
const TMap<FGuid,FStreamingGenerationActorDescView * > & FStreamingGenerationActorDescViewMap::GetActorDescViewsByGuid() const
```

Границы Ctags · строки 226–226

```
226 Возвращает ActorDescViewsByGuid
```

<a id="sym-1393399"></a>

## FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 246 · function

```
FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection()
```

AST · строки 246–246

```
246 Инициализирует — : CollectionType(ECollectionType::Invalid)
246 Пустое тело функции.
```

<a id="sym-1393400"></a>

## FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 247 · prototype

```
FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection(std::initializer_list<TObjectPtr<const UActorDescContainerInstance>> ActorDescContainerInstanceArray,const ECollectionType & InCollectionType)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363985)

<a id="sym-1393401"></a>

## FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 248 · prototype

```
FStreamingGenerationContainerInstanceCollection::FStreamingGenerationContainerInstanceCollection(const TArray<const UActorDescContainerInstance * > & ActorDescContainerInstances,const ECollectionType & InCollectionType)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363986)

<a id="sym-1393402"></a>

## FStreamingGenerationContainerInstanceCollection::GetWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 250 · prototype

```
UWorld * FStreamingGenerationContainerInstanceCollection::GetWorld() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363987)

<a id="sym-1393403"></a>

## FStreamingGenerationContainerInstanceCollection::GetBaseContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 251 · prototype

```
const UActorDescContainerInstance * FStreamingGenerationContainerInstanceCollection::GetBaseContainerInstance() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363989)

<a id="sym-1393404"></a>

## FStreamingGenerationContainerInstanceCollection::GetBaseContainerInstancePackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 252 · prototype

```
FName FStreamingGenerationContainerInstanceCollection::GetBaseContainerInstancePackageName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363990)

<a id="sym-1393405"></a>

## FStreamingGenerationContainerInstanceCollection::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 253 · prototype

```
FGuid FStreamingGenerationContainerInstanceCollection::GetContentBundleGuid() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363988)

<a id="sym-1393406"></a>

## FStreamingGenerationContainerInstanceCollection::SetCollectionType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 256 · function

```
void FStreamingGenerationContainerInstanceCollection::SetCollectionType(const ECollectionType & InCollectionType)
```

AST · строки 256–256

```
256 Вызывает check(CollectionType == ECollectionType::Invalid)
256 Записывает в CollectionType значение InCollectionType
```

<a id="sym-1393407"></a>

## FStreamingGenerationContainerInstanceCollection::GetCollectionType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 257 · function

```
ECollectionType FStreamingGenerationContainerInstanceCollection::GetCollectionType() const
```

AST · строки 257–257

```
257 Возвращает CollectionType
```

<a id="sym-1393408"></a>

## FStreamingGenerationContainerInstanceCollection::InitializeCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 258 · prototype

```
void FStreamingGenerationContainerInstanceCollection::InitializeCollection()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363994)

<a id="sym-1393409"></a>

## FStreamingGenerationContainerInstanceCollection::GetBaseContainerPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 259 · prototype

```
FName FStreamingGenerationContainerInstanceCollection::GetBaseContainerPackageName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1393410"></a>

## FStreamingGenerationContainerInstanceCollection::GetExternalDataLayerContainerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 260 · prototype

```
TArrayView<const UActorDescContainerInstance * const> FStreamingGenerationContainerInstanceCollection::GetExternalDataLayerContainerInstances() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363991)

<a id="sym-1393411"></a>

## FStreamingGenerationContainerInstanceCollection::GetContentBundleContainerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 261 · prototype

```
TArrayView<const UActorDescContainerInstance * const> FStreamingGenerationContainerInstanceCollection::GetContentBundleContainerInstances() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363992)

<a id="sym-1393412"></a>

## FStreamingGenerationContainerInstanceCollection::OnCollectionChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 262 · prototype

```
void FStreamingGenerationContainerInstanceCollection::OnCollectionChanged()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363993)

<a id="sym-1393413"></a>

## FStreamingGenerationContainerInstanceCollection::ShouldRegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGeneration.h, строка 263 · function

```
bool FStreamingGenerationContainerInstanceCollection::ShouldRegisterDelegates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–263

```
263 Возвращает false
```

<a id="sym-1393414"></a>

## IStreamingGenerationContext::~IStreamingGenerationContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 26 · prototype

```
IStreamingGenerationContext::~IStreamingGenerationContext()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1393415"></a>

## IStreamingGenerationContext::FActorSetContainerInstance::FActorSetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 41 · function

```
IStreamingGenerationContext::FActorSetContainerInstance::FActorSetContainerInstance()
```

AST · строки 41–45

```
42 Инициализирует — : ActorDescViewMap(nullptr) , DataLayerResolvers(nullptr) , ContainerInstanceCollection(nullptr)
45 Пустое тело функции.
```

<a id="sym-1393416"></a>

## IStreamingGenerationContext::FActorSetContainerInstance::FActorSetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 48 · prototype

```
IStreamingGenerationContext::FActorSetContainerInstance::FActorSetContainerInstance(const FActorSetContainerInstance &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1393417"></a>

## IStreamingGenerationContext::FActorSetContainerInstance::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 49 · prototype

```
FActorSetContainerInstance & IStreamingGenerationContext::FActorSetContainerInstance::operator =(const FActorSetContainerInstance &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1393418"></a>

## IStreamingGenerationContext::FActorSetInstance::ForEachActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 76 · function

```
void IStreamingGenerationContext::FActorSetInstance::ForEachActor(Func InFunc) const
```

AST · строки 76–90

```
78 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
80 Перебор — for (const FGuid& ActorGuid : ActorSet->Actors)
82   Если (!FilteredActors || !FilteredActors->Contains(ActorGuid))
84     Если (!Invoker(ActorGuid))
86       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1393419"></a>

## IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 92 · prototype

```
const UExternalDataLayerAsset * IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364011)

<a id="sym-1393420"></a>

## IStreamingGenerationContext::FActorInstance::FActorInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 100 · function

```
IStreamingGenerationContext::FActorInstance::FActorInstance(const FGuid & InActorGuid,const FActorSetInstance * InActorSetInstance)
```

AST · строки 100–103

```
101 Инициализирует — : ActorGuid(InActorGuid) , ActorSetInstance(InActorSetInstance)
103 Пустое тело функции.
```

<a id="sym-1393421"></a>

## IStreamingGenerationContext::FActorInstance::GetActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 108 · prototype

```
const FStreamingGenerationActorDescView & IStreamingGenerationContext::FActorInstance::GetActorDescView() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364007)

<a id="sym-1393422"></a>

## IStreamingGenerationContext::FActorInstance::GetContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 109 · prototype

```
const FActorContainerID & IStreamingGenerationContext::FActorInstance::GetContainerID() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364008)

<a id="sym-1393423"></a>

## IStreamingGenerationContext::FActorInstance::GetTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 110 · prototype

```
const FTransform & IStreamingGenerationContext::FActorInstance::GetTransform() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364009)

<a id="sym-1393424"></a>

## IStreamingGenerationContext::FActorInstance::GetBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 111 · prototype

```
const FBox IStreamingGenerationContext::FActorInstance::GetBounds() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364010)

<a id="sym-1393425"></a>

## IStreamingGenerationContext::GetWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 114 · prototype

```
FBox IStreamingGenerationContext::GetWorldBounds() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393426"></a>

## IStreamingGenerationContext::GetActorSetContainerForContextBaseContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 116 · prototype

```
const FActorSetContainerInstance * IStreamingGenerationContext::GetActorSetContainerForContextBaseContainerInstance() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393427"></a>

## IStreamingGenerationContext::ForEachActorSetInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 117 · prototype

```
void IStreamingGenerationContext::ForEachActorSetInstance(TFunctionRef<void (const FActorSetInstance &)> Func) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393428"></a>

## IStreamingGenerationContext::ForEachActorSetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 118 · prototype

```
void IStreamingGenerationContext::ForEachActorSetContainerInstance(TFunctionRef<void (const FActorSetContainerInstance &)> Func) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1393429"></a>

## FStreamingGenerationContextProxy::FStreamingGenerationContextProxy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 124 · function

```
FStreamingGenerationContextProxy::FStreamingGenerationContextProxy(const IStreamingGenerationContext * InSourceContext)
```

AST · строки 124–126

```
125 Инициализирует — : SourceContext(InSourceContext)
126 Пустое тело функции.
```

<a id="sym-1393430"></a>

## FStreamingGenerationContextProxy::GetWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 128 · function

```
FBox FStreamingGenerationContextProxy::GetWorldBounds() const
```

Возвращает результат SourceContext->GetWorldBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает SourceContext->GetWorldBounds()
```

<a id="sym-1393431"></a>

## FStreamingGenerationContextProxy::GetActorSetContainerForContextBaseContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 133 · function

```
const FActorSetContainerInstance * FStreamingGenerationContextProxy::GetActorSetContainerForContextBaseContainerInstance() const
```

Возвращает результат SourceContext->GetActorSetContainerForContextBaseContainerInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает SourceContext->GetActorSetContainerForContextBaseContainerInstance()
```

<a id="sym-1393432"></a>

## FStreamingGenerationContextProxy::ForEachActorSetInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 138 · function

```
void FStreamingGenerationContextProxy::ForEachActorSetInstance(TFunctionRef<void (const FActorSetInstance &)> Func) const
```

AST · строки 138–154

```
140 Если (ActorSetInstanceFilterFunc.IsSet())
142   Вызывает SourceContext->ForEachActorSetInstance([this, Func](const FActorSetInstance& ActorSetInstance) { if ((*ActorSetInstanceFilterFunc)(ActorSetInstance)) { Func(ActorSetInstance); } })
150 Иначе
152   Вызывает SourceContext->ForEachActorSetInstance(Func)
```

<a id="sym-1393433"></a>

## FStreamingGenerationContextProxy::ForEachActorSetInstance::__anon19b6e96f0102

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 143 · function

```
FStreamingGenerationContextProxy::ForEachActorSetInstance::__anon19b6e96f0102(const FActorSetInstance& ActorSetInstance)
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [this, Func]
144 Если ((*ActorSetInstanceFilterFunc)(ActorSetInstance))
146   Вызывает Func(ActorSetInstance)
```

<a id="sym-1393434"></a>

## FStreamingGenerationContextProxy::ForEachActorSetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 156 · function

```
void FStreamingGenerationContextProxy::ForEachActorSetContainerInstance(TFunctionRef<void (const FActorSetContainerInstance &)> Func) const
```

Передаёт управление SourceContext->ForEachActorSetContainerInstance с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает SourceContext->ForEachActorSetContainerInstance(Func)
```

<a id="sym-1393435"></a>

## FStreamingGenerationContextProxy::SetActorSetInstanceFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingGenerationContext.h, строка 161 · function

```
void FStreamingGenerationContextProxy::SetActorSetInstanceFilter(const TFunction<bool (const IStreamingGenerationContext::FActorSetInstance &)> & InActorSetInstanceFilterFunc)
```

Выполняет присваивание ActorSetInstanceFilterFunc из InActorSetInstanceFilterFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в ActorSetInstanceFilterFunc значение InActorSetInstanceFilterFunc
```

<a id="sym-1393436"></a>

## FActivatedCells::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 29 · prototype

```
FActivatedCells::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393437"></a>

## FActivatedCells::Remove

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 32 · prototype

```
void FActivatedCells::Remove(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364056)

<a id="sym-1393438"></a>

## FActivatedCells::Contains

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 33 · function

```
bool FActivatedCells::Contains(const UWorldPartitionRuntimeCell * InCell) const
```

Возвращает результат Cells.Contains с аргументами InCell. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Cells.Contains(InCell)
```

<a id="sym-1393439"></a>

## FActivatedCells::OnAddedToWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 34 · prototype

```
void FActivatedCells::OnAddedToWorld(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364058)

<a id="sym-1393440"></a>

## FActivatedCells::OnRemovedFromWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 35 · prototype

```
void FActivatedCells::OnRemovedFromWorld(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364059)

<a id="sym-1393441"></a>

## FActivatedCells::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 36 · prototype

```
void FActivatedCells::Reset()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364057)

<a id="sym-1393442"></a>

## FActivatedCells::GetCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 38 · function

```
const TSet<TObjectPtr<const UWorldPartitionRuntimeCell>> & FActivatedCells::GetCells() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Cells
```

<a id="sym-1393443"></a>

## FActivatedCells::GetPendingAddToWorldCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 39 · function

```
const TSet<const UWorldPartitionRuntimeCell * > & FActivatedCells::GetPendingAddToWorldCells() const
```

Границы Ctags · строки 39–39

```
39 Возвращает PendingAddToWorldCells
```

<a id="sym-1393444"></a>

## FWorldPartitionUpdateStreamingTargetState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 52 · prototype

```
FWorldPartitionUpdateStreamingTargetState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393445"></a>

## FWorldPartitionUpdateStreamingTargetState::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 75 · prototype

```
bool FWorldPartitionUpdateStreamingTargetState::IsEmpty() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364062)

<a id="sym-1393446"></a>

## FWorldPartitionUpdateStreamingTargetState::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 76 · prototype

```
void FWorldPartitionUpdateStreamingTargetState::Reset()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364063)

<a id="sym-1393447"></a>

## FWorldPartitionUpdateStreamingCurrentState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 82 · prototype

```
FWorldPartitionUpdateStreamingCurrentState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393448"></a>

## FWorldPartitionUpdateStreamingCurrentState::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 93 · prototype

```
void FWorldPartitionUpdateStreamingCurrentState::Reset()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364060)

<a id="sym-1393449"></a>

## FWorldPartitionUpdateStreamingCurrentState::CopyFrom

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 94 · prototype

```
void FWorldPartitionUpdateStreamingCurrentState::CopyFrom(const FWorldPartitionUpdateStreamingCurrentState & InCurrentState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364061)

<a id="sym-1393450"></a>

## UWorldPartitionStreamingPolicy::GetIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 103 · prototype

```
bool UWorldPartitionStreamingPolicy::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364019)

<a id="sym-1393451"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 104 · prototype

```
void UWorldPartitionStreamingPolicy::UpdateStreamingState()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364023)

<a id="sym-1393452"></a>

## UWorldPartitionStreamingPolicy::CanAddCellToWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 105 · prototype

```
bool UWorldPartitionStreamingPolicy::CanAddCellToWorld(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364047)

<a id="sym-1393453"></a>

## UWorldPartitionStreamingPolicy::DrawRuntimeHash2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 106 · prototype

```
bool UWorldPartitionStreamingPolicy::DrawRuntimeHash2D(FWorldPartitionDraw2DContext & DrawContext)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364051)

<a id="sym-1393454"></a>

## UWorldPartitionStreamingPolicy::DrawRuntimeHash3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 107 · prototype

```
void UWorldPartitionStreamingPolicy::DrawRuntimeHash3D()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364052)

<a id="sym-1393455"></a>

## UWorldPartitionStreamingPolicy::DrawRuntimeCellsDetails

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 108 · function

```
void UWorldPartitionStreamingPolicy::DrawRuntimeCellsDetails(class UCanvas * Canvas,FVector2D & Offset)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1393456"></a>

## UWorldPartitionStreamingPolicy::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 110 · prototype

```
bool UWorldPartitionStreamingPolicy::IsStreamingCompleted(const TArray<FWorldPartitionStreamingSource> * InStreamingSources) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364048)

<a id="sym-1393457"></a>

## UWorldPartitionStreamingPolicy::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 111 · prototype

```
bool UWorldPartitionStreamingPolicy::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState=true) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364049)

<a id="sym-1393458"></a>

## UWorldPartitionStreamingPolicy::OnCellShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 113 · prototype

```
void UWorldPartitionStreamingPolicy::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364053)

<a id="sym-1393459"></a>

## UWorldPartitionStreamingPolicy::OnCellHidden

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 114 · prototype

```
void UWorldPartitionStreamingPolicy::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364054)

<a id="sym-1393460"></a>

## UWorldPartitionStreamingPolicy::GetRuntimeCellClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 117 · prototype

```
TSubclassOf<class UWorldPartitionRuntimeCell> UWorldPartitionStreamingPolicy::GetRuntimeCellClass() const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1393461"></a>

## UWorldPartitionStreamingPolicy::PrepareActorToCellRemapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 120 · function

```
void UWorldPartitionStreamingPolicy::PrepareActorToCellRemapping()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1393462"></a>

## UWorldPartitionStreamingPolicy::SetContainerResolver

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 121 · function

```
void UWorldPartitionStreamingPolicy::SetContainerResolver(const FWorldPartitionRuntimeContainerResolver & InContainerResolver)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1393463"></a>

## UWorldPartitionStreamingPolicy::RemapSoftObjectPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 122 · function

```
void UWorldPartitionStreamingPolicy::RemapSoftObjectPath(FSoftObjectPath & ObjectPath) const
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1393464"></a>

## UWorldPartitionStreamingPolicy::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 124 · function

```
bool UWorldPartitionStreamingPolicy::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase & OutExternalStreamingObject)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1393465"></a>

## UWorldPartitionStreamingPolicy::ConvertContainerPathToEditorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 125 · function

```
bool UWorldPartitionStreamingPolicy::ConvertContainerPathToEditorPath(const FActorContainerID & InContainerID,const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-1393466"></a>

## UWorldPartitionStreamingPolicy::GetOnScreenMessages

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 129 · prototype

```
void UWorldPartitionStreamingPolicy::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364041)

<a id="sym-1393467"></a>

## UWorldPartitionStreamingPolicy::ConvertEditorPathToRuntimePath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 133 · function

```
bool UWorldPartitionStreamingPolicy::ConvertEditorPathToRuntimePath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1393468"></a>

## UWorldPartitionStreamingPolicy::GetSubObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 134 · function

```
UObject * UWorldPartitionStreamingPolicy::GetSubObject(const TCHAR * SubObjectPath)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-1393469"></a>

## UWorldPartitionStreamingPolicy::GetStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 136 · function

```
const TArray<FWorldPartitionStreamingSource> & UWorldPartitionStreamingPolicy::GetStreamingSources() const
```

Границы Ctags · строки 136–136

```
136 Возвращает CurrentState.StreamingSources
```

<a id="sym-1393470"></a>

## UWorldPartitionStreamingPolicy::GetStreamingPerformance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 138 · function

```
EWorldPartitionStreamingPerformance UWorldPartitionStreamingPolicy::GetStreamingPerformance() const
```

AST · строки 138–138

```
138 Возвращает CurrentStreamingPerformance
```

<a id="sym-1393471"></a>

## UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 140 · prototype

```
bool UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364017)

<a id="sym-1393472"></a>

## UWorldPartitionStreamingPolicy::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 142 · function

```
bool UWorldPartitionStreamingPolicy::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-1393473"></a>

## UWorldPartitionStreamingPolicy::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 143 · function

```
bool UWorldPartitionStreamingPolicy::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-1393474"></a>

## UWorldPartitionStreamingPolicy::SetShouldMergeStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 145 · function

```
void UWorldPartitionStreamingPolicy::SetShouldMergeStreamingSourceInfo(bool bInShouldMergeStreamingSourceInfo)
```

Выполняет присваивание bShouldMergeStreamingSourceInfo из bInShouldMergeStreamingSourceInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в bShouldMergeStreamingSourceInfo значение bInShouldMergeStreamingSourceInfo
```

<a id="sym-1393475"></a>

## UWorldPartitionStreamingPolicy::SetCellStateToLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 148 · prototype

```
void UWorldPartitionStreamingPolicy::SetCellStateToLoaded(const UWorldPartitionRuntimeCell * InCell,int32 & InOutMaxCellsToLoad)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364044)

<a id="sym-1393476"></a>

## UWorldPartitionStreamingPolicy::SetCellStateToActivated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 149 · prototype

```
void UWorldPartitionStreamingPolicy::SetCellStateToActivated(const UWorldPartitionRuntimeCell * InCell,int32 & InOutMaxCellsToLoad)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364045)

<a id="sym-1393477"></a>

## UWorldPartitionStreamingPolicy::SetCellsStateToUnloaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 150 · prototype

```
void UWorldPartitionStreamingPolicy::SetCellsStateToUnloaded(const TArray<TObjectPtr<const UWorldPartitionRuntimeCell>> & ToUnloadCells)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364046)

<a id="sym-1393478"></a>

## UWorldPartitionStreamingPolicy::GetCellsToUpdate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 151 · prototype

```
void UWorldPartitionStreamingPolicy::GetCellsToUpdate(TArray<const UWorldPartitionRuntimeCell * > & OutToLoadCells,TArray<const UWorldPartitionRuntimeCell * > & OutToActivateCells)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364042)

<a id="sym-1393479"></a>

## UWorldPartitionStreamingPolicy::GetCellsToReprioritize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 152 · prototype

```
void UWorldPartitionStreamingPolicy::GetCellsToReprioritize(TArray<const UWorldPartitionRuntimeCell * > & OutToLoadCells,TArray<const UWorldPartitionRuntimeCell * > & OutToActivateCells)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364043)

<a id="sym-1393480"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 153 · prototype

```
void UWorldPartitionStreamingPolicy::UpdateStreamingSources(bool bCanOptimizeUpdate)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364014)

<a id="sym-1393481"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingPerformance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 155 · prototype

```
void UWorldPartitionStreamingPolicy::UpdateStreamingPerformance(EWorldPartitionStreamingPerformance NewStreamingPerformance,bool bBlockOnSlowStreaming)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364040)

<a id="sym-1393482"></a>

## UWorldPartitionStreamingPolicy::IsInBlockTillLevelStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 156 · prototype

```
bool UWorldPartitionStreamingPolicy::IsInBlockTillLevelStreamingCompleted(bool bIsCausedByBadStreamingPerformance=false) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364015)

<a id="sym-1393483"></a>

## UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::FUpdateStreamingStateParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 171 · prototype

```
UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::FUpdateStreamingStateParams(UWorldPartitionStreamingPolicy * InPolicy,const FWorldPartitionUpdateStreamingCurrentState & InCurrentState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364065)

<a id="sym-1393484"></a>

## UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::SetRequiredWorldDataLayersEffectiveStatesCopy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 172 · prototype

```
FUpdateStreamingStateParams & UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::SetRequiredWorldDataLayersEffectiveStatesCopy(bool bInRequiredEffectiveStatesCopy)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364066)

<a id="sym-1393485"></a>

## UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::GetWorldDataLayersEffectiveStates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 200 · function

```
const FWorldDataLayersEffectiveStates & UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::GetWorldDataLayersEffectiveStates() const
```

Возвращает результат WorldDataLayersEffectiveStatesCopy.Get с аргументами WorldDataLayersEffectiveStatesRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–200

```
200 Возвращает WorldDataLayersEffectiveStatesCopy.Get(WorldDataLayersEffectiveStatesRef)
```

<a id="sym-1393486"></a>

## UWorldPartitionStreamingPolicy::ComputeUpdateStreamingHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 207 · prototype

```
uint32 UWorldPartitionStreamingPolicy::ComputeUpdateStreamingHash(bool bCanOptimizeUpdate) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364018)

Комментарий исходника

```
Update optimization
```

<a id="sym-1393487"></a>

## UWorldPartitionStreamingPolicy::ComputeServerStreamingEnabledEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 208 · prototype

```
int32 UWorldPartitionStreamingPolicy::ComputeServerStreamingEnabledEpoch() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364016)

<a id="sym-1393488"></a>

## UWorldPartitionStreamingPolicy::OnStreamingStateUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 210 · prototype

```
void UWorldPartitionStreamingPolicy::OnStreamingStateUpdated()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364036)

<a id="sym-1393489"></a>

## UWorldPartitionStreamingPolicy::OnPreChangeStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 211 · prototype

```
void UWorldPartitionStreamingPolicy::OnPreChangeStreamingContent()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364034)

<a id="sym-1393490"></a>

## UWorldPartitionStreamingPolicy::WaitForAsyncUpdateStreamingState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 212 · prototype

```
bool UWorldPartitionStreamingPolicy::WaitForAsyncUpdateStreamingState()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364035)

<a id="sym-1393491"></a>

## UWorldPartitionStreamingPolicy::PostUpdateStreamingStateInternal_GameThread

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 213 · prototype

```
void UWorldPartitionStreamingPolicy::PostUpdateStreamingStateInternal_GameThread(FWorldPartitionUpdateStreamingTargetState & InOutTargetState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364033)

<a id="sym-1393492"></a>

## UWorldPartitionStreamingPolicy::GetServerDisallowedStreamingOutDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 214 · prototype

```
const TSet<FName> & UWorldPartitionStreamingPolicy::GetServerDisallowedStreamingOutDataLayers() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364022)

<a id="sym-1393493"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 215 · prototype

```
void UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal(const FUpdateStreamingStateParams & InParams,FWorldPartitionUpdateStreamingTargetState & OutTargetState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364024)

<a id="sym-1393494"></a>

## UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingPolicy.h, строка 275 · prototype

```
void UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority(const TSet<const UWorldPartitionRuntimeCell * > & InActivateStreamingCells,const TSet<const UWorldPartitionRuntimeCell * > & InLoadStreamingCells,bool bInShouldMergeStreamingSourceInfo,TArray<TPair<FGuid,float>> * OutTraceData)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364038)

<a id="sym-1393495"></a>

## FSphericalSector::FSphericalSector

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 17 · function

```
FSphericalSector::FSphericalSector(EForceInit)
```

AST · строки 17–22

```
18 Инициализирует — : Center(ForceInit) , Radius(0.0f) , Axis(ForceInit) , Angle(360.0f)
22 Пустое тело функции.
```

<a id="sym-1393496"></a>

## FSphericalSector::FSphericalSector

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 25 · function

```
FSphericalSector::FSphericalSector(const FVector & InCenter,FReal InRadius)
```

AST · строки 25–30

```
26 Инициализирует — : Center(InCenter) , Radius(InRadius) , Axis(FVector::ForwardVector) , Angle(360.0f)
30 Пустое тело функции.
```

<a id="sym-1393497"></a>

## FSphericalSector::FSphericalSector

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 33 · function

```
FSphericalSector::FSphericalSector(const FVector & InCenter,FReal InRadius,const FVector & InAxis,FReal InAngle)
```

AST · строки 33–41

```
34 Инициализирует — : Center(InCenter) , Radius(InRadius) , Axis(InAxis) , Angle(InAngle)
39 Вызывает check(InAxis.IsNormalized())
40 Вызывает check(InAngle >= 0 && InAngle <= 360)
```

<a id="sym-1393498"></a>

## FSphericalSector::SetCenter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 43 · function

```
void FSphericalSector::SetCenter(const FVector & InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в Center значение InCenter
```

<a id="sym-1393499"></a>

## FSphericalSector::GetCenter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 44 · function

```
const FVector & FSphericalSector::GetCenter() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Center
```

<a id="sym-1393500"></a>

## FSphericalSector::SetRadius

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 46 · function

```
void FSphericalSector::SetRadius(FReal InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в Radius значение InRadius
```

<a id="sym-1393501"></a>

## FSphericalSector::GetRadius

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 47 · function

```
FReal FSphericalSector::GetRadius() const
```

AST · строки 47–47

```
47 Возвращает Radius
```

<a id="sym-1393502"></a>

## FSphericalSector::SetAngle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 49 · function

```
void FSphericalSector::SetAngle(FReal InAngle)
```

AST · строки 49–49

```
49 Записывает в Angle значение (InAngle <= 0.0f || InAngle > 360.0f) ? 360.0f : InAngle
```

<a id="sym-1393503"></a>

## FSphericalSector::GetAngle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 50 · function

```
FReal FSphericalSector::GetAngle() const
```

AST · строки 50–50

```
50 Возвращает Angle
```

<a id="sym-1393504"></a>

## FSphericalSector::SetAxis

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 52 · function

```
void FSphericalSector::SetAxis(const FVector & InAxis)
```

AST · строки 52–52

```
52 Записывает в Axis значение InAxis.GetSafeNormal()
```

<a id="sym-1393505"></a>

## FSphericalSector::GetAxis

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 53 · function

```
FVector FSphericalSector::GetAxis() const
```

AST · строки 53–53

```
53 Возвращает Axis
```

<a id="sym-1393506"></a>

## FSphericalSector::GetScaledAxis

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 54 · function

```
FVector FSphericalSector::GetScaledAxis() const
```

AST · строки 54–54

```
54 Возвращает Axis * Radius
```

<a id="sym-1393507"></a>

## FSphericalSector::SetAsSphere

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 56 · function

```
void FSphericalSector::SetAsSphere()
```

Выполняет присваивание Angle из 360.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в Angle значение 360.0f
```

<a id="sym-1393508"></a>

## FSphericalSector::IsSphere

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 57 · function

```
bool FSphericalSector::IsSphere() const
```

AST · строки 57–57

```
57 Возвращает FMath::IsNearlyEqual(Angle, (FReal)360.0)
```

<a id="sym-1393509"></a>

## FSphericalSector::IsNearlyZero

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 59 · function

```
bool FSphericalSector::IsNearlyZero() const
```

AST · строки 59–59

```
59 Возвращает FMath::IsNearlyZero(Radius) || Axis.IsNearlyZero() || FMath::IsNearlyZero(Angle)
```

<a id="sym-1393510"></a>

## FSphericalSector::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 60 · function

```
bool FSphericalSector::IsValid() const
```

AST · строки 60–60

```
60 Возвращает !IsNearlyZero()
```

<a id="sym-1393511"></a>

## FSphericalSector::CalcBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 62 · function

```
FBox FSphericalSector::CalcBounds() const
```

AST · строки 62–66

```
64 Объявляет — const FVector Offset(Radius);
65 Возвращает FBox(Center - Offset, Center + Offset)
```

<a id="sym-1393512"></a>

## FSphericalSector::TransformBy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 69 · function

```
FSphericalSector FSphericalSector::TransformBy(const FTransform & M) const
```

AST · строки 69–72

```
71 Возвращает FSphericalSector(M.TransformPosition(Center), M.GetMaximumAxisScale() * Radius, M.TransformVector(Axis), Angle)
```

<a id="sym-1393513"></a>

## FSphericalSector::BuildDebugMesh

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 75 · prototype

```
TArray<TPair<FVector,FVector>> FSphericalSector::BuildDebugMesh() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364070)

Комментарий исходника

```
Helper method that builds a list of debug display segments
```

<a id="sym-1393514"></a>

## FSphericalSector::IntersectsBox

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 78 · prototype

```
bool FSphericalSector::IntersectsBox(const FBox2D & InBox) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364071)

Комментарий исходника

```
Returns whether spherical sector intersects 2D box
```

<a id="sym-1393515"></a>

## FStreamingSourceShape::FStreamingSourceShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 99 · function

```
FStreamingSourceShape::FStreamingSourceShape()
```

AST · строки 99–107

```
100 Инициализирует — : bUseGridLoadingRange(true) , LoadingRangeScale(1.f) , Radius(10000.0f) , bIsSector(false) , SectorAngle(360.0f) , Location(ForceInitToZero) , Rotation(ForceInitToZero)
107 Пустое тело функции.
```

<a id="sym-1393516"></a>

## FStreamingSourceShape::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 137 · prototype

```
FString FStreamingSourceShape::ToString() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364067)

<a id="sym-1393517"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 139 · function

```
uint32 GetTypeHash(const FStreamingSourceShape & InShape)
```

AST · строки 139–153

```
141 Объявляет — uint32 Hash = GetTypeHash(InShape.bUseGridLoadingRange);
142 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.LoadingRangeScale))
143 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Radius))
144 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.bIsSector))
145 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.SectorAngle))
146 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Location.X))
147 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Location.Y))
148 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Location.Z))
149 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Rotation.Pitch))
150 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Rotation.Yaw))
151 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InShape.Rotation.Roll))
152 Возвращает Hash
```

<a id="sym-1393518"></a>

## FStreamingSourceShapeHelper::IsSourceAffectingGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 167 · function

```
bool FStreamingSourceShapeHelper::IsSourceAffectingGrid(const TSet<FName> & InSourceTargetGrids,EStreamingSourceTargetBehavior InSourceTargetBehavior,FName InGridName)
```

AST · строки 167–180

```
169 Выбор ветви — switch (InSourceTargetBehavior)
171   Ветка EStreamingSourceTargetBehavior::Include
172     Возвращает InSourceTargetGrids.IsEmpty() || InSourceTargetGrids.Contains(InGridName)
173   Ветка EStreamingSourceTargetBehavior::Exclude
174     Возвращает !InSourceTargetGrids.Contains(InGridName)
175   Ветка default
176     Вызывает checkNoEntry()
179 Возвращает false
```

<a id="sym-1393519"></a>

## FStreamingSourceShapeHelper::ForEachShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 182 · function

```
void FStreamingSourceShapeHelper::ForEachShape(float InGridLoadingRange,float InDefaultRadius,bool bInProjectIn2D,const FVector & InLocation,const FRotator & InRotation,const TArray<FStreamingSourceShape> & InShapes,TFunctionRef<void (const FSphericalSector &)> InOperation,float InExtraRadius=0.f,float InExtraAngle=0.f)
```

AST · строки 182–211

```
184 Объявляет — const FTransform Transform(bInProjectIn2D ? FRotator(0, InRotation.Yaw, 0) : InRotation, InLocation);
185 Если (InShapes.IsEmpty())
187   Если ((InDefaultRadius + InExtraRadius) > 0)
189     Объявляет — const FSphericalSector LocalShape(FVector::ZeroVector, InDefaultRadius + InExtraRadius);
190     Вызывает check(LocalShape.IsValid())
192     Вызывает InOperation(LocalShape.TransformBy(Transform))
195 Иначе
197   Перебор — for (const FStreamingSourceShape& Shape : InShapes)
199     Объявляет — const FVector::FReal ShapeRadius = (Shape.bUseGridLoadingRange ? (InGridLoadingRange * Shape.LoadingRangeScale) : Shape.Radius) + InExtraRadius;
200     Объявляет — const FVector::FReal ShapeAngle = Shape.bIsSector ? FMath::Min(Shape.SectorAngle + InExtraAngle, 360.0f) : 360.0f;
201     Объявляет — const FRotator ShapeRotation = bInProjectIn2D ? FRotator(0, Shape.Rotation.Yaw, 0) : Shape.Rotation;
202     Объявляет — const FVector ShapeAxis = ShapeRotation.IsNearlyZero() ? FVector::ForwardVector : ShapeRotation.Vector();
203     Объявляет — const FSphericalSector LocalShape(bInProjectIn2D ? FVector(Shape.Location.X, Shape.Location.Y, 0) : Shape.Location, ShapeRadius, ShapeAxis, ShapeAngle);
205     Если (LocalShape.IsValid())
207       Вызывает InOperation(LocalShape.TransformBy(Transform))
```

<a id="sym-1393520"></a>

## GetStreamingSourceTargetStateName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 224 · function

```
const TCHAR * GetStreamingSourceTargetStateName(EStreamingSourceTargetState StreamingSourceTargetState)
```

AST · строки 224–234

```
226 Выбор ветви — switch(StreamingSourceTargetState)
229   Ветка EStreamingSourceTargetState::Loaded
229     Возвращает TEXT("Loaded")
230   Ветка EStreamingSourceTargetState::Activated
230     Возвращает TEXT("Activated")
231   Ветка default
231     Вызывает check(0)
233 Возвращает TEXT("Invalid")
```

<a id="sym-1393521"></a>

## FWorldPartitionStreamingQuerySource::FWorldPartitionStreamingQuerySource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 244 · function

```
GENERATED_USTRUCT_BODY () FWorldPartitionStreamingQuerySource::FWorldPartitionStreamingQuerySource()
```

AST · строки 244–253

```
245 Инициализирует — : Location(FVector::ZeroVector) , Radius(0.f) , bUseGridLoadingRange(true) , bDataLayersOnly(false) , bIncludeAnyDataLayer(false) , bSpatialQuery(true) , Rotation(ForceInitToZero) , TargetBehavior(EStreamingSourceTargetBehavior::Include)
253 Пустое тело функции.
```

<a id="sym-1393522"></a>

## FWorldPartitionStreamingQuerySource::FWorldPartitionStreamingQuerySource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 255 · function

```
FWorldPartitionStreamingQuerySource::FWorldPartitionStreamingQuerySource(const FVector & InLocation)
```

AST · строки 255–264

```
256 Инициализирует — : Location(InLocation) , Radius(0.f) , bUseGridLoadingRange(true) , bDataLayersOnly(false) , bIncludeAnyDataLayer(false) , bSpatialQuery(true) , Rotation(ForceInitToZero) , TargetBehavior(EStreamingSourceTargetBehavior::Include)
264 Пустое тело функции.
```

<a id="sym-1393523"></a>

## FWorldPartitionStreamingQuerySource::ForEachShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 306 · function

```
void FWorldPartitionStreamingQuerySource::ForEachShape(float InGridLoadingRange,bool bInProjectIn2D,TFunctionRef<void (const FSphericalSector &)> InOperation) const
```

AST · строки 306–312

```
308 Если (bSpatialQuery)
310   Вызывает FStreamingSourceShapeHelper::ForEachShape(InGridLoadingRange, bUseGridLoadingRange ? InGridLoadingRange : Radius, bInProjectIn2D, Location, Rotation, Shapes, InOperation)
```

<a id="sym-1393524"></a>

## FWorldPartitionStreamingQuerySource::ForEachShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 315 · function

```
void FWorldPartitionStreamingQuerySource::ForEachShape(float InGridLoadingRange,FName InGridName,bool bInProjectIn2D,TFunctionRef<void (const FSphericalSector &)> InOperation) const
```

AST · строки 315–321

```
317 Если (FStreamingSourceShapeHelper::IsSourceAffectingGrid(TargetGrids, TargetBehavior, InGridName))
319   Вызывает ForEachShape(InGridLoadingRange, bInProjectIn2D, InOperation)
```

<a id="sym-1393525"></a>

## FWorldPartitionStreamingSource::FWorldPartitionStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 343 · function

```
FWorldPartitionStreamingSource::FWorldPartitionStreamingSource()
```

AST · строки 343–363

```
344 Инициализирует — : Name(NAME_None) , Location(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , TargetState(EStreamingSourceTargetState::Activated) , bBlockOnSlowLoading(false) , Priority(EStreamingSourcePriority::Default) , Velocity(FVector::Zero()) , bUseVelocityContributionToCellsSorting(false) , DebugColor(ForceInit) , TargetBehavior(EStreamingSourceTargetBehavior::Include) , bReplay(false) , bRemote(false) , bForce2D(false) , Hash2D(0) , Hash3D(0) , QuantizedLocation(FVector::ZeroVector) , QuantizedRotation(FRotator::ZeroRotator) , ExtraRadius(0) , ExtraAngle(0)
363 Пустое тело функции.
```

<a id="sym-1393526"></a>

## FWorldPartitionStreamingSource::FWorldPartitionStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 365 · function

```
FWorldPartitionStreamingSource::FWorldPartitionStreamingSource(FName InName,const FVector & InLocation,const FRotator & InRotation,EStreamingSourceTargetState InTargetState,bool bInBlockOnSlowLoading,EStreamingSourcePriority InPriority,bool bRemote,FVector InVelocity=FVector::Zero ())
```

AST · строки 365–385

```
366 Инициализирует — : Name(InName) , Location(InLocation) , Rotation(InRotation) , TargetState(InTargetState) , bBlockOnSlowLoading(bInBlockOnSlowLoading) , Priority(InPriority) , Velocity(InVelocity) , bUseVelocityContributionToCellsSorting(false) , DebugColor(ForceInit) , TargetBehavior(EStreamingSourceTargetBehavior::Include) , bReplay(false) , bRemote(bRemote) , bForce2D(false) , Hash2D(0) , Hash3D(0) , QuantizedLocation(InLocation) , QuantizedRotation(InRotation) , ExtraRadius(0) , ExtraAngle(0)
385 Пустое тело функции.
```

<a id="sym-1393527"></a>

## FWorldPartitionStreamingSource::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 387 · function

```
FColor FWorldPartitionStreamingSource::GetDebugColor() const
```

AST · строки 387–395

```
389 Если (!DebugColor.ToPackedBGRA())
391   Возвращает FColor::MakeRedToGreenColorFromScalar(FRandomStream(Name).GetFraction())
394 Возвращает FColor(DebugColor.R, DebugColor.G, DebugColor.B, 255)
```

<a id="sym-1393528"></a>

## FWorldPartitionStreamingSource::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 397 · prototype

```
void FWorldPartitionStreamingSource::UpdateHash()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364069)

<a id="sym-1393529"></a>

## FWorldPartitionStreamingSource::GetHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 398 · function

```
uint32 FWorldPartitionStreamingSource::GetHash(bool bInclude3DInformation=true) const
```

Выбирает возвращаемое выражение по условию bInclude3DInformation. При истинном условии вычисляется Hash3D, при ложном — Hash2D.

AST · строки 398–398

```
398 Возвращает bInclude3DInformation ? Hash3D : Hash2D
```

<a id="sym-1393530"></a>

## FWorldPartitionStreamingSource::CalcBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 446 · function

```
FBox FWorldPartitionStreamingSource::CalcBounds(float InGridLoadingRange,FName InGridName,bool bCalcIn2D=false) const
```

AST · строки 446–454

```
448 Объявляет — FBox OutBounds(ForceInit);
449 Вызывает ForEachShape(InGridLoadingRange, InGridName, bCalcIn2D, [&OutBounds](const FSphericalSector& Sector) { OutBounds += Sector.CalcBounds(); })
453 Возвращает OutBounds
```

<a id="sym-1393531"></a>

## FWorldPartitionStreamingSource::CalcBounds::__anon0a7134ef0102

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 450 · function

```
FWorldPartitionStreamingSource::CalcBounds::__anon0a7134ef0102(const FSphericalSector& Sector)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [&OutBounds]
451 Обновляет OutBounds операцией += с Sector.CalcBounds()
```

<a id="sym-1393532"></a>

## FWorldPartitionStreamingSource::ForEachShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 457 · function

```
void FWorldPartitionStreamingSource::ForEachShape(float InGridLoadingRange,bool bInProjectIn2D,TFunctionRef<void (const FSphericalSector &)> InOperation) const
```

Передаёт управление FStreamingSourceShapeHelper::ForEachShape с аргументами InGridLoadingRange, InGridLoadingRange, bInProjectIn2D, Location, Rotation, Shapes, InOperation, ExtraRadius, ExtraAngle. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает FStreamingSourceShapeHelper::ForEachShape(InGridLoadingRange, InGridLoadingRange, bInProjectIn2D, Location, Rotation, Shapes, InOperation, ExtraRadius, ExtraAngle)
```

<a id="sym-1393533"></a>

## FWorldPartitionStreamingSource::ForEachShape

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 463 · function

```
void FWorldPartitionStreamingSource::ForEachShape(float InGridLoadingRange,FName InGridName,bool bInProjectIn2D,TFunctionRef<void (const FSphericalSector &)> InOperation) const
```

AST · строки 463–469

```
465 Если (FStreamingSourceShapeHelper::IsSourceAffectingGrid(TargetGrids, TargetBehavior, InGridName))
467   Вызывает FStreamingSourceShapeHelper::ForEachShape(InGridLoadingRange, InGridLoadingRange, bInProjectIn2D, Location, Rotation, Shapes, InOperation, ExtraRadius, ExtraAngle)
```

<a id="sym-1393534"></a>

## FWorldPartitionStreamingSource::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 471 · prototype

```
FString FWorldPartitionStreamingSource::ToString() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364068)

<a id="sym-1393535"></a>

## FWorldPartitionStreamingSource::GetLocationQuantization

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 473 · function

```
int32 FWorldPartitionStreamingSource::GetLocationQuantization()
```

AST · строки 473–473

```
473 Возвращает LocationQuantization
```

<a id="sym-1393536"></a>

## FWorldPartitionStreamingSource::GetRotationQuantization

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 474 · function

```
int32 FWorldPartitionStreamingSource::GetRotationQuantization()
```

AST · строки 474–474

```
474 Возвращает RotationQuantization
```

<a id="sym-1393537"></a>

## FSetStreamingSourceExtraRadius::FSetStreamingSourceExtraRadius

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 504 · function

```
FSetStreamingSourceExtraRadius::FSetStreamingSourceExtraRadius(FWorldPartitionStreamingSource & InStreamingSource,float InExtraRadius)
```

AST · строки 504–510

```
506 Если (ensure(InExtraRadius >= 0.f))
508   Записывает в InStreamingSource.ExtraRadius значение InExtraRadius
```

<a id="sym-1393538"></a>

## FSetStreamingSourceExtraAngle::FSetStreamingSourceExtraAngle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 518 · function

```
FSetStreamingSourceExtraAngle::FSetStreamingSourceExtraAngle(FWorldPartitionStreamingSource & InStreamingSource,float InExtraAngle)
```

AST · строки 518–524

```
520 Если (ensure(InExtraAngle >= 0.f))
522   Записывает в InStreamingSource.ExtraAngle значение InExtraAngle
```

<a id="sym-1393539"></a>

## IWorldPartitionStreamingSourceProvider::GetStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 534 · function

```
bool IWorldPartitionStreamingSourceProvider::GetStreamingSource(FWorldPartitionStreamingSource & StreamingSource) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 534–537

```
536 Возвращает false
```

<a id="sym-1393540"></a>

## IWorldPartitionStreamingSourceProvider::GetStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 539 · function

```
bool IWorldPartitionStreamingSourceProvider::GetStreamingSources(TArray<FWorldPartitionStreamingSource> & StreamingSources) const
```

AST · строки 539–548

```
541 Объявляет — FWorldPartitionStreamingSource StreamingSource;
542 Если (GetStreamingSource(StreamingSource))
544   Вызывает StreamingSources.Add(MoveTemp(StreamingSource))
545   Возвращает true
547 Возвращает false
```

<a id="sym-1393541"></a>

## IWorldPartitionStreamingSourceProvider::GetStreamingSourceOwner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingSource.h, строка 550 · function

```
const UObject * IWorldPartitionStreamingSourceProvider::GetStreamingSourceOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 550–550

```
550 Возвращает nullptr
```

<a id="sym-1393542"></a>

## FWorldPartitionStreamingTrace::TraceStreamingStateChange

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 21 · prototype

```
void FWorldPartitionStreamingTrace::TraceStreamingStateChange(const UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ELevelStreamingState InState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364073)

<a id="sym-1393543"></a>

## FWorldPartitionStreamingTrace::TraceStreamingSourceUpdate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 22 · prototype

```
void FWorldPartitionStreamingTrace::TraceStreamingSourceUpdate(const UWorld * InWorld,const FWorldPartitionStreamingSource & InStreamingSource)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364075)

<a id="sym-1393544"></a>

## FWorldPartitionStreamingTrace::EndStreamingSourceUpdates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 23 · prototype

```
void FWorldPartitionStreamingTrace::EndStreamingSourceUpdates(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364076)

<a id="sym-1393545"></a>

## FWorldPartitionStreamingTrace::TraceStreamingContainerPriorities

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 25 · prototype

```
void FWorldPartitionStreamingTrace::TraceStreamingContainerPriorities(const UWorld * InWorld,TArrayView<const TPair<FGuid,float>> InCellPriorities)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364077)

<a id="sym-1393546"></a>

## FWorldPartitionStreamingTrace::GetStreamingContainerState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 29 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE::WorldStreamingTrace::EStreamingContainerState FWorldPartitionStreamingTrace::GetStreamingContainerState(ELevelStreamingState InState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1393547"></a>

## FWorldPartitionStreamingTrace::EnsureContainerHierarchyDescribed

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionStreamingTrace.h, строка 33 · prototype

```
void FWorldPartitionStreamingTrace::EnsureContainerHierarchyDescribed(UWorldStreamingTraceSubsystem * InSubsystem,uint64 InCellId,const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364074)

<a id="sym-1393548"></a>

## FStreamingSourceVelocity::FStreamingSourceVelocity

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 34 · prototype

```
FStreamingSourceVelocity::FStreamingSourceVelocity(const FName & InSourceName)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364162)

<a id="sym-1393549"></a>

## FStreamingSourceVelocity::Invalidate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 35 · function

```
void FStreamingSourceVelocity::Invalidate()
```

Выполняет присваивание bIsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bIsValid значение false
```

<a id="sym-1393550"></a>

## FStreamingSourceVelocity::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 36 · function

```
bool FStreamingSourceVelocity::IsValid()
```

AST · строки 36–36

```
36 Возвращает bIsValid
```

<a id="sym-1393551"></a>

## FStreamingSourceVelocity::GetAverageVelocity

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 37 · prototype

```
FVector FStreamingSourceVelocity::GetAverageVelocity(const FVector & NewPosition,double CurrentTime)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364163)

<a id="sym-1393552"></a>

## UWorldPartitionSubsystem::UWorldPartitionSubsystem

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 68 · prototype

```
UWorldPartitionSubsystem::UWorldPartitionSubsystem()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364091)

<a id="sym-1393553"></a>

## UWorldPartitionSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 71 · prototype

```
void UWorldPartitionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364101)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1393554"></a>

## UWorldPartitionSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 72 · prototype

```
void UWorldPartitionSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364102)

<a id="sym-1393555"></a>

## UWorldPartitionSubsystem::OnWorldBeginPlay

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 76 · prototype

```
void UWorldPartitionSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364140)

Комментарий исходника

```
~ Begin UWorldSubsystem Interface.
```

<a id="sym-1393556"></a>

## UWorldPartitionSubsystem::OnWorldComponentsUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 77 · prototype

```
void UWorldPartitionSubsystem::OnWorldComponentsUpdated(UWorld & World)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364142)

<a id="sym-1393557"></a>

## UWorldPartitionSubsystem::OnUpdateStreamingState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 81 · prototype

```
void UWorldPartitionSubsystem::OnUpdateStreamingState()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364141)

Комментарий исходника

```
~Begin IStreamingWorldSubsystemInterface
```

<a id="sym-1393558"></a>

## UWorldPartitionSubsystem::Tick

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 85 · prototype

```
void UWorldPartitionSubsystem::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364123)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-1393559"></a>

## UWorldPartitionSubsystem::IsTickableInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 86 · function

```
bool UWorldPartitionSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1393560"></a>

## UWorldPartitionSubsystem::GetTickableTickType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 87 · prototype

```
ETickableTickType UWorldPartitionSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364124)

<a id="sym-1393561"></a>

## UWorldPartitionSubsystem::GetStatId

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 88 · prototype

```
TStatId UWorldPartitionSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364125)

<a id="sym-1393562"></a>

## UWorldPartitionSubsystem::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 92 · prototype

```
bool UWorldPartitionSubsystem::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364128)

<a id="sym-1393563"></a>

## UWorldPartitionSubsystem::IsAllStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 96 · prototype

```
bool UWorldPartitionSubsystem::IsAllStreamingCompleted()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364126)

Комментарий исходника

```
Returns true if world partition is done streaming levels, adding them to the world or removing them from the world.
```

<a id="sym-1393564"></a>

## UWorldPartitionSubsystem::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 102 · prototype

```
bool UWorldPartitionSubsystem::IsStreamingCompleted(const IWorldPartitionStreamingSourceProvider * InStreamingSourceProvider=nullptr) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364127)

Комментарий исходника

```
Returns true if world partition is done streaming levels, adding them to the world or removing them from the world. 
When provided, the test is reduced to streaming levels affected by the optional streaming source provider.
```

<a id="sym-1393565"></a>

## UWorldPartitionSubsystem::DumpStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 104 · prototype

```
void UWorldPartitionSubsystem::DumpStreamingSources(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364132)

<a id="sym-1393566"></a>

## UWorldPartitionSubsystem::DumpWorldPartitions

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 105 · prototype

```
void UWorldPartitionSubsystem::DumpWorldPartitions(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364129)

<a id="sym-1393567"></a>

## UWorldPartitionSubsystem::GetStreamingSourceProviders

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 107 · prototype

```
TSet<IWorldPartitionStreamingSourceProvider * > UWorldPartitionSubsystem::GetStreamingSourceProviders() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364122)

<a id="sym-1393568"></a>

## UWorldPartitionSubsystem::RegisterStreamingSourceProvider

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 108 · prototype

```
void UWorldPartitionSubsystem::RegisterStreamingSourceProvider(IWorldPartitionStreamingSourceProvider * StreamingSource)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364119)

<a id="sym-1393569"></a>

## UWorldPartitionSubsystem::IsStreamingSourceProviderRegistered

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 109 · prototype

```
bool UWorldPartitionSubsystem::IsStreamingSourceProviderRegistered(IWorldPartitionStreamingSourceProvider * StreamingSource) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364120)

<a id="sym-1393570"></a>

## UWorldPartitionSubsystem::UnregisterStreamingSourceProvider

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 110 · prototype

```
bool UWorldPartitionSubsystem::UnregisterStreamingSourceProvider(IWorldPartitionStreamingSourceProvider * StreamingSource)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364121)

<a id="sym-1393571"></a>

## UWorldPartitionSubsystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 112 · prototype

```
UWorldPartitionSubsystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FWorldPartitionStreamingSourceProviderFilter,const IWorldPartitionStreamingSourceProvider *)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FWorldPartitionStreamingSourceProviderFilter,const IWorldPartitionStreamingSourceProvider *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1393572"></a>

## UWorldPartitionSubsystem::OnIsStreamingSourceProviderFiltered

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 113 · function

```
FWorldPartitionStreamingSourceProviderFilter & UWorldPartitionSubsystem::OnIsStreamingSourceProviderFiltered()
```

Границы Ctags · строки 113–113

```
113 Возвращает IsStreamingSourceProviderFiltered
```

<a id="sym-1393573"></a>

## UWorldPartitionSubsystem::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 115 · prototype

```
UWorldPartitionSubsystem::DECLARE_MULTICAST_DELEGATE(FWorldPartitionStreamingStateUpdated)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionStreamingStateUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1393574"></a>

## UWorldPartitionSubsystem::OnStreamingStateUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 116 · function

```
FWorldPartitionStreamingStateUpdated & UWorldPartitionSubsystem::OnStreamingStateUpdated()
```

Границы Ctags · строки 116–116

```
116 Возвращает StreamingStateUpdated
```

<a id="sym-1393575"></a>

## UWorldPartitionSubsystem::ForEachWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 121 · prototype

```
void UWorldPartitionSubsystem::ForEachWorldPartition(TFunctionRef<bool (UWorldPartition *)> Func)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364104)

<a id="sym-1393576"></a>

## UWorldPartitionSubsystem::SetOverrideLoadingRange

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 124 · prototype

```
void UWorldPartitionSubsystem::SetOverrideLoadingRange(FName Name,int32 LoadingRange)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364105)

<a id="sym-1393577"></a>

## UWorldPartitionSubsystem::GetOverrideLoadingRange

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 125 · prototype

```
bool UWorldPartitionSubsystem::GetOverrideLoadingRange(FName Name,int32 & LoadingRange)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364106)

<a id="sym-1393578"></a>

## UWorldPartitionSubsystem::GetOverriddenLoadingRangesEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 126 · prototype

```
uint32 UWorldPartitionSubsystem::GetOverriddenLoadingRangesEpoch()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364107)

<a id="sym-1393579"></a>

## UWorldPartitionSubsystem::GetWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 130 · prototype

```
FWorldPartitionActorFilter UWorldPartitionSubsystem::GetWorldPartitionActorFilter(const FString & InWorldPackage,EWorldPartitionActorFilterType InFilterTypes=EWorldPartitionActorFilterType::Loading) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364094)

<a id="sym-1393580"></a>

## UWorldPartitionSubsystem::GetFilteredActorsPerContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 131 · prototype

```
TMap<FActorContainerID,TSet<FGuid>> UWorldPartitionSubsystem::GetFilteredActorsPerContainer(const FActorContainerID & InContainerID,const FString & InWorldPackage,const FWorldPartitionActorFilter & InActorFilter,EWorldPartitionActorFilterType InFilterTypes=EWorldPartitionActorFilterType::Loading)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364096)

<a id="sym-1393581"></a>

## UWorldPartitionSubsystem::IsRunningConvertWorldPartitionCommandlet

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 133 · prototype

```
bool UWorldPartitionSubsystem::IsRunningConvertWorldPartitionCommandlet()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364100)

<a id="sym-1393582"></a>

## UWorldPartitionSubsystem::GetDynamicLoadingRangeScales

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 136 · function

```
const FDynamicLoadingRangeScales & UWorldPartitionSubsystem::GetDynamicLoadingRangeScales() const
```

Границы Ctags · строки 136–136

```
136 Возвращает LoadingRangeScales
```

<a id="sym-1393583"></a>

## UWorldPartitionSubsystem::GetWorldPartitionActorFilterInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 141 · prototype

```
FWorldPartitionActorFilter UWorldPartitionSubsystem::GetWorldPartitionActorFilterInternal(const FString & InWorldPackage,EWorldPartitionActorFilterType InFilterTypes,TSet<FString> & InOutVisitedPackageStack) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364095)

<a id="sym-1393584"></a>

## UWorldPartitionSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 146 · prototype

```
bool UWorldPartitionSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364103)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1393585"></a>

## UWorldPartitionSubsystem::UpdateStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 157 · prototype

```
void UWorldPartitionSubsystem::UpdateStreamingSources()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364136)

Комментарий исходника

```
Streaming Sources
```

<a id="sym-1393586"></a>

## UWorldPartitionSubsystem::GetStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 158 · prototype

```
void UWorldPartitionSubsystem::GetStreamingSources(const UWorldPartition * InWorldPartition,TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364137)

<a id="sym-1393587"></a>

## UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 159 · prototype

```
void UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity(const UWorldPartition * InWorldPartition,TArray<FWorldPartitionStreamingSource> & InOutStreamingSources) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364138)

<a id="sym-1393588"></a>

## UWorldPartitionSubsystem::GetStreamingSourcesHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 160 · function

```
uint32 UWorldPartitionSubsystem::GetStreamingSourcesHash() const
```

AST · строки 160–160

```
160 Возвращает StreamingSourcesHash
```

<a id="sym-1393589"></a>

## UWorldPartitionSubsystem::OnStartGameInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 163 · prototype

```
void UWorldPartitionSubsystem::OnStartGameInstance(UGameInstance * GameInstance)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364108)

<a id="sym-1393590"></a>

## UWorldPartitionSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 165 · prototype

```
void UWorldPartitionSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364109)

<a id="sym-1393591"></a>

## UWorldPartitionSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 166 · prototype

```
void UWorldPartitionSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364110)

<a id="sym-1393592"></a>

## UWorldPartitionSubsystem::OnLevelStreamingStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 167 · prototype

```
void UWorldPartitionSubsystem::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PreviousState,ELevelStreamingState NewState)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364115)

<a id="sym-1393593"></a>

## UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 168 · prototype

```
void UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLevelIfLoaded,ELevelStreamingState InCurrentState,ELevelStreamingTargetState InPrevTarget,ELevelStreamingTargetState InNewTarget)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364118)

<a id="sym-1393594"></a>

## UWorldPartitionSubsystem::OnLevelBeginMakingVisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 169 · prototype

```
void UWorldPartitionSubsystem::OnLevelBeginMakingVisible(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364116)

<a id="sym-1393595"></a>

## UWorldPartitionSubsystem::OnLevelBeginMakingInvisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 170 · prototype

```
void UWorldPartitionSubsystem::OnLevelBeginMakingInvisible(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364117)

<a id="sym-1393596"></a>

## UWorldPartitionSubsystem::UpdateLoadingAndPendingLoadStreamingLevels

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 171 · prototype

```
void UWorldPartitionSubsystem::UpdateLoadingAndPendingLoadStreamingLevels(const ULevelStreaming * InStreamingLevel)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364114)

<a id="sym-1393597"></a>

## UWorldPartitionSubsystem::IncrementalUpdateStreamingState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 172 · prototype

```
bool UWorldPartitionSubsystem::IncrementalUpdateStreamingState()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364143)

<a id="sym-1393598"></a>

## UWorldPartitionSubsystem::GetServerClientsVisibleLevelsHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 175 · function

```
uint32 UWorldPartitionSubsystem::GetServerClientsVisibleLevelsHash() const
```

AST · строки 175–175

```
175 Возвращает ServerClientsVisibleLevelsHash
```

<a id="sym-1393599"></a>

## UWorldPartitionSubsystem::UpdateServerClientsVisibleLevelNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 176 · prototype

```
void UWorldPartitionSubsystem::UpdateServerClientsVisibleLevelNames()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364135)

<a id="sym-1393600"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 178 · prototype

```
void UWorldPartitionSubsystem::UpdateStreamingStateInternal(const UWorld * InWorld,UWorldPartition * InWorldPartition=nullptr)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364145)

<a id="sym-1393601"></a>

## UWorldPartitionSubsystem::IsServer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 179 · prototype

```
bool UWorldPartitionSubsystem::IsServer(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364133)

<a id="sym-1393602"></a>

## UWorldPartitionSubsystem::HasAnyWorldPartitionServerStreamingEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 181 · prototype

```
bool UWorldPartitionSubsystem::HasAnyWorldPartitionServerStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364134)

<a id="sym-1393603"></a>

## UWorldPartitionSubsystem::HasUninitializationPendingStreamingLevels

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 182 · prototype

```
bool UWorldPartitionSubsystem::HasUninitializationPendingStreamingLevels(const UWorldPartition * InWorldPartition) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364112)

<a id="sym-1393604"></a>

## UWorldPartitionSubsystem::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 184 · prototype

```
UWorldPartition * UWorldPartitionSubsystem::GetWorldPartition()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364092)

<a id="sym-1393605"></a>

## UWorldPartitionSubsystem::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 185 · prototype

```
const UWorldPartition * UWorldPartitionSubsystem::GetWorldPartition() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364093)

<a id="sym-1393606"></a>

## UWorldPartitionSubsystem::CanDebugDraw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 186 · prototype

```
bool UWorldPartitionSubsystem::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364152)

<a id="sym-1393607"></a>

## UWorldPartitionSubsystem::Draw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 187 · prototype

```
void UWorldPartitionSubsystem::Draw(class UCanvas * Canvas,class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364153)

<a id="sym-1393608"></a>

## UWorldPartitionSubsystem::DrawStreamingStatusLegend

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 188 · prototype

```
void UWorldPartitionSubsystem::DrawStreamingStatusLegend(class UCanvas * Canvas,FVector2D & Offset,const UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364158)

<a id="sym-1393609"></a>

## UWorldPartitionSubsystem::InitDynamicLoadingRangeScale

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 194 · prototype

```
void UWorldPartitionSubsystem::InitDynamicLoadingRangeScale()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364160)

Комментарий исходника

```
If enabled, compute a linear loading range scaling ramp to boost initial PIE availability, at the cost of popping.
```

<a id="sym-1393610"></a>

## UWorldPartitionSubsystem::UpdateDynamicLoadingRangeScale

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionSubsystem.h, строка 195 · prototype

```
void UWorldPartitionSubsystem::UpdateDynamicLoadingRangeScale()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364161)

<a id="sym-1393611"></a>

## FWorldPartitionUtils::FSimulateCookedSession::FSimulateCookedSession

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 32 · prototype

```
FWorldPartitionUtils::FSimulateCookedSession::FSimulateCookedSession(UWorld * InWorld,const FSimulateCookSessionParams & Params=FSimulateCookSessionParams ())
```

[Разбор связанной реализации](symbols-1365.md#sym-1364164)

<a id="sym-1393612"></a>

## FWorldPartitionUtils::FSimulateCookedSession::~FSimulateCookedSession

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 33 · prototype

```
FWorldPartitionUtils::FSimulateCookedSession::~FSimulateCookedSession()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364166)

<a id="sym-1393613"></a>

## FWorldPartitionUtils::FSimulateCookedSession::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 35 · function

```
bool FWorldPartitionUtils::FSimulateCookedSession::IsValid() const
```

AST · строки 35–35

```
35 Возвращает !!CookContext
```

<a id="sym-1393614"></a>

## FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 36 · prototype

```
bool FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells(TFunctionRef<void (const IWorldPartitionCell *)> Func)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364167)

<a id="sym-1393615"></a>

## FWorldPartitionUtils::FSimulateCookedSession::GetIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 37 · prototype

```
bool FWorldPartitionUtils::FSimulateCookedSession::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364169)

<a id="sym-1393616"></a>

## FWorldPartitionUtils::FSimulateCookedSession::SimulateCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 40 · prototype

```
bool FWorldPartitionUtils::FSimulateCookedSession::SimulateCook(const FSimulateCookSessionParams & Params)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364165)

<a id="sym-1393617"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 51 · prototype

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const T & Value)
```

Комментарий исходника

```
Hash helpers
```

<a id="sym-1393618"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 53 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FGuid & Value)
```

AST · строки 53–57

```
55 Операция — static_assert(sizeof(FGuid) == 4 * sizeof(uint32));
56 Вызывает Builder.Update(&Value, sizeof(FGuid))
```

<a id="sym-1393619"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 59 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FName & Value)
```

AST · строки 59–64

```
61 Объявляет — TCHAR NameBuffer[FName::StringBufferSize];
62 Объявляет — uint32 Length = Value.ToStringTruncate(NameBuffer);
63 Вызывает Builder.Update(MakeMemoryView(NameBuffer, Length * sizeof(TCHAR)))
```

<a id="sym-1393620"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 66 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FString & Value)
```

AST · строки 66–69

```
68 Вызывает Builder.Update(*Value, Value.Len() * sizeof(FString::ElementType))
```

<a id="sym-1393621"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 72 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FTopLevelAssetPath & Value)
```

AST · строки 72–76

```
74 Вызывает UpdateHash(Builder, Value.GetPackageName())
75 Вызывает UpdateHash(Builder, Value.GetAssetName())
```

<a id="sym-1393622"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 78 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FTransform & Value)
```

AST · строки 78–81

```
80 Вызывает Builder.Update(&Value, sizeof(FTransform))
```

<a id="sym-1393623"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 83 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,bool Value)
```

AST · строки 83–86

```
85 Вызывает Builder.Update(&Value, sizeof(bool))
```

<a id="sym-1393624"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 89 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const FActorContainerID & Value)
```

AST · строки 89–93

```
91 Операция — static_assert(sizeof(FActorContainerID) == sizeof(FGuid));
92 Вызывает Builder.Update(&Value, sizeof(FGuid))
```

<a id="sym-1393625"></a>

## UE::Private::WorldPartition::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionUtils.h, строка 95 · function

```
void UE::Private::WorldPartition::UpdateHash(HashBuilder & Builder,const TArray<T> & Values)
```

AST · строки 95–101

```
97 Перебор — for (const T& Val : Values)
99   Вызывает UpdateHash(Builder, Val)
```

<a id="sym-1393626"></a>

## ADEPRECATED_WorldPartitionVolume::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionVolume.h, строка 18 · function

```
bool ADEPRECATED_WorldPartitionVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-1393627"></a>

## ADEPRECATED_WorldPartitionVolume::IsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionVolume.h, строка 23 · function

```
bool ADEPRECATED_WorldPartitionVolume::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1393628"></a>

## ADEPRECATED_WorldPartitionVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionVolume.h, строка 25 · function

```
bool ADEPRECATED_WorldPartitionVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1393629"></a>

## FkHitResult::FkHitResult

Source/Runtime/Engine/Public/kDOP.h, строка 23 · function

```
FkHitResult::FkHitResult()
```

AST · строки 23–28

```
24 Инициализирует — : Normal (0,0,0,0) , Time (1.0f) , Item (INDEX_NONE)
27 Пустое тело функции.
```

<a id="sym-1393630"></a>

## TTraversalHistory::TTraversalHistory

Source/Runtime/Engine/Public/kDOP.h, строка 83 · function

```
TTraversalHistory::TTraversalHistory()
```

AST · строки 83–90

```
85 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeHistoryLength; NodeIndex++)
88   Записывает в Nodes[NodeIndex] значение 0xFFFFFFFF
```

<a id="sym-1393631"></a>

## TTraversalHistory::AddNode

Source/Runtime/Engine/Public/kDOP.h, строка 92 · function

```
TTraversalHistory TTraversalHistory::AddNode(KDOP_IDX_TYPE NewNodeIndex) const
```

AST · строки 92–100

```
94 Объявляет — TTraversalHistory NewHistory;
96 Вызывает CopyAssignItems(NewHistory.Nodes + 1, Nodes, NodeHistoryLength - 1)
98 Записывает в NewHistory.Nodes[0] значение NewNodeIndex
99 Возвращает NewHistory
```

<a id="sym-1393632"></a>

## TTraversalHistory::GetOldestNode

Source/Runtime/Engine/Public/kDOP.h, строка 102 · function

```
KDOP_IDX_TYPE TTraversalHistory::GetOldestNode() const
```

AST · строки 102–106

```
105 Возвращает Nodes[NodeHistoryLength - 1]
```

<a id="sym-1393633"></a>

## appLineCheckTriangle

Source/Runtime/Engine/Public/kDOP.h, строка 122 · function

```
bool appLineCheckTriangle(const FVector4 & Start,const FVector4 & End,const FVector4 & Dir,const FVector4 & V0,const FVector4 & V1,const FVector4 & V2,const FVector4 & Normal,float & IntersectionTime)
```

AST с фрагментами · строки 122–166

```
124 Объявляет — const float StartDist = FPlane(Normal).PlaneDot(Start);
125 Объявляет — const float EndDist = FPlane(Normal).PlaneDot(End);
128 Ветка препроцессора — #if 1
129   Если ((StartDist == EndDist) || (StartDist < -0.001f && EndDist < -0.001f) || (StartDist > 0.001f && EndDist > 0.001f))
131     Если ( (StartDist * EndDist) > -0.0001f )
131       Операция — 
134 Возвращает false
138 Объявляет — float Time = -StartDist / (EndDist - StartDist);
141 Если (Time < 0.f || Time >= IntersectionTime)
143   Возвращает false
147 Объявляет — const FVector4& Intersection = Start + Dir * Time;
148 Объявляет — const FVector4* Verts[3] = { &V0, &V1, &V2 };
154 Цикл — for( int32 SideIndex = 0; SideIndex < 3; SideIndex++ )
156   Объявляет — const FVector4& SideDirection = Normal ^ (*Verts[(SideIndex + 1) % 3] - *Verts[SideIndex]);
157   Объявляет — const float SideW = Dot3(SideDirection, *Verts[SideIndex]);
158   Объявляет — const float DotW = Dot3(SideDirection, Intersection);
159   Если ((DotW - SideW) >= 0.001f)
161     Возвращает false
164 Записывает в IntersectionTime значение Time
165 Возвращает true
```

<a id="sym-1393634"></a>

## appLineCheckTriangleSOA

Source/Runtime/Engine/Public/kDOP.h, строка 190 · function

```
int32 appLineCheckTriangleSOA(const FVector3SOA & Start,const FVector3SOA & End,const FVector3SOA & Dir,const FTriangleSOA & Triangle4,float & InOutIntersectionTime)
```

AST · строки 190–268

```
192 Объявляет — VectorRegister TriangleMask;
194 Объявляет — VectorRegister StartDist;
195 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.X, Start.X, Triangle4.Normals.W )
196 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.Y, Start.Y, StartDist )
197 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.Z, Start.Z, StartDist )
199 Объявляет — VectorRegister EndDist;
200 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.X, End.X, Triangle4.Normals.W )
201 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.Y, End.Y, EndDist )
202 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.Z, End.Z, EndDist )
205 Записывает в TriangleMask значение VectorMask_LE( VectorMultiply( StartDist, EndDist ), GSmallNegativeNumber )
206 Если ( VectorMaskBits(TriangleMask) == 0 )
208   Возвращает -1
212 Объявляет — VectorRegister Time = VectorDivide( StartDist, VectorSubtract(StartDist, EndDist) );
215 Объявляет — VectorRegister IntersectionTime = VectorLoadFloat1( &InOutIntersectionTime );
216 Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorMask_GE( Time, VectorZero() ) )
217 Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorMask_LT( Time, IntersectionTime ) )
218 Если ( VectorMaskBits(TriangleMask) == 0 )
220   Возвращает -1
224 Объявляет — const VectorRegister IntersectionX = VectorMultiplyAdd( Dir.X, Time, Start.X );
225 Объявляет — const VectorRegister IntersectionY = VectorMultiplyAdd( Dir.Y, Time, Start.Y );
226 Объявляет — const VectorRegister IntersectionZ = VectorMultiplyAdd( Dir.Z, Time, Start.Z );
229 Цикл — for( int32 SideIndex = 0; SideIndex < 3; SideIndex++ )
231   Объявляет — const VectorRegister EdgeX = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].X, Triangle4.Positions[SideIndex].X );
232   Объявляет — const VectorRegister EdgeY = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].Y, Triangle4.Positions[SideIndex].Y );
233   Объявляет — const VectorRegister EdgeZ = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].Z, Triangle4.Positions[SideIndex].Z );
234   Объявляет — const VectorRegister SideDirectionX = VectorNegateMultiplyAdd( Triangle4.Normals.Z, EdgeY, VectorMultiply( Triangle4.Normals.Y, EdgeZ ) );
235   Объявляет — const VectorRegister SideDirectionY = VectorNegateMultiplyAdd( Triangle4.Normals.X, EdgeZ, VectorMultiply( Triangle4.Normals.Z, EdgeX ) );
236   Объявляет — const VectorRegister SideDirectionZ = VectorNegateMultiplyAdd( Triangle4.Normals.Y, EdgeX, VectorMultiply( Triangle4.Normals.X, EdgeY ) );
237   Объявляет — VectorRegister SideW;
238   Записывает в SideW значение VectorMultiply( SideDirectionX, Triangle4.Positions[SideIndex].X )
239   Записывает в SideW значение VectorMultiplyAdd( SideDirectionY, Triangle4.Positions[SideIndex].Y, SideW )
240   Записывает в SideW значение VectorMultiplyAdd( SideDirectionZ, Triangle4.Positions[SideIndex].Z, SideW )
241   Объявляет — VectorRegister DotW;
242   Записывает в DotW значение VectorMultiply( SideDirectionX, IntersectionX )
243   Записывает в DotW значение VectorMultiplyAdd( SideDirectionY, IntersectionY, DotW )
244   Записывает в DotW значение VectorMultiplyAdd( SideDirectionZ, IntersectionZ, DotW )
245   Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorMask_LT( VectorSubtract(DotW, SideW), GSmallNumber ) )
246   Если ( VectorMaskBits(TriangleMask) == 0 )
248     Возвращает -1
253 Записывает в Time значение VectorSelect( TriangleMask, Time, VectorOne() )
256 Объявляет — VectorRegister BestTimes = VectorMin( Time, VectorSwizzle(Time, 2, 3, 0, 0) );
257 Записывает в BestTimes значение VectorMin( BestTimes, VectorSwizzle(BestTimes, 1, 0, 0, 0) )
258 Записывает в IntersectionTime значение VectorReplicate( BestTimes, 0 )
262 Объявляет — int32 SubIndex = VectorMaskBits( VectorMask_EQ( Time, IntersectionTime ) );
263 Записывает в SubIndex значение appCountTrailingZeros( SubIndex )
266 Вызывает VectorStoreFloat1( IntersectionTime, &InOutIntersectionTime )
267 Возвращает SubIndex
```

<a id="sym-1393635"></a>

## FkDOPBuildCollisionTriangle::GetCentroid

Source/Runtime/Engine/Public/kDOP.h, строка 291 · function

```
FVector4 FkDOPBuildCollisionTriangle::GetCentroid() const
```

AST · строки 291–294

```
293 Возвращает (V0 + V1 + V2) / 3.f
```

<a id="sym-1393636"></a>

## FkDOPBuildCollisionTriangle::GetLocalNormal

Source/Runtime/Engine/Public/kDOP.h, строка 295 · function

```
FVector4 FkDOPBuildCollisionTriangle::GetLocalNormal() const
```

AST · строки 295–300

```
297 Объявляет — FVector4 LocalNormal = ((V1 - V2) ^ (V0 - V2)).GetSafeNormal();
298 Записывает в LocalNormal.W значение Dot3(V0, LocalNormal)
299 Возвращает LocalNormal
```

<a id="sym-1393637"></a>

## FkDOPBuildCollisionTriangle::FkDOPBuildCollisionTriangle

Source/Runtime/Engine/Public/kDOP.h, строка 306 · function

```
FkDOPBuildCollisionTriangle::FkDOPBuildCollisionTriangle(KDOP_IDX_TYPE InMaterialIndex,const FVector4 & vert0,const FVector4 & vert1,const FVector4 & vert2)
```

AST · строки 306–312

```
308 Инициализирует — : V0(vert0), V1(vert1), V2(vert2), MaterialIndex(InMaterialIndex)
311 Пустое тело функции.
```

<a id="sym-1393638"></a>

## FFourBox::SetBox

Source/Runtime/Engine/Public/kDOP.h, строка 341 · function

```
void FFourBox::SetBox(int32 BoundingVolumeIndex,const FBox & Box)
```

AST · строки 341–349

```
343 Записывает в Min[0].Component(BoundingVolumeIndex) значение Box.Min.X
344 Записывает в Min[1].Component(BoundingVolumeIndex) значение Box.Min.Y
345 Записывает в Min[2].Component(BoundingVolumeIndex) значение Box.Min.Z
346 Записывает в Max[0].Component(BoundingVolumeIndex) значение Box.Max.X
347 Записывает в Max[1].Component(BoundingVolumeIndex) значение Box.Max.Y
348 Записывает в Max[2].Component(BoundingVolumeIndex) значение Box.Max.Z
```

<a id="sym-1393639"></a>

## FFourBox::GetBox

Source/Runtime/Engine/Public/kDOP.h, строка 358 · function

```
FBox FFourBox::GetBox(int32 BoundingVolumeIndex)
```

AST · строки 358–364

```
360 Объявляет — FBox Box;
361 Записывает в Box.Min значение FVector4(Min[0][BoundingVolumeIndex],Min[1][BoundingVolumeIndex],Min[2][BoundingVolumeIndex],1)
362 Записывает в Box.Max значение FVector4(Max[0][BoundingVolumeIndex],Max[1][BoundingVolumeIndex],Max[2][BoundingVolumeIndex],1)
363 Возвращает Box
```

<a id="sym-1393640"></a>

## TkDOPNode::TkDOPNode

Source/Runtime/Engine/Public/kDOP.h, строка 413 · function

```
TkDOPNode::TkDOPNode()
```

AST · строки 413–417

```
415 Записывает в n.LeftNode значение ((KDOP_IDX_TYPE) -1)
416 Записывает в n.RightNode значение ((KDOP_IDX_TYPE) -1)
```

<a id="sym-1393641"></a>

## TkDOPNode::SplitTriangleList

Source/Runtime/Engine/Public/kDOP.h, строка 430 · function

```
FBox TkDOPNode::SplitTriangleList(int32 Start,int32 NumTris,TArray<FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>> & BuildTriangles,kDOPArray<FTriangleSOA> & SOATriangles,kDOPArray<NodeType> & Nodes)
```

AST · строки 430–629

```
436 Если (NumTris > 4)
439   Записывает в bIsLeaf значение 0
440   Записывает в Occupancy значение 0
441   Объявляет — int32 BestPlane = -1;
442   Объявляет — float BestMean = 0.f;
443   Объявляет — float BestVariance = 0.f;
447   Объявляет — double Mean[NUM_PLANES] = { 0 };
448   Объявляет — double Variance[NUM_PLANES] = { 0 };
451   Цикл — for (int32 nTriangle = Start; nTriangle < Start + NumTris; nTriangle++)
456     Объявляет — FVector4 Centroid = BuildTriangles[nTriangle].GetCentroid();
458     Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
460       Обновляет Mean[nPlane] операцией += с Centroid[nPlane]
465   Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
467     Обновляет Mean[nPlane] операцией /= с NumTris
471   Цикл — for (int32 nTriangle = Start; nTriangle < Start + NumTris; nTriangle++)
474     Объявляет — FVector4 Centroid = BuildTriangles[nTriangle].GetCentroid();
477     Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
479       Обновляет Variance[nPlane] операцией += с (Centroid[nPlane] - Mean[nPlane]) * (Centroid[nPlane] - Mean[nPlane])
484   Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
487     Обновляет Variance[nPlane] операцией /= с NumTris
488     Если (Variance[nPlane] >= BestVariance)
490       Записывает в BestPlane значение nPlane
491       Записывает в BestVariance значение (float)Variance[nPlane]
492       Записывает в BestMean значение (float)Mean[nPlane]
499   Объявляет — int32 Left = Start - 1;
500   Объявляет — int32 Right = Start + NumTris;
502   Цикл — for (;;)
507     Объявляет — float Dot;
509     Цикл — for (++Left; Left < Right; ++Left)
511       Записывает в Dot значение BuildTriangles[Left].GetCentroid()[BestPlane]
512       Если (Dot < BestMean)
514         Выходит из ближайшего цикла или switch — break;
517     Если (Left == Right)
519       Выходит из ближайшего цикла или switch — break;
522     Цикл — for (--Right; Left < Right; --Right)
524       Записывает в Dot значение BuildTriangles[Right].GetCentroid()[BestPlane]
525       Если (Dot >= BestMean)
527         Выходит из ближайшего цикла или switch — break;
530     Если (Left == Right)
532       Выходит из ближайшего цикла или switch — break;
535     Вызывает Swap(BuildTriangles[Left], BuildTriangles[Right])
540   Если (Left == Start + NumTris || Right == Start)
542     Записывает в Left значение Start + (NumTris / 2)
545   Записывает в n.LeftNode значение Nodes.AddZeroed(2)
546   Записывает в n.RightNode значение n.LeftNode + 1
548   Объявляет — FBox LeftBoundingVolume = Nodes[n.LeftNode].SplitTriangleList(Start,Left - Start,BuildTriangles,SOATriangles,Nodes);
549   Вызывает BoundingVolumes.SetBox(0,LeftBoundingVolume)
551   Вызывает BoundingVolumes.SetBox(2,Nodes[n.LeftNode].BoundingVolumes.GetBox(0))
552   Вызывает BoundingVolumes.SetBox(3,Nodes[n.LeftNode].BoundingVolumes.GetBox(1))
555   Объявляет — FBox RightBoundingVolume = Nodes[n.RightNode].SplitTriangleList(Left,Start + NumTris - Left,BuildTriangles,SOATriangles,Nodes);
556   Вызывает BoundingVolumes.SetBox(1,RightBoundingVolume)
559   Возвращает LeftBoundingVolume + RightBoundingVolume
561 Иначе
567   Объявляет — FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE> EmptyTriangle(0,FVector4(0,0,0,0),FVector4(0,0,0,0),FVector4(0,0,0,0));
569   Записывает в t.StartIndex значение SOATriangles.Num()
570   Записывает в t.NumTriangles значение Align<int32>(NumTris, 4) / 4
571   Вызывает SOATriangles.AddZeroed( t.NumTriangles )
573   Объявляет — int32 BuildTriIndex = Start;
574   Цикл — for ( uint32 SOAIndex=0; SOAIndex < t.NumTriangles; ++SOAIndex )
576     Объявляет — FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>* Tris[4] = { &EmptyTriangle, &EmptyTriangle, &EmptyTriangle, &EmptyTriangle };
577     Объявляет — FTriangleSOA& SOA = SOATriangles[t.StartIndex + SOAIndex];
578     Объявляет — int32 SubIndex = 0;
579     Цикл — for ( ; SubIndex < 4 && BuildTriIndex < (Start+NumTris); ++SubIndex, ++BuildTriIndex )
581       Записывает в Tris[SubIndex] значение &BuildTriangles[BuildTriIndex]
582       Записывает в SOA.Payload[SubIndex] значение Tris[SubIndex]->MaterialIndex
584     Цикл — for ( ; SubIndex < 4; ++SubIndex )
586       Записывает в SOA.Payload[SubIndex] значение 0xffffffff
589     Записывает в SOA.Positions[0].X значение VectorSet( Tris[0]->V0.X, Tris[1]->V0.X, Tris[2]->V0.X, Tris[3]->V0.X )
590     Записывает в SOA.Positions[0].Y значение VectorSet( Tris[0]->V0.Y, Tris[1]->V0.Y, Tris[2]->V0.Y, Tris[3]->V0.Y )
591     Записывает в SOA.Positions[0].Z значение VectorSet( Tris[0]->V0.Z, Tris[1]->V0.Z, Tris[2]->V0.Z, Tris[3]->V0.Z )
592     Записывает в SOA.Positions[1].X значение VectorSet( Tris[0]->V1.X, Tris[1]->V1.X, Tris[2]->V1.X, Tris[3]->V1.X )
593     Записывает в SOA.Positions[1].Y значение VectorSet( Tris[0]->V1.Y, Tris[1]->V1.Y, Tris[2]->V1.Y, Tris[3]->V1.Y )
594     Записывает в SOA.Positions[1].Z значение VectorSet( Tris[0]->V1.Z, Tris[1]->V1.Z, Tris[2]->V1.Z, Tris[3]->V1.Z )
595     Записывает в SOA.Positions[2].X значение VectorSet( Tris[0]->V2.X, Tris[1]->V2.X, Tris[2]->V2.X, Tris[3]->V2.X )
596     Записывает в SOA.Positions[2].Y значение VectorSet( Tris[0]->V2.Y, Tris[1]->V2.Y, Tris[2]->V2.Y, Tris[3]->V2.Y )
597     Записывает в SOA.Positions[2].Z значение VectorSet( Tris[0]->V2.Z, Tris[1]->V2.Z, Tris[2]->V2.Z, Tris[3]->V2.Z )
599     Объявляет — const FVector4& Tris0LocalNormal = Tris[0]->GetLocalNormal();
600     Объявляет — const FVector4& Tris1LocalNormal = Tris[1]->GetLocalNormal();
601     Объявляет — const FVector4& Tris2LocalNormal = Tris[2]->GetLocalNormal();
602     Объявляет — const FVector4& Tris3LocalNormal = Tris[3]->GetLocalNormal();
604     Записывает в SOA.Normals.X значение VectorSet( Tris0LocalNormal.X, Tris1LocalNormal.X, Tris2LocalNormal.X, Tris3LocalNormal.X )
605     Записывает в SOA.Normals.Y значение VectorSet( Tris0LocalNormal.Y, Tris1LocalNormal.Y, Tris2LocalNormal.Y, Tris3LocalNormal.Y )
606     Записывает в SOA.Normals.Z значение VectorSet( Tris0LocalNormal.Z, Tris1LocalNormal.Z, Tris2LocalNormal.Z, Tris3LocalNormal.Z )
607     Записывает в SOA.Normals.W значение VectorSet( -Tris0LocalNormal.W, -Tris1LocalNormal.W, -Tris2LocalNormal.W, -Tris3LocalNormal.W )
611   Записывает в bIsLeaf значение 1
612   Записывает в Occupancy значение NumTris
615   Объявляет — FBox BoundingVolume(ForceInit);
616   Цикл — for (int32 TriangleIndex=Start; TriangleIndex<Start + NumTris; TriangleIndex++)
618     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V0)
619     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V1)
620     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V2)
622   Вызывает BoundingVolumes.SetBox(0,BoundingVolume)
623   Вызывает BoundingVolumes.SetBox(1,BoundingVolume)
624   Вызывает BoundingVolumes.SetBox(2,BoundingVolume)
625   Вызывает BoundingVolumes.SetBox(3,BoundingVolume)
627   Возвращает BoundingVolume
```

<a id="sym-1393642"></a>

## TkDOPNode::LineCheckBounds

Source/Runtime/Engine/Public/kDOP.h, строка 651 · function

```
void TkDOPNode::LineCheckBounds(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,FVector4 & HitTime,int32 NodeHit[4]) const
```

AST · строки 651–722

```
653 Операция — #define PLAIN_C 0
654 Ветка препроцессора — #if PLAIN_C
655   Цикл — for( int32 BoxIndex=0; BoxIndex<4; BoxIndex++ )
658     Объявляет — FVector4 BoxMin( BoundingVolumes.Min[0][BoxIndex], BoundingVolumes.Min[1][BoxIndex], BoundingVolumes.Min[2][BoxIndex], 0 );
659     Объявляет — FVector4 BoxMax( BoundingVolumes.Max[0][BoxIndex], BoundingVolumes.Max[1][BoxIndex], BoundingVolumes.Max[2][BoxIndex], 0 );
662     Объявляет — FVector4 Slab1 = (BoxMin - Check.LocalStart) * Check.LocalOneOverDir;
663     Объявляет — FVector4 Slab2 = (BoxMax - Check.LocalStart) * Check.LocalOneOverDir;
666     Объявляет — FVector4 SlabMin = FVector4( FMath::Min(Slab1.X, Slab2.X), FMath::Min(Slab1.Y, Slab2.Y), FMath::Min(Slab1.Z, Slab2.Z), FMath::Min(Slab1.W, Slab2.W) );
667     Объявляет — FVector4 SlabMax = FVector4( FMath::Max(Slab1.X, Slab2.X), FMath::Max(Slab1.Y, Slab2.Y), FMath::Max(Slab1.Z, Slab2.Z), FMath::Max(Slab1.W, Slab2.W) );
670     Объявляет — float MinTime = Max3( SlabMin.X, SlabMin.Y, SlabMin.Z );
671     Объявляет — float MaxTime = Min3( SlabMax.X, SlabMax.Y, SlabMax.Z );
674     Записывает в HitTime[BoxIndex] значение MinTime
675     Записывает в NodeHit[BoxIndex] значение (MaxTime >= 0 && MaxTime >= MinTime && MinTime < Check.Result->Time) ? 0xFFFFFFFF : 0
677   Ветка препроцессора — #else
679     Объявляет — const VectorRegister OriginX = VectorSetFloat1( Check.LocalStart.X );
680     Объявляет — const VectorRegister OriginY = VectorSetFloat1( Check.LocalStart.Y );
681     Объявляет — const VectorRegister OriginZ = VectorSetFloat1( Check.LocalStart.Z );
682     Объявляет — const VectorRegister InvDirX = VectorSetFloat1( Check.LocalOneOverDir.X );
683     Объявляет — const VectorRegister InvDirY = VectorSetFloat1( Check.LocalOneOverDir.Y );
684     Объявляет — const VectorRegister InvDirZ = VectorSetFloat1( Check.LocalOneOverDir.Z );
685     Объявляет — const VectorRegister CurrentHitTime = VectorSetFloat1( Check.Result->Time );
687     Объявляет — const VectorRegister BoxMinX = VectorLoadAligned( &BoundingVolumes.Min[0] );
688     Объявляет — const VectorRegister BoxMinY = VectorLoadAligned( &BoundingVolumes.Min[1] );
689     Объявляет — const VectorRegister BoxMinZ = VectorLoadAligned( &BoundingVolumes.Min[2] );
690     Объявляет — const VectorRegister BoxMaxX = VectorLoadAligned( &BoundingVolumes.Max[0] );
691     Объявляет — const VectorRegister BoxMaxY = VectorLoadAligned( &BoundingVolumes.Max[1] );
692     Объявляет — const VectorRegister BoxMaxZ = VectorLoadAligned( &BoundingVolumes.Max[2] );
695     Объявляет — const VectorRegister BoxMinSlabX = VectorMultiply( VectorSubtract( BoxMinX, OriginX ), InvDirX );
696     Объявляет — const VectorRegister BoxMinSlabY = VectorMultiply( VectorSubtract( BoxMinY, OriginY ), InvDirY );
697     Объявляет — const VectorRegister BoxMinSlabZ = VectorMultiply( VectorSubtract( BoxMinZ, OriginZ ), InvDirZ );
698     Объявляет — const VectorRegister BoxMaxSlabX = VectorMultiply( VectorSubtract( BoxMaxX, OriginX ), InvDirX );
699     Объявляет — const VectorRegister BoxMaxSlabY = VectorMultiply( VectorSubtract( BoxMaxY, OriginY ), InvDirY );
700     Объявляет — const VectorRegister BoxMaxSlabZ = VectorMultiply( VectorSubtract( BoxMaxZ, OriginZ ), InvDirZ );
703     Объявляет — const VectorRegister SlabMinX = VectorMin( BoxMinSlabX, BoxMaxSlabX );
704     Объявляет — const VectorRegister SlabMinY = VectorMin( BoxMinSlabY, BoxMaxSlabY );
705     Объявляет — const VectorRegister SlabMinZ = VectorMin( BoxMinSlabZ, BoxMaxSlabZ );
706     Объявляет — const VectorRegister SlabMaxX = VectorMax( BoxMinSlabX, BoxMaxSlabX );
707     Объявляет — const VectorRegister SlabMaxY = VectorMax( BoxMinSlabY, BoxMaxSlabY );
708     Объявляет — const VectorRegister SlabMaxZ = VectorMax( BoxMinSlabZ, BoxMaxSlabZ );
711     Объявляет — const VectorRegister SlabMinXY = VectorMax( SlabMinX , SlabMinY );
712     Объявляет — const VectorRegister MinTime = VectorMax( SlabMinXY, SlabMinZ );
713     Объявляет — const VectorRegister SlabMaxXY = VectorMin( SlabMaxX , SlabMaxY );
714     Объявляет — const VectorRegister MaxTime = VectorMin( SlabMaxXY, SlabMaxZ );
717     Вызывает VectorStoreAligned( MinTime, &HitTime )
718     Объявляет — const VectorRegister OutNodeHit = VectorBitwiseAnd( VectorCompareGE( MaxTime, VectorZero() ), VectorCompareGE( MaxTime, MinTime ) );
719     Объявляет — const VectorRegister CloserNodeHit = VectorBitwiseAnd( OutNodeHit, VectorCompareGT( CurrentHitTime, MinTime ) );
720     Вызывает VectorStoreAligned( CloserNodeHit, (float*) NodeHit )
```

<a id="sym-1393643"></a>

## TkDOPNode::LineCheck

Source/Runtime/Engine/Public/kDOP.h, строка 731 · function

```
bool TkDOPNode::LineCheck(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,TTraversalHistory<KDOP_IDX_TYPE> History) const
```

AST с фрагментами · строки 731–802

```
733 Объявляет — bool bHit = 0;
737 Если (bIsLeaf == 0)
740   Объявляет — FVector4 NodeHitTime;
741   Вызывает MS_ALIGN(16)
741   Объявляет — int32 NodeHit[4]
741   Вызывает GCC_ALIGN(16)
742   Вызывает LineCheckBounds( Check, NodeHitTime, NodeHit )
745   Если ( NodeHit[0] )
748     Если ( NodeHit[1] )
751       Если ( NodeHitTime.X < NodeHitTime.Y )
753         Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
755         Если ( NodeHitTime.Y < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
759           Обновляет bHit операцией |= с Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
763       Иначе
765         Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
767         Если ( NodeHitTime.X < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
771           Обновляет bHit операцией |= с Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
776     Иначе
778       Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
782   Иначе
785     Если ( NodeHit[1] )
787       Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
790     Иначе
792       Возвращает false
796 Иначе
799   Записывает в bHit значение LineCheckTriangles(Check,History)
801 Возвращает bHit
```

<a id="sym-1393644"></a>

## TkDOPNode::LineCheckPreCalculated

Source/Runtime/Engine/Public/kDOP.h, строка 811 · function

```
bool TkDOPNode::LineCheckPreCalculated(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,const FVector4 & NodeHitTime,TTraversalHistory<KDOP_IDX_TYPE> History,int32 * NodeHit) const
```

AST · строки 811–877

```
813 Объявляет — bool bHit = 0;
817 Если (bIsLeaf == 0)
820   Если ( NodeHit[2] )
823     Если ( NodeHit[3] )
826       Если ( NodeHitTime.Z < NodeHitTime.W )
828         Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
830         Если ( NodeHitTime.W < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
834           Обновляет bHit операцией |= с Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
838       Иначе
840         Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
842         Если ( NodeHitTime.Z < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
846           Обновляет bHit операцией |= с Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
851     Иначе
853       Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
857   Иначе
860     Если ( NodeHit[3] )
862       Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
865     Иначе
867       Возвращает false
871 Иначе
874   Записывает в bHit значение LineCheckTriangles(Check,History)
876 Возвращает bHit
```

<a id="sym-1393645"></a>

## TkDOPNode::LineCheckTriangles

Source/Runtime/Engine/Public/kDOP.h, строка 885 · function

```
bool TkDOPNode::LineCheckTriangles(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,const TTraversalHistory<KDOP_IDX_TYPE> & History) const
```

AST · строки 885–910

```
888 Объявляет — bool bHit = false;
889 Цикл — for ( KDOP_IDX_TYPE SOAIndex = t.StartIndex; SOAIndex < (t.StartIndex + t.NumTriangles); SOAIndex++ )
891   Объявляет — const FTriangleSOA& TriangleSOA = Check.SOATriangles[SOAIndex];
892   Объявляет — int32 SubIndex = appLineCheckTriangleSOA( Check.StartSOA, Check.EndSOA, Check.DirSOA, TriangleSOA, Check.Result->Time );
893   Если ( SubIndex >= 0 )
895     Записывает в bHit значение true
896     Записывает в Check.LocalHitNormal.X значение VectorGetComponentDynamic(TriangleSOA.Normals.X, SubIndex)
897     Записывает в Check.LocalHitNormal.Y значение VectorGetComponentDynamic(TriangleSOA.Normals.Y, SubIndex)
898     Записывает в Check.LocalHitNormal.Z значение VectorGetComponentDynamic(TriangleSOA.Normals.Z, SubIndex)
899     Записывает в Check.Result->Item значение TriangleSOA.Payload[SubIndex]
900     Записывает в Check.HitNodeIndex значение History.GetOldestNode()
903     Если ( !Check.bFindClosestIntersection )
905       Выходит из ближайшего цикла или switch — break;
909 Возвращает bHit
```

<a id="sym-1393646"></a>

## TkDOPTree::Build

Source/Runtime/Engine/Public/kDOP.h, строка 938 · function

```
void TkDOPTree::Build(TArray<FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>> & BuildTriangles)
```

AST · строки 938–959

```
940 Объявляет — float kDOPBuildTime = 0;
946 Вызывает Nodes.Empty(BuildTriangles.Num())
947 Вызывает SOATriangles.Empty(BuildTriangles.Num())
950 Вызывает Nodes.AddZeroed()
953 Вызывает Nodes[0].SplitTriangleList(0,BuildTriangles.Num(),BuildTriangles,SOATriangles,Nodes)
956 Вызывает Nodes.Shrink()
957 Вызывает SOATriangles.Shrink()
```

<a id="sym-1393647"></a>

## TkDOPTree::LineCheck

Source/Runtime/Engine/Public/kDOP.h, строка 967 · function

```
bool TkDOPTree::LineCheck(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check) const
```

AST · строки 967–973

```
970 Объявляет — TTraversalHistory<KDOP_IDX_TYPE> History;
971 Объявляет — bool bHit = Nodes[0].LineCheck(Check, History.AddNode(0));
972 Возвращает bHit
```

<a id="sym-1393648"></a>

## TkDOPCollisionCheck::TkDOPCollisionCheck

Source/Runtime/Engine/Public/kDOP.h, строка 1012 · function

```
TkDOPCollisionCheck::TkDOPCollisionCheck(const DataProviderType & InCollDataProvider)
```

AST · строки 1012–1018

```
1012 Инициализирует — : CollDataProvider(InCollDataProvider), kDOPTree(CollDataProvider.GetkDOPTree()), Nodes(kDOPTree.Nodes), SOATriangles(kDOPTree.SOATriangles)
1017 Пустое тело функции.
```

<a id="sym-1393649"></a>

## TkDOPLineCollisionCheck::TkDOPLineCollisionCheck

Source/Runtime/Engine/Public/kDOP.h, строка 1071 · function

```
TkDOPLineCollisionCheck::TkDOPLineCollisionCheck(const FVector4 & InStart,const FVector4 & InEnd,bool bInbFindClosestIntersection,const COLL_DATA_PROVIDER & InCollDataProvider,FkHitResult * InResult)
```

AST · строки 1071–1104

```
1075 Инициализирует — : TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>(InCollDataProvider), Result(InResult), Start(InStart), End(InEnd), bFindClosestIntersection(bInbFindClosestIntersection), HitNodeIndex(0xFFFFFFFF)
1083 Объявляет — const FMatrix& WorldToLocal = TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetWorldToLocal();
1085 Записывает в LocalStart значение WorldToLocal.TransformPosition(Start)
1086 Записывает в LocalEnd значение WorldToLocal.TransformPosition(End)
1088 Записывает в LocalDir значение LocalEnd - LocalStart
1090 Записывает в LocalOneOverDir.X значение LocalDir.X ? 1.f / LocalDir.X : UE_MAX_FLT
1091 Записывает в LocalOneOverDir.Y значение LocalDir.Y ? 1.f / LocalDir.Y : UE_MAX_FLT
1092 Записывает в LocalOneOverDir.Z значение LocalDir.Z ? 1.f / LocalDir.Z : UE_MAX_FLT
1095 Записывает в StartSOA.X значение VectorLoadFloat1( &LocalStart.X )
1096 Записывает в StartSOA.Y значение VectorLoadFloat1( &LocalStart.Y )
1097 Записывает в StartSOA.Z значение VectorLoadFloat1( &LocalStart.Z )
1098 Записывает в EndSOA.X значение VectorLoadFloat1( &LocalEnd.X )
1099 Записывает в EndSOA.Y значение VectorLoadFloat1( &LocalEnd.Y )
1100 Записывает в EndSOA.Z значение VectorLoadFloat1( &LocalEnd.Z )
1101 Записывает в DirSOA.X значение VectorLoadFloat1( &LocalDir.X )
1102 Записывает в DirSOA.Y значение VectorLoadFloat1( &LocalDir.Y )
1103 Записывает в DirSOA.Z значение VectorLoadFloat1( &LocalDir.Z )
```

<a id="sym-1393650"></a>

## TkDOPLineCollisionCheck::GetHitNormal

Source/Runtime/Engine/Public/kDOP.h, строка 1110 · function

```
FVector4 TkDOPLineCollisionCheck::GetHitNormal(void)
```

AST · строки 1110–1120

```
1113 Объявляет — FVector4 Normal = TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetLocalToWorldTransposeAdjoint().TransformVector(LocalHitNormal).GetSafeNormal();
1115 Если (TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetDeterminant() < 0.f)
1117   Записывает в Normal значение -Normal
1119 Возвращает Normal
```

<a id="sym-1393651"></a>

## FEngineMessagesModule::StartupModule

Source/Runtime/EngineMessages/Private/EngineMessagesModule.cpp, строка 16 · function

```
void FEngineMessagesModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1393652"></a>

## FEngineMessagesModule::ShutdownModule

Source/Runtime/EngineMessages/Private/EngineMessagesModule.cpp, строка 17 · function

```
void FEngineMessagesModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1393653"></a>

## FEngineMessagesModule::SupportsDynamicReloading

Source/Runtime/EngineMessages/Private/EngineMessagesModule.cpp, строка 19 · function

```
bool FEngineMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1393654"></a>

## IMPLEMENT_MODULE

Source/Runtime/EngineMessages/Private/EngineMessagesModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FEngineMessagesModule,EngineMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1393655"></a>

## FEngineServicePong::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 30 · prototype

```
FEngineServicePong::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393656"></a>

## FEngineServiceAuthDeny::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 71 · prototype

```
FEngineServiceAuthDeny::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393657"></a>

## FEngineServiceAuthGrant::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 89 · prototype

```
FEngineServiceAuthGrant::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393658"></a>

## FEngineServiceExecuteCommand::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 111 · prototype

```
FEngineServiceExecuteCommand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393659"></a>

## FEngineServiceExecuteCommand::FEngineServiceExecuteCommand

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 122 · function

```
FEngineServiceExecuteCommand::FEngineServiceExecuteCommand()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1393660"></a>

## FEngineServiceExecuteCommand::FEngineServiceExecuteCommand

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 125 · function

```
FEngineServiceExecuteCommand::FEngineServiceExecuteCommand(const FString & InCommand,const FString & InUserName)
```

AST · строки 125–128

```
126 Инициализирует — : Command(InCommand) , UserName(InUserName)
128 Пустое тело функции.
```

<a id="sym-1393661"></a>

## FEngineServiceTerminate::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 138 · prototype

```
FEngineServiceTerminate::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393662"></a>

## FEngineServiceTerminate::FEngineServiceTerminate

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 145 · function

```
FEngineServiceTerminate::FEngineServiceTerminate()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1393663"></a>

## FEngineServiceTerminate::FEngineServiceTerminate

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 148 · function

```
FEngineServiceTerminate::FEngineServiceTerminate(const FString & InUserName)
```

AST · строки 148–150

```
149 Инициализирует — : UserName(InUserName)
150 Пустое тело функции.
```

<a id="sym-1393664"></a>

## FEngineServiceNotification::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 163 · prototype

```
FEngineServiceNotification::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393665"></a>

## FEngineServiceNotification::FEngineServiceNotification

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 174 · function

```
FEngineServiceNotification::FEngineServiceNotification()
```

AST · строки 174–174

```
174 Инициализирует — : TimeSeconds(0.0)
174 Пустое тело функции.
```

<a id="sym-1393666"></a>

## FEngineServiceNotification::FEngineServiceNotification

Source/Runtime/EngineMessages/Public/EngineServiceMessages.h, строка 177 · function

```
FEngineServiceNotification::FEngineServiceNotification(const FString & InText,double InTimeSeconds)
```

AST · строки 177–180

```
178 Инициализирует — : Text(InText) , TimeSeconds(InTimeSeconds)
180 Пустое тело функции.
```

<a id="sym-1393667"></a>

## FTraceControlStatus::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 31 · prototype

```
FTraceControlStatus::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393668"></a>

## FTraceChannelPreset::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 91 · prototype

```
FTraceChannelPreset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393669"></a>

## FTraceCapability::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 106 · prototype

```
FTraceCapability::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393670"></a>

## FTraceControlSettings::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 119 · prototype

```
FTraceControlSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393671"></a>

## FTraceControlChannelsPing::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 143 · prototype

```
FTraceControlChannelsPing::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393672"></a>

## FTraceControlChannelsDesc::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 156 · prototype

```
FTraceControlChannelsDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393673"></a>

## FTraceControlChannelsStatus::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 178 · prototype

```
FTraceControlChannelsStatus::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393674"></a>

## FTraceControlChannelsSet::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 191 · prototype

```
FTraceControlChannelsSet::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393675"></a>

## FTraceControlChannelsSetError::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 206 · prototype

```
FTraceControlChannelsSetError::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393676"></a>

## FTraceControlDiscoveryPing::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 219 · prototype

```
FTraceControlDiscoveryPing::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393677"></a>

## FTraceControlDiscovery::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 236 · prototype

```
FTraceControlDiscovery::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393678"></a>

## FTraceControlStartCommon::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 260 · prototype

```
FTraceControlStartCommon::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393679"></a>

## FTraceControlSend::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 275 · prototype

```
FTraceControlSend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393680"></a>

## FTraceControlFile::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 287 · prototype

```
FTraceControlFile::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393681"></a>

## FTraceControlSecureResponse::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 326 · prototype

```
FTraceControlSecureResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393682"></a>

## FTraceControlSnapshotSend::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 373 · prototype

```
FTraceControlSnapshotSend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393683"></a>

## FTraceControlSnapshotFile::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 385 · prototype

```
FTraceControlSnapshotFile::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393684"></a>

## FTraceControlBookmark::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 397 · prototype

```
FTraceControlBookmark::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393685"></a>

## FTraceControlScreenshot::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 409 · prototype

```
FTraceControlScreenshot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393686"></a>

## FTraceControlSetStatNamedEvents::GENERATED_USTRUCT_BODY

Source/Runtime/EngineMessages/Public/TraceControlMessages.h, строка 424 · prototype

```
FTraceControlSetStatNamedEvents::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393687"></a>

## FAutoCompleteCommand::GENERATED_USTRUCT_BODY

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 17 · prototype

```
FAutoCompleteCommand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393688"></a>

## FAutoCompleteCommand::operator <

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 27 · function

```
bool FAutoCompleteCommand::operator <(const FAutoCompleteCommand & rhs) const
```

Результат определяет оператор < для левого операнда Command и правого операнда rhs.Command.

AST · строки 27–30

```
29 Возвращает Command < rhs.Command
```

<a id="sym-1393689"></a>

## FAutoCompleteCommand::GetLeft

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 33 · function

```
const FString & FAutoCompleteCommand::GetLeft() const
```

Границы Ctags · строки 33–36

```
35 Возвращает IsHistory() ? Desc : Command
```

<a id="sym-1393690"></a>

## FAutoCompleteCommand::GetRight

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 39 · function

```
const FString & FAutoCompleteCommand::GetRight() const
```

Границы Ctags · строки 39–42

```
41 Возвращает IsHistory() ? Command : Desc
```

<a id="sym-1393691"></a>

## FAutoCompleteCommand::IsHistory

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 45 · function

```
bool FAutoCompleteCommand::IsHistory() const
```

AST · строки 45–48

```
47 Возвращает Desc == TEXT(">")
```

<a id="sym-1393692"></a>

## FAutoCompleteCommand::SetHistory

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 49 · function

```
void FAutoCompleteCommand::SetHistory()
```

AST · строки 49–52

```
51 Записывает в Desc значение TEXT(">")
```

<a id="sym-1393693"></a>

## UConsoleSettings::GetFilteredManualAutoCompleteCommands

Source/Runtime/EngineSettings/Classes/ConsoleSettings.h, строка 110 · prototype

```
TArray<FString> UConsoleSettings::GetFilteredManualAutoCompleteCommands(FStringView Substring) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393708)

Комментарий исходника

```
Returns an array with the auto-complete command names that match all the words in the substring.
```

<a id="sym-1393694"></a>

## FGameModeName::GENERATED_USTRUCT_BODY

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 48 · prototype

```
FGameModeName::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393695"></a>

## FTemplateMapInfoOverride::GENERATED_USTRUCT_BODY

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 74 · prototype

```
FTemplateMapInfoOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1393696"></a>

## FTemplateMapInfoOverride::FTemplateMapInfoOverride

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 88 · function

```
FTemplateMapInfoOverride::FTemplateMapInfoOverride()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1393697"></a>

## UGameMapsSettings::GetGameDefaultMap

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 113 · prototype

```
FString UGameMapsSettings::GetGameDefaultMap(EDefaultMapRequestType RequestType=EDefaultMapRequestType::Default)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393719)

Комментарий исходника

```
Get the default map specified in the settings.
Makes a choice based on running as listen server/client vs dedicated server if RequestType is Default

@param RequestType If default, it will return the map for your currently running configuration, otherwise you can request the client or server map specifically
@return the default map specified in the settings
```

<a id="sym-1393698"></a>

## UGameMapsSettings::GetGlobalDefaultGameMode

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 121 · prototype

```
FString UGameMapsSettings::GetGlobalDefaultGameMode()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393720)

Комментарий исходника

```
Get the global default game type specified in the configuration
Makes a choice based on running as listen server/client vs dedicated server

@return the proper global default game type
```

<a id="sym-1393699"></a>

## UGameMapsSettings::GetGameModeForName

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 128 · prototype

```
FString UGameMapsSettings::GetGameModeForName(const FString & GameModeName)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393721)

Комментарий исходника

```
Searches the GameModeClassAliases list for a named game mode, if not found will return passed in string

@return the proper game type class path to load
```

<a id="sym-1393700"></a>

## UGameMapsSettings::GetGameModeForMapName

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 135 · prototype

```
FString UGameMapsSettings::GetGameModeForMapName(const FString & MapName)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393722)

Комментарий исходника

```
Searches the GameModeMapPrefixes list for a named game mode, if not found will return passed in string

@return the proper game type class path to load, or empty if not found
```

<a id="sym-1393701"></a>

## UGameMapsSettings::SetGameDefaultMap

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 142 · prototype

```
void UGameMapsSettings::SetGameDefaultMap(const FString & NewMap)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393723)

Комментарий исходника

```
Set the default map to use (see GameDefaultMap below)

@param NewMap name of valid map to use
```

<a id="sym-1393702"></a>

## UGameMapsSettings::SetGlobalDefaultGameMode

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 149 · prototype

```
void UGameMapsSettings::SetGlobalDefaultGameMode(const FString & NewGameMode)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393724)

Комментарий исходника

```
Set the default game type (see GlobalDefaultGameMode below)

@param NewGameMode name of valid map to use
```

<a id="sym-1393703"></a>

## UGameMapsSettings::PostInitProperties

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 151 · prototype

```
void UGameMapsSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393729)

<a id="sym-1393704"></a>

## UGameMapsSettings::PostReloadConfig

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 152 · prototype

```
void UGameMapsSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393730)

<a id="sym-1393705"></a>

## UGameMapsSettings::GetGameMapsSettings

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 238 · prototype

```
UGameMapsSettings * UGameMapsSettings::GetGameMapsSettings()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393725)

Комментарий исходника

```
Returns the game local maps settings
```

<a id="sym-1393706"></a>

## UGameMapsSettings::SetSkipAssigningGamepadToPlayer1

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 246 · prototype

```
void UGameMapsSettings::SetSkipAssigningGamepadToPlayer1(bool bSkipFirstPlayer=true)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393726)

Комментарий исходника

```
Modify "Skip Assigning Gamepad to Player 1" GameMapsSettings option
@param bSkipFirstPlayer		If set connected game pads will only be assigned to the second and subsequent players
@note This value is saved to local config when changed.
```

<a id="sym-1393707"></a>

## UGameMapsSettings::GetSkipAssigningGamepadToPlayer1

Source/Runtime/EngineSettings/Classes/GameMapsSettings.h, строка 249 · prototype

```
bool UGameMapsSettings::GetSkipAssigningGamepadToPlayer1() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393727)

<a id="sym-1393708"></a>

## UConsoleSettings::GetFilteredManualAutoCompleteCommands

Source/Runtime/EngineSettings/Private/ConsoleSettings.cpp, строка 7 · function

```
TArray<FString> UConsoleSettings::GetFilteredManualAutoCompleteCommands(FStringView Substring) const
```

AST · строки 7–37

```
10 Объявляет — TArray<FString> Commands;
11 Вызывает Commands.Reserve(Substring.IsEmpty() ? ManualAutoCompleteList.Num() : 20)
14 Объявляет — TArray<FString> Tokens;
15 Вызывает FString(Substring).ParseIntoArrayWS(Tokens)
17 Перебор — for (const FAutoCompleteCommand& Command : ManualAutoCompleteList)
19   Объявляет — bool bAllMatch = true;
21   Перебор — for (const FString& Token : Tokens)
23     Если (!Command.Command.Contains(Token))
25       Записывает в bAllMatch значение false
26       Выходит из ближайшего цикла или switch — break;
30   Если (bAllMatch)
32     Вызывает Commands.Add(Command.Command)
36 Возвращает Commands
```

<a id="sym-1393709"></a>

## FEngineSettingsModule::StartupModule

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 25 · function

```
void FEngineSettingsModule::StartupModule()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1393710"></a>

## FEngineSettingsModule::ShutdownModule

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 26 · function

```
void FEngineSettingsModule::ShutdownModule()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1393711"></a>

## FEngineSettingsModule::SupportsDynamicReloading

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 28 · function

```
bool FEngineSettingsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-1393712"></a>

## UConsoleSettings::UConsoleSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 38 · function

```
UConsoleSettings::UConsoleSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–40

```
39 Инициализирует — : Super(ObjectInitializer)
40 Пустое тело функции.
```

<a id="sym-1393713"></a>

## UGameMapsSettings::UGameMapsSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 43 · function

```
UGameMapsSettings::UGameMapsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–50

```
44 Инициализирует — : Super(ObjectInitializer) , bUseSplitscreen(true) , TwoPlayerSplitscreenLayout(ETwoPlayerSplitScreenType::Horizontal) , ThreePlayerSplitscreenLayout(EThreePlayerSplitScreenType::FavorTop) , bShowAllPlayerWidgetsWhenSplitscreenDisabled(false) , bOffsetPlayerGamepadIds(false)
50 Пустое тело функции.
```

<a id="sym-1393714"></a>

## UGameNetworkManagerSettings::UGameNetworkManagerSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 53 · function

```
UGameNetworkManagerSettings::UGameNetworkManagerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 53–55

```
54 Инициализирует — : Super(ObjectInitializer)
55 Пустое тело функции.
```

<a id="sym-1393715"></a>

## UGameSessionSettings::UGameSessionSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 58 · function

```
UGameSessionSettings::UGameSessionSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–60

```
59 Инициализирует — : Super(ObjectInitializer)
60 Пустое тело функции.
```

<a id="sym-1393716"></a>

## UGeneralEngineSettings::UGeneralEngineSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 63 · function

```
UGeneralEngineSettings::UGeneralEngineSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 63–65

```
64 Инициализирует — : Super(ObjectInitializer)
65 Пустое тело функции.
```

<a id="sym-1393717"></a>

## UGeneralProjectSettings::UGeneralProjectSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 68 · function

```
UGeneralProjectSettings::UGeneralProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 68–81

```
69 Инициализирует — : Super(ObjectInitializer) , bShouldWindowPreserveAspectRatio(true) , bUseBorderlessWindow(false) , bStartInVR(false) , bAllowWindowResize(true) , bAllowClose(true) , bAllowMaximize(true) , bAllowMinimize(true) , EyeOffsetForFakeStereoRenderingDevice(0.0320000005f) , FOVForFakeStereoRenderingDevice(90) , TopFOVRatioForFakeStereoRenderingDevice(0.47f) , DifferenceBetweenEyesForFakeStereoRenderingDevice(0.2f)
81 Пустое тело функции.
```

<a id="sym-1393718"></a>

## UHudSettings::UHudSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 84 · function

```
UHudSettings::UHudSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 84–86

```
85 Инициализирует — : Super(ObjectInitializer)
86 Пустое тело функции.
```

<a id="sym-1393719"></a>

## UGameMapsSettings::GetGameDefaultMap

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 92 · function

```
FString UGameMapsSettings::GetGameDefaultMap(EDefaultMapRequestType RequestType)
```

AST · строки 92–108

```
94 Выбор ветви — switch (RequestType)
96   Ветка EDefaultMapRequestType::Client
97     Возвращает GetDefault<UGameMapsSettings>()->GameDefaultMap.GetLongPackageName()
99   Ветка EDefaultMapRequestType::Server
100     Возвращает GetDefault<UGameMapsSettings>()->ServerDefaultMap.GetLongPackageName()
102   Ветка EDefaultMapRequestType::Default
103   Ветка default
104     Возвращает IsRunningDedicatedServer() ? GetDefault<UGameMapsSettings>()->ServerDefaultMap.GetLongPackageName() : GetDefault<UGameMapsSettings>()->GameDefaultMap.GetLongPackageName()
107 Операция — ;
```

<a id="sym-1393720"></a>

## UGameMapsSettings::GetGlobalDefaultGameMode

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 111 · function

```
FString UGameMapsSettings::GetGlobalDefaultGameMode()
```

AST · строки 111–118

```
113 Объявляет — UGameMapsSettings* GameMapsSettings = Cast<UGameMapsSettings>(UGameMapsSettings::StaticClass()->GetDefaultObject());
115 Возвращает IsRunningDedicatedServer() && GameMapsSettings->GlobalDefaultServerGameMode.IsValid() ? GameMapsSettings->GlobalDefaultServerGameMode.ToString() : GameMapsSettings->GlobalDefaultGameMode.ToString()
```

<a id="sym-1393721"></a>

## UGameMapsSettings::GetGameModeForName

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 120 · function

```
FString UGameMapsSettings::GetGameModeForName(const FString & GameModeName)
```

AST · строки 120–162

```
122 Объявляет — UGameMapsSettings* GameMapsSettings = Cast<UGameMapsSettings>(UGameMapsSettings::StaticClass()->GetDefaultObject());
125 Перебор — for (const FGameModeName& Alias : GameMapsSettings->GameModeClassAliases)
127   Если (GameModeName == Alias.Name)
130     Возвращает Alias.GameMode.ToString()
135 Объявляет — const FConfigSection* GameModeSection = GConfig->GetSection(TEXT("/Script/Engine.GameMode"), false, GGameIni);
137 Если (GameModeSection)
139   Объявляет — TArray<FString> ConfigLines;
140   Вызывает GameModeSection->MultiFind(TEXT("GameModeClassAliases"), ConfigLines)
142   Если (ConfigLines.Num())
144     Вызывает UE_LOGF(LogLoad, Warning, "GameMode::GameModeClassAliases are deprecated, move to GameMapsSettings")
146     Перебор — for (FString& ConfigString : ConfigLines)
148       Объявляет — FString ModeName, ModePath;
149       Если (FParse::Value(*ConfigString, TEXT("ShortName="), ModeName) && FParse::Value(*ConfigString, TEXT("GameClassName="), ModePath))
151         Если (ModeName == GameModeName)
153           Возвращает ModePath
161 Возвращает GameModeName
```

<a id="sym-1393722"></a>

## UGameMapsSettings::GetGameModeForMapName

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 164 · function

```
FString UGameMapsSettings::GetGameModeForMapName(const FString & MapName)
```

AST · строки 164–205

```
166 Объявляет — UGameMapsSettings* GameMapsSettings = Cast<UGameMapsSettings>(UGameMapsSettings::StaticClass()->GetDefaultObject());
169 Перебор — for (const FGameModeName& Prefix : GameMapsSettings->GameModeMapPrefixes)
171   Если ((Prefix.Name.Len() > 0) && MapName.StartsWith(Prefix.Name))
173     Возвращает Prefix.GameMode.ToString()
178 Объявляет — const FConfigSection* GameModeSection = GConfig->GetSection(TEXT("/Script/Engine.WorldSettings"), false, GGameIni);
180 Если (GameModeSection)
182   Объявляет — TArray<FString> ConfigLines;
183   Вызывает GameModeSection->MultiFind(TEXT("DefaultMapPrefixes"), ConfigLines)
185   Если (ConfigLines.Num())
187     Вызывает UE_LOGF(LogLoad, Warning, "GameMode::DefaultMapPrefixes are deprecated, move to GameMapsSettings::GameModeMapPrefixes")
189     Перебор — for (FString& ConfigString : ConfigLines)
191       Объявляет — FString Prefix, ModePath;
192       Если (FParse::Value(*ConfigString, TEXT("Prefix="), Prefix) && FParse::Value(*ConfigString, TEXT("GameMode="), ModePath))
194         Если (MapName.StartsWith(Prefix))
196           Возвращает ModePath
204 Возвращает FString()
```

<a id="sym-1393723"></a>

## UGameMapsSettings::SetGameDefaultMap

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 207 · function

```
void UGameMapsSettings::SetGameDefaultMap(const FString & NewMap)
```

AST · строки 207–219

```
209 Объявляет — UGameMapsSettings* GameMapsSettings = Cast<UGameMapsSettings>(UGameMapsSettings::StaticClass()->GetDefaultObject());
211 Если (IsRunningDedicatedServer())
213   Записывает в GameMapsSettings->ServerDefaultMap значение NewMap
215 Иначе
217   Записывает в GameMapsSettings->GameDefaultMap значение NewMap
```

<a id="sym-1393724"></a>

## UGameMapsSettings::SetGlobalDefaultGameMode

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 221 · function

```
void UGameMapsSettings::SetGlobalDefaultGameMode(const FString & NewGameMode)
```

AST · строки 221–226

```
223 Объявляет — UGameMapsSettings* GameMapsSettings = Cast<UGameMapsSettings>(UGameMapsSettings::StaticClass()->GetDefaultObject());
225 Записывает в GameMapsSettings->GlobalDefaultGameMode значение NewGameMode
```

<a id="sym-1393725"></a>

## UGameMapsSettings::GetGameMapsSettings

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 228 · function

```
UGameMapsSettings * UGameMapsSettings::GetGameMapsSettings()
```

AST · строки 228–231

```
230 Возвращает GetMutableDefault<UGameMapsSettings>()
```

<a id="sym-1393726"></a>

## UGameMapsSettings::SetSkipAssigningGamepadToPlayer1

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 233 · function

```
void UGameMapsSettings::SetSkipAssigningGamepadToPlayer1(bool bSkipFirstPlayer)
```

Выполняет присваивание bOffsetPlayerGamepadIds из bSkipFirstPlayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в bOffsetPlayerGamepadIds значение bSkipFirstPlayer
```

<a id="sym-1393727"></a>

## UGameMapsSettings::GetSkipAssigningGamepadToPlayer1

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 238 · function

```
bool UGameMapsSettings::GetSkipAssigningGamepadToPlayer1() const
```

AST · строки 238–241

```
240 Возвращает bOffsetPlayerGamepadIds
```

<a id="sym-1393728"></a>

## FixMapAssetRef

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 244 · function

```
void FixMapAssetRef(FSoftObjectPath & MapAssetReference)
```

AST · строки 244–254

```
246 Объявляет — const FString AssetRefStr = MapAssetReference.ToString();
247 Объявляет — int32 DummyIndex;
248 Если (!AssetRefStr.IsEmpty() && !AssetRefStr.FindLastChar(TEXT('.'), DummyIndex))
250   Объявляет — FString MapName, MapPath;
251   Вызывает AssetRefStr.Split(TEXT("/"), &MapPath, &MapName, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
252   Вызывает MapAssetReference.SetPath(FString::Printf(TEXT("%s/%s.%s"),*MapPath, *MapName, *MapName))
```

<a id="sym-1393729"></a>

## UGameMapsSettings::PostInitProperties

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 256 · function

```
void UGameMapsSettings::PostInitProperties()
```

AST · строки 256–266

```
258 Вызывает Super::PostInitProperties()
260 Ветка препроцессора — #if WITH_EDITORONLY_DATA
261   Вызывает FixMapAssetRef(EditorStartupMap)
263 Вызывает FixMapAssetRef(GameDefaultMap)
264 Вызывает FixMapAssetRef(ServerDefaultMap)
265 Вызывает FixMapAssetRef(TransitionMap)
```

<a id="sym-1393730"></a>

## UGameMapsSettings::PostReloadConfig

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 268 · function

```
void UGameMapsSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST с фрагментами · строки 268–301

```
270 Если (PropertyThatWasLoaded)
272   Ветка препроцессора — #if WITH_EDITORONLY_DATA
273     Если (PropertyThatWasLoaded->GetFName() == GET_MEMBER_NAME_CHECKED(UGameMapsSettings, EditorStartupMap))
275       Вызывает FixMapAssetRef(EditorStartupMap)
277     Фрагмент с неоднозначным синтаксисом — else
279   Если (PropertyThatWasLoaded->GetFName() == GET_MEMBER_NAME_CHECKED(UGameMapsSettings, GameDefaultMap))
281     Вызывает FixMapAssetRef(GameDefaultMap)
283   Иначе
283     Если (PropertyThatWasLoaded->GetFName() == GET_MEMBER_NAME_CHECKED(UGameMapsSettings, ServerDefaultMap))
285       Вызывает FixMapAssetRef(ServerDefaultMap)
287     Иначе
287       Если (PropertyThatWasLoaded->GetFName() == GET_MEMBER_NAME_CHECKED(UGameMapsSettings, TransitionMap))
289         Вызывает FixMapAssetRef(TransitionMap)
292 Иначе
294   Ветка препроцессора — #if WITH_EDITORONLY_DATA
295     Вызывает FixMapAssetRef(EditorStartupMap)
297   Вызывает FixMapAssetRef(GameDefaultMap)
298   Вызывает FixMapAssetRef(ServerDefaultMap)
299   Вызывает FixMapAssetRef(TransitionMap)
```

<a id="sym-1393731"></a>

## IMPLEMENT_MODULE

Source/Runtime/EngineSettings/Private/EngineSettingsModule.cpp, строка 304 · prototype

```
IMPLEMENT_MODULE(FEngineSettingsModule,EngineSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1393732"></a>

## FMovieSceneConstraintChannel::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintChannel.cpp, строка 7 · function

```
bool FMovieSceneConstraintChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

AST · строки 7–30

```
9 Если (Times.IsEmpty())
11   Если (bHasDefaultValue)
13     Записывает в OutValue значение DefaultValue
14     Возвращает true
16   Возвращает false
19 Если (InTime.FrameNumber < Times[0])
21   Если (bHasDefaultValue && !Values.IsEmpty() && !Values[0])
23     Записывает в OutValue значение DefaultValue
24     Возвращает true
26   Возвращает false
29 Возвращает FMovieSceneBoolChannel::Evaluate(InTime, OutValue)
```

<a id="sym-1393733"></a>

## FMovieSceneConstraintChannel::IsInfinite

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintChannel.cpp, строка 32 · function

```
bool FMovieSceneConstraintChannel::IsInfinite() const
```

AST · строки 32–35

```
34 Возвращает Times.IsEmpty() && bHasDefaultValue && DefaultValue
```

<a id="sym-1393734"></a>

## UConstraintSubsystem::UConstraintSubsystem

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 18 · function

```
UConstraintSubsystem::UConstraintSubsystem()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1393735"></a>

## UConstraintSubsystem::Initialize

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 22 · function

```
void UConstraintSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 22–36

```
24 Вызывает Super::Initialize(Collection)
26 Если (GEngine && GEngine->IsInitialized())
28   Вызывает InitializeInternal()
30 Иначе
32   Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UConstraintSubsystem::InitializeInternal)
35 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1393736"></a>

## UConstraintSubsystem::InitializeInternal

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 38 · function

```
void UConstraintSubsystem::InitializeInternal()
```

AST · строки 38–51

```
40 Вызывает RegisterConfig<UTickableTranslationConstraint>()
41 Вызывает RegisterConfig<UTickableRotationConstraint>()
42 Вызывает RegisterConfig<UTickableScaleConstraint>()
43 Вызывает RegisterConfig<UTickableParentConstraint>()
44 Вызывает RegisterConfig<UTickableLookAtConstraint>()
46 Записывает в OnWorldInitHandle значение FWorldDelegates::OnPreWorldInitialization.AddStatic(&UConstraintSubsystem::OnWorldInit)
47 Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddStatic(&UConstraintSubsystem::OnWorldCleanup)
48 Записывает в OnPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&UConstraintSubsystem::OnPostGarbageCollect)
50 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-1393737"></a>

## UConstraintSubsystem::GetConfig

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 53 · function

```
UTickableConstraint * UConstraintSubsystem::GetConfig(const UClass * InConstraintClass)
```

AST · строки 53–58

```
55 Объявляет — const TObjectPtr<UTickableConstraint>* ObjectKey = ConstraintsConfig.Find(InConstraintClass);
56 Вызывает ensure(ObjectKey && ObjectKey->Get())
57 Возвращает ObjectKey ? ObjectKey->Get() : nullptr
```

<a id="sym-1393738"></a>

## UConstraintSubsystem::Deinitialize

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 60 · function

```
void UConstraintSubsystem::Deinitialize()
```

AST · строки 60–73

```
62 Цикл — for (int32 Index = ConstraintsInWorld.Num() - 1; Index >= 0; --Index)
64   Вызывает ConstraintsInWorld[Index].RemoveConstraints(ConstraintsInWorld[Index].World.Get())
66 Вызывает ConstraintsInWorld.Reset()
68 Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(OnWorldInitHandle)
69 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
70 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(OnPostGarbageCollectHandle)
72 Вызывает Super::Deinitialize()
```

<a id="sym-1393739"></a>

## UConstraintSubsystem::Get

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 75 · function

```
UConstraintSubsystem * UConstraintSubsystem::Get()
```

AST · строки 75–82

```
77 Если (GEngine && GEngine->IsInitialized())
79   Возвращает GEngine->GetEngineSubsystem<UConstraintSubsystem>()
81 Возвращает nullptr
```

<a id="sym-1393740"></a>

## UConstraintSubsystem::GetConstraintsInWorldIndex

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 84 · function

```
int32 UConstraintSubsystem::GetConstraintsInWorldIndex(const UWorld * InWorld) const
```

AST · строки 84–90

```
86 Возвращает ConstraintsInWorld.IndexOfByPredicate([InWorld](const FConstraintsInWorld& ConstInWorld) { return ConstInWorld.World.Get() == InWorld; })
```

<a id="sym-1393741"></a>

## UConstraintSubsystem::GetConstraintsInWorldIndex::__anona8040cda0102

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 87 · function

```
UConstraintSubsystem::GetConstraintsInWorldIndex::__anona8040cda0102(const FConstraintsInWorld& ConstInWorld)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [InWorld]
88 Возвращает ConstInWorld.World.Get() == InWorld
```

<a id="sym-1393742"></a>

## UConstraintSubsystem::ConstraintsInWorldFind

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 92 · function

```
const FConstraintsInWorld * UConstraintSubsystem::ConstraintsInWorldFind(const UWorld * InWorld) const
```

AST · строки 92–101

```
94 Если (bNeedsCleanup)
96   Вызывает CleanupInvalidConstraints()
99 Объявляет — const int32 Index = GetConstraintsInWorldIndex(InWorld);
100 Возвращает Index != INDEX_NONE ? &ConstraintsInWorld[Index] : nullptr
```

<a id="sym-1393743"></a>

## UConstraintSubsystem::ConstraintsInWorldFind

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 103 · function

```
FConstraintsInWorld * UConstraintSubsystem::ConstraintsInWorldFind(const UWorld * InWorld)
```

AST · строки 103–112

```
105 Если (bNeedsCleanup)
107   Вызывает CleanupInvalidConstraints()
110 Объявляет — const int32 Index = GetConstraintsInWorldIndex(InWorld);
111 Возвращает Index != INDEX_NONE ? &ConstraintsInWorld[Index] : nullptr
```

<a id="sym-1393744"></a>

## UConstraintSubsystem::ConstraintsInWorldFindOrAdd

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 114 · function

```
FConstraintsInWorld & UConstraintSubsystem::ConstraintsInWorldFindOrAdd(UWorld * InWorld)
```

Границы Ctags · строки 114–136

```
116 Если (bNeedsCleanup)
118   Вызывает CleanupInvalidConstraints()
121 Объявляет — const int32 Index = GetConstraintsInWorldIndex(InWorld);
122 Если (Index != INDEX_NONE)
124   Возвращает ConstraintsInWorld[Index]
127 Объявляет — FConstraintsInWorld& NewConstraintsInWorld = ConstraintsInWorld.Emplace_GetRef();
128 Записывает в NewConstraintsInWorld.World значение InWorld
130 Вызывает Algo::ForEach(ConstraintsInWorld, [](FConstraintsInWorld& ConstInWorld) { return ConstInWorld.InvalidateGraph(); })
135 Возвращает NewConstraintsInWorld
```

<a id="sym-1393745"></a>

## UConstraintSubsystem::ConstraintsInWorldFindOrAdd::__anona8040cda0202

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 131 · function

```
UConstraintSubsystem::ConstraintsInWorldFindOrAdd::__anona8040cda0202(FConstraintsInWorld& ConstInWorld)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — []
132 Возвращает ConstInWorld.InvalidateGraph()
```

<a id="sym-1393746"></a>

## UConstraintSubsystem::GetConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 138 · function

```
TArray<TWeakObjectPtr<UTickableConstraint>> UConstraintSubsystem::GetConstraints(const UWorld * InWorld) const
```

AST · строки 138–146

```
140 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > DummyArray;
141 Если (const FConstraintsInWorld* Constraints = ConstraintsInWorldFind(InWorld))
143   Возвращает (Constraints->Constraints)
145 Возвращает DummyArray
```

<a id="sym-1393747"></a>

## UConstraintSubsystem::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 148 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & UConstraintSubsystem::GetConstraintsArray(const UWorld * InWorld) const
```

Границы Ctags · строки 148–156

```
150 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > DummyArray;
151 Если (const FConstraintsInWorld* Constraints = ConstraintsInWorldFind(InWorld))
153   Возвращает (Constraints->Constraints)
155 Возвращает DummyArray
```

<a id="sym-1393748"></a>

## UConstraintSubsystem::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 158 · function

```
void UConstraintSubsystem::AddConstraint(UWorld * InWorld,UTickableConstraint * InConstraint)
```

AST · строки 158–168

```
160 Вызывает Modify()
161 Объявляет — FConstraintsInWorld& Constraints = ConstraintsInWorldFindOrAdd(InWorld);
162 Если (Constraints.Constraints.Contains(InConstraint) == false)
164   Вызывает Constraints.Constraints.Emplace(InConstraint)
165   Вызывает Constraints.InvalidateGraph()
167 Вызывает OnConstraintAddedToSystem_BP.Broadcast(this, InConstraint)
```

<a id="sym-1393749"></a>

## UConstraintSubsystem::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 170 · function

```
void UConstraintSubsystem::RemoveConstraint(UWorld * InWorld,UTickableConstraint * InConstraint,bool bDoNoCompensate)
```

AST · строки 170–220

```
172 Вызывает Modify()
173 Вызывает OnConstraintRemovedFromSystem_BP.Broadcast(this, InConstraint, bDoNoCompensate)
176 Объявляет — const FConstraintTickFunction* RemovedTickFunction = InConstraint->FindTickFunction(InWorld);
179 Вызывает InConstraint->Modify()
180 Вызывает InConstraint->TeardownConstraint(InWorld)
182 Если (FConstraintsInWorld* Constraints = ConstraintsInWorldFind(InWorld))
184   Вызывает Constraints->Constraints.Remove(InConstraint)
185   Вызывает Constraints->InvalidateGraph()
188   Объявляет — const FConstraintTickFunction* RemainingTickFunction = InConstraint->FindTickFunction(InWorld);
189   Объявляет — const bool bTickFunctionRemoved = RemovedTickFunction && (!RemainingTickFunction || !RemainingTickFunction->IsTickFunctionRegistered());
190   Если (bTickFunctionRemoved)
192     Объявляет — static constexpr bool bEvenIfPendingKill = true;
193     Перебор — for (const TWeakObjectPtr<UTickableConstraint>& OtherConstraint: Constraints->Constraints)
195       Если (OtherConstraint.IsValid() && !OtherConstraint.IsStale())
197         Если (FConstraintTickFunction* OtherTickFunction = OtherConstraint->FindTickFunction(InWorld))
199           Объявляет — TArray<FTickPrerequisite>& Prerequisites = OtherTickFunction->GetPrerequisites();
200           Цикл — for (int32 PrereqIndex = 0; PrereqIndex < Prerequisites.Num(); PrereqIndex++)
202             Объявляет — FTickPrerequisite& Prerequisite = Prerequisites[PrereqIndex];
203             Объявляет — UObject* PrereqObject = Prerequisite.PrerequisiteObject.Get(bEvenIfPendingKill);
204             Если (!PrereqObject)
207               Вызывает Prerequisites.RemoveAtSwap(PrereqIndex--)
209             Иначе
209               Если (PrereqObject == InConstraint && Prerequisite.PrerequisiteTickFunction == RemovedTickFunction)
212                 Вызывает Prerequisites.RemoveAtSwap(PrereqIndex--)
```

<a id="sym-1393750"></a>

## UConstraintSubsystem::SetConstraintDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 223 · function

```
void UConstraintSubsystem::SetConstraintDependencies(FConstraintTickFunction * InFunctionToTickBefore,FConstraintTickFunction * InFunctionToTickAfter)
```

AST · строки 223–267

```
227 Если (!InFunctionToTickBefore || !InFunctionToTickAfter || InFunctionToTickBefore == InFunctionToTickAfter)
229   Завершает вызов без значения
232 Если (!ensure(InFunctionToTickBefore->Constraint.IsValid() && InFunctionToTickAfter->Constraint.IsValid()))
234   Завершает вызов без значения
238 Объявляет — const TArray<FTickPrerequisite>& ParentPrerequisites = InFunctionToTickAfter->GetPrerequisites();
239 Объявляет — const bool bIsChildAPrerexOfParent = ParentPrerequisites.ContainsByPredicate([InFunctionToTickBefore](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == InFunctionToTickBefore; });
245 Если (bIsChildAPrerexOfParent)
247   Завершает вызов без значения
251 Объявляет — const TArray<FTickPrerequisite>& ChildPrerequisites = InFunctionToTickBefore->GetPrerequisites();
252 Объявляет — const bool bIsParentAPrerexOfChild = ChildPrerequisites.ContainsByPredicate([InFunctionToTickAfter](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == InFunctionToTickAfter; });
259 Если (bIsParentAPrerexOfChild)
261   Вызывает InFunctionToTickBefore->RemovePrerequisite(InFunctionToTickAfter->Constraint.Get(), *InFunctionToTickAfter)
266 Вызывает InFunctionToTickAfter->AddPrerequisite(InFunctionToTickBefore->Constraint.Get(), *InFunctionToTickBefore)
```

<a id="sym-1393751"></a>

## UConstraintSubsystem::SetConstraintDependencies::__anona8040cda0302

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 240 · function

```
UConstraintSubsystem::SetConstraintDependencies::__anona8040cda0302(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [InFunctionToTickBefore]
241 Возвращает Prerex.PrerequisiteTickFunction == InFunctionToTickBefore
```

<a id="sym-1393752"></a>

## UConstraintSubsystem::SetConstraintDependencies::__anona8040cda0402

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 253 · function

```
UConstraintSubsystem::SetConstraintDependencies::__anona8040cda0402(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [InFunctionToTickAfter]
254 Возвращает Prerex.PrerequisiteTickFunction == InFunctionToTickAfter
```

<a id="sym-1393753"></a>

## UConstraintSubsystem::HasConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 269 · function

```
bool UConstraintSubsystem::HasConstraint(UWorld * InWorld,UTickableConstraint * InConstraint) const
```

AST · строки 269–273

```
271 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = GetConstraintsArray(InWorld);
272 Возвращает Constraints.Contains(InConstraint)
```

<a id="sym-1393754"></a>

## UConstraintSubsystem::GetEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 275 · function

```
FConstraintsEvaluationGraph & UConstraintSubsystem::GetEvaluationGraph(UWorld * InWorld)
```

Границы Ctags · строки 275–278

```
277 Возвращает ConstraintsInWorldFindOrAdd(InWorld).GetEvaluationGraph()
```

<a id="sym-1393755"></a>

## UConstraintSubsystem::InvalidateConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 280 · function

```
void UConstraintSubsystem::InvalidateConstraints()
```

Выполняет присваивание bNeedsCleanup из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–283

```
282 Записывает в bNeedsCleanup значение true
```

<a id="sym-1393756"></a>

## UConstraintSubsystem::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 287 · function

```
void UConstraintSubsystem::PostEditUndo()
```

AST · строки 287–297

```
289 Вызывает Super::PostEditUndo()
291 Перебор — for (FConstraintsInWorld& ConstsInWorld: ConstraintsInWorld)
293   Вызывает ConstsInWorld.InvalidateGraph()
296 Вызывает FConstraintsManagerController::Notify(EConstraintsManagerNotifyType::ManagerUpdated, this)
```

<a id="sym-1393757"></a>

## UConstraintSubsystem::OnWorldInit

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 300 · function

```
void UConstraintSubsystem::OnWorldInit(UWorld * InWorld,const UWorld::InitializationValues)
```

AST · строки 300–306

```
302 Если (UConstraintSubsystem* System = Get())
304   Вызывает System->ConstraintsInWorldFindOrAdd(InWorld)
```

<a id="sym-1393758"></a>

## UConstraintSubsystem::OnWorldCleanup

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 308 · function

```
void UConstraintSubsystem::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 308–324

```
310 Если (UConstraintSubsystem* System = Get())
312   Объявляет — const int32 Index = System->GetConstraintsInWorldIndex(InWorld);
313   Если (Index != INDEX_NONE)
315     Вызывает System->ConstraintsInWorld[Index].RemoveConstraints(InWorld)
316     Вызывает System->ConstraintsInWorld.RemoveAt(Index)
318     Вызывает Algo::ForEach(System->ConstraintsInWorld, [](FConstraintsInWorld& ConstInWorld) { return ConstInWorld.InvalidateGraph(); })
```

<a id="sym-1393759"></a>

## UConstraintSubsystem::OnWorldCleanup::__anona8040cda0502

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 319 · function

```
UConstraintSubsystem::OnWorldCleanup::__anona8040cda0502(FConstraintsInWorld& ConstInWorld)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — []
320 Возвращает ConstInWorld.InvalidateGraph()
```

<a id="sym-1393760"></a>

## UConstraintSubsystem::OnPostGarbageCollect

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 326 · function

```
void UConstraintSubsystem::OnPostGarbageCollect()
```

AST · строки 326–332

```
328 Если (UConstraintSubsystem* System = Get())
330   Вызывает System->InvalidateConstraints()
```

<a id="sym-1393761"></a>

## UConstraintSubsystem::CleanupInvalidConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 334 · function

```
void UConstraintSubsystem::CleanupInvalidConstraints() const
```

AST · строки 334–377

```
336 Если (UConstraintSubsystem* System = Get())
338   Перебор — for (FConstraintsInWorld& WorldConstraints: System->ConstraintsInWorld)
340     Объявляет — UWorld* World = WorldConstraints.World.Get();
343     Вызывает WorldConstraints.Constraints.RemoveAll([](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { return !InConstraint.IsValid() || InConstraint.IsStale(); })
348     Если (World)
350       Объявляет — static constexpr bool bEvenIfPendingKill = true;
353       Перебор — for (const TWeakObjectPtr<UTickableConstraint>& Constraint : WorldConstraints.Constraints)
355         Если (FConstraintTickFunction* TickFunction = Constraint->FindTickFunction(World))
357           Объявляет — TArray<FTickPrerequisite>& Prerequisites = TickFunction->GetPrerequisites();
358           Цикл — for (int32 PrereqIndex = 0; PrereqIndex < Prerequisites.Num(); PrereqIndex++)
360             Объявляет — FTickPrerequisite& Prerequisite = Prerequisites[PrereqIndex];
362             Объявляет — UObject* PrereqObject = Prerequisite.PrerequisiteObject.Get(bEvenIfPendingKill);
363             Если (!PrereqObject)
366               Вызывает Prerequisites.RemoveAtSwap(PrereqIndex--)
373     Вызывает WorldConstraints.InvalidateGraph()
375   Записывает в bNeedsCleanup значение false
```

<a id="sym-1393762"></a>

## UConstraintSubsystem::CleanupInvalidConstraints::__anona8040cda0602

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 344 · function

```
UConstraintSubsystem::CleanupInvalidConstraints::__anona8040cda0602(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — []
345 Возвращает !InConstraint.IsValid() || InConstraint.IsStale()
```

<a id="sym-1393763"></a>

## FConstraintsInWorld::RemoveConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 383 · function

```
void FConstraintsInWorld::RemoveConstraints(UWorld * InWorld)
```

AST · строки 383–394

```
385 Перебор — for (TWeakObjectPtr<UTickableConstraint>& Constraint : Constraints)
387   Если (Constraint.IsValid())
389     Вызывает Constraint->TeardownConstraint(InWorld)
392 Вызывает Constraints.SetNum(0)
393 Вызывает InvalidateGraph()
```

<a id="sym-1393764"></a>

## FConstraintsInWorld::GetEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 396 · function

```
FConstraintsEvaluationGraph & FConstraintsInWorld::GetEvaluationGraph()
```

Границы Ctags · строки 396–403

```
398 Если (!EvaluationGraph)
400   Записывает в EvaluationGraph значение MakeShared<FConstraintsEvaluationGraph>(this)
402 Возвращает *EvaluationGraph
```

<a id="sym-1393765"></a>

## FConstraintsInWorld::InvalidateGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.cpp, строка 405 · function

```
void FConstraintsInWorld::InvalidateGraph()
```

AST · строки 405–412

```
407 Если (EvaluationGraph)
409   Вызывает EvaluationGraph.Reset()
411 Вызывает FConstraintsManagerController::Notify(EConstraintsManagerNotifyType::GraphUpdated, nullptr)
```

<a id="sym-1393766"></a>

## FConstraintsInWorld::RemoveConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 29 · prototype

```
void FConstraintsInWorld::RemoveConstraints(UWorld * World)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393763)

<a id="sym-1393767"></a>

## FConstraintsInWorld::GetEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 31 · prototype

```
FConstraintsEvaluationGraph & FConstraintsInWorld::GetEvaluationGraph()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393764)

<a id="sym-1393768"></a>

## FConstraintsInWorld::InvalidateGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 32 · prototype

```
void FConstraintsInWorld::InvalidateGraph()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393765)

<a id="sym-1393769"></a>

## UConstraintSubsystem::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 46 · prototype

```
UConstraintSubsystem::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FOnConstraintAddedToSystem,UConstraintSubsystem,OnConstraintAddedToSystem_BP,UConstraintSubsystem *,Mananger,UTickableConstraint *,Constraint)
```

[Одноимённые определения макроса](macros.md#macro-300)

Комментарий исходника

```
Dynamic blueprintable delegates for knowing when a constraints are added or deleted
```

<a id="sym-1393770"></a>

## UConstraintSubsystem::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 47 · prototype

```
UConstraintSubsystem::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams(FOnConstraintRemovedFromSystem,UConstraintSubsystem,OnConstraintRemovedFromSystem_BP,UConstraintSubsystem *,Mananger,UTickableConstraint *,Constraint,bool,bDoNotCompensate)
```

[Одноимённые определения макроса](macros.md#macro-299)

<a id="sym-1393771"></a>

## UConstraintSubsystem::UConstraintSubsystem

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 49 · prototype

```
UConstraintSubsystem::UConstraintSubsystem()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393734)

<a id="sym-1393772"></a>

## UConstraintSubsystem::Get

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 51 · prototype

```
UConstraintSubsystem * UConstraintSubsystem::Get()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393739)

<a id="sym-1393773"></a>

## UConstraintSubsystem::Initialize

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 52 · prototype

```
void UConstraintSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393735)

<a id="sym-1393774"></a>

## UConstraintSubsystem::Deinitialize

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 53 · prototype

```
void UConstraintSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393738)

<a id="sym-1393775"></a>

## UConstraintSubsystem::SetConstraintDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 56 · prototype

```
void UConstraintSubsystem::SetConstraintDependencies(FConstraintTickFunction * InFunctionToTickBefore,FConstraintTickFunction * InFunctionToTickAfter)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393750)

Комментарий исходника

```
Set tick dependencies between two constraints.
```

<a id="sym-1393776"></a>

## UConstraintSubsystem::GetConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 60 · prototype

```
TArray<TWeakObjectPtr<UTickableConstraint>> UConstraintSubsystem::GetConstraints(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393746)

<a id="sym-1393777"></a>

## UConstraintSubsystem::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 61 · prototype

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & UConstraintSubsystem::GetConstraintsArray(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393747)

<a id="sym-1393778"></a>

## UConstraintSubsystem::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 63 · prototype

```
void UConstraintSubsystem::AddConstraint(UWorld * InWorld,UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393748)

<a id="sym-1393779"></a>

## UConstraintSubsystem::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 64 · prototype

```
void UConstraintSubsystem::RemoveConstraint(UWorld * InWorld,UTickableConstraint * InConstraint,bool bDoNoCompensate)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393749)

<a id="sym-1393780"></a>

## UConstraintSubsystem::HasConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 65 · prototype

```
bool UConstraintSubsystem::HasConstraint(UWorld * InWorld,UTickableConstraint * InConstraint) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393753)

<a id="sym-1393781"></a>

## UConstraintSubsystem::GetEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 67 · prototype

```
FConstraintsEvaluationGraph & UConstraintSubsystem::GetEvaluationGraph(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393754)

<a id="sym-1393782"></a>

## UConstraintSubsystem::InvalidateConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 69 · prototype

```
void UConstraintSubsystem::InvalidateConstraints()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393755)

<a id="sym-1393783"></a>

## UConstraintSubsystem::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 72 · prototype

```
void UConstraintSubsystem::PostEditUndo()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393756)

<a id="sym-1393784"></a>

## UConstraintSubsystem::GetConfig

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 84 · prototype

```
UTickableConstraint * UConstraintSubsystem::GetConfig(const UClass * InConstraintClass)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393737)

Комментарий исходника

```
Returns a UTickableConstraint instance that can be used as a configuration constraints.
```

<a id="sym-1393785"></a>

## UConstraintSubsystem::RegisterConfig

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 88 · function

```
void UConstraintSubsystem::RegisterConfig()
```

AST · строки 88–106

```
90 Операция — static_assert(TIsDerivedFrom<ConstraintType, UTickableConstraint>::Value, "The template class ConstraintType must be a subclass of UTickableConstraint.");
93 Если (UConstraintSubsystem* SubSystem = Get())
95   Объявляет — UClass* ConstraintClass = ConstraintType::StaticClass();
96   Если (ensureAlways(!ConstraintClass->HasAnyClassFlags(CLASS_Abstract)))
98     Если (!ConstraintsConfig.Contains(ConstraintClass))
100       Вызывает ConstraintsConfig.Emplace( ConstraintClass, NewObject<ConstraintType>(SubSystem, NAME_None, RF_Transactional))
```

<a id="sym-1393786"></a>

## UConstraintSubsystem::OnWorldInit

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 114 · prototype

```
void UConstraintSubsystem::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393757)

<a id="sym-1393787"></a>

## UConstraintSubsystem::OnWorldCleanup

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 117 · prototype

```
void UConstraintSubsystem::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393758)

<a id="sym-1393788"></a>

## UConstraintSubsystem::OnPostGarbageCollect

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 121 · prototype

```
void UConstraintSubsystem::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393760)

<a id="sym-1393789"></a>

## UConstraintSubsystem::InitializeInternal

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 123 · prototype

```
void UConstraintSubsystem::InitializeInternal()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393736)

<a id="sym-1393790"></a>

## UConstraintSubsystem::ConstraintsInWorldFind

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 127 · prototype

```
const FConstraintsInWorld * UConstraintSubsystem::ConstraintsInWorldFind(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393742)

<a id="sym-1393791"></a>

## UConstraintSubsystem::ConstraintsInWorldFind

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 128 · prototype

```
FConstraintsInWorld * UConstraintSubsystem::ConstraintsInWorldFind(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393743)

<a id="sym-1393792"></a>

## UConstraintSubsystem::ConstraintsInWorldFindOrAdd

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 129 · prototype

```
FConstraintsInWorld & UConstraintSubsystem::ConstraintsInWorldFindOrAdd(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393744)

<a id="sym-1393793"></a>

## UConstraintSubsystem::GetConstraintsInWorldIndex

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 131 · prototype

```
int32 UConstraintSubsystem::GetConstraintsInWorldIndex(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393740)

<a id="sym-1393794"></a>

## UConstraintSubsystem::CleanupInvalidConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintSubsystem.h, строка 133 · prototype

```
void UConstraintSubsystem::CleanupInvalidConstraints() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393761)

<a id="sym-1393795"></a>

## AConstraintsActor::AConstraintsActor

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 10 · function

```
AConstraintsActor::AConstraintsActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–20

```
11 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PrimaryActorTick.bCanEverTick значение true
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в bLockLocation значение true
18   Записывает в bHiddenEd значение true
```

<a id="sym-1393796"></a>

## AConstraintsActor::~AConstraintsActor

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 22 · function

```
AConstraintsActor::~AConstraintsActor()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1393797"></a>

## AConstraintsActor::BeginDestroy

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 25 · function

```
void AConstraintsActor::BeginDestroy()
```

AST · строки 25–33

```
27 Если (IsValid(ConstraintsManager))
29   Вызывает ConstraintsManager->Clear(GetWorld())
32 Вызывает Super::BeginDestroy()
```

<a id="sym-1393798"></a>

## AConstraintsActor::Destroyed

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 35 · function

```
void AConstraintsActor::Destroyed()
```

AST · строки 35–42

```
37 Если (IsValid(ConstraintsManager))
39   Вызывает ConstraintsManager->Clear(GetWorld())
41 Вызывает Super::Destroyed()
```

<a id="sym-1393799"></a>

## AConstraintsActor::BeginPlay

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 44 · function

```
void AConstraintsActor::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Super::BeginPlay()
```

<a id="sym-1393800"></a>

## AConstraintsActor::Tick

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 49 · function

```
void AConstraintsActor::Tick(float DeltaTime)
```

Передаёт управление Super::Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-1393801"></a>

## AConstraintsActor::PostRegisterAllComponents

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 54 · function

```
void AConstraintsActor::PostRegisterAllComponents()
```

AST · строки 54–64

```
56 Вызывает Super::PostRegisterAllComponents()
58 Если (ConstraintsManager == nullptr)
60   Записывает в ConstraintsManager значение NewObject<UConstraintsManager>(this, NAME_None, RF_Transactional)
62 Вызывает ConstraintsManager->Init(GetWorld())
63 Вызывает RegisterConstraintsTickFunctions()
```

<a id="sym-1393802"></a>

## AConstraintsActor::RegisterConstraintsTickFunctions

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 66 · function

```
void AConstraintsActor::RegisterConstraintsTickFunctions() const
```

AST · строки 66–87

```
69 Если (ULevel* Level = GetLevel())
71   Если (ConstraintsManager)
74     Объявляет — static constexpr bool bDeepValidityCheck = false;
75     Вызывает ConstraintsManager->Constraints.RemoveAll([](const TObjectPtr<UTickableConstraint>& InConstraint) { return !IsValid(InConstraint) || !InConstraint->IsValid(bDeepValidityCheck); })
81     Перебор — for (const TObjectPtr<UTickableConstraint>& ConstPtr: ConstraintsManager->Constraints)
83       Вызывает FConstraintsManagerController::Get(GetWorld()).AddConstraint(ConstPtr)
```

<a id="sym-1393803"></a>

## AConstraintsActor::RegisterConstraintsTickFunctions::__anon208d58970102

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 76 · function

```
AConstraintsActor::RegisterConstraintsTickFunctions::__anon208d58970102(const TObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает !IsValid(InConstraint) || !InConstraint->IsValid(bDeepValidityCheck)
```

<a id="sym-1393804"></a>

## AConstraintsActor::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsActor.cpp, строка 90 · function

```
void AConstraintsActor::PostEditUndo()
```

Передаёт управление Super::PostEditUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Super::PostEditUndo()
```

<a id="sym-1393805"></a>

## UE::Anim::Constraints::UseFastEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluation.cpp, строка 18 · function

```
bool UE::Anim::Constraints::UseFastEvaluation()
```

AST · строки 18–21

```
20 Возвращает bUseFastEvaluation && TransformableHandleUtils::SkipTicking()
```

<a id="sym-1393806"></a>

## UE::Anim::Constraints::EvaluateConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluation.cpp, строка 23 · function

```
void UE::Anim::Constraints::EvaluateConstraints(TConstArrayView<TWeakObjectPtr<UTickableConstraint>> InConstraints)
```

AST · строки 23–47

```
25 Если (UseFastEvaluation())
27   Объявляет — FSequentialConstraintsEvaluator Evaluator;
28   Перебор — for (const TWeakObjectPtr<UTickableConstraint>& Constraint : InConstraints)
30     Если (Constraint.IsValid())
32       Вызывает Evaluator.DoEvaluate(Constraint.Get())
36 Иначе
38   Объявляет — static constexpr bool bTickHandles = true;
39   Перебор — for (const TWeakObjectPtr<UTickableConstraint>& InConstraint : InConstraints)
41     Если (InConstraint.IsValid())
43       Вызывает InConstraint->Evaluate(bTickHandles)
```

<a id="sym-1393807"></a>

## FSequentialConstraintsEvaluator::FSequentialConstraintsEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluation.cpp, строка 51 · function

```
FSequentialConstraintsEvaluator::FSequentialConstraintsEvaluator(USceneComponent * InInitialComponent)
```

AST · строки 51–53

```
52 Инициализирует — : LastMarkedForEvaluation(InInitialComponent)
53 Пустое тело функции.
```

<a id="sym-1393808"></a>

## FSequentialConstraintsEvaluator::DoEvaluate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluation.cpp, строка 55 · function

```
void FSequentialConstraintsEvaluator::DoEvaluate(UTickableConstraint * InConstraint,const FConstraintTickFunction * InConstraintTickFunction)
```

AST · строки 55–94

```
57 Если (!ensure(UE::Anim::Constraints::UseFastEvaluation()))
59   Завершает вызов без значения
62 Объявляет — const bool bIsConstraintActive = InConstraint && InConstraint->IsFullyActive();
63 Если (!bIsConstraintActive)
65   Завершает вызов без значения
68 Если (InConstraintTickFunction)
70   Если (!InConstraintTickFunction->IsTickFunctionRegistered() || !InConstraintTickFunction->IsTickFunctionEnabled())
72     Завершает вызов без значения
76 Если (UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint))
78   Объявляет — bool bAlsoTick = false;
79   Если (USceneComponent* Component = TransformableHandleUtils::GetTarget<USceneComponent>(TransformConstraint->ParentTRSHandle))
81     Если (Component != LastMarkedForEvaluation)
83       Записывает в bAlsoTick значение true
84       Записывает в LastMarkedForEvaluation значение Component
87   Вызывает InConstraint->Evaluate(bAlsoTick)
89 Иначе
91   Объявляет — static constexpr bool bTickHandles = true;
92   Вызывает InConstraint->Evaluate(bTickHandles)
```

<a id="sym-1393809"></a>

## FConstraintsEvaluationGraph::GetNode

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 21 · function

```
FConstraintNode & FConstraintsEvaluationGraph::GetNode(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

Границы Ctags · строки 21–37

```
23 Объявляет — const int32 Found = Nodes.IndexOfByPredicate([InConstraint](const FConstraintNode& Node) { return InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID; });
28 Если (Found != INDEX_NONE)
30   Возвращает Nodes[Found]
33 Объявляет — FConstraintNode Node;
34 Записывает в Node.ConstraintID значение InConstraint->ConstraintID
35 Записывает в Node.ConstraintTick значение &InConstraint->GetTickFunction(ConstraintsInWorld.World.Get())
36 Возвращает Nodes.Emplace_GetRef(MoveTemp(Node))
```

<a id="sym-1393810"></a>

## FConstraintsEvaluationGraph::GetNode::__anon79e07b280102

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 24 · function

```
FConstraintsEvaluationGraph::GetNode::__anon79e07b280102(const FConstraintNode& Node)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [InConstraint]
25 Возвращает InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID
```

<a id="sym-1393811"></a>

## FConstraintsEvaluationGraph::FindNode

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 39 · function

```
FConstraintNode * FConstraintsEvaluationGraph::FindNode(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

AST · строки 39–50

```
41 Если (!InConstraint.IsValid())
43   Возвращает nullptr
46 Возвращает Nodes.FindByPredicate([InConstraint](const FConstraintNode& Node) { return InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID; })
```

<a id="sym-1393812"></a>

## FConstraintsEvaluationGraph::FindNode::__anon79e07b280202

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 47 · function

```
FConstraintsEvaluationGraph::FindNode::__anon79e07b280202(const FConstraintNode& Node)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [InConstraint]
48 Возвращает InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID
```

<a id="sym-1393813"></a>

## FConstraintsEvaluationGraph::FlushPendingEvaluations

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 52 · function

```
void FConstraintsEvaluationGraph::FlushPendingEvaluations()
```

AST · строки 52–87

```
54 Если (State == InvalidData || State == Flushing)
56   Завершает вызов без значения
59 Если (Nodes.IsEmpty())
61   Завершает вызов без значения
64 Если (ConstraintsEvaluationGraph::bDebugGraph)
66   Вызывает UE_LOGF(LogTemp, Warning, "Flush Constraints Evaluation Graph")
69 Записывает в State значение Flushing
71 Объявляет — TGuardValue<FSequentialConstraintsEvaluator> SequentialEvaluatorGuard(SequentialEvaluator, nullptr);
72 Перебор — for (FConstraintNode& Node: Nodes)
74   Если (Node.bMarkedForEvaluation)
76     Вызывает Evaluate(&Node)
80 Объявляет — const bool bHasNodesToEvaluate = Nodes.ContainsByPredicate([](const FConstraintNode& Node) { return Node.bMarkedForEvaluation; });
84 Вызывает ensure(!bHasNodesToEvaluate)
86 Записывает в State значение ReadyForEvaluation
```

<a id="sym-1393814"></a>

## FConstraintsEvaluationGraph::FlushPendingEvaluations::__anon79e07b280302

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 81 · function

```
FConstraintsEvaluationGraph::FlushPendingEvaluations::__anon79e07b280302(const FConstraintNode& Node)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — []
82 Возвращает Node.bMarkedForEvaluation
```

<a id="sym-1393815"></a>

## FConstraintsEvaluationGraph::Rebuild

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 89 · function

```
void FConstraintsEvaluationGraph::Rebuild()
```

AST · строки 89–110

```
91 Вызывает Nodes.Empty()
92 Записывает в SequentialEvaluator значение FSequentialConstraintsEvaluator(nullptr)
94 Если (!ensure(ConstraintsInWorld.World.Get()))
96   Завершает вызов без значения
99 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = ConstraintsInWorld.Constraints;
100 Если (Constraints.IsEmpty())
102   Завершает вызов без значения
105 Вызывает UE::Constraints::Graph::BuildGraph(ConstraintsInWorld.World.Get(), Constraints, Nodes)
107 Записывает в State значение ReadyForEvaluation
109 Вызывает Dump()
```

<a id="sym-1393816"></a>

## FConstraintsEvaluationGraph::GetSortedConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 112 · function

```
bool FConstraintsEvaluationGraph::GetSortedConstraints(TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

AST · строки 112–147

```
114 Вызывает OutConstraints.Reset()
116 Если (!ensure(ConstraintsInWorld.World.Get()))
118   Возвращает false
121 Если (State == InvalidData)
123   Вызывает Rebuild()
126 Если (Nodes.IsEmpty())
128   Возвращает false
131 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
132 Объявляет — const TArray<ConstraintPtr>& Constraints = ConstraintsInWorld.Constraints;
134 Вызывает OutConstraints.Reserve(Nodes.Num())
135 Перебор — for (const FConstraintNode& Node: Nodes)
137   Объявляет — const ConstraintPtr Constraint = Constraints[Node.ConstraintIndex];
138   Если (Constraint.IsValid())
140     Вызывает OutConstraints.Add(Constraint)
144 Вызывает ensure(OutConstraints.Num() == Constraints.Num())
146 Возвращает true
```

<a id="sym-1393817"></a>

## FConstraintsEvaluationGraph::IsPendingEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 149 · function

```
bool FConstraintsEvaluationGraph::IsPendingEvaluation() const
```

Результат определяет оператор == для левого операнда State и правого операнда PendingEvaluation.

AST · строки 149–152

```
151 Возвращает State == PendingEvaluation
```

<a id="sym-1393818"></a>

## FConstraintsEvaluationGraph::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 154 · function

```
void FConstraintsEvaluationGraph::Evaluate(FConstraintNode * InNode)
```

AST · строки 154–196

```
156 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = ConstraintsInWorld.Constraints;
157 Если (!Constraints.IsValidIndex(InNode->ConstraintIndex))
159   Завершает вызов без значения
162 Объявляет — const TWeakObjectPtr<UTickableConstraint> Constraint = Constraints[InNode->ConstraintIndex];
163 Если (!Constraint.IsValid())
165   Завершает вызов без значения
168 Если (InNode->bEvaluating)
170   Завершает вызов без значения
174 Объявляет — TGuardValue<bool> ReentrantGuard(InNode->bEvaluating, true);
175 Если (UE::Anim::Constraints::UseFastEvaluation())
177   Вызывает SequentialEvaluator.DoEvaluate(Constraint.Get(), InNode->ConstraintTick)
179 Иначе
181   Если (Constraint->IsFullyActive() && InNode->ConstraintTick->IsTickFunctionRegistered() && InNode->ConstraintTick->IsTickFunctionEnabled())
183     Вызывает Constraint->Evaluate(TransformableHandleUtils::SkipTicking())
186 Записывает в InNode->bMarkedForEvaluation значение false
189 Перебор — for (const uint32 ChildIndex: InNode->Children)
191   Если (ensure(Nodes.IsValidIndex(ChildIndex)))
193     Вызывает Evaluate(&Nodes[ChildIndex])
```

<a id="sym-1393819"></a>

## FConstraintsEvaluationGraph::InvalidateData

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 198 · function

```
void FConstraintsEvaluationGraph::InvalidateData()
```

AST · строки 198–203

```
200 Записывает в State значение InvalidData
201 Вызывает Nodes.Empty()
202 Записывает в SequentialEvaluator значение FSequentialConstraintsEvaluator(nullptr)
```

<a id="sym-1393820"></a>

## FConstraintsEvaluationGraph::MarkForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 205 · function

```
void FConstraintsEvaluationGraph::MarkForEvaluation(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

AST · строки 205–242

```
207 Если (State == InvalidData)
209   Вызывает Rebuild()
212 Если (State == Flushing)
216   Завершает вызов без значения
219 Если (FConstraintNode* Node = FindNode(InConstraint))
221   Объявляет — auto GetConstraintLabel = [](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { #if WITH_EDITOR return InConstraint->GetFullLabel(); #else return InConstraint->GetName(); #endif };
230   Если (ConstraintsEvaluationGraph::bDebugGraph)
232     Вызывает UE_LOGF(LogTemp, Warning, "Mark %ls For Evaluation", *GetConstraintLabel(InConstraint))
235   Записывает в Node->bMarkedForEvaluation значение true
237   Если (State == ReadyForEvaluation)
239     Записывает в State значение PendingEvaluation
```

<a id="sym-1393821"></a>

## FConstraintsEvaluationGraph::MarkForEvaluation::__anon79e07b280402

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 222 · function

```
FConstraintsEvaluationGraph::MarkForEvaluation::__anon79e07b280402(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — []
223 Ветка препроцессора — #if WITH_EDITOR
224   Возвращает InConstraint->GetFullLabel()
225   Ветка препроцессора — #else
226     Возвращает InConstraint->GetName()
```

<a id="sym-1393822"></a>

## FConstraintsEvaluationGraph::Dump

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 244 · function

```
void FConstraintsEvaluationGraph::Dump() const
```

AST · строки 244–286

```
246 Если (!ConstraintsEvaluationGraph::bDebugGraph)
248   Завершает вызов без значения
251 Объявляет — auto GetConstraintLabel = [](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { #if WITH_EDITOR return InConstraint->GetFullLabel(); #else return InConstraint->GetName(); #endif };
260 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = ConstraintsInWorld.Constraints;
261 Вызывает UE_LOGF(LogTemp, Warning, "Nb Constraints = %d", Constraints.Num())
262 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ConstraintIndex++)
264   Если (Constraints[ConstraintIndex].IsValid())
266     Вызывает UE_LOGF(LogTemp, Warning, "\tConstraint[%d] = %ls", ConstraintIndex, *GetConstraintLabel(Constraints[ConstraintIndex]))
270 Вызывает UE_LOGF(LogTemp, Warning, "Nb Nodes = %d", Nodes.Num())
271 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
273   Объявляет — const FConstraintNode& Node = Nodes[NodeIndex];
274   Вызывает ensure(Constraints.IsValidIndex(Node.ConstraintIndex))
275   Вызывает ensure(Node.NodeIndex == NodeIndex)
276   Вызывает UE_LOGF(LogTemp, Warning, "\tNode[%d] = %ls [%d]", NodeIndex, *GetConstraintLabel(Constraints[Node.ConstraintIndex]), Node.ConstraintIndex)
277   Перебор — for (const uint32 ChildIndex: Node.Children)
279     Если (ensure(Nodes.IsValidIndex(ChildIndex)))
281       Объявляет — const FConstraintNode& ChildNode = Nodes[ChildIndex];
282       Вызывает UE_LOGF(LogTemp, Warning, "\t\tChild[%d] = %ls [%d]", ChildIndex, *GetConstraintLabel(Constraints[ChildNode.ConstraintIndex]), ChildNode.ConstraintIndex)
```

<a id="sym-1393823"></a>

## FConstraintsEvaluationGraph::Dump::__anon79e07b280502

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 252 · function

```
FConstraintsEvaluationGraph::Dump::__anon79e07b280502(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 252–258

```
251 Захват лямбды — []
253 Ветка препроцессора — #if WITH_EDITOR
254   Возвращает InConstraint->GetFullLabel()
255   Ветка препроцессора — #else
256     Возвращает InConstraint->GetName()
```

<a id="sym-1393824"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::FGraphBuildHelper

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 293 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::FGraphBuildHelper(UWorld * InWorld,const TArrayView<const ConstraintPtr> & InConstraints,TArray<FConstraintNode> & OutNodes)
```

AST · строки 293–297

```
294 Инициализирует — : World(InWorld) , Constraints(InConstraints) , Nodes(OutNodes)
297 Пустое тело функции.
```

<a id="sym-1393825"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::Build

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 299 · function

```
void UE::Constraints::Graph::Private::FGraphBuildHelper::Build()
```

AST · строки 299–311

```
301 Вызывает Nodes.Reset()
303 Если (!World || Constraints.IsEmpty())
305   Завершает вызов без значения
308 Вызывает BuildNodes()
309 Вызывает BuildNodeDependencies()
310 Вызывает SortNodes()
```

<a id="sym-1393826"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::GetNode

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 319 · function

```
FConstraintNode & UE::Constraints::Graph::Private::FGraphBuildHelper::GetNode(const ConstraintPtr & InConstraint) const
```

Границы Ctags · строки 319–335

```
321 Объявляет — const int32 Found = Nodes.IndexOfByPredicate([InConstraint](const FConstraintNode& Node) { return InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID; });
326 Если (Found != INDEX_NONE)
328   Возвращает Nodes[Found]
331 Объявляет — FConstraintNode Node;
332 Записывает в Node.ConstraintID значение InConstraint->ConstraintID
333 Записывает в Node.ConstraintTick значение &InConstraint->GetTickFunction(World)
334 Возвращает Nodes.Emplace_GetRef(MoveTemp(Node))
```

<a id="sym-1393827"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::GetNode::__anon79e07b280602

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 322 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::GetNode::__anon79e07b280602(const FConstraintNode& Node)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [InConstraint]
323 Возвращает InConstraint.IsValid() && Node.ConstraintID == InConstraint->ConstraintID
```

<a id="sym-1393828"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodes

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 338 · function

```
void UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodes() const
```

AST · строки 338–349

```
340 Цикл — for (int32 ConstraintIndex = 0, NumConstraints = Constraints.Num(), NodeIndex = 0; ConstraintIndex < NumConstraints; ConstraintIndex++)
342   Если (Constraints[ConstraintIndex].IsValid())
344     Объявляет — FConstraintNode& Node = GetNode(Constraints[ConstraintIndex]);
345     Записывает в Node.NodeIndex значение NodeIndex++
346     Записывает в Node.ConstraintIndex значение ConstraintIndex
```

<a id="sym-1393829"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodeDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 352 · function

```
void UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodeDependencies() const
```

AST · строки 352–398

```
354 Перебор — for (FConstraintNode& Node: Nodes)
356   Объявляет — const TArray<FTickPrerequisite>& Prerequisites = Node.ConstraintTick->GetPrerequisites();
357   Перебор — for (const FTickPrerequisite& Prerex: Prerequisites)
359     Если (const FTickFunction* PrerexFunction = Prerex.Get())
361       Объявляет — FConstraintNode* PrerexNode = Nodes.FindByPredicate([PrerexFunction, Node](const FConstraintNode& OtherNode) { if (OtherNode.NodeIndex != Node.NodeIndex) { if (OtherNode.ConstraintTick == PrerexFunction) { return true; } } return false; });
373       Если (PrerexNode)
375         Если (!PrerexNode->Parents.Contains(Node.NodeIndex))
377           Вызывает Node.Parents.Add(PrerexNode->NodeIndex)
379         Иначе
382           Вызывает ensure(false)
385         Если (!Node.Children.Contains(PrerexNode->NodeIndex))
387           Вызывает PrerexNode->Children.Add(Node.NodeIndex)
389         Иначе
392           Вызывает ensure(false)
```

<a id="sym-1393830"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodeDependencies::__anon79e07b280702

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 362 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::BuildNodeDependencies::__anon79e07b280702(const FConstraintNode& OtherNode)
```

Лямбда AST · строки 362–371

```
361 Захват лямбды — [PrerexFunction, Node]
363 Если (OtherNode.NodeIndex != Node.NodeIndex)
365   Если (OtherNode.ConstraintTick == PrerexFunction)
367     Возвращает true
370 Возвращает false
```

<a id="sym-1393831"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 401 · function

```
void UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes() const
```

AST · строки 401–522

```
403 Объявляет — const int32 NumNodes = Nodes.Num();
406 Объявляет — TArray<int32> Indices;
407 Вызывает Indices.Reserve(NumNodes)
408 Вызывает Algo::Transform(Nodes, Indices, [](const FConstraintNode& Node) { return Node.NodeIndex; })
411 Объявляет — const TArray IndicesBeforeSort(Indices);
412 Объявляет — const TArray NodesBeforeSort(Nodes);
415 Объявляет — auto GetDependencies = [this](const int32 Index) { return Nodes[Index].Parents.Array(); };
419 Объявляет — const bool bSucceeded = Algo::TopologicalSort(Indices, GetDependencies);
421 Объявляет — TMap<int32, int32> OldToNewIndex;
423 Если (ensure(bSucceeded))
426   Объявляет — bool bHasBeenReordered = false;
427   Цикл — for (int32 Index = 0; Index < NumNodes; ++Index)
429     Объявляет — const int32 OldIndex = IndicesBeforeSort.IndexOfByKey(Indices[Index]);
430     Вызывает OldToNewIndex.Emplace(OldIndex, Index)
431     Обновляет bHasBeenReordered операцией |= с OldIndex != Index
435   Если (!bHasBeenReordered)
437     Если (ConstraintsEvaluationGraph::bDebugGraph)
439       Вызывает UE_LOGF(LogTemp, Warning, "No need to re-index constraints.")
441     Завершает вызов без значения
445   Цикл — for (int32 Index = 0; Index < NumNodes; ++Index)
447     Объявляет — const int32 NewIndex = Indices[Index];
448     Записывает в Nodes[Index] значение NodesBeforeSort[NewIndex]
451 Иначе
455   Объявляет — auto Predicate = [](const FConstraintNode& LHS, const FConstraintNode& RHS) { const FConstraintTickFunction* LHSTickFunction = LHS.ConstraintTick; const FConstraintTickFunction* RHSTickFunction = RHS.ConstraintTick; if (!LHSTickFunction || !RHSTickFunction) { return LHS.ConstraintIndex < RHS.ConstraintIndex; } const TArray<FTickPrerequisite>& RHSPrerex = RHSTickFunction->GetPrerequisites(); const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == LHSTickFunction; }); if (bIsLHSAPrerexOfRHS) { return true; } const TArray<FTickPrerequisite>& LHSPrerex = LHSTickFunction->GetPrerequisites(); const bool bIsRHSAPrerexOfLHS = LHSPrerex.ContainsByPredicate([RHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == RHSTickFunction; }); if (bIsRHSAPrerexOfLHS) { return false; } // if not a prerequisite then compare constraints indices return LHS.ConstraintIndex < RHS.ConstraintIndex; };
491   Вызывает Algo::Sort(Nodes, Predicate)
494   Объявляет — bool bHasBeenReordered = false;
495   Цикл — for (int32 Index = 0; Index < NumNodes; ++Index)
497     Объявляет — const int32 OldIndex = IndicesBeforeSort.IndexOfByKey(Nodes[Index].NodeIndex);
498     Вызывает OldToNewIndex.Emplace(OldIndex, Index)
499     Обновляет bHasBeenReordered операцией |= с OldIndex != Index
503   Если (!bHasBeenReordered)
505     Если (ConstraintsEvaluationGraph::bDebugGraph)
507       Вызывает UE_LOGF(LogTemp, Warning, "No need to re-index constraints.")
509     Завершает вызов без значения
513 Если (ensure(OldToNewIndex.Num() == NumNodes))
516   Цикл — for (int32 Index = 0; Index < NumNodes; ++Index)
518     Объявляет — FConstraintNode& Node = Nodes[Index];
519     Вызывает ReIndexNode(Node, OldToNewIndex)
```

<a id="sym-1393832"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280802

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 408 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280802(const FConstraintNode& Node)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — []
408 Возвращает Node.NodeIndex
```

<a id="sym-1393833"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280902

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 416 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280902(const int32 Index)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [this]
417 Возвращает Nodes[Index].Parents.Array()
```

<a id="sym-1393834"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 456 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02(const FConstraintNode& LHS, const FConstraintNode& RHS)
```

Лямбда AST · строки 456–489

```
455 Захват лямбды — []
457 Объявляет — const FConstraintTickFunction* LHSTickFunction = LHS.ConstraintTick;
458 Объявляет — const FConstraintTickFunction* RHSTickFunction = RHS.ConstraintTick;
460 Если (!LHSTickFunction || !RHSTickFunction)
462   Возвращает LHS.ConstraintIndex < RHS.ConstraintIndex
465 Объявляет — const TArray<FTickPrerequisite>& RHSPrerex = RHSTickFunction->GetPrerequisites();
466 Объявляет — const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == LHSTickFunction; });
471 Если (bIsLHSAPrerexOfRHS)
473   Возвращает true
476 Объявляет — const TArray<FTickPrerequisite>& LHSPrerex = LHSTickFunction->GetPrerequisites();
477 Объявляет — const bool bIsRHSAPrerexOfLHS = LHSPrerex.ContainsByPredicate([RHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == RHSTickFunction; });
482 Если (bIsRHSAPrerexOfLHS)
484   Возвращает false
488 Возвращает LHS.ConstraintIndex < RHS.ConstraintIndex
```

<a id="sym-1393835"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02::__anon79e07b280b02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 467 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02::__anon79e07b280b02(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [LHSTickFunction]
468 Возвращает Prerex.PrerequisiteTickFunction == LHSTickFunction
```

<a id="sym-1393836"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02::__anon79e07b280c02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 478 · function

```
UE::Constraints::Graph::Private::FGraphBuildHelper::SortNodes::__anon79e07b280a02::__anon79e07b280c02(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [RHSTickFunction]
479 Возвращает Prerex.PrerequisiteTickFunction == RHSTickFunction
```

<a id="sym-1393837"></a>

## UE::Constraints::Graph::Private::FGraphBuildHelper::ReIndexNode

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 524 · function

```
void UE::Constraints::Graph::Private::FGraphBuildHelper::ReIndexNode(FConstraintNode & InOutNode,const TMap<int32,int32> & InOldToNewIndex)
```

AST · строки 524–552

```
527 Записывает в InOutNode.NodeIndex значение InOldToNewIndex[InOutNode.NodeIndex]
530 Если (!InOutNode.Parents.IsEmpty())
532   Объявляет — TSet<uint32> NewParents;
533   Вызывает NewParents.Reserve(InOutNode.Parents.Num())
534   Перебор — for (const int32 OldParentIndex: InOutNode.Parents)
536     Вызывает NewParents.Add(InOldToNewIndex[OldParentIndex])
538   Записывает в InOutNode.Parents значение MoveTemp(NewParents)
542 Если (!InOutNode.Children.IsEmpty())
544   Объявляет — TSet<uint32> NewChildren;
545   Вызывает NewChildren.Reserve(InOutNode.Children.Num())
546   Перебор — for (const int32 OldChildIndex: InOutNode.Children)
548     Вызывает NewChildren.Add(InOldToNewIndex[OldChildIndex])
550   Записывает в InOutNode.Children значение MoveTemp(NewChildren)
```

<a id="sym-1393838"></a>

## UE::Constraints::Graph::BuildGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 560 · function

```
void UE::Constraints::Graph::BuildGraph(UWorld * InWorld,const TArrayView<const ConstraintPtr> & InConstraints,TArray<FConstraintNode> & OutNodes)
```

AST · строки 560–576

```
562 Вызывает OutNodes.Empty()
564 Если (!ensure(InWorld))
566   Завершает вызов без значения
569 Если (InConstraints.IsEmpty())
571   Завершает вызов без значения
574 Объявляет — Private::FGraphBuildHelper BuildHelper(InWorld, InConstraints, OutNodes);
575 Вызывает BuildHelper.Build()
```

<a id="sym-1393839"></a>

## UE::Constraints::Graph::SortConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsEvaluationGraph.cpp, строка 578 · function

```
void UE::Constraints::Graph::SortConstraints(UWorld * InWorld,TArray<ConstraintPtr> & InOutConstraints)
```

AST · строки 578–598

```
581 Объявляет — TArray<FConstraintNode> Nodes;
582 Вызывает BuildGraph(InWorld, InOutConstraints, Nodes)
584 Если (!Nodes.IsEmpty())
587   Объявляет — const TArray<ConstraintPtr> ConstraintsCopy(InOutConstraints);
588   Вызывает InOutConstraints.Reset(Nodes.Num())
589   Цикл — for (int32 Index = 0, NumNodes = Nodes.Num(); Index < NumNodes; ++Index)
591     Объявляет — const int32 ConstraintIndex = Nodes[Index].ConstraintIndex;
592     Если (ConstraintsCopy.IsValidIndex(ConstraintIndex))
594       Вызывает InOutConstraints.Add(ConstraintsCopy[ConstraintIndex])
```

<a id="sym-1393840"></a>

## FConstraintTickFunction::FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 19 · function

```
FConstraintTickFunction::FConstraintTickFunction()
```

AST · строки 19–25

```
21 Записывает в TickGroup значение TG_PrePhysics
22 Записывает в bCanEverTick значение true
23 Записывает в bStartWithTickEnabled значение true
24 Записывает в bHighPriority значение true
```

<a id="sym-1393841"></a>

## FConstraintTickFunction::~FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 27 · function

```
FConstraintTickFunction::~FConstraintTickFunction()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-1393842"></a>

## FConstraintTickFunction::FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 30 · function

```
FConstraintTickFunction::FConstraintTickFunction(const FConstraintTickFunction & In)
```

AST · строки 30–37

```
30 Инициализирует — : FConstraintTickFunction()
32 Если (In.ConstraintFunctions.Num() > 0)
34   Вызывает ConstraintFunctions.Add(In.ConstraintFunctions[0])
36 Записывает в Constraint значение In.Constraint
```

<a id="sym-1393843"></a>

## FConstraintTickFunction::ExecuteTick

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 39 · function

```
void FConstraintTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление EvaluateFunctions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–46

```
45 Вызывает EvaluateFunctions()
```

<a id="sym-1393844"></a>

## FConstraintTickFunction::RegisterFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 48 · function

```
void FConstraintTickFunction::RegisterFunction(ConstraintFunction InConstraint)
```

AST · строки 48–54

```
50 Если (ConstraintFunctions.IsEmpty())
52   Вызывает ConstraintFunctions.Add(InConstraint)
```

<a id="sym-1393845"></a>

## FConstraintTickFunction::EvaluateFunctions

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 56 · function

```
void FConstraintTickFunction::EvaluateFunctions() const
```

AST · строки 56–62

```
58 Перебор — for (const ConstraintFunction& Function: ConstraintFunctions)
60   Вызывает Function()
```

<a id="sym-1393846"></a>

## FConstraintTickFunction::DiagnosticMessage

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 64 · function

```
FString FConstraintTickFunction::DiagnosticMessage()
```

AST · строки 64–76

```
66 Если (!Constraint.IsValid())
68   Возвращает FString::Printf(TEXT("FConstraintTickFunction::Tick[%p]"), this)
71 Ветка препроцессора — #if WITH_EDITOR
72   Возвращает FString::Printf(TEXT("FConstraintTickFunction::Tick[%p] (%s)"), this, *Constraint->GetLabel())
73   Ветка препроцессора — #else
74     Возвращает FString::Printf(TEXT("FConstraintTickFunction::Tick[%p] (%s)"), this, *Constraint->GetName())
```

<a id="sym-1393847"></a>

## UTickableConstraint::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 82 · function

```
FConstraintTickFunction & UTickableConstraint::GetTickFunction(const UWorld * InWorld)
```

Границы Ctags · строки 82–105

```
84 Если (!ensure(InWorld && InWorld->GetCurrentLevel()))
86   Объявляет — static FConstraintTickFunction DummyFunction;
87   Возвращает DummyFunction
92 Если (TUniquePtr<FConstraintTickFunction>* Found = ConstraintTicks.Find(InWorld->GetCurrentLevel()))
94   Если (!ensure(Found->Get()))
96     Записывает в (*Found) значение MakeUnique<FConstraintTickFunction>()
98   Записывает в (*Found)->Constraint значение this
99   Возвращает *Found->Get()
102 Объявляет — TUniquePtr<FConstraintTickFunction>& NewFunction = ConstraintTicks.Emplace(InWorld->GetCurrentLevel(), MakeUnique<FConstraintTickFunction>());
103 Записывает в NewFunction->Constraint значение this
104 Возвращает *NewFunction.Get()
```

<a id="sym-1393848"></a>

## UTickableConstraint::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 107 · function

```
const FConstraintTickFunction & UTickableConstraint::GetTickFunction(const UWorld * InWorld) const
```

Границы Ctags · строки 107–128

```
109 Если (!ensure(InWorld && InWorld->GetCurrentLevel()))
111   Объявляет — static const FConstraintTickFunction DummyFunction;
112   Возвращает DummyFunction
115 Если (TUniquePtr<FConstraintTickFunction>* Found = ConstraintTicks.Find(InWorld->GetCurrentLevel()))
117   Если (!ensure(Found->Get()))
119     Записывает в (*Found) значение MakeUnique<FConstraintTickFunction>()
121   Записывает в (*Found)->Constraint значение const_cast<UTickableConstraint*>(this)
122   Возвращает *Found->Get()
125 Объявляет — TUniquePtr<FConstraintTickFunction>& NewFunction = ConstraintTicks.Emplace(InWorld->GetCurrentLevel(), MakeUnique<FConstraintTickFunction>());
126 Записывает в NewFunction->Constraint значение const_cast<UTickableConstraint*>(this)
127 Возвращает *NewFunction.Get()
```

<a id="sym-1393849"></a>

## UTickableConstraint::FindTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 130 · function

```
FConstraintTickFunction * UTickableConstraint::FindTickFunction(const UWorld * InWorld) const
```

AST · строки 130–138

```
132 Если (!ensure(InWorld && InWorld->GetCurrentLevel()))
134   Возвращает nullptr
136 Объявляет — const TUniquePtr<FConstraintTickFunction>* Found = ConstraintTicks.Find(InWorld->GetCurrentLevel());
137 Возвращает Found && Found->IsValid() ? Found->Get() : nullptr
```

<a id="sym-1393850"></a>

## UTickableConstraint::SetActive

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 140 · function

```
void UTickableConstraint::SetActive(const bool bIsActive)
```

AST · строки 140–151

```
142 Записывает в Active значение bIsActive
144 Перебор — for (auto& [WeakLevel, UniqueFunction] : ConstraintTicks)
146   Если (WeakLevel.IsValid() && UniqueFunction.IsValid())
148     Вызывает UniqueFunction->SetTickFunctionEnable(bIsActive)
```

<a id="sym-1393851"></a>

## UTickableConstraint::IsFullyActive

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 153 · function

```
bool UTickableConstraint::IsFullyActive() const
```

AST · строки 153–156

```
155 Возвращает Active
```

<a id="sym-1393852"></a>

## UTickableConstraint::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 158 · function

```
void UTickableConstraint::Evaluate(bool bTickHandlesAlso) const
```

AST · строки 158–167

```
160 Перебор — for (const auto& [WeakLevel, UniqueFunction] : ConstraintTicks)
162   Если (WeakLevel.IsValid() && UniqueFunction.IsValid())
164     Вызывает UniqueFunction->EvaluateFunctions()
```

<a id="sym-1393853"></a>

## UTickableConstraint::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 169 · function

```
UTickableConstraint * UTickableConstraint::Duplicate(UObject * NewOuter) const
```

AST · строки 169–172

```
171 Возвращает DuplicateObject<UTickableConstraint>(this, NewOuter, GetFName())
```

<a id="sym-1393854"></a>

## UTickableConstraint::PostDuplicate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 174 · function

```
void UTickableConstraint::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 174–182

```
176 Вызывает Super::PostDuplicate(bDuplicateForPIE)
178 Если (!bDuplicateForPIE)
180   Записывает в ConstraintID значение FGuid::NewGuid()
```

<a id="sym-1393855"></a>

## UTickableConstraint::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 184 · function

```
void UTickableConstraint::PostLoad()
```

AST · строки 184–192

```
186 Вызывает Super::PostLoad()
188 Если (!ConstraintID.IsValid())
190   Записывает в ConstraintID значение FGuid::NewGuid()
```

<a id="sym-1393856"></a>

## UTickableConstraint::PostInitProperties

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 194 · function

```
void UTickableConstraint::PostInitProperties()
```

AST · строки 194–202

```
196 Вызывает Super::PostInitProperties()
198 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad) && !ConstraintID.IsValid())
200   Записывает в ConstraintID значение FGuid::NewGuid()
```

<a id="sym-1393857"></a>

## UTickableConstraint::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 206 · function

```
FString UTickableConstraint::GetLabel() const
```

AST · строки 206–209

```
208 Возвращает UTickableConstraint::StaticClass()->GetName()
```

<a id="sym-1393858"></a>

## UTickableConstraint::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 211 · function

```
FString UTickableConstraint::GetFullLabel() const
```

Возвращает результат GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает GetLabel()
```

<a id="sym-1393859"></a>

## UTickableConstraint::GetTypeLabel

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 216 · function

```
FString UTickableConstraint::GetTypeLabel() const
```

Возвращает результат GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает GetLabel()
```

<a id="sym-1393860"></a>

## UTickableConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 221 · function

```
void UTickableConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 221–240

```
223 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
225 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
226 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableConstraint, Active))
228   Перебор — for (auto& [WeakLevel, UniqueFunction] : ConstraintTicks)
230     Если (WeakLevel.IsValid() && UniqueFunction.IsValid())
232       Вызывает UniqueFunction->SetTickFunctionEnable(Active)
233       Если (Active)
235         Вызывает UniqueFunction->EvaluateFunctions()
```

<a id="sym-1393861"></a>

## UTickableConstraint::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 242 · function

```
void UTickableConstraint::PostEditUndo()
```

AST · строки 242–256

```
244 Вызывает Super::PostEditUndo()
247 Объявляет — const bool bActiveTick = ::IsValidChecked(this);
248 Перебор — for (auto& [WeakLevel, UniqueFunction] : ConstraintTicks)
250   Если (WeakLevel.IsValid() && UniqueFunction.IsValid())
252     Вызывает UniqueFunction->SetTickFunctionEnable(bActiveTick)
253     Записывает в UniqueFunction->bCanEverTick значение bActiveTick
```

<a id="sym-1393862"></a>

## UConstraintsManager::UConstraintsManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 264 · function

```
UConstraintsManager::UConstraintsManager()
```

AST · строки 264–265

```
265 Пустое тело функции.
```

<a id="sym-1393863"></a>

## UConstraintsManager::~UConstraintsManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 267 · function

```
UConstraintsManager::~UConstraintsManager()
```

AST · строки 267–270

```
268 Пустое тело функции.
```

<a id="sym-1393864"></a>

## UConstraintsManager::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 272 · function

```
void UConstraintsManager::PostLoad()
```

AST · строки 272–282

```
274 Вызывает Super::PostLoad()
275 Перебор — for (TObjectPtr<UTickableConstraint>& ConstPtr : Constraints)
277   Если (ConstPtr)
279     Вызывает ConstPtr->InitConstraint(GetWorld())
```

<a id="sym-1393865"></a>

## UConstraintsManager::OnActorDestroyed

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 284 · function

```
void UConstraintsManager::OnActorDestroyed(AActor * InActor)
```

AST · строки 284–320

```
286 Если (FConstraintsManagerController::bDoNotRemoveConstraint)
288   Завершает вызов без значения
291 Объявляет — USceneComponent* SceneComponent = InActor ? InActor->GetRootComponent() : nullptr;
292 Объявляет — UWorld* ActorWorld = InActor ? InActor->GetWorld() : nullptr;
293 Если (!ActorWorld || !SceneComponent)
295   Завершает вызов без значения
298 Объявляет — TArray< int32 > IndicesToRemove;
299 Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
302   Если (Constraints[Index] && IsValid(Constraints[Index].Get()) && Constraints[Index]->HasBoundObjects() == false && Constraints[Index]->ReferencesObject(SceneComponent))
304     Вызывает IndicesToRemove.Add(Index)
308 Если (!IndicesToRemove.IsEmpty())
310   Объявляет — constexpr bool bDoNotCompensate = true;
311   Цикл — for (int32 Index = IndicesToRemove.Num() - 1; Index >= 0; --Index)
313     Объявляет — const int32 ConstraintIndex = IndicesToRemove[Index];
314     Если (Constraints.IsValidIndex(ConstraintIndex))
316       Вызывает FConstraintsManagerController::Get(ActorWorld).RemoveConstraint(Constraints[ConstraintIndex], bDoNotCompensate)
```

<a id="sym-1393866"></a>

## UConstraintsManager::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 322 · function

```
void UConstraintsManager::RegisterDelegates(UWorld * World)
```

AST · строки 322–330

```
324 Если (!OnActorDestroyedHandle.IsValid())
326   Объявляет — FOnActorDestroyed::FDelegate ActorDestroyedDelegate = FOnActorDestroyed::FDelegate::CreateUObject(this, &UConstraintsManager::OnActorDestroyed);
328   Записывает в OnActorDestroyedHandle значение World->AddOnActorDestroyedHandler(ActorDestroyedDelegate)
```

<a id="sym-1393867"></a>

## UConstraintsManager::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 332 · function

```
void UConstraintsManager::UnregisterDelegates(UWorld * World)
```

AST · строки 332–339

```
334 Если (World && OnActorDestroyedHandle.IsValid())
336   Вызывает World->RemoveOnActorDestroyedHandler(OnActorDestroyedHandle)
338 Вызывает OnActorDestroyedHandle.Reset()
```

<a id="sym-1393868"></a>

## UConstraintsManager::Init

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 341 · function

```
void UConstraintsManager::Init(UWorld * World)
```

AST · строки 341–348

```
343 Если (World)
345   Вызывает UnregisterDelegates(World)
346   Вызывает RegisterDelegates(World)
```

<a id="sym-1393869"></a>

## UConstraintsManager::Get

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 350 · function

```
UConstraintsManager * UConstraintsManager::Get(UWorld * InWorld)
```

AST · строки 350–368

```
352 Если (!IsValid(InWorld))
354   Возвращает nullptr
357 Если (UConstraintsManager* Manager = Find(InWorld))
359   Возвращает Manager
363 Объявляет — AConstraintsActor* ConstraintsActor = InWorld->SpawnActor<AConstraintsActor>();
364 Ветка препроцессора — #if WITH_EDITOR
365   Вызывает ConstraintsActor->SetActorLabel(TEXT("Constraints Manager"))
367 Возвращает ConstraintsActor->ConstraintsManager
```

<a id="sym-1393870"></a>

## UConstraintsManager::Find

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 370 · function

```
UConstraintsManager * UConstraintsManager::Find(const UWorld * InWorld)
```

AST · строки 370–393

```
372 Если (!IsValid(InWorld))
374   Возвращает nullptr
378 Объявляет — const ULevel* Level = InWorld->GetCurrentLevel();
381 Объявляет — auto FindFirstConstraintsActor = [](const ULevel* Level) { const int32 Index = Level->Actors.IndexOfByPredicate([](const AActor* Actor) { return IsValid(Actor) && Actor->IsA<AConstraintsActor>(); } ); return Index != INDEX_NONE ? Cast<AConstraintsActor>(Level->Actors[Index]) : nullptr; };
391 Объявляет — const AConstraintsActor* ConstraintsActor = FindFirstConstraintsActor(Level);
392 Возвращает ConstraintsActor ? ConstraintsActor->ConstraintsManager : nullptr
```

<a id="sym-1393871"></a>

## UConstraintsManager::Find::__anon3d7b21390102

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 382 · function

```
UConstraintsManager::Find::__anon3d7b21390102(const ULevel* Level)
```

Лямбда AST · строки 382–389

```
381 Захват лямбды — []
383 Объявляет — const int32 Index = Level->Actors.IndexOfByPredicate([](const AActor* Actor) { return IsValid(Actor) && Actor->IsA<AConstraintsActor>(); } );
388 Возвращает Index != INDEX_NONE ? Cast<AConstraintsActor>(Level->Actors[Index]) : nullptr
```

<a id="sym-1393872"></a>

## UConstraintsManager::Find::__anon3d7b21390102::__anon3d7b21390202

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 384 · function

```
UConstraintsManager::Find::__anon3d7b21390102::__anon3d7b21390202(const AActor* Actor)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает IsValid(Actor) && Actor->IsA<AConstraintsActor>()
```

<a id="sym-1393873"></a>

## UConstraintsManager::Clear

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 394 · function

```
void UConstraintsManager::Clear(UWorld * InWorld)
```

Передаёт управление UnregisterDelegates с аргументами InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает UnregisterDelegates(InWorld)
```

<a id="sym-1393874"></a>

## UConstraintsManager::Dump

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 398 · function

```
void UConstraintsManager::Dump() const
```

AST · строки 398–409

```
400 Вызывает UE_LOGF(LogTemp, Error, "nb consts = %d", Constraints.Num())
401 Перебор — for (const TObjectPtr<UTickableConstraint>& Constraint: Constraints)
403   Если (IsValid(Constraint))
405     Вызывает UE_LOGF(LogTemp, Warning, "\t%ls (target hash = %u)", *Constraint->GetName(), Constraint->GetTargetHash())
```

<a id="sym-1393875"></a>

## UE::Private::FScopedControllerContext::FScopedControllerContext

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 421 · function

```
UE::Private::FScopedControllerContext::FScopedControllerContext(UWorld * InWorld)
```

AST · строки 421–423

```
422 Инициализирует — : World(InWorld)
423 Пустое тело функции.
```

<a id="sym-1393876"></a>

## UE::Private::FScopedControllerContext::GetWorld

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 425 · function

```
UWorld * UE::Private::FScopedControllerContext::GetWorld() const
```

AST · строки 425–428

```
427 Возвращает World.IsValid() ? World.Get() : nullptr
```

<a id="sym-1393877"></a>

## UE::Private::FScopedControllerContext::~FScopedControllerContext

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 430 · function

```
UE::Private::FScopedControllerContext::~FScopedControllerContext()
```

AST · строки 430–436

```
432 Если (UWorld* ContextWorld = GetWorld())
434   Операция — (void)FConstraintsManagerController::Get(ContextWorld)
```

<a id="sym-1393878"></a>

## FConstraintsManagerController::Get

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 446 · function

```
FConstraintsManagerController & FConstraintsManagerController::Get(UWorld * InWorld)
```

Границы Ctags · строки 446–451

```
448 Объявляет — static FConstraintsManagerController Singleton;
449 Записывает в Singleton.World значение InWorld
450 Возвращает Singleton
```

<a id="sym-1393879"></a>

## FConstraintsManagerController::GetManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 454 · function

```
UConstraintsManager * FConstraintsManagerController::GetManager()
```

AST · строки 454–473

```
456 Если (!World)
458   Возвращает nullptr
461 Объявляет — const UE::Private::FScopedControllerContext Context(World);
462 Если (UConstraintsManager* Manager = FindManager())
464   Возвращает Manager
468 Объявляет — AConstraintsActor* ConstraintsActor = Context.GetWorld()->SpawnActor<AConstraintsActor>();
469 Ветка препроцессора — #if WITH_EDITOR
470   Вызывает ConstraintsActor->SetActorLabel(TEXT("Constraints Manager"))
472 Возвращает ConstraintsActor->ConstraintsManager
```

<a id="sym-1393880"></a>

## FConstraintsManagerController::FindManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 475 · function

```
UConstraintsManager * FConstraintsManagerController::FindManager() const
```

AST · строки 475–497

```
477 Если (!World)
479   Возвращает nullptr
483 Объявляет — auto FindFirstConstraintsActor = [](const ULevel* Level) { const int32 Index = Level->Actors.IndexOfByPredicate([](const AActor* Actor) { return IsValid(Actor) && Actor->IsA<AConstraintsActor>(); } ); return Index != INDEX_NONE ? Cast<AConstraintsActor>(Level->Actors[Index]) : nullptr; };
494 Объявляет — const ULevel* Level = World->GetCurrentLevel();
495 Объявляет — const AConstraintsActor* ConstraintsActor = Level ? FindFirstConstraintsActor(Level) : nullptr;
496 Возвращает ConstraintsActor ? ConstraintsActor->ConstraintsManager : nullptr
```

<a id="sym-1393881"></a>

## FConstraintsManagerController::FindManager::__anon3d7b21390302

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 484 · function

```
FConstraintsManagerController::FindManager::__anon3d7b21390302(const ULevel* Level)
```

Лямбда AST · строки 484–491

```
483 Захват лямбды — []
485 Объявляет — const int32 Index = Level->Actors.IndexOfByPredicate([](const AActor* Actor) { return IsValid(Actor) && Actor->IsA<AConstraintsActor>(); } );
490 Возвращает Index != INDEX_NONE ? Cast<AConstraintsActor>(Level->Actors[Index]) : nullptr
```

<a id="sym-1393882"></a>

## FConstraintsManagerController::FindManager::__anon3d7b21390302::__anon3d7b21390402

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 486 · function

```
FConstraintsManagerController::FindManager::__anon3d7b21390302::__anon3d7b21390402(const AActor* Actor)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — []
487 Возвращает IsValid(Actor) && Actor->IsA<AConstraintsActor>()
```

<a id="sym-1393883"></a>

## FConstraintsManagerController::DestroyManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 499 · function

```
void FConstraintsManagerController::DestroyManager() const
```

AST · строки 499–517

```
501 Если (!World || !World->GetCurrentLevel())
503   Завершает вызов без значения
507 Объявляет — TArray<AActor*> ConstraintsActorsToRemove;
508 Вызывает Algo::CopyIf(World->GetCurrentLevel()->Actors, ConstraintsActorsToRemove, [](const AActor* Actor) { return IsValid(Actor) && Actor->IsA<AConstraintsActor>(); } )
513 Перебор — for (AActor* ConstraintsActor: ConstraintsActorsToRemove)
515   Вызывает World->DestroyActor(ConstraintsActor, true)
```

<a id="sym-1393884"></a>

## FConstraintsManagerController::DestroyManager::__anon3d7b21390502

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 509 · function

```
FConstraintsManagerController::DestroyManager::__anon3d7b21390502(const AActor* Actor)
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — []
510 Возвращает IsValid(Actor) && Actor->IsA<AConstraintsActor>()
```

<a id="sym-1393885"></a>

## FConstraintsManagerController::StaticConstraintCreated

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 519 · function

```
void FConstraintsManagerController::StaticConstraintCreated(UWorld * InWorld,UTickableConstraint * InConstraint)
```

Передаёт управление StaticConstraintCreated с аргументами InConstraint. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает StaticConstraintCreated(InConstraint)
```

<a id="sym-1393886"></a>

## FConstraintsManagerController::StaticConstraintCreated

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 524 · function

```
void FConstraintsManagerController::StaticConstraintCreated(UTickableConstraint * InConstraint)
```

AST · строки 524–536

```
526 Если (UConstraintsManager* Manager = GetManager())
528   Если (Manager->Constraints.Contains(InConstraint) == false)
530     Вызывает Manager->Modify()
531     Вызывает Manager->Constraints.Add(InConstraint)
532     Вызывает InConstraint->Rename(nullptr, Manager, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
533     Вызывает Manager->OnConstraintAdded_BP.Broadcast(Manager, InConstraint)
```

<a id="sym-1393887"></a>

## FConstraintsManagerController::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 538 · function

```
bool FConstraintsManagerController::AddConstraint(UTickableConstraint * InConstraint) const
```

AST · строки 538–569

```
540 Если (!InConstraint || !World)
542   Возвращает false
544 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
545 Если (!Subsystem)
547   Возвращает false
551 Объявляет — const UE::Private::FScopedControllerContext Context(World);
552 Если (Subsystem->HasConstraint(Context.GetWorld(), InConstraint))
554   Возвращает false
557 Вызывает InConstraint->InitConstraint(Context.GetWorld())
559 Вызывает Subsystem->AddConstraint(Context.GetWorld(), InConstraint)
562 Вызывает InConstraint->AddedToWorld(Context.GetWorld())
566 Вызывает Notify(EConstraintsManagerNotifyType::ConstraintAdded, InConstraint)
568 Возвращает true
```

<a id="sym-1393888"></a>

## FConstraintsManagerController::GetConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 571 · function

```
int32 FConstraintsManagerController::GetConstraintIndex(const FName & InConstraintName) const
```

AST · строки 571–585

```
573 Объявляет — const UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
574 Если (!Subsystem ||!World)
576   Возвращает INDEX_NONE
579 Объявляет — const UE::Private::FScopedControllerContext Context(World);
580 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
581 Возвращает Constraints.IndexOfByPredicate([InConstraintName](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return (Constraint.IsValid() && Constraint->GetFName() == InConstraintName); } )
```

<a id="sym-1393889"></a>

## FConstraintsManagerController::GetConstraintIndex::__anon3d7b21390602

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 582 · function

```
FConstraintsManagerController::GetConstraintIndex::__anon3d7b21390602(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [InConstraintName]
583 Возвращает (Constraint.IsValid() && Constraint->GetFName() == InConstraintName)
```

<a id="sym-1393890"></a>

## FConstraintsManagerController::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 588 · function

```
bool FConstraintsManagerController::RemoveConstraint(UTickableConstraint * InConstraint,bool bDoNotCompensate)
```

AST · строки 588–612

```
590 Если (bDoNotRemoveConstraint)
592   Возвращает false
595 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
596 Если (!Subsystem || !World)
598   Возвращает false
601 Объявляет — int32 Index = INDEX_NONE;
603 Объявляет — const UE::Private::FScopedControllerContext Context(World);
604 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
605 Записывает в Index значение Constraints.IndexOfByPredicate([InConstraint](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return (Constraint.IsValid() && Constraint.Get() == InConstraint); })
611 Возвращает Index != INDEX_NONE ? RemoveConstraint(Index, bDoNotCompensate) : false
```

<a id="sym-1393891"></a>

## FConstraintsManagerController::RemoveConstraint::__anon3d7b21390702

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 606 · function

```
FConstraintsManagerController::RemoveConstraint::__anon3d7b21390702(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [InConstraint]
607 Возвращает (Constraint.IsValid() && Constraint.Get() == InConstraint)
```

<a id="sym-1393892"></a>

## FConstraintsManagerController::UnregisterConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 614 · function

```
bool FConstraintsManagerController::UnregisterConstraint(UTickableConstraint * InConstraint)
```

AST · строки 614–636

```
616 Если (!InConstraint || !World)
618   Возвращает false
621 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
622 Если (!Subsystem)
624   Возвращает false
627 Объявляет — const UE::Private::FScopedControllerContext Context(World);
629 Объявляет — static constexpr bool bDoNotCompensate = true;
630 Если (Subsystem->HasConstraint(Context.GetWorld(), InConstraint))
632   Вызывает Subsystem->RemoveConstraint(Context.GetWorld(), InConstraint, bDoNotCompensate)
633   Возвращает true
635 Возвращает false
```

<a id="sym-1393893"></a>

## FConstraintsManagerController::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 638 · function

```
bool FConstraintsManagerController::RemoveConstraint(const int32 InConstraintIndex,bool bDoNotCompensate)
```

AST · строки 638–700

```
640 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
641 Если (!Subsystem || !World)
643   Возвращает false
646 Объявляет — UTickableConstraint* Constraint = nullptr;
648 Объявляет — const UE::Private::FScopedControllerContext Context(World);
649 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
650 Если (Constraints.IsValidIndex(InConstraintIndex))
652   Записывает в Constraint значение Constraints[InConstraintIndex].Get()
656 Если (!Constraint)
658   Возвращает false
663 Объявляет — auto GetRemoveNotifyType = [bDoNotCompensate]() { if(bDoNotCompensate) { return EConstraintsManagerNotifyType::ConstraintRemoved; } return EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation; };
672 Объявляет — const UE::Private::FScopedControllerContext Context(World);
673 Вызывает Notify(GetRemoveNotifyType(), Constraint)
674 Вызывает Subsystem->Modify()
675 Вызывает Subsystem->RemoveConstraint(Context.GetWorld(), Constraint, bDoNotCompensate)
678 Если (UConstraintsManager* Manager = FindManager())
680   Если (Manager->Constraints.Contains(Constraint))
684     Объявляет — const UE::Private::FScopedControllerContext Context(World);
685     Вызывает Manager->Modify()
686     Вызывает Manager->Constraints.Remove(Constraint)
687     Вызывает Manager->OnConstraintRemoved_BP.Broadcast(Manager, Constraint, bDoNotCompensate)
691     Если (Manager->Constraints.IsEmpty())
693       Вызывает DestroyManager()
698 Возвращает true
```

<a id="sym-1393894"></a>

## FConstraintsManagerController::RemoveConstraint::__anon3d7b21390802

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 664 · function

```
FConstraintsManagerController::RemoveConstraint::__anon3d7b21390802()
```

Лямбда AST · строки 664–670

```
663 Захват лямбды — [bDoNotCompensate]
665 Если (bDoNotCompensate)
667   Возвращает EConstraintsManagerNotifyType::ConstraintRemoved
669 Возвращает EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation
```

<a id="sym-1393895"></a>

## FConstraintsManagerController::GetConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 702 · function

```
UTickableConstraint * FConstraintsManagerController::GetConstraint(const FGuid & InGuid) const
```

AST · строки 702–718

```
704 Объявляет — const UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
705 Если (!Subsystem || !World)
707   Возвращает nullptr
710 Объявляет — const UE::Private::FScopedControllerContext Context(World);
711 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
712 Объявляет — const int32 Index = Constraints.IndexOfByPredicate([InGuid](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return (Constraint.IsValid() && Constraint->ConstraintID == InGuid); });
717 Возвращает Constraints.IsValidIndex(Index) ? Constraints[Index].Get() : nullptr
```

<a id="sym-1393896"></a>

## FConstraintsManagerController::GetConstraint::__anon3d7b21390902

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 713 · function

```
FConstraintsManagerController::GetConstraint::__anon3d7b21390902(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 713–715

```
712 Захват лямбды — [InGuid]
714 Возвращает (Constraint.IsValid() && Constraint->ConstraintID == InGuid)
```

<a id="sym-1393897"></a>

## FConstraintsManagerController::GetConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 720 · function

```
UTickableConstraint * FConstraintsManagerController::GetConstraint(const int32 InConstraintIndex) const
```

AST · строки 720–736

```
722 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
723 Если (!Subsystem || !World)
725   Возвращает nullptr
728 Объявляет — const UE::Private::FScopedControllerContext Context(World);
729 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
730 Если (!Constraints.IsValidIndex(InConstraintIndex))
732   Возвращает nullptr
735 Возвращает Constraints[InConstraintIndex].Get()
```

<a id="sym-1393898"></a>

## FConstraintsManagerController::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 738 · function

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetParentConstraints(const uint32 InTargetHash,const bool bSorted) const
```

AST · строки 738–791

```
742 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > DummyArray;
744 Если (InTargetHash == 0)
746   Возвращает DummyArray
749 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
750 Если (!Subsystem || !World)
752   Возвращает DummyArray
755 Объявляет — const UE::Private::FScopedControllerContext Context(World);
756 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
758 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
760 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > FilteredConstraints = Constraints.FilterByPredicate( [InTargetHash](const ConstraintPtr& Constraint) { return Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->GetTargetHash() == InTargetHash; } );
766 Если (bSorted)
769   Объявляет — auto TicksBefore = [&Context](const UTickableConstraint& LHS, const UTickableConstraint& RHS) { if (UWorld* CtxWorld = Context.GetWorld()) { const TArray<FTickPrerequisite>& RHSPrerex = RHS.GetTickFunction(CtxWorld).GetPrerequisites(); const FConstraintTickFunction& LHSTickFunction = LHS.GetTickFunction(CtxWorld); const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([&LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == &LHSTickFunction; }); return bIsLHSAPrerexOfRHS; } return false; };
784   Вызывает Algo::StableSort(FilteredConstraints, [TicksBefore](const ConstraintPtr& LHS, const ConstraintPtr& RHS) { return TicksBefore(*LHS, *RHS); })
790 Возвращает FilteredConstraints
```

<a id="sym-1393899"></a>

## FConstraintsManagerController::GetParentConstraints::__anon3d7b21390a02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 762 · function

```
FConstraintsManagerController::GetParentConstraints::__anon3d7b21390a02(const ConstraintPtr& Constraint)
```

Лямбда AST · строки 762–764

```
761 Захват лямбды — [InTargetHash]
763 Возвращает Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->GetTargetHash() == InTargetHash
```

<a id="sym-1393900"></a>

## FConstraintsManagerController::GetParentConstraints::__anon3d7b21390b02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 770 · function

```
FConstraintsManagerController::GetParentConstraints::__anon3d7b21390b02(const UTickableConstraint& LHS, const UTickableConstraint& RHS)
```

Лямбда AST · строки 770–782

```
769 Захват лямбды — [&Context]
771 Если (UWorld* CtxWorld = Context.GetWorld())
773   Объявляет — const TArray<FTickPrerequisite>& RHSPrerex = RHS.GetTickFunction(CtxWorld).GetPrerequisites();
774   Объявляет — const FConstraintTickFunction& LHSTickFunction = LHS.GetTickFunction(CtxWorld);
775   Объявляет — const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([&LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == &LHSTickFunction; });
779   Возвращает bIsLHSAPrerexOfRHS
781 Возвращает false
```

<a id="sym-1393901"></a>

## FConstraintsManagerController::GetParentConstraints::__anon3d7b21390b02::__anon3d7b21390c02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 776 · function

```
FConstraintsManagerController::GetParentConstraints::__anon3d7b21390b02::__anon3d7b21390c02(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [&LHSTickFunction]
777 Возвращает Prerex.PrerequisiteTickFunction == &LHSTickFunction
```

<a id="sym-1393902"></a>

## FConstraintsManagerController::GetParentConstraints::__anon3d7b21390d02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 785 · function

```
FConstraintsManagerController::GetParentConstraints::__anon3d7b21390d02(const ConstraintPtr& LHS, const ConstraintPtr& RHS)
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — [TicksBefore]
786 Возвращает TicksBefore(*LHS, *RHS)
```

<a id="sym-1393903"></a>

## FConstraintsManagerController::SetConstraintsDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 793 · function

```
void FConstraintsManagerController::SetConstraintsDependencies(const FName & InNameToTickBefore,const FName & InNameToTickAfter) const
```

AST · строки 793–831

```
797 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
798 Если (!Subsystem || !World)
800   Завершает вызов без значения
803 Объявляет — const UE::Private::FScopedControllerContext Context(World);
805 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
807 Объявляет — auto GetIndex = [&Constraints](const FName& InName) { return Constraints.IndexOfByPredicate([InName](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return (Constraint.IsValid() && Constraint->GetFName() == InName); } ); };
815 Объявляет — const int32 IndexBefore = GetIndex(InNameToTickBefore);
816 Объявляет — const int32 IndexAfter = GetIndex(InNameToTickAfter);
817 Если (!Constraints.IsValidIndex(IndexBefore) || !Constraints.IsValidIndex(IndexAfter) || IndexAfter == IndexBefore)
819   Завершает вызов без значения
822 Если (UWorld* CtxWorld = Context.GetWorld())
824   Объявляет — FConstraintTickFunction& FunctionToTickBefore = Constraints[IndexBefore]->GetTickFunction(CtxWorld);
825   Объявляет — FConstraintTickFunction& FunctionToTickAfter = Constraints[IndexAfter]->GetTickFunction(CtxWorld);
827   Вызывает Subsystem->SetConstraintDependencies(&FunctionToTickBefore, &FunctionToTickAfter)
829   Вызывает InvalidateEvaluationGraph()
```

<a id="sym-1393904"></a>

## FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21390e02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 808 · function

```
FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21390e02(const FName& InName)
```

Лямбда AST · строки 808–813

```
807 Захват лямбды — [&Constraints]
809 Возвращает Constraints.IndexOfByPredicate([InName](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return (Constraint.IsValid() && Constraint->GetFName() == InName); } )
```

<a id="sym-1393905"></a>

## FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21390e02::__anon3d7b21390f02

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 810 · function

```
FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21390e02::__anon3d7b21390f02(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 810–812

```
809 Захват лямбды — [InName]
811 Возвращает (Constraint.IsValid() && Constraint->GetFName() == InName)
```

<a id="sym-1393906"></a>

## FConstraintsManagerController::SetConstraintsDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 833 · function

```
void FConstraintsManagerController::SetConstraintsDependencies(const FGuid & InGuidToTickBefore,const FGuid & InGuidToTickAfter) const
```

AST · строки 833–872

```
835 Если (!InGuidToTickBefore.IsValid() || !InGuidToTickAfter.IsValid() || InGuidToTickBefore == InGuidToTickAfter)
837   Завершает вызов без значения
840 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
841 Если (!Subsystem || !World)
843   Завершает вызов без значения
846 Объявляет — const UE::Private::FScopedControllerContext Context(World);
847 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraintsArray(Context.GetWorld());
848 Объявляет — const int32 IndexBefore = Constraints.IndexOfByPredicate([InGuidToTickBefore](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return Constraint.IsValid() && Constraint->ConstraintID == InGuidToTickBefore; });
853 Объявляет — const int32 IndexAfter = Constraints.IndexOfByPredicate([InGuidToTickAfter](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return Constraint.IsValid() && Constraint->ConstraintID == InGuidToTickAfter; });
858 Если (IndexBefore == INDEX_NONE || IndexAfter == INDEX_NONE || IndexAfter == IndexBefore)
860   Завершает вызов без значения
863 Если (UWorld* CtxWorld = Context.GetWorld())
865   Объявляет — FConstraintTickFunction& FunctionToTickBefore = Constraints[IndexBefore]->GetTickFunction(CtxWorld);
866   Объявляет — FConstraintTickFunction& FunctionToTickAfter = Constraints[IndexAfter]->GetTickFunction(CtxWorld);
868   Вызывает Subsystem->SetConstraintDependencies(&FunctionToTickBefore, &FunctionToTickAfter)
870   Вызывает InvalidateEvaluationGraph()
```

<a id="sym-1393907"></a>

## FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21391002

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 849 · function

```
FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21391002(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — [InGuidToTickBefore]
850 Возвращает Constraint.IsValid() && Constraint->ConstraintID == InGuidToTickBefore
```

<a id="sym-1393908"></a>

## FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21391102

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 854 · function

```
FConstraintsManagerController::SetConstraintsDependencies::__anon3d7b21391102(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 854–856

```
853 Захват лямбды — [InGuidToTickAfter]
855 Возвращает Constraint.IsValid() && Constraint->ConstraintID == InGuidToTickAfter
```

<a id="sym-1393909"></a>

## FConstraintsManagerController::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 874 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & FConstraintsManagerController::GetConstraintsArray() const
```

Границы Ctags · строки 874–885

```
876 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
877 Если (!Subsystem || !World)
879   Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
880   Возвращает Empty
883 Объявляет — const UE::Private::FScopedControllerContext Context(World);
884 Возвращает Subsystem->GetConstraintsArray(Context.GetWorld())
```

<a id="sym-1393910"></a>

## FConstraintsManagerController::RemoveAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 887 · function

```
bool FConstraintsManagerController::RemoveAllConstraints(bool bDoNotCompensate)
```

AST · строки 887–909

```
889 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
890 Если (Subsystem && World)
892   Вызывает Subsystem->Modify()
894   Объявляет — TArray<TWeakObjectPtr<UTickableConstraint>> Constraints;
896   Объявляет — const UE::Private::FScopedControllerContext Context(World);
897   Записывает в Constraints значение Subsystem->GetConstraints(Context.GetWorld())
900   Объявляет — bool bRemoved = false;
901   Перебор — for (TWeakObjectPtr<UTickableConstraint>& Constraint : Constraints)
903     Обновляет bRemoved операцией |= с RemoveConstraint(Constraint.Get(), bDoNotCompensate)
905   Возвращает bRemoved
908 Возвращает false
```

<a id="sym-1393911"></a>

## FConstraintsManagerController::GetStaticConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 911 · function

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetStaticConstraints(const bool bSorted) const
```

AST · строки 911–935

```
913 Объявляет — UConstraintsManager* Manager = FindManager();
914 Если (!Manager)
916   Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
917   Возвращает Empty
921 Вызывает Manager->Constraints.RemoveAll([](const TObjectPtr<UTickableConstraint>& ExistingConstraint) -> bool { return !IsValid(ExistingConstraint); })
926 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints(Manager->Constraints);
927 Если (!bSorted)
929   Возвращает Constraints
932 Вызывает UE::Constraints::Graph::SortConstraints(World, Constraints)
934 Возвращает Constraints
```

<a id="sym-1393912"></a>

## FConstraintsManagerController::GetStaticConstraints::__anon3d7b21391202

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 922 · function

```
bool FConstraintsManagerController::GetStaticConstraints::__anon3d7b21391202(const TObjectPtr<UTickableConstraint>& ExistingConstraint)
```

Лямбда AST · строки 922–924

```
921 Захват лямбды — []
923 Возвращает !IsValid(ExistingConstraint)
```

<a id="sym-1393913"></a>

## FConstraintsManagerController::GetAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 937 · function

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetAllConstraints(const bool bSorted) const
```

AST · строки 937–965

```
939 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
940 Если (!Subsystem || !World)
942   Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
943   Возвращает Empty
946 Объявляет — const UE::Private::FScopedControllerContext Context(World);
949 Если (bSorted)
951   Объявляет — TArray<TWeakObjectPtr<UTickableConstraint>> SortedConstraints;
952   Если (Subsystem->GetEvaluationGraph(Context.GetWorld()).GetSortedConstraints(SortedConstraints))
954     Возвращает SortedConstraints
958 Объявляет — TArray<TWeakObjectPtr<UTickableConstraint>> Constraints = Subsystem->GetConstraints(Context.GetWorld());
960 Вызывает Constraints.RemoveAll([](const TWeakObjectPtr<UTickableConstraint>& ExistingConstraint) -> bool { return ExistingConstraint.IsStale(); })
964 Возвращает Constraints
```

<a id="sym-1393914"></a>

## FConstraintsManagerController::GetAllConstraints::__anon3d7b21391302

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 961 · function

```
bool FConstraintsManagerController::GetAllConstraints::__anon3d7b21391302(const TWeakObjectPtr<UTickableConstraint>& ExistingConstraint)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — []
962 Возвращает ExistingConstraint.IsStale()
```

<a id="sym-1393915"></a>

## FConstraintsManagerController::EvaluateAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 967 · function

```
void FConstraintsManagerController::EvaluateAllConstraints() const
```

AST · строки 967–979

```
969 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
971 Объявляет — static constexpr bool bSorted = true;
972 Объявляет — const TArray<ConstraintPtr> Constraints = GetAllConstraints(bSorted);
973 Если (Constraints.IsEmpty())
975   Завершает вызов без значения
978 Вызывает UE::Anim::Constraints::EvaluateConstraints(Constraints)
```

<a id="sym-1393916"></a>

## FConstraintsManagerController::OnSceneComponentConstrained

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 981 · function

```
FConstraintsManagerController::FOnSceneComponentConstrained & FConstraintsManagerController::OnSceneComponentConstrained()
```

Границы Ctags · строки 981–985

```
983 Объявляет — static FOnSceneComponentConstrained SceneComponentConstrained;
984 Возвращает SceneComponentConstrained
```

<a id="sym-1393917"></a>

## FConstraintsManagerController::GetNotifyDelegate

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 987 · function

```
FConstraintsManagerNotifyDelegate & FConstraintsManagerController::GetNotifyDelegate()
```

Границы Ctags · строки 987–991

```
989 Объявляет — static FConstraintsManagerNotifyDelegate NotifyDelegate;
990 Возвращает NotifyDelegate
```

<a id="sym-1393918"></a>

## FConstraintsManagerController::Notify

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 993 · function

```
void FConstraintsManagerController::Notify(EConstraintsManagerNotifyType InNotifyType,UObject * InObject)
```

AST · строки 993–1016

```
995 Выбор ветви — switch (InNotifyType)
997   Ветка EConstraintsManagerNotifyType::ConstraintAdded
998   Ветка EConstraintsManagerNotifyType::ConstraintRemoved
999   Ветка EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation
1000     Вызывает checkSlow(Cast<UTickableConstraint>(InObject) != nullptr)
1001     Выходит из ближайшего цикла или switch — break;
1003   Ветка EConstraintsManagerNotifyType::ManagerUpdated
1004     Вызывает checkSlow(Cast<UConstraintSubsystem>(InObject) != nullptr)
1005     Выходит из ближайшего цикла или switch — break;
1007   Ветка EConstraintsManagerNotifyType::GraphUpdated
1008     Выходит из ближайшего цикла или switch — break;
1010   Ветка default
1011     Вызывает checkfSlow(false, TEXT("Unchecked EConstraintsManagerNotifyType!"))
1012     Выходит из ближайшего цикла или switch — break;
1015 Вызывает GetNotifyDelegate().Broadcast(InNotifyType, InObject)
```

<a id="sym-1393919"></a>

## FConstraintsManagerController::MarkConstraintForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 1018 · function

```
void FConstraintsManagerController::MarkConstraintForEvaluation(UTickableConstraint * InConstraint) const
```

AST · строки 1018–1028

```
1020 Объявляет — UConstraintSubsystem* SubSystem = UConstraintSubsystem::Get();
1021 Если (!SubSystem || !World)
1023   Завершает вызов без значения
1026 Объявляет — const UE::Private::FScopedControllerContext Context(World);
1027 Вызывает SubSystem->GetEvaluationGraph(Context.GetWorld()).MarkForEvaluation(InConstraint)
```

<a id="sym-1393920"></a>

## FConstraintsManagerController::InvalidateEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 1030 · function

```
void FConstraintsManagerController::InvalidateEvaluationGraph() const
```

AST · строки 1030–1044

```
1032 Объявляет — UConstraintSubsystem* SubSystem = UConstraintSubsystem::Get();
1033 Если (!SubSystem || !World)
1035   Завершает вызов без значения
1039 Объявляет — const UE::Private::FScopedControllerContext Context(World);
1040 Вызывает SubSystem->GetEvaluationGraph(Context.GetWorld()).InvalidateData()
1043 Вызывает Notify(EConstraintsManagerNotifyType::GraphUpdated, nullptr)
```

<a id="sym-1393921"></a>

## FConstraintsManagerController::FlushEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 1046 · function

```
void FConstraintsManagerController::FlushEvaluationGraph() const
```

AST · строки 1046–1060

```
1048 Объявляет — UConstraintSubsystem* SubSystem = UConstraintSubsystem::Get();
1049 Если (!SubSystem || !World)
1051   Завершает вызов без значения
1054 Объявляет — const UE::Private::FScopedControllerContext Context(World);
1055 Объявляет — FConstraintsEvaluationGraph& EvaluationGraph = SubSystem->GetEvaluationGraph(Context.GetWorld());
1056 Если (EvaluationGraph.IsPendingEvaluation())
1058   Вызывает EvaluationGraph.FlushPendingEvaluations()
```

<a id="sym-1393922"></a>

## FConstraintsManagerController::DoesExistInAnyWorld

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsManager.cpp, строка 1062 · function

```
bool FConstraintsManagerController::DoesExistInAnyWorld(UTickableConstraint * InConstraint)
```

AST · строки 1062–1086

```
1064 Объявляет — bool bFound = false;
1066 Если (InConstraint)
1068   Если (UConstraintSubsystem * Subsystem = UConstraintSubsystem::Get())
1070     Объявляет — const UE::Private::FScopedControllerContext CtrlContext(World);
1072     Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1074       Если (Context.World())
1076         Если (Subsystem->GetConstraintsArray(Context.World()).Find(InConstraint) != INDEX_NONE)
1078           Записывает в bFound значение true
1079           Выходит из ближайшего цикла или switch — break;
1085 Возвращает bFound
```

<a id="sym-1393923"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsModule.cpp, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConstraints,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1393924"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogConstraints)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1393925"></a>

## FConstraintsModule::StartupModule

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsModule.cpp, строка 15 · function

```
void FConstraintsModule::StartupModule()
```

Передаёт управление FTransformableRegistry::RegisterBaseObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FTransformableRegistry::RegisterBaseObjects()
```

<a id="sym-1393926"></a>

## FConstraintsModule::ShutdownModule

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsModule.cpp, строка 20 · function

```
void FConstraintsModule::ShutdownModule()
```

Передаёт управление FTransformableRegistry::UnregisterAllObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FTransformableRegistry::UnregisterAllObjects()
```

<a id="sym-1393927"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FConstraintsModule,Constraints)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1393928"></a>

## UConstraintsScriptingLibrary::GetManager

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 13 · function

```
UConstraintsManager * UConstraintsScriptingLibrary::GetManager(UWorld * InWorld)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 13–16

```
15 Возвращает nullptr
```

<a id="sym-1393929"></a>

## UConstraintsScriptingLibrary::CreateTransformableComponentHandle

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 18 · function

```
UTransformableComponentHandle * UConstraintsScriptingLibrary::CreateTransformableComponentHandle(UWorld * InWorld,USceneComponent * InSceneComponent,const FName & InSocketName)
```

AST · строки 18–23

```
21 Объявляет — UTransformableComponentHandle* Handle = UE::TransformConstraintUtil::CreateHandleForSceneComponent(InSceneComponent, InSocketName);
22 Возвращает Handle
```

<a id="sym-1393930"></a>

## UConstraintsScriptingLibrary::CreateTransformableHandle

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 25 · function

```
UTransformableHandle * UConstraintsScriptingLibrary::CreateTransformableHandle(UWorld * InWorld,UObject * InObject,const FName & InAttachmentName)
```

AST · строки 25–49

```
27 Если (!InObject)
29   Если (InAttachmentName == NAME_None)
31     Вызывает UE_LOGF(LogTemp, Error, "CreateTransformableHandle: InObject in null.")
33   Иначе
35     Вызывает UE_LOGF(LogTemp, Error, "CreateTransformableHandle ('%ls'): InObject in null.", *InAttachmentName.ToString())
37   Возвращает nullptr
41 Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
42 Если (const FTransformableRegistry::CreateHandleFuncT CreateFunction = Registry.GetCreateFunction(InObject->GetClass()))
44   Возвращает CreateFunction(InObject, InAttachmentName)
47 Вызывает UE_LOGF(LogTemp, Error, "CreateTransformableHandle: Object Class '%ls' not supported.", *InObject->GetClass()->GetName())
48 Возвращает nullptr
```

<a id="sym-1393931"></a>

## UConstraintsScriptingLibrary::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 52 · function

```
UTickableTransformConstraint * UConstraintsScriptingLibrary::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType)
```

AST · строки 52–58

```
56 Объявляет — UTickableTransformConstraint* Constraint = UE::TransformConstraintUtil::CreateFromType(InWorld, InType);
57 Возвращает Constraint
```

<a id="sym-1393932"></a>

## UConstraintsScriptingLibrary::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 60 · function

```
bool UConstraintsScriptingLibrary::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * InConstraint,const bool bMaintainOffset)
```

AST · строки 60–86

```
63 Если (!InWorld)
65   Вызывает UE_LOGF(LogTemp, Error, "AddConstraint: Need Valid World.")
66   Возвращает false
69 Если (!InConstraint)
71   Вызывает UE_LOGF(LogTemp, Error, "AddConstraint: InConstraint is null.")
72   Возвращает false
75 Объявляет — const bool bAdded = UE::TransformConstraintUtil::AddConstraint(InWorld, InParentHandle, InChildHandle,InConstraint, bMaintainOffset);
76 Если (!bAdded)
78   Вызывает UE_LOGF(LogTemp, Error, "AddConstraint: Constraint not added")
79   Возвращает false
82 Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
83 Вызывает Controller.StaticConstraintCreated(InConstraint)
85 Возвращает true
```

<a id="sym-1393933"></a>

## UConstraintsScriptingLibrary::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 88 · function

```
TArray<UTickableConstraint * > UConstraintsScriptingLibrary::GetConstraintsArray(UWorld * InWorld)
```

AST · строки 88–98

```
90 Объявляет — TArray<UTickableConstraint*> Constraints;
91 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
92 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& ConstraintsArray = Controller.GetConstraintsArray();
93 Перебор — for (const TWeakObjectPtr<UTickableConstraint>& Constraint : ConstraintsArray)
95   Вызывает Constraints.Add(Constraint.Get())
97 Возвращает Constraints
```

<a id="sym-1393934"></a>

## UConstraintsScriptingLibrary::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 100 · function

```
bool UConstraintsScriptingLibrary::RemoveConstraint(UWorld * InWorld,int32 InIndex)
```

AST · строки 100–104

```
102 Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
103 Возвращает Controller.RemoveConstraint(InIndex)
```

<a id="sym-1393935"></a>

## UConstraintsScriptingLibrary::RemoveThisConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/ConstraintsScripting.cpp, строка 106 · function

```
bool UConstraintsScriptingLibrary::RemoveThisConstraint(UWorld * InWorld,UTickableConstraint * InTickableConstraint)
```

AST · строки 106–119

```
108 Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
109 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& ConstraintsArray = Controller.GetConstraintsArray();
110 Цикл — for (int32 Index = 0; Index < ConstraintsArray.Num(); ++Index)
112   Если (InTickableConstraint == ConstraintsArray[Index].Get())
114     Возвращает Controller.RemoveConstraint(Index)
118 Возвращает false
```

<a id="sym-1393936"></a>

## UE::Anim::GetComponentName

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 25 · function

```
FString UE::Anim::GetComponentName(const USceneComponent * InSceneComponent)
```

AST · строки 25–33

```
27 Ветка препроцессора — #if WITH_EDITOR
28   Объявляет — const AActor* Actor = InSceneComponent->GetOwner();
29   Возвращает Actor ? Actor->GetActorLabel() : InSceneComponent->GetName()
30   Ветка препроцессора — #else
31     Возвращает InSceneComponent->GetName()
```

<a id="sym-1393937"></a>

## UE::Anim::FAnimationEvaluator::FAnimationEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 35 · function

```
UE::Anim::FAnimationEvaluator::FAnimationEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 35–39

```
36 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent)
38 Вызывает BindDelegates()
```

<a id="sym-1393938"></a>

## UE::Anim::IsCaching

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 46 · function

```
bool UE::Anim::IsCaching()
```

Результат определяет оператор > для левого операнда CachingCount и правого операнда 0.

AST · строки 46–49

```
48 Возвращает CachingCount > 0
```

<a id="sym-1393939"></a>

## UE::Anim::FEvaluationForCachingScope::FEvaluationForCachingScope

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 51 · function

```
UE::Anim::FEvaluationForCachingScope::FEvaluationForCachingScope(const float InDeltaTime)
```

AST · строки 51–62

```
53 Если (ensure(CachingCount == 0))
55   Записывает в CachingDelta значение InDeltaTime
57   Объявляет — TScopeLock ScopeLock(CachingLock);
58   Вызывает CachedForDeltaTime.Reset()
61 Операция — ++CachingCount
```

<a id="sym-1393940"></a>

## UE::Anim::FEvaluationForCachingScope::~FEvaluationForCachingScope

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 64 · function

```
UE::Anim::FEvaluationForCachingScope::~FEvaluationForCachingScope()
```

AST · строки 64–78

```
66 Вызывает ensure(CachingCount > 0)
68 Операция — --CachingCount
69 Если (CachingCount <= 0)
71   Записывает в CachingDelta значение 0.f
72   Записывает в CachingCount значение 0
74   Объявляет — TScopeLock ScopeLock(CachingLock);
75   Вызывает CachedForDeltaTime.Reset()
```

<a id="sym-1393941"></a>

## UE::Anim::FAnimationEvaluator::~FAnimationEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 80 · function

```
UE::Anim::FAnimationEvaluator::~FAnimationEvaluator()
```

AST · строки 80–84

```
82 Вызывает UnbindDelegates()
83 Вызывает PostEvaluationTasks.Reset()
```

<a id="sym-1393942"></a>

## UE::Anim::FAnimationEvaluator::Update

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 86 · function

```
void UE::Anim::FAnimationEvaluator::Update(const bool bRefreshBoneTransforms)
```

AST · строки 86–94

```
88 Вызывает Context.Clear()
90 Если (bRefreshBoneTransforms)
92   Вызывает RefreshBoneTransforms()
```

<a id="sym-1393943"></a>

## UE::Anim::FAnimationEvaluator::IsValid

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 96 · function

```
bool UE::Anim::FAnimationEvaluator::IsValid(const bool bForTransform) const
```

AST · строки 96–110

```
98 Если (!SkeletalMeshComponent.IsValid() || Context.ComponentSpaceTransforms.IsEmpty())
100   Возвращает false
103 Если (bForTransform)
105   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = SkeletalMeshComponent->GetComponentSpaceTransforms();
106   Возвращает Context.ComponentSpaceTransforms.Num() == ComponentSpaceTransforms.Num()
109 Возвращает Context.SkeletalMesh != nullptr
```

<a id="sym-1393944"></a>

## UE::Anim::FAnimationEvaluator::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 112 · function

```
FTransform UE::Anim::FAnimationEvaluator::GetGlobalTransform(const FName InSocketName) const
```

AST · строки 112–145

```
114 Объявляет — USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get();
115 Если (!RawSkeletalMeshComponent)
117   Возвращает FTransform::Identity
120 Объявляет — USceneComponent* Parent = RawSkeletalMeshComponent->GetAttachParent();
121 Объявляет — FName AttachSocket = RawSkeletalMeshComponent->GetAttachSocketName();
122 Если (!Parent)
124   Возвращает GetRelativeTransform(InSocketName)
127 Объявляет — FTransform Global = GetRelativeTransform(InSocketName);
128 Цикл с условием — while (Parent)
130   Если (USkeletalMeshComponent* ParentSkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent))
132     Объявляет — const FAnimationEvaluator& ParentEvaluator = FAnimationEvaluationCache::Get().GetEvaluator(ParentSkeletalMeshComponent);
133     Записывает в Global значение Global * ParentEvaluator.GetRelativeTransform(AttachSocket)
135   Иначе
137     Записывает в Global значение Global * Parent->GetRelativeTransform()
140   Записывает в AttachSocket значение Parent->GetAttachSocketName()
141   Записывает в Parent значение Parent->GetAttachParent()
144 Возвращает Global
```

<a id="sym-1393945"></a>

## UE::Anim::FAnimationEvaluator::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 147 · function

```
FTransform UE::Anim::FAnimationEvaluator::GetRelativeTransform(const FName InSocketName) const
```

AST · строки 147–189

```
149 Объявляет — USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get();
150 Если (!RawSkeletalMeshComponent)
152   Возвращает FTransform::Identity
156 Объявляет — USkeletalMesh* SkeletalMesh = IsValid() ? Context.SkeletalMesh : RawSkeletalMeshComponent->GetSkeletalMeshAsset();
157 Объявляет — auto GetSocketTransform = [InSocketName, RawSkeletalMeshComponent, SkeletalMesh](const TArray<FTransform>& ComponentSpaceTransforms) { FTransform SocketTransform; int32 BoneIndex = INDEX_NONE; if (RawSkeletalMeshComponent->GetSocketInfoByName(InSocketName, SocketTransform, BoneIndex)) { if (ensure(BoneIndex != INDEX_NONE && ComponentSpaceTransforms.IsValidIndex(BoneIndex))) { return SocketTransform * ComponentSpaceTransforms[BoneIndex]; } } if (SkeletalMesh) { BoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(InSocketName); if (ensure(BoneIndex != INDEX_NONE && ComponentSpaceTransforms.IsValidIndex(BoneIndex))) { return ComponentSpaceTransforms[BoneIndex]; } } return FTransform::Identity; };
182 Объявляет — const FTransform& RelativeTransform = RawSkeletalMeshComponent->GetRelativeTransform();
184 Объявляет — constexpr bool bValidForTransforms = true;
185 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = IsValid(bValidForTransforms) ? Context.ComponentSpaceTransforms : RawSkeletalMeshComponent->GetComponentSpaceTransforms();
188 Возвращает InSocketName == NAME_None ? RelativeTransform : GetSocketTransform(ComponentSpaceTransforms) * RelativeTransform
```

<a id="sym-1393946"></a>

## UE::Anim::FAnimationEvaluator::GetRelativeTransform::__anonf19c35890102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 158 · function

```
UE::Anim::FAnimationEvaluator::GetRelativeTransform::__anonf19c35890102(const TArray<FTransform>& ComponentSpaceTransforms)
```

Лямбда AST · строки 158–180

```
157 Захват лямбды — [InSocketName, RawSkeletalMeshComponent, SkeletalMesh]
159 Объявляет — FTransform SocketTransform;
160 Объявляет — int32 BoneIndex = INDEX_NONE;
162 Если (RawSkeletalMeshComponent->GetSocketInfoByName(InSocketName, SocketTransform, BoneIndex))
164   Если (ensure(BoneIndex != INDEX_NONE && ComponentSpaceTransforms.IsValidIndex(BoneIndex)))
166     Возвращает SocketTransform * ComponentSpaceTransforms[BoneIndex]
170 Если (SkeletalMesh)
172   Записывает в BoneIndex значение SkeletalMesh->GetRefSkeleton().FindBoneIndex(InSocketName)
173   Если (ensure(BoneIndex != INDEX_NONE && ComponentSpaceTransforms.IsValidIndex(BoneIndex)))
175     Возвращает ComponentSpaceTransforms[BoneIndex]
179 Возвращает FTransform::Identity
```

<a id="sym-1393947"></a>

## UE::Anim::FAnimationEvaluator::AddPostEvaluationTask

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 191 · function

```
bool UE::Anim::FAnimationEvaluator::AddPostEvaluationTask(const FAnimationEvaluationTask & InTask)
```

AST · строки 191–203

```
193 Если (USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get())
195   Если (InTask.IsValid(RawSkeletalMeshComponent) && !PostEvaluationTasks.Contains(InTask.Guid))
197     Вызывает PostEvaluationTasks.FindOrAdd(InTask.Guid, InTask)
198     Возвращает true
202 Возвращает false
```

<a id="sym-1393948"></a>

## UE::Anim::FAnimationEvaluator::BindDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 205 · function

```
void UE::Anim::FAnimationEvaluator::BindDelegates()
```

AST · строки 205–220

```
207 Вызывает UnbindDelegates()
209 Если (USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get())
211   Объявляет — const FOnBoneTransformsFinalizedMultiCast::FDelegate OnBoneTransformsFinalizedDelegate = FOnBoneTransformsFinalizedMultiCast::FDelegate::CreateRaw(this, &FAnimationEvaluator::BoneTransformsFinalized);
213   Записывает в OnBoneTransformsFinalizedHandle значение RawSkeletalMeshComponent->RegisterOnBoneTransformsFinalizedDelegate(OnBoneTransformsFinalizedDelegate)
215   Если (bLogNewEvaluation)
217     Вызывает UE_LOGF(LogTemp, Warning, "[%p] FAnimationEvaluator register finalize bone from %ls", this, *GetComponentName(RawSkeletalMeshComponent))
```

<a id="sym-1393949"></a>

## UE::Anim::FAnimationEvaluator::UnbindDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 222 · function

```
void UE::Anim::FAnimationEvaluator::UnbindDelegates()
```

AST · строки 222–237

```
224 Если (OnBoneTransformsFinalizedHandle.IsValid())
226   Объявляет — constexpr bool bEvenIfPendingKill = true;
227   Если (USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get(bEvenIfPendingKill))
229     Вызывает RawSkeletalMeshComponent->UnregisterOnBoneTransformsFinalizedDelegate(OnBoneTransformsFinalizedHandle)
230     Если (bLogNewEvaluation)
232       Вызывает UE_LOGF(LogTemp, Warning, "[%p]  FAnimationEvaluator unregister finalize bone from %ls", this, *GetComponentName(RawSkeletalMeshComponent))
235   Вызывает OnBoneTransformsFinalizedHandle.Reset()
```

<a id="sym-1393950"></a>

## UE::Anim::FAnimationEvaluator::UpdateContext

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 239 · function

```
void UE::Anim::FAnimationEvaluator::UpdateContext()
```

AST · строки 239–258

```
241 Если (!SkeletalMeshComponent.IsValid())
243   Вызывает Context.Clear()
244   Завершает вызов без значения
247 Объявляет — const bool bEvaluatePostProcessInstance = SkeletalMeshComponent->ShouldEvaluatePostProcessInstance();
249 Записывает в Context.SkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
250 Записывает в Context.AnimInstance значение SkeletalMeshComponent->AnimScriptInstance
251 Записывает в Context.PostProcessAnimInstance значение bEvaluatePostProcessInstance? ToRawPtr(SkeletalMeshComponent->PostProcessAnimInstance): nullptr
252 Записывает в Context.bDoEvaluation значение true
253 Записывает в Context.bDoInterpolation значение false
254 Записывает в Context.bDuplicateToCacheBones значение false
255 Записывает в Context.bDuplicateToCacheCurve значение false
256 Записывает в Context.bDuplicateToCachedAttributes значение false
257 Записывает в Context.bForceRefPose значение false
```

<a id="sym-1393951"></a>

## UE::Anim::FAnimationEvaluator::RefreshBoneTransforms

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 260 · function

```
void UE::Anim::FAnimationEvaluator::RefreshBoneTransforms()
```

AST · строки 260–291

```
263 Если (!SkeletalMeshComponent.IsValid())
265   Завершает вызов без значения
269 Если (SkeletalMeshComponent->IsPostEvaluatingAnimation())
271   Завершает вызов без значения
274 Объявляет — constexpr bool bBlockOnTask = true, bPerformPostAnimEvaluation = true;
275 Если (SkeletalMeshComponent->HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation))
277   Завершает вызов без значения
281 Операция — using UROGuard = TGuardValue_Bitfield_Cleanup<TFunction<void()>>;
282 Объявляет — UROGuard Guard([URORefValue = SkeletalMeshComponent->bEnableUpdateRateOptimizations, this]() { SkeletalMeshComponent->bEnableUpdateRateOptimizations = URORefValue; });
286 Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение false
289 Вызывает UpdateContext()
290 Вызывает EvaluateAnimation()
```

<a id="sym-1393952"></a>

## UE::Anim::FAnimationEvaluator::RefreshBoneTransforms::__anonf19c35890202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 283 · function

```
UE::Anim::FAnimationEvaluator::RefreshBoneTransforms::__anonf19c35890202()
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [URORefValue = SkeletalMeshComponent->bEnableUpdateRateOptimizations, this]
284 Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение URORefValue
```

<a id="sym-1393953"></a>

## UE::Anim::FAnimationEvaluator::EvaluateAnimation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 293 · function

```
void UE::Anim::FAnimationEvaluator::EvaluateAnimation()
```

AST · строки 293–395

```
295 Объявляет — USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get();
296 Если (!RawSkeletalMeshComponent)
298   Завершает вызов без значения
303 Если (Context.AnimInstance)
305   Вызывает Context.AnimInstance->PreEvaluateAnimation()
308 Если (Context.PostProcessAnimInstance)
310   Вызывает Context.PostProcessAnimInstance->PreEvaluateAnimation()
316 Объявляет — bool bShouldTickAnimation = false;
318 Если (Context.AnimInstance && !Context.AnimInstance->NeedsUpdate())
320   Записывает в bShouldTickAnimation значение !Context.AnimInstance->GetUpdateCounter().HasEverBeenUpdated()
323 Объявляет — const bool bBPEnabled = !RawSkeletalMeshComponent->GetDisablePostProcessBlueprint() && RawSkeletalMeshComponent->ShouldEvaluatePostProcessAnimBP();
324 Если (bBPEnabled && Context.PostProcessAnimInstance && !Context.PostProcessAnimInstance->NeedsUpdate())
326   Обновляет bShouldTickAnimation операцией |= с !Context.PostProcessAnimInstance->GetUpdateCounter().HasEverBeenUpdated()
329 Если (bShouldTickAnimation || IsCaching())
332   Объявляет — auto GetDeltaTime = [&CachedInOut = CachedForDeltaTime, ToEvaluateForDeltaTime = RawSkeletalMeshComponent]() { constexpr float DeltaTime = 0.0f; if (!IsCaching()) { return DeltaTime; } bool bAlreadyContained = false; { TScopeLock ScopeLock(CachingLock); CachedInOut.FindOrAdd(ToEvaluateForDeltaTime, &bAlreadyContained); } return bAlreadyContained ? DeltaTime : CachingDelta; };
347   Объявляет — static constexpr bool bNeedsValidRootMotion = false;
349   Вызывает RawSkeletalMeshComponent->TickAnimation(GetDeltaTime(), bNeedsValidRootMotion)
355 Записывает в Context.ComponentSpaceTransforms значение RawSkeletalMeshComponent->GetEditableComponentSpaceTransforms()
356 Записывает в Context.CachedComponentSpaceTransforms значение RawSkeletalMeshComponent->GetCachedComponentSpaceTransforms()
357 Записывает в Context.BoneSpaceTransforms значение RawSkeletalMeshComponent->GetBoneSpaceTransforms()
358 Записывает в Context.Curve значение RawSkeletalMeshComponent->GetAnimCurves()
359 Записывает в Context.RootBoneTranslation значение RawSkeletalMeshComponent->RootBoneTranslation
366 Вызывает RawSkeletalMeshComponent->PerformAnimationProcessing( Context.SkeletalMesh, Context.AnimInstance, Context.bDoEvaluation, Context.bForceRefPose, Context.ComponentSpaceTransforms, Context.BoneSpaceTransforms, Context.RootBoneTranslation, Context.Curve, Context.CustomAttributes)
379 Цикл — for (auto PostEvaluationTaskIt = PostEvaluationTasks.CreateIterator(); PostEvaluationTaskIt; ++PostEvaluationTaskIt)
381   Объявляет — const FAnimationEvaluationTask& PostEvaluationTask = PostEvaluationTaskIt.Value();
382   Если (!PostEvaluationTask.IsValid(RawSkeletalMeshComponent))
384     Вызывает PostEvaluationTaskIt.RemoveCurrent()
386   Иначе
388     Если (bLogNewEvaluation)
390       Вызывает UE_LOGF(LogTemp, Warning, "EvaluateTask %ls", *PostEvaluationTask.Guid.ToString() )
392     Вызывает PostEvaluationTask.PostEvaluationFunction()
```

<a id="sym-1393954"></a>

## UE::Anim::FAnimationEvaluator::EvaluateAnimation::__anonf19c35890302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 333 · function

```
UE::Anim::FAnimationEvaluator::EvaluateAnimation::__anonf19c35890302()
```

Лямбда AST · строки 333–346

```
332 Захват лямбды — [&CachedInOut = CachedForDeltaTime, ToEvaluateForDeltaTime = RawSkeletalMeshComponent]
334 Объявляет — constexpr float DeltaTime = 0.0f;
335 Если (!IsCaching())
337   Возвращает DeltaTime
340 Объявляет — bool bAlreadyContained = false;
342 Объявляет — TScopeLock ScopeLock(CachingLock);
343 Вызывает CachedInOut.FindOrAdd(ToEvaluateForDeltaTime, &bAlreadyContained)
345 Возвращает bAlreadyContained ? DeltaTime : CachingDelta
```

<a id="sym-1393955"></a>

## UE::Anim::FAnimationEvaluator::BoneTransformsFinalized

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 397 · function

```
void UE::Anim::FAnimationEvaluator::BoneTransformsFinalized()
```

AST · строки 397–436

```
399 Если (!IsValid())
401   Завершает вызов без значения
404 Объявляет — USkeletalMeshComponent* RawSkeletalMeshComponent = SkeletalMeshComponent.Get();
406 Объявляет — bool bFinalized = false;
409 Объявляет — const TArrayView<const FTransform> BonesTransforms = RawSkeletalMeshComponent->GetComponentSpaceTransforms();
410 Если (Context.ComponentSpaceTransforms.Num() == BonesTransforms.Num())
412   Цикл — for (int32 Index = 0; Index < BonesTransforms.Num(); ++Index)
414     Объявляет — FTransform& ContextBoneTransform = Context.ComponentSpaceTransforms[Index];
415     Если (!ContextBoneTransform.Equals(BonesTransforms[Index]))
417       Записывает в ContextBoneTransform значение BonesTransforms[Index]
418       Записывает в bFinalized значение true
424 Цикл — for (auto PostEvaluationTaskIt = PostEvaluationTasks.CreateIterator(); PostEvaluationTaskIt; ++PostEvaluationTaskIt)
426   Объявляет — const FAnimationEvaluationTask& PostEvaluationTask = PostEvaluationTaskIt.Value();
427   Если (!PostEvaluationTask.IsValid(RawSkeletalMeshComponent))
429     Вызывает PostEvaluationTaskIt.RemoveCurrent()
431   Иначе
433     Вызывает PostEvaluationTask.PostEvaluationFunction()
```

<a id="sym-1393956"></a>

## UE::Anim::FAnimationEvaluationCache::Get

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 438 · function

```
FAnimationEvaluationCache & UE::Anim::FAnimationEvaluationCache::Get()
```

Границы Ctags · строки 438–446

```
440 Объявляет — static FAnimationEvaluationCache AnimationEvaluationCache;
441 Если (!AnimationEvaluationCache.ConstraintsNotificationHandle.IsValid())
443   Вызывает AnimationEvaluationCache.RegisterNotifications()
445 Возвращает AnimationEvaluationCache
```

<a id="sym-1393957"></a>

## UE::Anim::FAnimationEvaluationCache::~FAnimationEvaluationCache

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 448 · function

```
UE::Anim::FAnimationEvaluationCache::~FAnimationEvaluationCache()
```

AST · строки 448–452

```
450 Вызывает UnregisterNotifications()
451 Вызывает PerSkeletalMeshEvaluator.Reset()
```

<a id="sym-1393958"></a>

## UE::Anim::FAnimationEvaluationCache::MarkForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 454 · function

```
void UE::Anim::FAnimationEvaluationCache::MarkForEvaluation(const USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 454–477

```
456 Если (!InSkeletalMeshComponent)
458   Завершает вызов без значения
461 Если (TUniquePtr<FAnimationEvaluator>* Found = PerSkeletalMeshEvaluator.Find(InSkeletalMeshComponent))
463   Объявляет — FAnimationEvaluator* AnimationEvaluator = Found->Get();
464   Если (ensure(AnimationEvaluator))
466     Если (AnimationEvaluator->IsValid())
468       Если (bLogNewEvaluation)
470         Вызывает UE_LOGF(LogTemp, Warning, "Marked %ls's evaluator for evaluation.", *GetComponentName(InSkeletalMeshComponent))
472       Объявляет — constexpr bool bDoNotRefreshBones = false;
473       Вызывает AnimationEvaluator->Update(bDoNotRefreshBones)
```

<a id="sym-1393959"></a>

## UE::Anim::FAnimationEvaluationCache::GetEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 479 · function

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::GetEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent)
```

Границы Ctags · строки 479–518

```
481 Если (!InSkeletalMeshComponent)
483   Объявляет — static const FAnimationEvaluator Invalid(nullptr);
484   Возвращает Invalid
487 Объявляет — constexpr bool bRefreshBones = true;
489 Если (TUniquePtr<FAnimationEvaluator>* Found = PerSkeletalMeshEvaluator.Find(InSkeletalMeshComponent))
491   Объявляет — FAnimationEvaluator* AnimationEvaluator = Found->Get();
492   Если (!ensure(AnimationEvaluator))
494     Записывает в (*Found) значение MakeUnique<FAnimationEvaluator>(InSkeletalMeshComponent)
495     Записывает в AnimationEvaluator значение Found->Get()
498   Если (!AnimationEvaluator->IsValid())
500     Если (bLogNewEvaluation)
502       Вызывает UE_LOGF(LogTemp, Warning, "Update %ls's evaluator for evaluation.", *GetComponentName(InSkeletalMeshComponent))
504     Вызывает AnimationEvaluator->Update(bRefreshBones)
506   Возвращает *AnimationEvaluator
509 Объявляет — TUniquePtr<FAnimationEvaluator>& NewEvaluator = PerSkeletalMeshEvaluator.Emplace(InSkeletalMeshComponent, new FAnimationEvaluator(InSkeletalMeshComponent));
510 Вызывает NewEvaluator.Get()->Update(bRefreshBones)
512 Если (bLogNewEvaluation)
514   Вызывает UE_LOGF(LogTemp, Warning, "Create new evaluator for %ls.", *GetComponentName(InSkeletalMeshComponent))
517 Возвращает *NewEvaluator.Get()
```

<a id="sym-1393960"></a>

## UE::Anim::FAnimationEvaluationCache::GetEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 520 · function

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::GetEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent,const FAnimationEvaluationTask & InTask)
```

Границы Ctags · строки 520–566

```
523 Если (!InSkeletalMeshComponent)
525   Объявляет — static const FAnimationEvaluator Invalid(nullptr);
526   Возвращает Invalid
529 Объявляет — constexpr bool bRefreshBones = true;
531 Если (TUniquePtr<FAnimationEvaluator>* Found = PerSkeletalMeshEvaluator.Find(InSkeletalMeshComponent))
533   Объявляет — FAnimationEvaluator* AnimationEvaluator = Found->Get();
534   Если (!ensure(AnimationEvaluator))
536     Записывает в (*Found) значение MakeUnique<FAnimationEvaluator>(InSkeletalMeshComponent)
537     Записывает в AnimationEvaluator значение Found->Get()
540   Объявляет — const bool bAdded = AnimationEvaluator->AddPostEvaluationTask(InTask);
541   Если (!AnimationEvaluator->IsValid())
543     Если (bLogNewEvaluation)
545       Вызывает UE_LOGF(LogTemp, Warning, "Update %ls's evaluator for evaluation.", *GetComponentName(InSkeletalMeshComponent))
547     Вызывает AnimationEvaluator->Update(bRefreshBones)
549   Иначе
549     Если (bAdded && InTask.IsValid(InSkeletalMeshComponent))
551       Вызывает InTask.PostEvaluationFunction()
553   Возвращает *AnimationEvaluator
556 Объявляет — TUniquePtr<FAnimationEvaluator>& NewEvaluator = PerSkeletalMeshEvaluator.Emplace(InSkeletalMeshComponent, new FAnimationEvaluator(InSkeletalMeshComponent));
557 Вызывает NewEvaluator.Get()->AddPostEvaluationTask(InTask)
558 Вызывает NewEvaluator.Get()->Update(bRefreshBones)
560 Если (bLogNewEvaluation)
562   Вызывает UE_LOGF(LogTemp, Warning, "Create new evaluator for %ls.", *GetComponentName(InSkeletalMeshComponent))
565 Возвращает *NewEvaluator.Get()
```

<a id="sym-1393961"></a>

## UE::Anim::FAnimationEvaluationCache::FindEvaluator

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 568 · function

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::FindEvaluator(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

Границы Ctags · строки 568–580

```
570 Если (const TUniquePtr<FAnimationEvaluator>* Found = InSkeletalMeshComponent ? PerSkeletalMeshEvaluator.Find(InSkeletalMeshComponent) : nullptr)
572   Если (const FAnimationEvaluator* AnimationEvaluator = Found->Get())
574     Возвращает *AnimationEvaluator
578 Объявляет — static const FAnimationEvaluator Invalid(nullptr);
579 Возвращает Invalid
```

<a id="sym-1393962"></a>

## UE::Anim::FAnimationEvaluationCache::RegisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 582 · function

```
void UE::Anim::FAnimationEvaluationCache::RegisterNotifications()
```

AST · строки 582–595

```
584 Если (!ConstraintsNotificationHandle.IsValid())
586   Записывает в ConstraintsNotificationHandle значение FConstraintsManagerController::GetNotifyDelegate().AddLambda([this](EConstraintsManagerNotifyType InNotifyType, UObject* InObject) { if (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated) { PerSkeletalMeshEvaluator.Reset(); } })
```

<a id="sym-1393963"></a>

## UE::Anim::FAnimationEvaluationCache::RegisterNotifications::__anonf19c35890402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 588 · function

```
UE::Anim::FAnimationEvaluationCache::RegisterNotifications::__anonf19c35890402(EConstraintsManagerNotifyType InNotifyType, UObject* InObject)
```

Лямбда AST · строки 588–593

```
587 Захват лямбды — [this]
589 Если (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated)
591   Вызывает PerSkeletalMeshEvaluator.Reset()
```

<a id="sym-1393964"></a>

## UE::Anim::FAnimationEvaluationCache::UnregisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 597 · function

```
void UE::Anim::FAnimationEvaluationCache::UnregisterNotifications()
```

AST · строки 597–604

```
599 Если (ConstraintsNotificationHandle.IsValid())
601   Вызывает FConstraintsManagerController::GetNotifyDelegate().Remove(ConstraintsNotificationHandle)
602   Вызывает ConstraintsNotificationHandle.Reset()
```

<a id="sym-1393965"></a>

## UE::Anim::MarkComponentForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 606 · function

```
void UE::Anim::MarkComponentForEvaluation(const USceneComponent * InSceneComponent)
```

AST · строки 606–612

```
608 Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent))
610   Вызывает FAnimationEvaluationCache::Get().MarkForEvaluation(SkeletalMeshComponent)
```

<a id="sym-1393966"></a>

## UE::Anim::EvaluateComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/AnimationEvaluation.cpp, строка 614 · function

```
const FAnimationEvaluator & UE::Anim::EvaluateComponent(USceneComponent * InSceneComponent)
```

Границы Ctags · строки 614–623

```
616 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent))
618   Возвращает FAnimationEvaluationCache::Get().GetEvaluator(SkeletalMeshComponent)
621 Объявляет — static const FAnimationEvaluator Invalid(nullptr);
622 Возвращает Invalid
```

<a id="sym-1393967"></a>

## DependencyLocals::GetConstrainableHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 15 · function

```
uint32 DependencyLocals::GetConstrainableHash(const UObject * InObject)
```

AST · строки 15–25

```
18 Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
19 Если (const FTransformableRegistry::GetHashFuncT HashFunction = Registry.GetHashFunction(InObject->GetClass()))
21   Возвращает HashFunction(InObject, NAME_None)
24 Возвращает 0
```

<a id="sym-1393968"></a>

## DependencyLocals::GetHandleTarget

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 27 · function

```
UObject * DependencyLocals::GetHandleTarget(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 27–30

```
29 Возвращает IsValid(InHandle) ? InHandle->GetTarget().Get() : nullptr
```

<a id="sym-1393969"></a>

## DependencyLocals::GetConstraintLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 44 · function

```
FString DependencyLocals::GetConstraintLabel(const UTickableConstraint * InConstraint)
```

AST · строки 44–51

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Возвращает InConstraint->GetFullLabel()
48   Ветка препроцессора — #else
49     Возвращает InConstraint->GetName()
```

<a id="sym-1393970"></a>

## DependencyLocals::GetHandleLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 53 · function

```
FString DependencyLocals::GetHandleLabel(const UTransformableHandle * InHandle)
```

AST · строки 53–60

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Возвращает InHandle->GetFullLabel()
57   Ветка препроцессора — #else
58     Возвращает InHandle->GetName()
```

<a id="sym-1393971"></a>

## DependencyLocals::LogDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 62 · function

```
void DependencyLocals::LogDependency(const FString & InDescription,const UTransformableHandle * InParentHandle,const UTransformableHandle * InChildHandle,const UTickableConstraint * InParentConstraint,const UTickableConstraint * InChildConstraint)
```

AST · строки 62–79

```
65 Если (!bDebugDependencies)
67   Завершает вызов без значения
70 Если (!InParentHandle || !InChildHandle || !InParentConstraint || !InChildConstraint)
72   Завершает вызов без значения
75 Вызывает UE_LOGF(LogTemp, Warning, "%ls: '%ls' is parent of '%ls' so '%ls' must tick before '%ls'", *InDescription, *GetHandleLabel(InParentHandle), *GetHandleLabel(InChildHandle), *GetConstraintLabel(InParentConstraint), *GetConstraintLabel(InChildConstraint))
```

<a id="sym-1393972"></a>

## DependencyLocals::LogIndirectDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 81 · function

```
void DependencyLocals::LogIndirectDependency(const UTransformableHandle * InParentHandle,const UTransformableHandle * InChildHandle,const UTickableConstraint * InParentConstraint,const UTickableConstraint * InChildConstraint)
```

AST · строки 81–97

```
84 Если (!bDebugDependencies)
86   Завершает вызов без значения
89 Если (!InParentHandle || !InChildHandle || !InParentConstraint || !InChildConstraint)
91   Завершает вызов без значения
94 Вызывает UE_LOGF(LogTemp, Warning, "Self Indirect Dependency: '%ls' has a lower hierarchy depth compared to '%ls' so '%ls' must tick before '%ls'", *GetHandleLabel(InParentHandle), *GetHandleLabel(InChildHandle), *GetConstraintLabel(InParentConstraint), *GetConstraintLabel(InChildConstraint))
```

<a id="sym-1393973"></a>

## DependencyLocals::LogAttachmentDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 99 · function

```
void DependencyLocals::LogAttachmentDependency(const FString & InDescription,const UTransformableHandle * InAttachHandle,const UTransformableHandle * InChildHandle,const UTickableConstraint * InAttachConstraint,const UTickableConstraint * InChildConstraint)
```

AST · строки 99–116

```
102 Если (!bDebugDependencies)
104   Завершает вызов без значения
107 Если (!InAttachHandle || !InChildHandle || !InAttachConstraint || !InChildConstraint)
109   Завершает вызов без значения
112 Вызывает UE_LOGF(LogTemp, Warning, "%ls: '%ls' is an attach parent of '%ls' so '%ls' must tick before '%ls'", *InDescription, *GetHandleLabel(InAttachHandle), *GetHandleLabel(InChildHandle), *GetConstraintLabel(InAttachConstraint), *GetConstraintLabel(InChildConstraint))
```

<a id="sym-1393974"></a>

## DependencyLocals::HasConstraintDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 119 · function

```
bool DependencyLocals::HasConstraintDependencyWith(UWorld * InWorld,const UTransformableHandle * InParentHandle,const UTransformableHandle * InChildHandle)
```

AST · строки 119–163

```
121 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
122 Операция — using HandlePtr = TObjectPtr<UTransformableHandle>;
124 Объявляет — static constexpr bool bSorted = false;
125 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
126 Объявляет — const TArray<ConstraintPtr> Constraints = Controller.GetParentConstraints(InParentHandle->GetHash(), bSorted);
129 Объявляет — TArray< HandlePtr > ParentHandles;
130 Перебор — for (const ConstraintPtr& Constraint: Constraints)
132   Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()))
134     Если (IsValid(TransformConstraint->ParentTRSHandle))
136       Вызывает ParentHandles.Add(TransformConstraint->ParentTRSHandle)
142 Объявляет — const uint32 ChildHash = InChildHandle->GetHash();
143 Объявляет — const bool bIsParentADependency = ParentHandles.ContainsByPredicate([ChildHash](const HandlePtr& InHandle) { return InHandle->GetHash() == ChildHash; });
148 Если (bIsParentADependency)
150   Возвращает true
154 Перебор — for (const HandlePtr& ParentHandle: ParentHandles)
156   Если (HasConstraintDependencyWith(InWorld, ParentHandle, InChildHandle))
158     Возвращает true
162 Возвращает false
```

<a id="sym-1393975"></a>

## DependencyLocals::HasConstraintDependencyWith::__anon675148b70102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 144 · function

```
DependencyLocals::HasConstraintDependencyWith::__anon675148b70102(const HandlePtr& InHandle)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [ChildHash]
145 Возвращает InHandle->GetHash() == ChildHash
```

<a id="sym-1393976"></a>

## FDependencyBuilder::LogDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 167 · function

```
bool FDependencyBuilder::LogDependencies()
```

AST · строки 167–170

```
169 Возвращает DependencyLocals::bDebugDependencies
```

<a id="sym-1393977"></a>

## FDependencyBuilder::BuildSelfDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 172 · function

```
void FDependencyBuilder::BuildSelfDependencies(UWorld * InWorld,UTickableTransformConstraint * InConstraint)
```

AST · строки 172–283

```
174 Объявляет — using namespace DependencyLocals;
175 Операция — using ConstraintWeakPtr = TWeakObjectPtr<UTickableConstraint>;
177 Объявляет — static const TCHAR* SelfDependencyDesc = TEXT("Self Dependency");
179 Если (!InConstraint || !InConstraint->IsValid())
181   Завершает вызов без значения
184 Объявляет — const UTransformableHandle* ParentHandle = InConstraint->ParentTRSHandle.Get();
185 Объявляет — const UTransformableHandle* ChildHandle = InConstraint->ChildTRSHandle.Get();
187 Объявляет — const UObject* ParentTarget = GetHandleTarget(InConstraint->ParentTRSHandle);
188 Объявляет — const UObject* ChildTarget = GetHandleTarget(InConstraint->ChildTRSHandle);
190 Объявляет — const bool bSelf = ParentTarget && ParentTarget == ChildTarget;
191 Если (!bSelf)
193   Завершает вызов без значения
196 Объявляет — const UObject* SelfTarget = ChildTarget;
198 Объявляет — auto SetDependency = [InWorld](const FGuid& InGuidToTickBefore, const FGuid& InGuidToTickAfter) { FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld); Controller.SetConstraintsDependencies(InGuidToTickBefore, InGuidToTickAfter); };
204 Объявляет — auto SelfTargetPredicate = [InConstraint, SelfTarget](const ConstraintWeakPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); if (!TransformConstraint || TransformConstraint == InConstraint) { return false; } const UObject* ParentTarget = GetHandleTarget(TransformConstraint->ParentTRSHandle); const UObject* ChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle); return ParentTarget == SelfTarget && ChildTarget == SelfTarget; };
215 Объявляет — const TArray< ConstraintWeakPtr > SelfConstraints = FConstraintsManagerController::Get(InWorld).GetConstraintsByPredicate(SelfTargetPredicate);
217 Объявляет — bool bDirectDependencyAdded = false;
218 Перебор — for (const ConstraintWeakPtr& SelfConstraint: SelfConstraints)
220   Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(SelfConstraint);
223   Если (ParentHandle->HasDirectDependencyWith(*TransformConstraint->ChildTRSHandle))
225     Вызывает SetDependency(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
226     Вызывает LogDependency(SelfDependencyDesc, TransformConstraint->ChildTRSHandle, ParentHandle, TransformConstraint, InConstraint)
227     Записывает в bDirectDependencyAdded значение true
229   Иначе
229     Если (ChildHandle->HasDirectDependencyWith(*TransformConstraint->ChildTRSHandle))
231       Вызывает SetDependency(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
232       Вызывает LogDependency(SelfDependencyDesc, TransformConstraint->ChildTRSHandle, ChildHandle, TransformConstraint, InConstraint)
233       Записывает в bDirectDependencyAdded значение true
237   Если (TransformConstraint->ParentTRSHandle->HasDirectDependencyWith(*ChildHandle))
239     Вызывает SetDependency(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
240     Вызывает LogDependency(SelfDependencyDesc, ChildHandle, TransformConstraint->ParentTRSHandle, InConstraint, TransformConstraint)
241     Записывает в bDirectDependencyAdded значение true
243   Иначе
243     Если (TransformConstraint->ChildTRSHandle->HasDirectDependencyWith(*ChildHandle))
245       Вызывает SetDependency(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
246       Вызывает LogDependency(SelfDependencyDesc, ChildHandle, TransformConstraint->ChildTRSHandle, InConstraint, TransformConstraint)
247       Записывает в bDirectDependencyAdded значение true
252 Если (bSupportIndirectDependencies && !bDirectDependencyAdded)
254   Перебор — for (const ConstraintWeakPtr& SelfConstraint: SelfConstraints)
256     Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(SelfConstraint);
259     Если (ParentHandle->HasIndirectDependencyWith(*TransformConstraint->ChildTRSHandle))
261       Вызывает SetDependency(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
262       Вызывает LogIndirectDependency(TransformConstraint->ChildTRSHandle, ParentHandle, TransformConstraint, InConstraint)
264     Иначе
264       Если (ChildHandle->HasIndirectDependencyWith(*TransformConstraint->ChildTRSHandle))
266         Вызывает SetDependency(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
267         Вызывает LogIndirectDependency(TransformConstraint->ChildTRSHandle, ChildHandle, TransformConstraint, InConstraint)
271     Если (TransformConstraint->ParentTRSHandle->HasIndirectDependencyWith(*ChildHandle))
273       Вызывает SetDependency(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
274       Вызывает LogIndirectDependency(ChildHandle, TransformConstraint->ParentTRSHandle, InConstraint, TransformConstraint)
276     Иначе
276       Если (TransformConstraint->ChildTRSHandle->HasIndirectDependencyWith(*ChildHandle))
278         Вызывает SetDependency(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
279         Вызывает LogIndirectDependency(ChildHandle, TransformConstraint->ChildTRSHandle, InConstraint, TransformConstraint)
```

<a id="sym-1393978"></a>

## FDependencyBuilder::BuildSelfDependencies::__anon675148b70202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 199 · function

```
FDependencyBuilder::BuildSelfDependencies::__anon675148b70202(const FGuid& InGuidToTickBefore, const FGuid& InGuidToTickAfter)
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [InWorld]
200 Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
201 Вызывает Controller.SetConstraintsDependencies(InGuidToTickBefore, InGuidToTickAfter)
```

<a id="sym-1393979"></a>

## FDependencyBuilder::BuildSelfDependencies::__anon675148b70302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 205 · function

```
FDependencyBuilder::BuildSelfDependencies::__anon675148b70302(const ConstraintWeakPtr& Constraint)
```

Лямбда AST · строки 205–214

```
204 Захват лямбды — [InConstraint, SelfTarget]
206 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
207 Если (!TransformConstraint || TransformConstraint == InConstraint)
209   Возвращает false
211 Объявляет — const UObject* ParentTarget = GetHandleTarget(TransformConstraint->ParentTRSHandle);
212 Объявляет — const UObject* ChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle);
213 Возвращает ParentTarget == SelfTarget && ChildTarget == SelfTarget
```

<a id="sym-1393980"></a>

## FDependencyBuilder::BuildExternalDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 285 · function

```
void FDependencyBuilder::BuildExternalDependencies(UWorld * InWorld,UTickableTransformConstraint * InConstraint)
```

AST · строки 285–506

```
287 Объявляет — using namespace DependencyLocals;
288 Операция — using ConstraintWeakPtr = TWeakObjectPtr<UTickableConstraint>;
290 Если (!InConstraint || !InConstraint->IsValid())
292   Завершает вызов без значения
295 Объявляет — const UTransformableHandle* ParentHandle = InConstraint->ParentTRSHandle.Get();
296 Объявляет — const UTransformableHandle* ChildHandle = InConstraint->ChildTRSHandle.Get();
298 Объявляет — const UObject* ParentTarget = GetHandleTarget(InConstraint->ParentTRSHandle);
299 Объявляет — const UObject* ChildTarget = GetHandleTarget(InConstraint->ChildTRSHandle);
301 Объявляет — const bool bSelf = ParentTarget && ParentTarget == ChildTarget;
302 Если (bSelf)
304   Завершает вызов без значения
309 Объявляет — auto SameChildTargetPredicate = [ChildTarget](const ConstraintWeakPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); if (!TransformConstraint) { return false; } const UObject* OtherChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle); return OtherChildTarget && OtherChildTarget == ChildTarget; };
319 Объявляет — TArray< ConstraintWeakPtr > ChildTargetParentConstraints = FConstraintsManagerController::Get(InWorld).GetConstraintsByPredicate(SameChildTargetPredicate);
322 Объявляет — const int32 ConstrainIndex = ChildTargetParentConstraints.IndexOfByKey(InConstraint);
323 Если (ensure(ChildTargetParentConstraints.IsValidIndex(ConstrainIndex)))
325   Вызывает ChildTargetParentConstraints.RemoveAt(ConstrainIndex)
328 Если (!ChildTargetParentConstraints.IsEmpty())
330   Объявляет — static const TCHAR* ExternalDependencyDesc = TEXT("External Dependency");
332   Объявляет — TBitArray<> ManagedDependencies(false, ChildTargetParentConstraints.Num());
334   Объявляет — const FConstraintTickFunction& TickFunction = InConstraint->GetTickFunction(InWorld);
335   Объявляет — const TArray<FTickPrerequisite> PrerexCopy = TickFunction.GetPrerequisites();
337   Цикл — for (int32 Index = 0; Index < ChildTargetParentConstraints.Num(); ++Index)
339     Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(ChildTargetParentConstraints[Index]);
342     Если (ParentHandle->HasDirectDependencyWith(*TransformConstraint->ChildTRSHandle))
344       Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
345       Записывает в ManagedDependencies[Index] значение true
346       Вызывает LogDependency(ExternalDependencyDesc, TransformConstraint->ChildTRSHandle, ParentHandle, TransformConstraint, InConstraint)
348     Иначе
348       Если (ChildHandle->HasDirectDependencyWith(*TransformConstraint->ChildTRSHandle))
350         Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
351         Записывает в ManagedDependencies[Index] значение true
352         Вызывает LogDependency(ExternalDependencyDesc, TransformConstraint->ChildTRSHandle, ChildHandle, TransformConstraint, InConstraint)
356     Если (TransformConstraint->ParentTRSHandle->HasDirectDependencyWith(*ChildHandle))
358       Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
359       Записывает в ManagedDependencies[Index] значение true
360       Вызывает LogDependency(ExternalDependencyDesc, ChildHandle, TransformConstraint->ParentTRSHandle, InConstraint, TransformConstraint)
362     Иначе
362       Если (TransformConstraint->ChildTRSHandle->HasDirectDependencyWith(*ChildHandle))
364         Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(InConstraint->ConstraintID, TransformConstraint->ConstraintID)
365         Записывает в ManagedDependencies[Index] значение true
366         Вызывает LogDependency(ExternalDependencyDesc, ChildHandle, TransformConstraint->ChildTRSHandle, InConstraint, TransformConstraint)
372   Объявляет — const bool bPrerexChanged = TickFunction.GetPrerequisites() != PrerexCopy;
373   Если (!bPrerexChanged && ManagedDependencies.IsValidIndex(ConstrainIndex-1))
375     Цикл — for (int32 Index = ConstrainIndex-1; Index >= 0; Index--)
377       Если (!ManagedDependencies[Index])
379         Объявляет — const UTickableTransformConstraint* LastConstraintSharingSameTarget = Cast<UTickableTransformConstraint>(ChildTargetParentConstraints[Index]);
380         Объявляет — TSet<const FTickFunction*> VisitedFunctions;
381         Объявляет — const FTickFunction& ParentTickFunctionToCheck = LastConstraintSharingSameTarget->GetTickFunction(InWorld);
382         Если (!FConstraintCycleChecker::HasPrerequisiteDependencyWith(&TickFunction, &ParentTickFunctionToCheck, VisitedFunctions) && !FConstraintCycleChecker::HasPrerequisiteDependencyWith(&ParentTickFunctionToCheck, &TickFunction, VisitedFunctions))
385           Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(LastConstraintSharingSameTarget->ConstraintID, InConstraint->ConstraintID)
386           Если (bDebugDependencies)
388             Вызывает UE_LOGF(LogTemp, Warning, "Creation Order Dependency: '%ls' must tick before '%ls' to respect creation order.", *GetConstraintLabel(LastConstraintSharingSameTarget), *GetConstraintLabel(InConstraint))
391           Выходит из ближайшего цикла или switch — break;
401 Объявляет — auto SameParentTargetPredicate = [ParentTarget](const ConstraintWeakPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); if (!TransformConstraint) { return false; } const UObject* OtherChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle); return OtherChildTarget && OtherChildTarget == ParentTarget; };
411 Объявляет — TArray< ConstraintWeakPtr > ParentTargetParentConstraints = FConstraintsManagerController::Get(InWorld).GetConstraintsByPredicate(SameParentTargetPredicate);
414 Объявляет — const int32 ConstrainIndex = ParentTargetParentConstraints.IndexOfByKey(InConstraint);
415 Если (ParentTargetParentConstraints.IsValidIndex(ConstrainIndex))
417   Вызывает ParentTargetParentConstraints.RemoveAt(ConstrainIndex)
420 Если (!ParentTargetParentConstraints.IsEmpty())
422   Объявляет — static const TCHAR* ExternalDependencyDesc = TEXT("External Dependency");
424   Объявляет — TBitArray<> ManagedDependencies(false, ParentTargetParentConstraints.Num());
426   Объявляет — const FConstraintTickFunction& TickFunction = InConstraint->GetTickFunction(InWorld);
427   Объявляет — const TArray<FTickPrerequisite> PrerexCopy = TickFunction.GetPrerequisites();
429   Цикл — for (int32 Index = 0; Index < ParentTargetParentConstraints.Num(); ++Index)
431     Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(ParentTargetParentConstraints[Index]);
434     Если (ParentHandle->HasDirectDependencyWith(*TransformConstraint->ChildTRSHandle))
436       Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(TransformConstraint->ConstraintID, InConstraint->ConstraintID)
437       Записывает в ManagedDependencies[Index] значение true
438       Вызывает LogDependency(ExternalDependencyDesc, TransformConstraint->ChildTRSHandle, ParentHandle, TransformConstraint, InConstraint)
444   Объявляет — const bool bPrerexChanged = TickFunction.GetPrerequisites() != PrerexCopy;
445   Объявляет — const int32 LastIndex = ManagedDependencies.IsValidIndex(ConstrainIndex-1) ? ConstrainIndex-1 : ParentTargetParentConstraints.Num()-1;
446   Если (!bPrerexChanged && ManagedDependencies.IsValidIndex(LastIndex))
448     Цикл — for (int32 Index = LastIndex; Index >= 0; Index--)
450       Если (!ManagedDependencies[Index])
452         Объявляет — const UTickableTransformConstraint* LastConstraintSharingSameTarget = Cast<UTickableTransformConstraint>(ParentTargetParentConstraints[Index]);
453         Объявляет — TSet<const FTickFunction*> VisitedFunctions;
454         Объявляет — const FTickFunction& ParentTickFunctionToCheck = LastConstraintSharingSameTarget->GetTickFunction(InWorld);
455         Если (!FConstraintCycleChecker::HasPrerequisiteDependencyWith(&TickFunction, &ParentTickFunctionToCheck, VisitedFunctions) && !FConstraintCycleChecker::HasPrerequisiteDependencyWith(&ParentTickFunctionToCheck, &TickFunction, VisitedFunctions))
458           Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(LastConstraintSharingSameTarget->ConstraintID, InConstraint->ConstraintID)
459           Если (bDebugDependencies)
461             Вызывает UE_LOGF(LogTemp, Warning, "Creation Order Dependency: '%ls' must tick before '%ls' to respect creation order.", *GetConstraintLabel(LastConstraintSharingSameTarget), *GetConstraintLabel(InConstraint))
464           Выходит из ближайшего цикла или switch — break;
474 Объявляет — auto SameParentAsChildTargetPredicate = [ChildTarget, InConstraint](const ConstraintWeakPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); if (!TransformConstraint || TransformConstraint == InConstraint) { return false; } const UObject* OtherParentTarget = GetHandleTarget(TransformConstraint->ParentTRSHandle); return OtherParentTarget && OtherParentTarget == ChildTarget; };
484 Объявляет — TArray< ConstraintWeakPtr > ParentTargetChildConstraints = FConstraintsManagerController::Get(InWorld).GetConstraintsByPredicate(SameParentAsChildTargetPredicate);
486 Объявляет — const FConstraintTickFunction& TickFunction = InConstraint->GetTickFunction(InWorld);
487 Перебор — for (const ConstraintWeakPtr& Constraint: ParentTargetChildConstraints)
489   Объявляет — const UTickableTransformConstraint* ConstraintSharingParentTarget = Cast<UTickableTransformConstraint>(Constraint);
490   Объявляет — const FTickFunction& ParentTickFunctionToCheck = ConstraintSharingParentTarget->GetTickFunction(InWorld);
492   Объявляет — TSet<const FTickFunction*> VisitedFunctions0, VisitedFunctions1;
494   Если (!FConstraintCycleChecker::HasPrerequisiteDependencyWith(&TickFunction, &ParentTickFunctionToCheck, VisitedFunctions0) && !FConstraintCycleChecker::HasPrerequisiteDependencyWith(&ParentTickFunctionToCheck, &TickFunction, VisitedFunctions1))
497     Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(InConstraint->ConstraintID, ConstraintSharingParentTarget->ConstraintID)
498     Если (bDebugDependencies)
500       Вызывает UE_LOGF(LogTemp, Warning, "External Dependency: '%ls' must tick before '%ls' as it acts on its parent.", *GetConstraintLabel(InConstraint), *GetConstraintLabel(ConstraintSharingParentTarget))
```

<a id="sym-1393981"></a>

## FDependencyBuilder::BuildExternalDependencies::__anon675148b70402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 310 · function

```
FDependencyBuilder::BuildExternalDependencies::__anon675148b70402(const ConstraintWeakPtr& Constraint)
```

Лямбда AST · строки 310–318

```
309 Захват лямбды — [ChildTarget]
311 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
312 Если (!TransformConstraint)
314   Возвращает false
316 Объявляет — const UObject* OtherChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle);
317 Возвращает OtherChildTarget && OtherChildTarget == ChildTarget
```

<a id="sym-1393982"></a>

## FDependencyBuilder::BuildExternalDependencies::__anon675148b70502

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 402 · function

```
FDependencyBuilder::BuildExternalDependencies::__anon675148b70502(const ConstraintWeakPtr& Constraint)
```

Лямбда AST · строки 402–410

```
401 Захват лямбды — [ParentTarget]
403 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
404 Если (!TransformConstraint)
406   Возвращает false
408 Объявляет — const UObject* OtherChildTarget = GetHandleTarget(TransformConstraint->ChildTRSHandle);
409 Возвращает OtherChildTarget && OtherChildTarget == ParentTarget
```

<a id="sym-1393983"></a>

## FDependencyBuilder::BuildExternalDependencies::__anon675148b70602

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 475 · function

```
FDependencyBuilder::BuildExternalDependencies::__anon675148b70602(const ConstraintWeakPtr& Constraint)
```

Лямбда AST · строки 475–483

```
474 Захват лямбды — [ChildTarget, InConstraint]
476 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
477 Если (!TransformConstraint || TransformConstraint == InConstraint)
479   Возвращает false
481 Объявляет — const UObject* OtherParentTarget = GetHandleTarget(TransformConstraint->ParentTRSHandle);
482 Возвращает OtherParentTarget && OtherParentTarget == ChildTarget
```

<a id="sym-1393984"></a>

## FDependencyBuilder::BuildDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 508 · function

```
bool FDependencyBuilder::BuildDependencies(UWorld * InWorld,UTickableTransformConstraint * InConstraint)
```

AST · строки 508–591

```
510 Объявляет — using namespace DependencyLocals;
511 Операция — using ConstraintWeakPtr = TWeakObjectPtr<UTickableConstraint>;
513 Если (!ensure(InWorld))
515   Возвращает false
518 Если (!InConstraint || !InConstraint->IsValid())
520   Возвращает false
523 Если (bDebugDependencies)
525   Вызывает UE_LOGF(LogTemp, Warning, "Building dependencies for '%ls' ...", *GetConstraintLabel(InConstraint))
528 Объявляет — const UTransformableHandle* ParentHandle = InConstraint->ParentTRSHandle.Get();
529 Объявляет — const UTransformableHandle* ChildHandle = InConstraint->ChildTRSHandle.Get();
532 Объявляет — TArray<ConstraintWeakPtr> ChildParentConstraints = FConstraintsManagerController::Get(InWorld).GetParentConstraints(ChildHandle->GetHash(), true);
533 Вызывает ChildParentConstraints.Remove(InConstraint)
536 Если (!ChildParentConstraints.IsEmpty())
538   Объявляет — const FGuid LastChildConstraintID = ChildParentConstraints.Last()->ConstraintID;
539   Если (bDebugDependencies)
541     Вызывает UE_LOGF(LogTemp, Warning, "Order Dependency: tick after last constraint.")
543   Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(LastChildConstraintID, InConstraint->ConstraintID)
546 Объявляет — const UObject* ParentTarget = ParentHandle->GetTarget().Get();
547 Объявляет — const UObject* ChildTarget = ChildHandle->GetTarget().Get();
548 Объявляет — const bool bSelf = ParentTarget && ParentTarget == ChildTarget;
551 Если (bSelf)
553   Вызывает BuildSelfDependencies(InWorld, InConstraint)
557 Вызывает InConstraint->EnsurePrimaryDependency(InWorld)
560 Объявляет — static const TCHAR* ChildDependencyDesc = TEXT("Child Dependency");
562 Объявляет — TArray<ConstraintWeakPtr> ChildChildConstraints;
563 Вызывает UE::TransformConstraintUtil::GetChildrenConstraints(InWorld, InConstraint, ChildChildConstraints, !bSelf)
564 Перебор — for (const ConstraintWeakPtr& ChildConstraint: ChildChildConstraints)
566   Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(InConstraint->ConstraintID, ChildConstraint->ConstraintID)
567   Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(ChildConstraint))
569     Вызывает LogDependency(ChildDependencyDesc, ChildHandle, TransformConstraint->ChildTRSHandle, InConstraint, TransformConstraint)
574 Вызывает BuildAttachmentsDependencies(InWorld, InConstraint)
576 Если (!bSelf)
578   Вызывает BuildExternalDependencies(InWorld, InConstraint)
582 Если (FConstraintCycleChecker::IsCycling(InConstraint->ChildTRSHandle))
584   Вызывает UE_LOGF(LogTemp, Warning, "A cycle has been formed while creating %ls.", *InConstraint->GetName())
588 Вызывает FConstraintsManagerController::Get(InWorld).InvalidateEvaluationGraph()
590 Возвращает true
```

<a id="sym-1393985"></a>

## FDependencyBuilder::BuildAttachmentsDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 593 · function

```
void FDependencyBuilder::BuildAttachmentsDependencies(UWorld * InWorld,const UTickableTransformConstraint * InConstraint)
```

AST · строки 593–646

```
595 Объявляет — using namespace DependencyLocals;
596 Операция — using ConstraintWeakPtr = TWeakObjectPtr<UTickableConstraint>;
598 Если (!ensure(InWorld))
600   Завершает вызов без значения
603 Если (!InConstraint || !InConstraint->IsValid())
605   Завершает вызов без значения
608 Объявляет — static const TCHAR* AttachmentDependencyDesc = TEXT("Attachment Dependency");
610 Объявляет — const UTransformableHandle* ChildHandle = InConstraint->ChildTRSHandle.Get();
611 Если (const USceneComponent* ChildComponent = Cast<USceneComponent>(ChildHandle->GetTarget().Get()))
613   Объявляет — static constexpr bool bIncludeAllDescendants = true;
615   Объявляет — TArray<USceneComponent*> ChildComponentChildren;
616   Вызывает ChildComponent->GetChildrenComponents(bIncludeAllDescendants, ChildComponentChildren)
618   Перебор — for (USceneComponent* ChildChildComponent: ChildComponentChildren)
620     Объявляет — const uint32 ChildHash = GetConstrainableHash(ChildChildComponent);
621     Если (ChildHash != 0)
623       Объявляет — auto IsHashChildOfConstraint = [ChildHash](const ConstraintWeakPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); const UTransformableHandle* ChildHandle = TransformConstraint ? TransformConstraint->ChildTRSHandle.Get() : nullptr; if (!ChildHandle || !ChildHandle->IsValid()) { return false; } return ChildHandle->GetHash() == ChildHash; };
634       Объявляет — const TArray< ConstraintWeakPtr > AttachChildConstraints = FConstraintsManagerController::Get(InWorld).GetConstraintsByPredicate(IsHashChildOfConstraint);
635       Перебор — for (const ConstraintWeakPtr& AttachChildConstraint: AttachChildConstraints)
637         Вызывает FConstraintsManagerController::Get(InWorld).SetConstraintsDependencies(InConstraint->ConstraintID, AttachChildConstraint->ConstraintID)
638         Если (const UTickableTransformConstraint* AttachTransformConstraint = Cast<UTickableTransformConstraint>(AttachChildConstraint))
640           Вызывает LogAttachmentDependency(AttachmentDependencyDesc, ChildHandle, AttachTransformConstraint->ChildTRSHandle, InConstraint, AttachTransformConstraint)
```

<a id="sym-1393986"></a>

## FDependencyBuilder::BuildAttachmentsDependencies::__anon675148b70702

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 624 · function

```
FDependencyBuilder::BuildAttachmentsDependencies::__anon675148b70702(const ConstraintWeakPtr& Constraint)
```

Лямбда AST · строки 624–632

```
623 Захват лямбды — [ChildHash]
625 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
626 Объявляет — const UTransformableHandle* ChildHandle = TransformConstraint ? TransformConstraint->ChildTRSHandle.Get() : nullptr;
627 Если (!ChildHandle || !ChildHandle->IsValid())
629   Возвращает false
631 Возвращает ChildHandle->GetHash() == ChildHash
```

<a id="sym-1393987"></a>

## FConstraintDependencyScope::FConstraintDependencyScope

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 650 · function

```
FConstraintDependencyScope::FConstraintDependencyScope(UTickableTransformConstraint * InConstraint,UWorld * InWorld)
```

AST · строки 650–654

```
651 Инициализирует — : WeakConstraint(InConstraint) , WeakWorld(InWorld) , bPreviousValidity(InConstraint ? InConstraint->IsValid() : false)
654 Пустое тело функции.
```

<a id="sym-1393988"></a>

## FConstraintDependencyScope::~FConstraintDependencyScope

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 656 · function

```
FConstraintDependencyScope::~FConstraintDependencyScope()
```

AST · строки 656–673

```
658 Если (!bPreviousValidity)
660   Если (UTickableTransformConstraint* Constraint = WeakConstraint.IsValid() ? WeakConstraint.Get() : nullptr)
662     Если (Constraint->IsValid())
664       Объявляет — const UObject* Target = DependencyLocals::GetHandleTarget(Constraint->ChildTRSHandle);
665       Объявляет — UWorld* World = WeakWorld.IsValid() ? WeakWorld.Get() : Target ? Target->GetWorld() : nullptr;
666       Если (::IsValid(World))
668         Вызывает FDependencyBuilder::BuildDependencies(World, Constraint)
```

<a id="sym-1393989"></a>

## FHandleDependencyChecker::FHandleDependencyChecker

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 675 · function

```
FHandleDependencyChecker::FHandleDependencyChecker(UWorld * InWorld)
```

AST · строки 675–677

```
676 Инициализирует — : WeakWorld(InWorld)
677 Пустое тело функции.
```

<a id="sym-1393990"></a>

## FHandleDependencyChecker::HasDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 679 · function

```
bool FHandleDependencyChecker::HasDependency(const UTransformableHandle & InHandle,const UTransformableHandle & InParentToCheck) const
```

AST · строки 679–709

```
682 Если (InHandle.HasDirectDependencyWith(InParentToCheck))
684   Возвращает true
687 Объявляет — UWorld* World = WeakWorld.IsValid() ? WeakWorld.Get() : nullptr;
688 Если (::IsValid(World))
691   Если (DependencyLocals::HasConstraintDependencyWith(World, &InHandle, &InParentToCheck))
693     Возвращает true
698   Объявляет — TSet<const FTickFunction*> VisitedFunctions;
699   Объявляет — const FTickFunction* TickFunction = InHandle.GetTickFunction();
700   Объявляет — const FTickFunction* ParentTickFunctionToCheck = InParentToCheck.GetTickFunction();
701   Если (FConstraintCycleChecker::HasPrerequisiteDependencyWith(TickFunction, ParentTickFunctionToCheck, VisitedFunctions))
703     Возвращает true
708 Возвращает false
```

<a id="sym-1393991"></a>

## FConstraintCycleChecker::IsCycling

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 711 · function

```
bool FConstraintCycleChecker::IsCycling(const TWeakObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 711–721

```
713 Если (!IsValid(InHandle.Get()))
715   Возвращает false
718 Объявляет — TSet<const FTickFunction*> VisitedFunctions;
719 Объявляет — const FTickFunction* TickFunction = InHandle->GetTickFunction();
720 Возвращает HasPrerequisiteDependencyWith(TickFunction, TickFunction, VisitedFunctions)
```

<a id="sym-1393992"></a>

## FConstraintCycleChecker::CheckAndFixCycles

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 723 · function

```
void FConstraintCycleChecker::CheckAndFixCycles(const UTickableTransformConstraint * InConstraint)
```

AST · строки 723–779

```
725 Если (!IsValid(InConstraint))
727   Завершает вызов без значения
731 Объявляет — UWorld* World = InConstraint->GetWorld();
732 Если (!IsValid(World))
734   Завершает вызов без значения
738 Объявляет — FTickFunction* ChildTickFunction = InConstraint->GetChildHandleTickFunction();
739 Если (!ChildTickFunction)
741   Завершает вызов без значения
745 Объявляет — auto Predicate = [ChildTickFunction](const ConstraintPtr& InConstraint) { const UTickableTransformConstraint* TransformConst = Cast<UTickableTransformConstraint>(InConstraint.Get()); if (!TransformConst) { return false; } const TObjectPtr<UTransformableHandle>& ChildHandle = TransformConst->ChildTRSHandle; if (!IsValid(ChildHandle) || !ChildHandle->IsValid()) { return false; } const FTickFunction* ParentTickFunction = TransformConst->GetParentHandleTickFunction(); return ParentTickFunction && ParentTickFunction == ChildTickFunction; };
763 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
764 Объявляет — const ConstraintArray CyclingConstraints = Controller.GetConstraintsByPredicate(Predicate);
765 Если (CyclingConstraints.IsEmpty())
767   Завершает вызов без значения
771 Объявляет — TSet<const FTickFunction*> VisitedFunctions;
772 Перебор — for (const ConstraintPtr& Constraint: CyclingConstraints)
774   Если (HasPrerequisiteDependencyWith(&Constraint->GetTickFunction(World), &InConstraint->GetTickFunction(World), VisitedFunctions))
776     Вызывает UpdateCyclingDependency(World, Cast<UTickableTransformConstraint>(Constraint))
```

<a id="sym-1393993"></a>

## FConstraintCycleChecker::CheckAndFixCycles::__anon675148b70802

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 746 · function

```
FConstraintCycleChecker::CheckAndFixCycles::__anon675148b70802(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 746–761

```
745 Захват лямбды — [ChildTickFunction]
747 Объявляет — const UTickableTransformConstraint* TransformConst = Cast<UTickableTransformConstraint>(InConstraint.Get());
748 Если (!TransformConst)
750   Возвращает false
753 Объявляет — const TObjectPtr<UTransformableHandle>& ChildHandle = TransformConst->ChildTRSHandle;
754 Если (!IsValid(ChildHandle) || !ChildHandle->IsValid())
756   Возвращает false
759 Объявляет — const FTickFunction* ParentTickFunction = TransformConst->GetParentHandleTickFunction();
760 Возвращает ParentTickFunction && ParentTickFunction == ChildTickFunction
```

<a id="sym-1393994"></a>

## FConstraintCycleChecker::HasPrerequisiteDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 781 · function

```
bool FConstraintCycleChecker::HasPrerequisiteDependencyWith(const FTickFunction * InSecondary,const FTickFunction * InPrimary,TSet<const FTickFunction * > & InOutVisitedFunctions)
```

AST · строки 781–823

```
783 Если (!InSecondary || !InPrimary)
785   Возвращает false
788 Объявляет — constexpr bool bEvenIfGarbage = false;
791 Объявляет — const TArray<FTickPrerequisite>& Prerequisites = InPrimary->GetPrerequisites();
792 Объявляет — const bool bIsSecondaryAPrereq = Prerequisites.ContainsByPredicate([InSecondary](const FTickPrerequisite& Prereq) { const FTickFunction* PrereqFunction = Prereq.PrerequisiteObject.IsValid(bEvenIfGarbage) ? Prereq.PrerequisiteTickFunction : nullptr; return PrereqFunction && (PrereqFunction == InSecondary); });
798 Если (bIsSecondaryAPrereq)
800   Возвращает true
804 Если (InOutVisitedFunctions.Contains(InPrimary))
806   Возвращает false
808 Вызывает InOutVisitedFunctions.Add(InPrimary)
811 Перебор — for (const FTickPrerequisite& Prerequisite : Prerequisites)
813   Если (Prerequisite.PrerequisiteObject.IsValid(bEvenIfGarbage))
815     Если (HasPrerequisiteDependencyWith(InSecondary, Prerequisite.PrerequisiteTickFunction, InOutVisitedFunctions))
817       Возвращает true
822 Возвращает false
```

<a id="sym-1393995"></a>

## FConstraintCycleChecker::HasPrerequisiteDependencyWith::__anon675148b70902

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 793 · function

```
FConstraintCycleChecker::HasPrerequisiteDependencyWith::__anon675148b70902(const FTickPrerequisite& Prereq)
```

Лямбда AST · строки 793–796

```
792 Захват лямбды — [InSecondary]
794 Объявляет — const FTickFunction* PrereqFunction = Prereq.PrerequisiteObject.IsValid(bEvenIfGarbage) ? Prereq.PrerequisiteTickFunction : nullptr;
795 Возвращает PrereqFunction && (PrereqFunction == InSecondary)
```

<a id="sym-1393996"></a>

## FConstraintCycleChecker::UpdateCyclingDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 825 · function

```
void FConstraintCycleChecker::UpdateCyclingDependency(UWorld * InWorld,UTickableTransformConstraint * InConstraintToUpdate)
```

AST · строки 825–876

```
828 Если (!InConstraintToUpdate->GetTickFunction(InWorld).IsTickFunctionEnabled())
830   Завершает вызов без значения
833 Объявляет — const TObjectPtr<UTransformableHandle>& ParentHandle = InConstraintToUpdate->ParentTRSHandle;
834 Объявляет — UObject* TargetObject = ParentHandle->GetPrerequisiteObject();
837 Объявляет — auto Predicate = [TargetObject](const ConstraintPtr& InConstraint) { const UTickableTransformConstraint* TransformConst = Cast<UTickableTransformConstraint>(InConstraint.Get()); if (!TransformConst) { return false; } const TObjectPtr<UTransformableHandle>& ChildHandle = TransformConst->ChildTRSHandle; if (!IsValid(ChildHandle) || !ChildHandle->IsValid()) { return false; } const UObject* ChildPrereqObject = ChildHandle->GetPrerequisiteObject(); return IsValid(ChildPrereqObject) && (ChildPrereqObject == TargetObject); };
855 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
856 Объявляет — const ConstraintArray ParentConstraints = Controller.GetConstraintsByPredicate(Predicate, true);
859 Объявляет — const bool bHasActiveParentConstraint = ParentConstraints.ContainsByPredicate([](const ConstraintPtr& Constraint) { return Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsFullyActive(); });
865 Если (FTickFunction* TargetTickFunction = InConstraintToUpdate->GetParentHandleTickFunction())
867   Если (bHasActiveParentConstraint)
869     Вызывает InConstraintToUpdate->GetTickFunction(InWorld).RemovePrerequisite(TargetObject, *TargetTickFunction)
871   Иначе
873     Вызывает InConstraintToUpdate->GetTickFunction(InWorld).AddPrerequisite(TargetObject, *TargetTickFunction)
```

<a id="sym-1393997"></a>

## FConstraintCycleChecker::UpdateCyclingDependency::__anon675148b70a02

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 838 · function

```
FConstraintCycleChecker::UpdateCyclingDependency::__anon675148b70a02(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 838–853

```
837 Захват лямбды — [TargetObject]
839 Объявляет — const UTickableTransformConstraint* TransformConst = Cast<UTickableTransformConstraint>(InConstraint.Get());
840 Если (!TransformConst)
842   Возвращает false
845 Объявляет — const TObjectPtr<UTransformableHandle>& ChildHandle = TransformConst->ChildTRSHandle;
846 Если (!IsValid(ChildHandle) || !ChildHandle->IsValid())
848   Возвращает false
851 Объявляет — const UObject* ChildPrereqObject = ChildHandle->GetPrerequisiteObject();
852 Возвращает IsValid(ChildPrereqObject) && (ChildPrereqObject == TargetObject)
```

<a id="sym-1393998"></a>

## FConstraintCycleChecker::UpdateCyclingDependency::__anon675148b70b02

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/DependencyBuilder.cpp, строка 860 · function

```
FConstraintCycleChecker::UpdateCyclingDependency::__anon675148b70b02(const ConstraintPtr& Constraint)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — []
861 Возвращает Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsFullyActive()
```

<a id="sym-1393999"></a>

## UE::Private::ShouldForceChildDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 22 · function

```
bool UE::Private::ShouldForceChildDependency()
```

Возвращает результат TransformableHandleUtils::SkipTicking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TransformableHandleUtils::SkipTicking()
```

<a id="sym-1394000"></a>

## UE::Private::ShouldForceParentDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 27 · function

```
bool UE::Private::ShouldForceParentDependency()
```

AST · строки 27–30

```
29 Возвращает !TransformableHandleUtils::SkipTicking()
```

