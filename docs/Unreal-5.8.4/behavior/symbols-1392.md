# Записи 1391001–1392000

[По модулям](README.md) · [Предыдущий том](symbols-1391.md) · [Следующий том](symbols-1393.md)

<a id="sym-1391001"></a>

## FDataLayerInstanceDesc::SupportsActorFilters

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 30 · prototype

```
bool FDataLayerInstanceDesc::SupportsActorFilters() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362020)

<a id="sym-1391002"></a>

## FDataLayerInstanceDesc::GetAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 33 · prototype

```
class:UDataLayerAsset * FDataLayerInstanceDesc::GetAsset() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362016)

<a id="sym-1391003"></a>

## FWorldDataLayersActorDesc::FWorldDataLayersActorDesc

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 71 · prototype

```
FWorldDataLayersActorDesc::FWorldDataLayersActorDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362023)

<a id="sym-1391004"></a>

## FWorldDataLayersActorDesc::IsValid

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 72 · function

```
bool FWorldDataLayersActorDesc::IsValid() const
```

AST · строки 72–72

```
72 Возвращает bIsValid
```

<a id="sym-1391005"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 73 · prototype

```
const TArray<FDataLayerInstanceDesc> & FWorldDataLayersActorDesc::GetDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362029)

<a id="sym-1391006"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 74 · prototype

```
const FDataLayerInstanceDesc * FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName(FName InDataLayerInstanceName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362031)

<a id="sym-1391007"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 75 · prototype

```
const FDataLayerInstanceDesc * FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath(FName InDataLayerAssetPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362033)

<a id="sym-1391008"></a>

## FWorldDataLayersActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 79 · prototype

```
void FWorldDataLayersActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362024)

Комментарий исходника

```
~ Begin FWorldPartitionActorDesc Interface.
```

<a id="sym-1391009"></a>

## FWorldDataLayersActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 80 · prototype

```
bool FWorldDataLayersActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362025)

<a id="sym-1391010"></a>

## FWorldDataLayersActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 81 · function

```
uint32 FWorldDataLayersActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FWorldDataLayersActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает sizeof(FWorldDataLayersActorDesc)
```

<a id="sym-1391011"></a>

## FWorldDataLayersActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 82 · prototype

```
void FWorldDataLayersActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362026)

<a id="sym-1391012"></a>

## FWorldDataLayersActorDesc::IsResaveNeeded

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 83 · function

```
bool FWorldDataLayersActorDesc::IsResaveNeeded() const
```

AST · строки 83–83

```
83 Возвращает !IsValid()
```

<a id="sym-1391013"></a>

## FWorldDataLayersActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 84 · prototype

```
bool FWorldDataLayersActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362027)

<a id="sym-1391014"></a>

## FWorldDataLayersActorDesc::ForEachDataLayerInstanceDesc

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 89 · prototype

```
void FWorldDataLayersActorDesc::ForEachDataLayerInstanceDesc(TFunctionRef<bool (const FDataLayerInstanceDesc &)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362030)

<a id="sym-1391015"></a>

## FWorldDataLayersActorDesc::GetExternalPackageDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 90 · prototype

```
const TArray<FDataLayerInstanceDesc> & FWorldDataLayersActorDesc::GetExternalPackageDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362028)

<a id="sym-1391016"></a>

## IStreamingGenerationErrorHandler::~IStreamingGenerationErrorHandler

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 21 · prototype

```
IStreamingGenerationErrorHandler::~IStreamingGenerationErrorHandler()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391017"></a>

## IStreamingGenerationErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 26 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391018"></a>

## IStreamingGenerationErrorHandler::OnInvalidReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 31 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391019"></a>

## IStreamingGenerationErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 36 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391020"></a>

## IStreamingGenerationErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 47 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391021"></a>

## IStreamingGenerationErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 52 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391022"></a>

## IStreamingGenerationErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 57 · prototype

```
void IStreamingGenerationErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391023"></a>

## IStreamingGenerationErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 68 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391024"></a>

## IStreamingGenerationErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 73 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391025"></a>

## IStreamingGenerationErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 88 · prototype

```
void IStreamingGenerationErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391026"></a>

## IStreamingGenerationErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 93 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391027"></a>

## IStreamingGenerationErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 98 · prototype

```
void IStreamingGenerationErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391028"></a>

## IStreamingGenerationErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 103 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391029"></a>

## IStreamingGenerationErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 108 · prototype

```
void IStreamingGenerationErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391030"></a>

## IStreamingGenerationErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 122 · prototype

```
void IStreamingGenerationErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391031"></a>

## IStreamingGenerationErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 127 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391032"></a>

## IStreamingGenerationErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 132 · prototype

```
void IStreamingGenerationErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391033"></a>

## IStreamingGenerationErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 142 · prototype

```
void IStreamingGenerationErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391034"></a>

## IStreamingGenerationErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 156 · prototype

```
void IStreamingGenerationErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391035"></a>

## IStreamingGenerationErrorHandler::GetActorName

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 159 · prototype

```
FString IStreamingGenerationErrorHandler::GetActorName(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362035)

Комментарий исходника

```
Helpers
```

<a id="sym-1391036"></a>

## IStreamingGenerationErrorHandler::GetFullActorName

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.h, строка 160 · prototype

```
FString IStreamingGenerationErrorHandler::GetFullActorName(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362036)

<a id="sym-1391037"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 10 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362037)

<a id="sym-1391038"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 11 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362038)

<a id="sym-1391039"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 12 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362039)

<a id="sym-1391040"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 13 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362040)

<a id="sym-1391041"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 14 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362043)

<a id="sym-1391042"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 15 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362041)

<a id="sym-1391043"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 16 · prototype

```
void FStreamingGenerationLogErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362042)

<a id="sym-1391044"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 17 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362044)

<a id="sym-1391045"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 18 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362045)

<a id="sym-1391046"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 19 · prototype

```
void FStreamingGenerationLogErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362046)

<a id="sym-1391047"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 20 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362047)

<a id="sym-1391048"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 21 · prototype

```
void FStreamingGenerationLogErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362048)

<a id="sym-1391049"></a>

## FStreamingGenerationLogErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 22 · prototype

```
void FStreamingGenerationLogErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362049)

<a id="sym-1391050"></a>

## FStreamingGenerationLogErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 23 · prototype

```
void FStreamingGenerationLogErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362050)

<a id="sym-1391051"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 24 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362051)

<a id="sym-1391052"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 25 · prototype

```
void FStreamingGenerationLogErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362052)

<a id="sym-1391053"></a>

## FStreamingGenerationLogErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 26 · prototype

```
void FStreamingGenerationLogErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362053)

<a id="sym-1391054"></a>

## FStreamingGenerationLogErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.h, строка 27 · prototype

```
void FStreamingGenerationLogErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362054)

<a id="sym-1391055"></a>

## FStreamingGenerationMapCheckErrorHandler::HandleTokenizedMessage

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationMapCheckErrorHandler.h, строка 10 · prototype

```
void FStreamingGenerationMapCheckErrorHandler::HandleTokenizedMessage(TSharedRef<FTokenizedMessage> && ErrorMessage)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362055)

<a id="sym-1391056"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 10 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1391057"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 11 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1391058"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 12 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1391059"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 13 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1391060"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 14 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1391061"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 15 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1391062"></a>

## FStreamingGenerationNullErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 16 · function

```
void FStreamingGenerationNullErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1391063"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 17 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1391064"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 18 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1391065"></a>

## FStreamingGenerationNullErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 19 · function

```
void FStreamingGenerationNullErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1391066"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 20 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1391067"></a>

## FStreamingGenerationNullErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 21 · function

```
void FStreamingGenerationNullErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1391068"></a>

## FStreamingGenerationNullErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 22 · function

```
void FStreamingGenerationNullErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Границы Ctags · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1391069"></a>

## FStreamingGenerationNullErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 23 · function

```
void FStreamingGenerationNullErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1391070"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 24 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1391071"></a>

## FStreamingGenerationNullErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 25 · function

```
void FStreamingGenerationNullErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1391072"></a>

## FStreamingGenerationNullErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 26 · function

```
void FStreamingGenerationNullErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1391073"></a>

## FStreamingGenerationNullErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationNullErrorHandler.h, строка 27 · function

```
void FStreamingGenerationNullErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1391074"></a>

## FStreamingGenerationProxyErrorHandler::FStreamingGenerationProxyErrorHandler

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 10 · function

```
FStreamingGenerationProxyErrorHandler::FStreamingGenerationProxyErrorHandler(IStreamingGenerationErrorHandler * InInnerErrorHandler)
```

AST · строки 10–12

```
11 Инициализирует — : InnerErrorHandler(InInnerErrorHandler)
12 Пустое тело функции.
```

<a id="sym-1391075"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 14 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362056)

<a id="sym-1391076"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 15 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362057)

<a id="sym-1391077"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 16 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362058)

<a id="sym-1391078"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 17 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362059)

<a id="sym-1391079"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 18 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362062)

<a id="sym-1391080"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 19 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362060)

<a id="sym-1391081"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 20 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362061)

<a id="sym-1391082"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 21 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362063)

<a id="sym-1391083"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 22 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362064)

<a id="sym-1391084"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 23 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362065)

<a id="sym-1391085"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 24 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362066)

<a id="sym-1391086"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 25 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362067)

<a id="sym-1391087"></a>

## FStreamingGenerationProxyErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 26 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362068)

<a id="sym-1391088"></a>

## FStreamingGenerationProxyErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 27 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362069)

<a id="sym-1391089"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 28 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362070)

<a id="sym-1391090"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 29 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362071)

<a id="sym-1391091"></a>

## FStreamingGenerationProxyErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 30 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362072)

<a id="sym-1391092"></a>

## FStreamingGenerationProxyErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.h, строка 31 · prototype

```
void FStreamingGenerationProxyErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362073)

<a id="sym-1391093"></a>

## ITokenizedMessageErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 11 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362074)

<a id="sym-1391094"></a>

## ITokenizedMessageErrorHandler::OnInvalidReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 12 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362075)

<a id="sym-1391095"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 13 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362076)

<a id="sym-1391096"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 14 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362077)

<a id="sym-1391097"></a>

## ITokenizedMessageErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 15 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362080)

<a id="sym-1391098"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 16 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362078)

<a id="sym-1391099"></a>

## ITokenizedMessageErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 17 · prototype

```
void ITokenizedMessageErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362079)

<a id="sym-1391100"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 18 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362081)

<a id="sym-1391101"></a>

## ITokenizedMessageErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 19 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362082)

<a id="sym-1391102"></a>

## ITokenizedMessageErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 20 · prototype

```
void ITokenizedMessageErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362083)

<a id="sym-1391103"></a>

## ITokenizedMessageErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 21 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362084)

<a id="sym-1391104"></a>

## ITokenizedMessageErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 22 · prototype

```
void ITokenizedMessageErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362085)

<a id="sym-1391105"></a>

## ITokenizedMessageErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 23 · prototype

```
void ITokenizedMessageErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362086)

<a id="sym-1391106"></a>

## ITokenizedMessageErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 24 · prototype

```
void ITokenizedMessageErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362087)

<a id="sym-1391107"></a>

## ITokenizedMessageErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 25 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362088)

<a id="sym-1391108"></a>

## ITokenizedMessageErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 26 · prototype

```
void ITokenizedMessageErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362089)

<a id="sym-1391109"></a>

## ITokenizedMessageErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 27 · prototype

```
void ITokenizedMessageErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362090)

<a id="sym-1391110"></a>

## ITokenizedMessageErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 28 · prototype

```
void ITokenizedMessageErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362091)

<a id="sym-1391111"></a>

## ITokenizedMessageErrorHandler::HandleTokenizedMessage

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 31 · prototype

```
void ITokenizedMessageErrorHandler::HandleTokenizedMessage(TSharedRef<FTokenizedMessage> && ErrorMessage)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391112"></a>

## FTokenizedMessageAccumulatorErrorHandler::GetErrorMessages

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 37 · function

```
const TArray<TSharedRef<FTokenizedMessage>> & FTokenizedMessageAccumulatorErrorHandler::GetErrorMessages() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ErrorMessages
```

<a id="sym-1391113"></a>

## FTokenizedMessageAccumulatorErrorHandler::HandleTokenizedMessage

Source/Runtime/Engine/Public/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.h, строка 40 · function

```
void FTokenizedMessageAccumulatorErrorHandler::HandleTokenizedMessage(TSharedRef<FTokenizedMessage> && ErrorMessage)
```

AST · строки 40–40

```
40 Вызывает ErrorMessages.Add(MoveTemp(ErrorMessage))
```

<a id="sym-1391114"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(EWorldPartitionActorFilterType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1391115"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 26 · function

```
GENERATED_USTRUCT_BODY () FWorldPartitionActorFilter::FWorldPartitionActorFilter()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1391116"></a>

## FWorldPartitionActorFilter::~FWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 27 · prototype

```
FWorldPartitionActorFilter::~FWorldPartitionActorFilter()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362092)

<a id="sym-1391117"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 29 · prototype

```
FWorldPartitionActorFilter::FWorldPartitionActorFilter(const FWorldPartitionActorFilter & Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362093)

<a id="sym-1391118"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 30 · prototype

```
FWorldPartitionActorFilter::FWorldPartitionActorFilter(FWorldPartitionActorFilter && Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362094)

<a id="sym-1391119"></a>

## FWorldPartitionActorFilter::operator =

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 32 · prototype

```
FWorldPartitionActorFilter & FWorldPartitionActorFilter::operator =(const FWorldPartitionActorFilter & Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362095)

<a id="sym-1391120"></a>

## FWorldPartitionActorFilter::operator =

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 33 · prototype

```
FWorldPartitionActorFilter & FWorldPartitionActorFilter::operator =(FWorldPartitionActorFilter && Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362096)

<a id="sym-1391121"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 36 · function

```
FWorldPartitionActorFilter::FWorldPartitionActorFilter(const FString & InDisplayName)
```

AST · строки 36–36

```
36 Инициализирует — : DisplayName(InDisplayName)
36 Пустое тело функции.
```

<a id="sym-1391122"></a>

## FWorldPartitionActorFilter::AddChildFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 38 · prototype

```
void FWorldPartitionActorFilter::AddChildFilter(const FGuid & InGuid,FWorldPartitionActorFilter * InChildFilter)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362098)

<a id="sym-1391123"></a>

## FWorldPartitionActorFilter::RemoveChildFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 39 · prototype

```
void FWorldPartitionActorFilter::RemoveChildFilter(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362099)

<a id="sym-1391124"></a>

## FWorldPartitionActorFilter::ClearChildFilters

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 40 · prototype

```
void FWorldPartitionActorFilter::ClearChildFilters()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362100)

<a id="sym-1391125"></a>

## FWorldPartitionActorFilter::Override

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 42 · prototype

```
void FWorldPartitionActorFilter::Override(const FWorldPartitionActorFilter & Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362101)

<a id="sym-1391126"></a>

## FWorldPartitionActorFilter::GetChildFilters

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 44 · function

```
const TMap<FGuid,FWorldPartitionActorFilter * > & FWorldPartitionActorFilter::GetChildFilters() const
```

Границы Ctags · строки 44–44

```
44 Возвращает ChildFilters
```

<a id="sym-1391127"></a>

## FWorldPartitionActorFilter::GetParentFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 45 · function

```
FWorldPartitionActorFilter * FWorldPartitionActorFilter::GetParentFilter() const
```

AST · строки 45–45

```
45 Возвращает Parent
```

<a id="sym-1391128"></a>

## FWorldPartitionActorFilter::FDataLayerFilter::FDataLayerFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 49 · function

```
FWorldPartitionActorFilter::FDataLayerFilter::FDataLayerFilter()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1391129"></a>

## FWorldPartitionActorFilter::FDataLayerFilter::FDataLayerFilter

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 51 · function

```
FWorldPartitionActorFilter::FDataLayerFilter::FDataLayerFilter(const FString & InDisplayName,bool bInIncluded)
```

AST · строки 51–53

```
52 Инициализирует — : bIncluded(bInIncluded) , DisplayName(InDisplayName)
53 Пустое тело функции.
```

<a id="sym-1391130"></a>

## FWorldPartitionActorFilter::Serialize

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 69 · prototype

```
bool FWorldPartitionActorFilter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362103)

<a id="sym-1391131"></a>

## FWorldPartitionActorFilter::operator ==

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 72 · prototype

```
bool FWorldPartitionActorFilter::operator ==(const FWorldPartitionActorFilter & Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362102)

Комментарий исходника

```
Operators.
```

<a id="sym-1391132"></a>

## FWorldPartitionActorFilter::operator !=

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 74 · function

```
bool FWorldPartitionActorFilter::operator !=(const FWorldPartitionActorFilter & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-1391133"></a>

## FWorldPartitionActorFilter::ExportTextItem

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 80 · prototype

```
bool FWorldPartitionActorFilter::ExportTextItem(FString & ValueStr,FWorldPartitionActorFilter const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362106)

Комментарий исходника

```
Needed for Copy/Paste/ResetToDefault
```

<a id="sym-1391134"></a>

## FWorldPartitionActorFilter::ImportTextItem

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 81 · prototype

```
bool FWorldPartitionActorFilter::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362107)

<a id="sym-1391135"></a>

## FWorldPartitionActorFilter::ToString

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 82 · prototype

```
FString FWorldPartitionActorFilter::ToString() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362105)

<a id="sym-1391136"></a>

## FWorldPartitionActorFilter::RequestFilterRefresh

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 84 · prototype

```
void FWorldPartitionActorFilter::RequestFilterRefresh(bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362097)

<a id="sym-1391137"></a>

## FWorldPartitionActorFilter::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 86 · prototype

```
FWorldPartitionActorFilter::DECLARE_MULTICAST_DELEGATE(FOnWorldPartitionActorFilterChanged)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPartitionActorFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1391138"></a>

## FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged

Source/Runtime/Engine/Public/WorldPartition/Filter/WorldPartitionActorFilter.h, строка 87 · function

```
FOnWorldPartitionActorFilterChanged & FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged()
```

Границы Ctags · строки 87–87

```
87 Возвращает OnWorldPartitionActorFilterChanged
```

<a id="sym-1391139"></a>

## AWorldPartitionCustomHLOD::AWorldPartitionCustomHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 16 · prototype

```
AWorldPartitionCustomHLOD::AWorldPartitionCustomHLOD(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362108)

<a id="sym-1391140"></a>

## AWorldPartitionCustomHLOD::GetUObject

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 19 · prototype

```
UObject * AWorldPartitionCustomHLOD::GetUObject() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362109)

Комментарий исходника

```
~Begin IWorldPartitionHLODObject interface
```

<a id="sym-1391141"></a>

## AWorldPartitionCustomHLOD::GetHLODLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 20 · prototype

```
ULevel * AWorldPartitionCustomHLOD::GetHLODLevel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362110)

<a id="sym-1391142"></a>

## AWorldPartitionCustomHLOD::GetHLODNameOrLabel

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 21 · prototype

```
FString AWorldPartitionCustomHLOD::GetHLODNameOrLabel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362111)

<a id="sym-1391143"></a>

## AWorldPartitionCustomHLOD::DoesRequireWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 22 · prototype

```
bool AWorldPartitionCustomHLOD::DoesRequireWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362112)

<a id="sym-1391144"></a>

## AWorldPartitionCustomHLOD::GetAssetsToWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 23 · prototype

```
TSet<UObject * > AWorldPartitionCustomHLOD::GetAssetsToWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362113)

<a id="sym-1391145"></a>

## AWorldPartitionCustomHLOD::SetVisibility

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 24 · prototype

```
void AWorldPartitionCustomHLOD::SetVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362115)

<a id="sym-1391146"></a>

## AWorldPartitionCustomHLOD::GetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 25 · prototype

```
const FGuid & AWorldPartitionCustomHLOD::GetSourceCellGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362117)

<a id="sym-1391147"></a>

## AWorldPartitionCustomHLOD::IsStandalone

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 26 · prototype

```
bool AWorldPartitionCustomHLOD::IsStandalone() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362118)

<a id="sym-1391148"></a>

## AWorldPartitionCustomHLOD::GetStandaloneHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 27 · prototype

```
const FGuid & AWorldPartitionCustomHLOD::GetStandaloneHLODGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362119)

<a id="sym-1391149"></a>

## AWorldPartitionCustomHLOD::IsCustomHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 28 · prototype

```
bool AWorldPartitionCustomHLOD::IsCustomHLOD() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362120)

<a id="sym-1391150"></a>

## AWorldPartitionCustomHLOD::GetCustomHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 29 · prototype

```
const FGuid & AWorldPartitionCustomHLOD::GetCustomHLODGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362121)

<a id="sym-1391151"></a>

## AWorldPartitionCustomHLOD::BeginPlay

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 33 · prototype

```
void AWorldPartitionCustomHLOD::BeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362122)

Комментарий исходника

```
~Begin AActor Interface
```

<a id="sym-1391152"></a>

## AWorldPartitionCustomHLOD::EndPlay

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 34 · prototype

```
void AWorldPartitionCustomHLOD::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362123)

<a id="sym-1391153"></a>

## AWorldPartitionCustomHLOD::PreSave

Source/Runtime/Engine/Public/WorldPartition/HLOD/CustomHLODActor.h, строка 39 · prototype

```
void AWorldPartitionCustomHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362124)

<a id="sym-1391154"></a>

## FWorldPartitionDestructibleHLODDamagedActorState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 23 · prototype

```
FWorldPartitionDestructibleHLODDamagedActorState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391155"></a>

## FWorldPartitionDestructibleHLODDamagedActorState::FWorldPartitionDestructibleHLODDamagedActorState

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 28 · function

```
FWorldPartitionDestructibleHLODDamagedActorState::FWorldPartitionDestructibleHLODDamagedActorState()
```

AST · строки 28–32

```
29 Инициализирует — : ActorIndex(INDEX_NONE) , ActorHealth(MAX_HEALTH)
31 Пустое тело функции.
```

<a id="sym-1391156"></a>

## FWorldPartitionDestructibleHLODDamagedActorState::FWorldPartitionDestructibleHLODDamagedActorState

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 34 · function

```
FWorldPartitionDestructibleHLODDamagedActorState::FWorldPartitionDestructibleHLODDamagedActorState(int32 InActorIndex)
```

AST · строки 34–38

```
35 Инициализирует — : ActorIndex(InActorIndex) , ActorHealth(MAX_HEALTH)
37 Пустое тело функции.
```

<a id="sym-1391157"></a>

## FWorldPartitionDestructibleHLODDamagedActorState::operator ==

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 40 · function

```
bool FWorldPartitionDestructibleHLODDamagedActorState::operator ==(const FWorldPartitionDestructibleHLODDamagedActorState & Other) const
```

AST · строки 40–43

```
42 Возвращает ActorIndex == Other.ActorIndex && ActorHealth == Other.ActorHealth
```

<a id="sym-1391158"></a>

## FWorldPartitionDestructibleHLODState::NetDeltaSerialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 60 · function

```
bool FWorldPartitionDestructibleHLODState::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 60–63

```
62 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FWorldPartitionDestructibleHLODDamagedActorState, FWorldPartitionDestructibleHLODState>(DamagedActors, DeltaParms, *this)
```

<a id="sym-1391159"></a>

## FWorldPartitionDestructibleHLODState::Initialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 65 · prototype

```
void FWorldPartitionDestructibleHLODState::Initialize(UWorldPartitionDestructibleHLODComponent * InDestructibleHLODComponent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362128)

<a id="sym-1391160"></a>

## FWorldPartitionDestructibleHLODState::SetActorHealth

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 66 · prototype

```
void FWorldPartitionDestructibleHLODState::SetActorHealth(int32 InActorIndex,uint8 InActorHealth)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362129)

<a id="sym-1391161"></a>

## FWorldPartitionDestructibleHLODState::IsClient

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 68 · function

```
const bool FWorldPartitionDestructibleHLODState::IsClient() const
```

AST · строки 68–68

```
68 Возвращает bIsClient
```

<a id="sym-1391162"></a>

## FWorldPartitionDestructibleHLODState::IsServer

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 69 · function

```
const bool FWorldPartitionDestructibleHLODState::IsServer() const
```

AST · строки 69–69

```
69 Возвращает bIsServer
```

<a id="sym-1391163"></a>

## FWorldPartitionDestructibleHLODState::PostReplicatedAdd

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 72 · prototype

```
void FWorldPartitionDestructibleHLODState::PostReplicatedAdd(const TArrayView<int32> & AddedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362131)

Комментарий исходника

```
~ FFastArraySerializer Contract Begin
```

<a id="sym-1391164"></a>

## FWorldPartitionDestructibleHLODState::PostReplicatedChange

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 73 · prototype

```
void FWorldPartitionDestructibleHLODState::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362132)

<a id="sym-1391165"></a>

## FWorldPartitionDestructibleHLODState::ApplyDamagedActorState

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 77 · prototype

```
void FWorldPartitionDestructibleHLODState::ApplyDamagedActorState(int32 DamagedActorIndex)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362133)

<a id="sym-1391166"></a>

## FComponentInstanceMapping::Make

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 110 · function

```
FComponentInstanceMapping FComponentInstanceMapping::Make(uint32 ComponentIndex,uint32 InstanceStart,uint32 InstanceCount)
```

AST · строки 110–118

```
112 Вызывает checkf((ComponentIndex & ~kComponentIndexMask) == 0, TEXT("ComponentIndex exceeds %u bits"), kComponentIndexBits)
113 Вызывает checkf((InstanceCount & ~kItemCountMask) == 0, TEXT("InstanceCount exceeds %u bits"), kItemCountBits)
114 Объявляет — FComponentInstanceMapping Mapping;
115 Записывает в Mapping.A значение ((ComponentIndex & kComponentIndexMask) << kComponentIndexShift) | (InstanceCount & kItemCountMask)
116 Записывает в Mapping.B значение InstanceStart
117 Возвращает Mapping
```

<a id="sym-1391167"></a>

## FComponentInstanceMapping::Decode

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 120 · function

```
void FComponentInstanceMapping::Decode(uint32 & ComponentIndex,uint32 & OutInstanceStart,uint32 & OutInstanceCount) const
```

AST · строки 120–125

```
122 Записывает в ComponentIndex значение (A >> kComponentIndexShift) & kComponentIndexMask
123 Записывает в OutInstanceCount значение A & kItemCountMask
124 Записывает в OutInstanceStart значение B
```

<a id="sym-1391168"></a>

## FActorInstanceMappingsRef::MakeMappingRange

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 162 · function

```
FActorInstanceMappingsRef FActorInstanceMappingsRef::MakeMappingRange(uint32 RangeOffset,uint32 RangeCount)
```

AST · строки 162–169

```
164 Вызывает checkf((RangeOffset & ~kRangeOffsetMask) == 0, TEXT("RangeOffset exceeds available storage"))
165 Объявляет — FActorInstanceMappingsRef Mapping;
166 Записывает в Mapping.A значение (RangeOffset & kRangeOffsetMask)
167 Записывает в Mapping.B значение RangeCount
168 Возвращает Mapping
```

<a id="sym-1391169"></a>

## FActorInstanceMappingsRef::MakeMappingInline

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 171 · function

```
FActorInstanceMappingsRef FActorInstanceMappingsRef::MakeMappingInline(uint32 ComponentIndex,uint32 InstanceStart,uint32 InstanceCount)
```

AST · строки 171–181

```
173 Вызывает checkf((ComponentIndex & ~kComponentIndexMask) == 0, TEXT("ComponentIndex exceeds %u bits"), kComponentIndexBits)
174 Вызывает checkf((InstanceCount & ~kItemCountMask) == 0, TEXT("InstanceCount exceeds %u bits"), kItemCountBits)
175 Объявляет — FActorInstanceMappingsRef Mapping;
176 Записывает в Mapping.A значение kInlineTagMask | ((ComponentIndex & kComponentIndexMask) << kComponentIndexShift) | (InstanceCount & kItemCountMask)
179 Записывает в Mapping.B значение InstanceStart
180 Возвращает Mapping
```

<a id="sym-1391170"></a>

## FActorInstanceMappingsRef::IsInline

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 183 · function

```
bool FActorInstanceMappingsRef::IsInline() const
```

AST · строки 183–186

```
185 Возвращает (A & kInlineTagMask) != 0
```

<a id="sym-1391171"></a>

## FActorInstanceMappingsRef::GetComponentsMappingRange

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 188 · function

```
void FActorInstanceMappingsRef::GetComponentsMappingRange(uint32 & OutRangeOffset,uint32 & OutRangeCount) const
```

AST · строки 188–193

```
190 Вызывает check(!IsInline())
191 Записывает в OutRangeOffset значение (A & kRangeOffsetMask)
192 Записывает в OutRangeCount значение B
```

<a id="sym-1391172"></a>

## FActorInstanceMappingsRef::GetInline

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 195 · function

```
void FActorInstanceMappingsRef::GetInline(uint32 & OutComponentIndex,uint32 & OutInstanceStart,uint32 & OutInstanceCount) const
```

AST · строки 195–201

```
197 Вызывает check(IsInline())
198 Записывает в OutComponentIndex значение (A >> kComponentIndexShift) & kComponentIndexMask
199 Записывает в OutInstanceCount значение A & kItemCountMask
200 Записывает в OutInstanceStart значение B
```

<a id="sym-1391173"></a>

## FHLODInstancingPackedMappingData::ForEachActorInstancingMapping

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 248 · function

```
void FHLODInstancingPackedMappingData::ForEachActorInstancingMapping(uint32 InActorIndex,TFunctionRef<void (UHLODInstancedStaticMeshComponent *,uint32,uint32)> InFunc) const
```

AST · строки 248–274

```
250 Если (const FActorInstanceMappingsRef* ActorMappingData = PerActorMappingData.Find(InActorIndex))
252   Если (ActorMappingData->IsInline())
254     Объявляет — uint32 ComponentIndex, InstanceStart, InstanceCount;
255     Вызывает ActorMappingData->GetInline(ComponentIndex, InstanceStart, InstanceCount)
257     Вызывает InFunc(ISMCs[ComponentIndex], InstanceStart, InstanceCount)
259   Иначе
261     Объявляет — uint32 RangeOffset, RangeCount;
262     Вызывает ActorMappingData->GetComponentsMappingRange(RangeOffset, RangeCount)
264     Цикл — for (uint32 i = 0; i < RangeCount; ++i)
266       Объявляет — const FComponentInstanceMapping& It = ComponentsMapping[RangeOffset + i];
267       Объявляет — uint32 ComponentIndex, InstanceStart, InstanceCount;
268       Вызывает It.Decode(ComponentIndex, InstanceStart, InstanceCount)
270       Вызывает InFunc(ISMCs[ComponentIndex], InstanceStart, InstanceCount)
```

<a id="sym-1391174"></a>

## UWorldPartitionDestructibleHLODComponent::GetDestructibleActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 284 · prototype

```
const TArray<FName> & UWorldPartitionDestructibleHLODComponent::GetDestructibleActors() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362127)

<a id="sym-1391175"></a>

## UWorldPartitionDestructibleHLODComponent::DestroyActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 285 · prototype

```
void UWorldPartitionDestructibleHLODComponent::DestroyActor(int32 ActorIndex)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362137)

<a id="sym-1391176"></a>

## UWorldPartitionDestructibleHLODComponent::DamageActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 286 · prototype

```
void UWorldPartitionDestructibleHLODComponent::DamageActor(int32 ActorIndex,float DamagePercent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362138)

<a id="sym-1391177"></a>

## UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 287 · prototype

```
void UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState(int32 ActorIndex,const uint8 ActorHealth)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362139)

<a id="sym-1391178"></a>

## UWorldPartitionDestructibleHLODComponent::OnDestructionStateUpdated

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 288 · prototype

```
void UWorldPartitionDestructibleHLODComponent::OnDestructionStateUpdated()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362136)

<a id="sym-1391179"></a>

## UWorldPartitionDestructibleHLODComponent::SetDestructibleActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 291 · prototype

```
void UWorldPartitionDestructibleHLODComponent::SetDestructibleActors(const TArray<FName> & InDestructibleActors)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362145)

<a id="sym-1391180"></a>

## UWorldPartitionDestructibleHLODComponent::SetDestructibleHLODMaterial

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 292 · prototype

```
void UWorldPartitionDestructibleHLODComponent::SetDestructibleHLODMaterial(UMaterialInterface * InDestructibleMaterial)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362146)

<a id="sym-1391181"></a>

## UWorldPartitionDestructibleHLODComponent::SetHLODInstancingPackedMappingData

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 293 · prototype

```
void UWorldPartitionDestructibleHLODComponent::SetHLODInstancingPackedMappingData(FHLODInstancingPackedMappingData && InHLODInstancingPackedMappingData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362147)

<a id="sym-1391182"></a>

## UWorldPartitionDestructibleHLODComponent::BeginPlay

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 297 · prototype

```
void UWorldPartitionDestructibleHLODComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362135)

<a id="sym-1391183"></a>

## UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 299 · prototype

```
void UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362141)

<a id="sym-1391184"></a>

## UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture

Source/Runtime/Engine/Public/WorldPartition/HLOD/DestructibleHLODComponent.h, строка 300 · prototype

```
void UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362143)

<a id="sym-1391185"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHLODHash,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1391186"></a>

## FExportHLODAssetsParams::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 55 · prototype

```
FExportHLODAssetsParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391187"></a>

## AWorldPartitionHLOD::GetLODLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 77 · function

```
uint32 AWorldPartitionHLOD::GetLODLevel() const
```

AST · строки 77–77

```
77 Возвращает LODLevel
```

<a id="sym-1391188"></a>

## AWorldPartitionHLOD::IsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 80 · function

```
bool AWorldPartitionHLOD::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-1391189"></a>

## AWorldPartitionHLOD::GetUObject

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 84 · function

```
UObject * AWorldPartitionHLOD::GetUObject() const
```

AST · строки 84–84

```
84 Возвращает const_cast<AWorldPartitionHLOD*>(this)
```

<a id="sym-1391190"></a>

## AWorldPartitionHLOD::GetHLODLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 85 · prototype

```
ULevel * AWorldPartitionHLOD::GetHLODLevel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362151)

<a id="sym-1391191"></a>

## AWorldPartitionHLOD::GetHLODNameOrLabel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 86 · prototype

```
FString AWorldPartitionHLOD::GetHLODNameOrLabel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362152)

<a id="sym-1391192"></a>

## AWorldPartitionHLOD::DoesRequireWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 87 · function

```
bool AWorldPartitionHLOD::DoesRequireWarmup() const
```

AST · строки 87–87

```
87 Возвращает bRequireWarmup
```

<a id="sym-1391193"></a>

## AWorldPartitionHLOD::GetAssetsToWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 88 · prototype

```
TSet<UObject * > AWorldPartitionHLOD::GetAssetsToWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362160)

<a id="sym-1391194"></a>

## AWorldPartitionHLOD::SetVisibility

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 89 · prototype

```
void AWorldPartitionHLOD::SetVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362158)

<a id="sym-1391195"></a>

## AWorldPartitionHLOD::GetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 90 · prototype

```
const FGuid & AWorldPartitionHLOD::GetSourceCellGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362153)

<a id="sym-1391196"></a>

## AWorldPartitionHLOD::IsStandalone

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 91 · prototype

```
bool AWorldPartitionHLOD::IsStandalone() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362154)

<a id="sym-1391197"></a>

## AWorldPartitionHLOD::GetStandaloneHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 92 · prototype

```
const FGuid & AWorldPartitionHLOD::GetStandaloneHLODGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362155)

<a id="sym-1391198"></a>

## AWorldPartitionHLOD::IsCustomHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 93 · prototype

```
bool AWorldPartitionHLOD::IsCustomHLOD() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362156)

<a id="sym-1391199"></a>

## AWorldPartitionHLOD::GetCustomHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 94 · prototype

```
const FGuid & AWorldPartitionHLOD::GetCustomHLODGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362157)

<a id="sym-1391200"></a>

## AWorldPartitionHLOD::SetHLODComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 100 · prototype

```
void AWorldPartitionHLOD::SetHLODComponents(const TArray<UActorComponent * > & InHLODComponents)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362183)

<a id="sym-1391201"></a>

## AWorldPartitionHLOD::SetSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 102 · prototype

```
void AWorldPartitionHLOD::SetSourceActors(UWorldPartitionHLODSourceActors * InSourceActors)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362185)

<a id="sym-1391202"></a>

## AWorldPartitionHLOD::GetSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 103 · prototype

```
UWorldPartitionHLODSourceActors * AWorldPartitionHLOD::GetSourceActors()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362187)

<a id="sym-1391203"></a>

## AWorldPartitionHLOD::GetSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 104 · prototype

```
const UWorldPartitionHLODSourceActors * AWorldPartitionHLOD::GetSourceActors() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362186)

<a id="sym-1391204"></a>

## AWorldPartitionHLOD::SetInputStats

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 106 · prototype

```
void AWorldPartitionHLOD::SetInputStats(const FHLODBuildInputStats & InInputStats)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362188)

<a id="sym-1391205"></a>

## AWorldPartitionHLOD::GetInputStats

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 107 · prototype

```
const FHLODBuildInputStats & AWorldPartitionHLOD::GetInputStats() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362189)

<a id="sym-1391206"></a>

## AWorldPartitionHLOD::SetRequireWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 109 · function

```
void AWorldPartitionHLOD::SetRequireWarmup(bool InRequireWarmup)
```

Выполняет присваивание bRequireWarmup из InRequireWarmup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в bRequireWarmup значение InRequireWarmup
```

<a id="sym-1391207"></a>

## AWorldPartitionHLOD::SetIsStandalone

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 110 · prototype

```
void AWorldPartitionHLOD::SetIsStandalone(bool bInIsStandalone)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362191)

<a id="sym-1391208"></a>

## AWorldPartitionHLOD::SetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 112 · prototype

```
void AWorldPartitionHLOD::SetSourceCellGuid(const FGuid & InSourceCellGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362190)

<a id="sym-1391209"></a>

## AWorldPartitionHLOD::SetLODLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 113 · function

```
void AWorldPartitionHLOD::SetLODLevel(uint32 InLODLevel)
```

Выполняет присваивание LODLevel из InLODLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в LODLevel значение InLODLevel
```

<a id="sym-1391210"></a>

## AWorldPartitionHLOD::GetHLODBounds

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 115 · prototype

```
const FBox & AWorldPartitionHLOD::GetHLODBounds() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362192)

<a id="sym-1391211"></a>

## AWorldPartitionHLOD::SetHLODBounds

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 116 · prototype

```
void AWorldPartitionHLOD::SetHLODBounds(const FBox & InBounds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362193)

<a id="sym-1391212"></a>

## AWorldPartitionHLOD::GetMinVisibleDistance

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 118 · function

```
double AWorldPartitionHLOD::GetMinVisibleDistance() const
```

AST · строки 118–118

```
118 Возвращает MinVisibleDistance
```

<a id="sym-1391213"></a>

## AWorldPartitionHLOD::SetMinVisibleDistance

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 119 · function

```
void AWorldPartitionHLOD::SetMinVisibleDistance(double InMinVisibleDistance)
```

Выполняет присваивание MinVisibleDistance из InMinVisibleDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в MinVisibleDistance значение InMinVisibleDistance
```

<a id="sym-1391214"></a>

## AWorldPartitionHLOD::GetHLODResourcesPackagePath

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 121 · function

```
FName AWorldPartitionHLOD::GetHLODResourcesPackagePath() const
```

AST · строки 121–121

```
121 Возвращает HLODResourcesPackagePath
```

<a id="sym-1391215"></a>

## AWorldPartitionHLOD::SetHLODResourcesPackagePath

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 122 · function

```
void AWorldPartitionHLOD::SetHLODResourcesPackagePath(FName InHLODResourcesPackagePath)
```

Выполняет присваивание HLODResourcesPackagePath из InHLODResourcesPackagePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в HLODResourcesPackagePath значение InHLODResourcesPackagePath
```

<a id="sym-1391216"></a>

## AWorldPartitionHLOD::GetHLODResourcesPackage

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 124 · prototype

```
UPackage * AWorldPartitionHLOD::GetHLODResourcesPackage() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362194)

<a id="sym-1391217"></a>

## AWorldPartitionHLOD::BuildHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 126 · prototype

```
bool AWorldPartitionHLOD::BuildHLOD(bool bForceBuild=false)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362197)

<a id="sym-1391218"></a>

## AWorldPartitionHLOD::ShouldBuildHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 127 · prototype

```
bool AWorldPartitionHLOD::ShouldBuildHLOD() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362198)

<a id="sym-1391219"></a>

## AWorldPartitionHLOD::GetStat

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 129 · prototype

```
int64 AWorldPartitionHLOD::GetStat(FName InStatName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362196)

<a id="sym-1391220"></a>

## AWorldPartitionHLOD::SetStat

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 130 · function

```
void AWorldPartitionHLOD::SetStat(FName InStatName,int64 InStatValue)
```

Передаёт управление HLODStats.Add с аргументами InStatName, InStatValue. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает HLODStats.Add(InStatName, InStatValue)
```

<a id="sym-1391221"></a>

## AWorldPartitionHLOD::ResetStats

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 131 · function

```
void AWorldPartitionHLOD::ResetStats()
```

Передаёт управление HLODStats.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает HLODStats.Reset()
```

<a id="sym-1391222"></a>

## AWorldPartitionHLOD::GetHLODBuildEventDelegate

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 133 · prototype

```
FWorldPartitionHLODBuildEventDelegate & AWorldPartitionHLOD::GetHLODBuildEventDelegate()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362199)

<a id="sym-1391223"></a>

## AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 134 · prototype

```
FWorldPartitionHLODActorEditorRegisteredDelegate & AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362200)

<a id="sym-1391224"></a>

## AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 135 · prototype

```
FWorldPartitionHLODActorEditorUnregisteredDelegate & AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362201)

<a id="sym-1391225"></a>

## AWorldPartitionHLOD::ExportHLODAssets

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 138 · prototype

```
TArray<UObject * > AWorldPartitionHLOD::ExportHLODAssets(const struct FExportHLODAssetsParams & ExportHLODAssetsParams,FString & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362205)

<a id="sym-1391226"></a>

## AWorldPartitionHLOD::UpdateHLODBuildReportHeader

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 140 · prototype

```
void AWorldPartitionHLOD::UpdateHLODBuildReportHeader()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362203)

<a id="sym-1391227"></a>

## AWorldPartitionHLOD::UpdateHLODBuildReportContent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 141 · prototype

```
void AWorldPartitionHLOD::UpdateHLODBuildReportContent()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362204)

<a id="sym-1391228"></a>

## AWorldPartitionHLOD::GetHLODRebuildPolicyDataSet

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 143 · prototype

```
const FHLODRebuildPolicyDataSet & AWorldPartitionHLOD::GetHLODRebuildPolicyDataSet() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362208)

<a id="sym-1391229"></a>

## AWorldPartitionHLOD::SetHLODRebuildPolicyDataSet

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 144 · prototype

```
void AWorldPartitionHLOD::SetHLODRebuildPolicyDataSet(const FHLODRebuildPolicyDataSet & InHLODRebuildPolicyDataSet)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362209)

<a id="sym-1391230"></a>

## AWorldPartitionHLOD::GetHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 147 · function

```
uint32 AWorldPartitionHLOD::GetHLODHash() const
```

AST · строки 147–147

```
147 Возвращает HLODHash_DEPRECATED
```

<a id="sym-1391231"></a>

## AWorldPartitionHLOD::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 149 · function

```
uint32 AWorldPartitionHLOD::ComputeHLODHash() const
```

AST · строки 149–149

```
149 Возвращает 0
```

<a id="sym-1391232"></a>

## AWorldPartitionHLOD::SetHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 151 · function

```
void AWorldPartitionHLOD::SetHLODHash(uint32 InHLODHash,const FString & InHLODBuildReportContent)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1391233"></a>

## AWorldPartitionHLOD::UpdateHLODBuildReportContent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 153 · prototype

```
void AWorldPartitionHLOD::UpdateHLODBuildReportContent(const FString & InHLODBuildReportContent)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1110](symbols-1363.md#sym-1362209)

<a id="sym-1391234"></a>

## AWorldPartitionHLOD::GetStats

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 156 · function

```
const FStats & AWorldPartitionHLOD::GetStats() const
```

Границы Ctags · строки 156–156

```
156 Возвращает HLODStats
```

<a id="sym-1391235"></a>

## AWorldPartitionHLOD::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 162 · prototype

```
void AWorldPartitionHLOD::BeginDestroy()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362171)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1391236"></a>

## AWorldPartitionHLOD::Serialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 163 · prototype

```
void AWorldPartitionHLOD::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362164)

<a id="sym-1391237"></a>

## AWorldPartitionHLOD::IsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 164 · prototype

```
bool AWorldPartitionHLOD::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362165)

<a id="sym-1391238"></a>

## AWorldPartitionHLOD::NeedsLoadForServer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 165 · prototype

```
bool AWorldPartitionHLOD::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362166)

<a id="sym-1391239"></a>

## AWorldPartitionHLOD::PostLoad

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 166 · prototype

```
void AWorldPartitionHLOD::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362167)

<a id="sym-1391240"></a>

## AWorldPartitionHLOD::PreSave

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 168 · prototype

```
void AWorldPartitionHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362168)

<a id="sym-1391241"></a>

## AWorldPartitionHLOD::RerunConstructionScripts

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 169 · prototype

```
void AWorldPartitionHLOD::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362180)

<a id="sym-1391242"></a>

## AWorldPartitionHLOD::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 170 · function

```
bool AWorldPartitionHLOD::CanEditChange(const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-1391243"></a>

## AWorldPartitionHLOD::CanEditChangeComponent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 171 · function

```
bool AWorldPartitionHLOD::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1391244"></a>

## AWorldPartitionHLOD::PostInitProperties

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 176 · prototype

```
void AWorldPartitionHLOD::PostInitProperties()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362170)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1391245"></a>

## AWorldPartitionHLOD::PreRegisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 177 · prototype

```
void AWorldPartitionHLOD::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362175)

<a id="sym-1391246"></a>

## AWorldPartitionHLOD::PostRegisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 178 · prototype

```
void AWorldPartitionHLOD::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362178)

<a id="sym-1391247"></a>

## AWorldPartitionHLOD::PostUnregisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 179 · prototype

```
void AWorldPartitionHLOD::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362179)

<a id="sym-1391248"></a>

## AWorldPartitionHLOD::BeginPlay

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 180 · prototype

```
void AWorldPartitionHLOD::BeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362162)

<a id="sym-1391249"></a>

## AWorldPartitionHLOD::EndPlay

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 181 · prototype

```
void AWorldPartitionHLOD::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362163)

<a id="sym-1391250"></a>

## AWorldPartitionHLOD::SupportsIncrementalPreRegisterComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 182 · function

```
bool AWorldPartitionHLOD::SupportsIncrementalPreRegisterComponents() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-1391251"></a>

## AWorldPartitionHLOD::SupportsIncrementalPreUnregisterComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 186 · function

```
bool AWorldPartitionHLOD::SupportsIncrementalPreUnregisterComponents() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–189

```
188 Возвращает false
```

<a id="sym-1391252"></a>

## AWorldPartitionHLOD::IsComponentRelevantForNavigation

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 190 · function

```
bool AWorldPartitionHLOD::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–193

```
192 Возвращает false
```

<a id="sym-1391253"></a>

## AWorldPartitionHLOD::IsRuntimeOnly

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 194 · function

```
bool AWorldPartitionHLOD::IsRuntimeOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–194

```
194 Возвращает true
```

<a id="sym-1391254"></a>

## AWorldPartitionHLOD::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 196 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldPartitionHLOD::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362182)

<a id="sym-1391255"></a>

## AWorldPartitionHLOD::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 197 · prototype

```
void AWorldPartitionHLOD::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362195)

<a id="sym-1391256"></a>

## AWorldPartitionHLOD::ShouldImport

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 199 · function

```
bool AWorldPartitionHLOD::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–199

```
199 Возвращает false
```

<a id="sym-1391257"></a>

## AWorldPartitionHLOD::IsLockLocation

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 200 · function

```
bool AWorldPartitionHLOD::IsLockLocation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-1391258"></a>

## AWorldPartitionHLOD::IsUserManaged

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 201 · function

```
bool AWorldPartitionHLOD::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–201

```
201 Возвращает false
```

<a id="sym-1391259"></a>

## AWorldPartitionHLOD::IsActorLabelEditable

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 202 · function

```
bool AWorldPartitionHLOD::IsActorLabelEditable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1391260"></a>

## AWorldPartitionHLOD::OnWorldCleanup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 208 · prototype

```
void AWorldPartitionHLOD::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362181)

<a id="sym-1391261"></a>

## AWorldPartitionHLOD::GenerateHLODBuildReportHeaderString

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 209 · prototype

```
FString AWorldPartitionHLOD::GenerateHLODBuildReportHeaderString() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362202)

<a id="sym-1391262"></a>

## AWorldPartitionHLOD::OnForceDisableShadowsCVarChanged

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 212 · prototype

```
void AWorldPartitionHLOD::OnForceDisableShadowsCVarChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362172)

<a id="sym-1391263"></a>

## AWorldPartitionHLOD::ApplyCastShadowToComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 213 · prototype

```
void AWorldPartitionHLOD::ApplyCastShadowToComponents(bool bInShouldCastShadows)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362173)

<a id="sym-1391264"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActor.h, строка 277 · prototype

```
DEFINE_ACTORDESC_TYPE(AWorldPartitionHLOD,FHLODActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1391265"></a>

## FHLODActorDesc::GetChildHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 28 · function

```
const TArray<FGuid> & FHLODActorDesc::GetChildHLODActors() const
```

Границы Ctags · строки 28–28

```
28 Возвращает ChildHLODActors
```

<a id="sym-1391266"></a>

## FHLODActorDesc::GetExternalChildHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 29 · function

```
const TArray<FGuid> & FHLODActorDesc::GetExternalChildHLODActors() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ExternalChildHLODActors
```

<a id="sym-1391267"></a>

## FHLODActorDesc::GetSourceHLODLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 30 · function

```
const FTopLevelAssetPath & FHLODActorDesc::GetSourceHLODLayer() const
```

Границы Ctags · строки 30–30

```
30 Возвращает SourceHLODLayer
```

<a id="sym-1391268"></a>

## FHLODActorDesc::GetStats

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 31 · function

```
const FStats & FHLODActorDesc::GetStats() const
```

Границы Ctags · строки 31–31

```
31 Возвращает HLODStats
```

<a id="sym-1391269"></a>

## FHLODActorDesc::GetStat

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 32 · prototype

```
int64 FHLODActorDesc::GetStat(FName InStatName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362211)

<a id="sym-1391270"></a>

## FHLODActorDesc::EqualsUnbuilt

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 35 · prototype

```
bool FHLODActorDesc::EqualsUnbuilt(const FHLODActorDesc & Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362216)

Комментарий исходника

```
Test if HLOD actor descriptors are equals, but without considering properties that may change after the HLOD actor is built.
```

<a id="sym-1391271"></a>

## FHLODActorDesc::FHLODActorDesc

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 38 · prototype

```
FHLODActorDesc::FHLODActorDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362210)

<a id="sym-1391272"></a>

## FHLODActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 41 · prototype

```
void FHLODActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362212)

Комментарий исходника

```
~ Begin FWorldPartitionActorDesc Interface.
```

<a id="sym-1391273"></a>

## FHLODActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 42 · prototype

```
bool FHLODActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362215)

<a id="sym-1391274"></a>

## FHLODActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 43 · function

```
uint32 FHLODActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FHLODActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает sizeof(FHLODActorDesc)
```

<a id="sym-1391275"></a>

## FHLODActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 44 · prototype

```
void FHLODActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362214)

<a id="sym-1391276"></a>

## FHLODActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorDesc.h, строка 45 · prototype

```
bool FHLODActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362217)

<a id="sym-1391277"></a>

## UHLODActorExternalResources::PreSave

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODActorExternalResources.h, строка 20 · prototype

```
void UHLODActorExternalResources::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362218)

<a id="sym-1391278"></a>

## UWorldPartitionHLODBlueprintLibrary::BuildHLODForActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBlueprintLibrary.h, строка 16 · prototype

```
bool UWorldPartitionHLODBlueprintLibrary::BuildHLODForActors(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362219)

<a id="sym-1391279"></a>

## UWorldPartitionHLODBlueprintLibrary::BuildHLODForVolume

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBlueprintLibrary.h, строка 19 · prototype

```
bool UWorldPartitionHLODBlueprintLibrary::BuildHLODForVolume(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362220)

<a id="sym-1391280"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHLODBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1391281"></a>

## UHLODBuilderSettings::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 34 · function

```
void UHLODBuilderSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1391282"></a>

## UHLODBuilderSettings::IsReusingSourceMaterials

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 41 · function

```
bool UHLODBuilderSettings::IsReusingSourceMaterials() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1391283"></a>

## UHLODBuilderSettings::GetCRC

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 44 · function

```
uint32 UHLODBuilderSettings::GetCRC() const
```

AST · строки 44–44

```
44 Возвращает 0
```

<a id="sym-1391284"></a>

## UHLODBuilder::SetHLODBuilderSettings

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 129 · prototype

```
void UHLODBuilder::SetHLODBuilderSettings(const UHLODBuilderSettings * InHLODBuilderSettings)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362226)

Комментарий исходника

```
Provide builder settings before a Build.
```

<a id="sym-1391285"></a>

## UHLODBuilder::Build

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 135 · prototype

```
FHLODBuildResult UHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362238)

Комментарий исходника

```
Build an HLOD representation of the input actors.
Components returned by this method needs to be properly outered & assigned to your target (HLOD) actor.
```

<a id="sym-1391286"></a>

## UHLODBuilder::Build

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 138 · function

```
TArray<UActorComponent * > UHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<AActor * > & InSourceActors) const
```

AST · строки 138–138

```
138 Возвращает Build(InHLODBuildContext).HLODComponents
```

<a id="sym-1391287"></a>

## UHLODBuilder::GetSettingsClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 143 · prototype

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilder::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362225)

Комментарий исходника

```
Return the setting subclass associated with this builder.
```

<a id="sym-1391288"></a>

## UHLODBuilder::RequiresWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 151 · prototype

```
bool UHLODBuilder::RequiresWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362227)

Комментарий исходника

```
Should return true if components generated from this builder need a warmup phase before being made visible.
If your components are using virtual textures or Nanite meshes, this should return true, as it will be necessary
to warmup the VT & Nanite caches before transitionning to HLOD. Otherwise, it's likely the initial first frames
could show a low resolution texture or mesh.
```

<a id="sym-1391289"></a>

## UHLODBuilder::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 161 · prototype

```
bool UHLODBuilder::ComputeHLODHash(class FHLODHashBuilder & InHashBuilder,const UActorComponent * InSourceComponent) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362228)

Комментарий исходника

```
For a given component, compute a unique hash from the properties that are relevant to HLOD generation.
Used to detect changes to the source components of an HLOD.
The base version can only support hashing of static mesh components. HLOD builder subclasses
should override this method and compute the hash of component types they support as input.
The provided hash builder state will be updated to reflect the hashed content.
Will return true if an hash could be computed, false otherwise.
```

<a id="sym-1391290"></a>

## UHLODBuilder::Build

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 166 · prototype

```
TArray<UActorComponent * > UHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

Явное объявление · строки 166–166

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391291"></a>

## UHLODBuilder::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 173 · prototype

```
void UHLODBuilder::ComputeHLODHash(class FHLODHashBuilder & HashBuilder,const TArray<UActorComponent * > & InSourceComponents)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362229)

Комментарий исходника

```
From a set of components, compute a unique hash from their properties that are relevant to HLOD generation.
Used to detect changes to the source actors and trigger an HLOD rebuild if necessary.
The provided hash builder state will be updated to reflect the hashed content.
```

<a id="sym-1391292"></a>

## UHLODBuilder::GetInstancedStaticMeshComponentClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 178 · prototype

```
TSubclassOf<UHLODInstancedStaticMeshComponent> UHLODBuilder::GetInstancedStaticMeshComponentClass()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362230)

Комментарий исходника

```
Get the InstancedStaticMeshComponent subclass that should be used when creating instanced static mesh HLODs.
```

<a id="sym-1391293"></a>

## UHLODBuilder::GetInstancedSkinnedMeshComponentClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 183 · prototype

```
TSubclassOf<UHLODInstancedSkinnedMeshComponent> UHLODBuilder::GetInstancedSkinnedMeshComponentClass()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362231)

Комментарий исходника

```
Get the InstancedStaticMeshComponent subclass that should be used when creating instanced skinned mesh HLODs.
```

<a id="sym-1391294"></a>

## UHLODBuilder::ShouldIgnoreBatchingPolicy

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 186 · function

```
bool UHLODBuilder::ShouldIgnoreBatchingPolicy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1391295"></a>

## UHLODBuilder::BatchInstances

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 188 · prototype

```
TArray<UActorComponent * > UHLODBuilder::BatchInstances(const TArray<UActorComponent * > & InSourceComponents)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362233)

<a id="sym-1391296"></a>

## UHLODBuilder::BatchInstances

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 189 · prototype

```
TArray<UActorComponent * > UHLODBuilder::BatchInstances(const TArray<UActorComponent * > & InSourceComponents,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362235)

<a id="sym-1391297"></a>

## UHLODBuilder::FilterComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 192 · function

```
TArray<TComponentClass * > UHLODBuilder::FilterComponents(const TArray<UActorComponent * > & InSourceComponents)
```

AST · строки 192–202

```
194 Объявляет — TArray<TComponentClass*> FilteredComponents;
195 Вызывает FilteredComponents.Reserve(InSourceComponents.Num())
196 Вызывает Algo::TransformIf(InSourceComponents, FilteredComponents, [](UActorComponent* SourceComponent) { return Cast<TComponentClass>(SourceComponent); }, [](UActorComponent* SourceComponent) { return Cast<TComponentClass>(SourceComponent); })
197 Если (InSourceComponents.Num() != FilteredComponents.Num())
199   Вызывает UE_LOGF(LogHLODBuilder, Warning, "Excluding %d components from the HLOD build.", InSourceComponents.Num() - FilteredComponents.Num())
201 Возвращает FilteredComponents
```

<a id="sym-1391298"></a>

## UHLODBuilder::FilterComponents::__anondc9ff3d60102

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 196 · function

```
UHLODBuilder::FilterComponents::__anondc9ff3d60102(UActorComponent* SourceComponent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1391298)

<a id="sym-1391299"></a>

## UHLODBuilder::FilterComponents::__anondc9ff3d60202

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 196 · function

```
UHLODBuilder::FilterComponents::__anondc9ff3d60202(UActorComponent* SourceComponent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1391299)

<a id="sym-1391300"></a>

## UNullHLODBuilder::RequiresWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 229 · function

```
bool UNullHLODBuilder::RequiresWarmup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–229

```
229 Возвращает false
```

<a id="sym-1391301"></a>

## UNullHLODBuilder::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 230 · function

```
bool UNullHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const UActorComponent * InSourceComponent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1391302"></a>

## UNullHLODBuilder::Build

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODBuilder.h, строка 231 · function

```
TArray<UActorComponent * > UNullHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 231–231

```
231 Возвращает {}
```

<a id="sym-1391303"></a>

## IHLODCreationFilter::~IHLODCreationFilter

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 17 · prototype

```
IHLODCreationFilter::~IHLODCreationFilter()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391304"></a>

## IHLODCreationFilter::IsActive

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 18 · prototype

```
bool IHLODCreationFilter::IsActive() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391305"></a>

## IHLODCreationFilter::PassesFilter

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 19 · prototype

```
bool IHLODCreationFilter::PassesFilter(const FHLODCreationFilterContext & InFilterContext) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391306"></a>

## UE::HLOD::CreationFilter::HasAnyActiveFilters

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 24 · prototype

```
UE_API bool UE::HLOD::CreationFilter::HasAnyActiveFilters(const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362240)

<a id="sym-1391307"></a>

## UE::HLOD::CreationFilter::PassesFilters

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 25 · prototype

```
UE_API bool UE::HLOD::CreationFilter::PassesFilters(const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters,const FHLODCreationFilterContext & InFilterContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362242)

<a id="sym-1391308"></a>

## FHLODCreationVolumeFilter::FHLODCreationVolumeFilter

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 30 · prototype

```
FHLODCreationVolumeFilter::FHLODCreationVolumeFilter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391309"></a>

## FHLODCreationVolumeFilter::FHLODCreationVolumeFilter

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 31 · prototype

```
UE_API FHLODCreationVolumeFilter::FHLODCreationVolumeFilter(TArray<FBox> && InFilterVolumes)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362244)

<a id="sym-1391310"></a>

## FHLODCreationVolumeFilter::IsActive

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 33 · prototype

```
UE_API bool FHLODCreationVolumeFilter::IsActive() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362245)

<a id="sym-1391311"></a>

## FHLODCreationVolumeFilter::PassesFilter

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODCreationFilter.h, строка 34 · prototype

```
UE_API bool FHLODCreationVolumeFilter::PassesFilter(const FHLODCreationFilterContext & InFilterContext) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362246)

<a id="sym-1391312"></a>

## FWorldPartitionHLODDestructionTag::FWorldPartitionHLODDestructionTag

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 19 · function

```
FWorldPartitionHLODDestructionTag::FWorldPartitionHLODDestructionTag()
```

AST · строки 19–23

```
20 Инициализирует — : HLODDestructionComponent() , ActorIndex(INDEX_NONE)
22 Пустое тело функции.
```

<a id="sym-1391313"></a>

## FWorldPartitionHLODDestructionTag::IsValid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 25 · function

```
bool FWorldPartitionHLODDestructionTag::IsValid() const
```

AST · строки 25–28

```
27 Возвращает HLODDestructionComponent != nullptr && ActorIndex != INDEX_NONE
```

<a id="sym-1391314"></a>

## IWorldPartitionDestructibleInHLODInterface::SetHLODDestructionTag

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 51 · prototype

```
void IWorldPartitionDestructibleInHLODInterface::SetHLODDestructionTag(const FWorldPartitionHLODDestructionTag & InDestructionTag)
```

Явное объявление · строки 51–51

```
51 Событие IWorldPartitionDestructibleInHLODInterface::SetHLODDestructionTag допускает переопределение в Blueprint. Нативная точка реализации — SetHLODDestructionTag_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1391315"></a>

## IWorldPartitionDestructibleInHLODInterface::GetHLODDestructionTag

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 54 · prototype

```
FWorldPartitionHLODDestructionTag IWorldPartitionDestructibleInHLODInterface::GetHLODDestructionTag() const
```

Явное объявление · строки 54–54

```
54 Событие IWorldPartitionDestructibleInHLODInterface::GetHLODDestructionTag допускает переопределение в Blueprint. Нативная точка реализации — GetHLODDestructionTag_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1391316"></a>

## UWorldPartitionDestructibleInHLODSupportLibrary::DestroyInHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 65 · prototype

```
void UWorldPartitionDestructibleInHLODSupportLibrary::DestroyInHLOD(const TScriptInterface<IWorldPartitionDestructibleInHLODInterface> & DestructibleInHLOD)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362251)

<a id="sym-1391317"></a>

## UWorldPartitionDestructibleInHLODSupportLibrary::DamageInHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODDestruction.h, строка 68 · prototype

```
void UWorldPartitionDestructibleInHLODSupportLibrary::DamageInHLOD(const TScriptInterface<IWorldPartitionDestructibleInHLODInterface> & DestructibleInHLOD,float DamagePercent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362252)

<a id="sym-1391318"></a>

## FHLODHashBuilder::PushObjectContext

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 22 · prototype

```
void FHLODHashBuilder::PushObjectContext(const class UObject * InObjectContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362254)

Комментарий исходника

```
Push a new context
```

<a id="sym-1391319"></a>

## FHLODHashBuilder::PopObjectContext

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 25 · prototype

```
void FHLODHashBuilder::PopObjectContext()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362255)

Комментарий исходника

```
Pop context
```

<a id="sym-1391320"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 28 · function

```
TEnableIf<TIsIntegral<TParamType>::Value,FArchive &>::Type FHLODHashBuilder::operator <<(TParamType InValue)
```

AST · строки 28–32

```
30 Объявляет — FArchive& Self = *this;
31 Возвращает Self << InValue
```

<a id="sym-1391321"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 37 · function

```
TEnableIf<TIsIntegral<T>::Value||TIsFloatingPoint<T>::Value||TIsEnum<T>::Value,void>::Type FHLODHashBuilder::HashField(const T & InFieldValue,const FName & InFieldName)
```

AST · строки 37–42

```
39 Вызывает AddField(InFieldName, FieldValueToString(InFieldValue))
41 Операция — *this << const_cast<T&>(InFieldValue)
```

<a id="sym-1391322"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 47 · function

```
TEnableIf<!(TIsIntegral<T>::Value||TIsFloatingPoint<T>::Value||TIsEnum<T>::Value),void>::Type FHLODHashBuilder::HashField(const T & InFieldValue,const FName & InFieldName)
```

AST · строки 47–55

```
49 Объявляет — FArchiveCrc32 FieldHashAr;
50 Операция — FieldHashAr << const_cast<T&>(InFieldValue)
52 Вызывает AddField(InFieldName, FString::Printf(TEXT("%08X"), FieldHashAr.GetCrc()))
54 Операция — *this << const_cast<T&>(InFieldValue)
```

<a id="sym-1391323"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 57 · function

```
void FHLODHashBuilder::HashField(const FString & InFieldValue,const FName & InFieldName)
```

AST · строки 57–62

```
59 Вызывает AddField(InFieldName, InFieldValue)
61 Операция — *this << const_cast<FString&>(InFieldValue)
```

<a id="sym-1391324"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 64 · function

```
void FHLODHashBuilder::HashField(const FName & InFieldValue,const FName & InFieldName)
```

AST · строки 64–69

```
66 Вызывает AddField(InFieldName, InFieldValue.ToString())
68 Операция — *this << const_cast<FName&>(InFieldValue)
```

<a id="sym-1391325"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 71 · function

```
void FHLODHashBuilder::HashField(const ANSICHAR * InFieldValue,const FName & InFieldName)
```

AST · строки 71–77

```
73 Вызывает AddField(InFieldName, InFieldValue)
75 Объявляет — FString StringValue(InFieldValue);
76 Операция — *this << StringValue
```

<a id="sym-1391326"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 79 · function

```
void FHLODHashBuilder::HashField(const WIDECHAR * InFieldValue,const FName & InFieldName)
```

AST · строки 79–85

```
81 Вызывает AddField(InFieldName, InFieldValue)
83 Объявляет — FString StringValue(InFieldValue);
84 Операция — *this << StringValue
```

<a id="sym-1391327"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 87 · function

```
void FHLODHashBuilder::HashField(const FTransform & InFieldValue,const FName & InFieldName)
```

AST · строки 87–92

```
89 Вызывает AddField(InFieldName, FString::Printf(TEXT("%08X"), TransformUtilities::GetRoundedTransformCRC32(InFieldValue)))
91 Операция — *this << const_cast<FTransform&>(InFieldValue)
```

<a id="sym-1391328"></a>

## FHLODHashBuilder::HashField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 95 · function

```
void FHLODHashBuilder::HashField(const TObjectPtr<T> & InFieldValue,const FName & InFieldName)
```

AST · строки 95–100

```
97 Вызывает AddField(InFieldName, InFieldValue ? InFieldValue->GetPathName() : TEXT("<none>"))
99 Операция — *this << const_cast<T*>(InFieldValue.Get())
```

<a id="sym-1391329"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 102 · prototype

```
FArchive & FHLODHashBuilder::operator <<(FTransform InTransform)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362256)

<a id="sym-1391330"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 103 · prototype

```
FArchive & FHLODHashBuilder::operator <<(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362264)

<a id="sym-1391331"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 104 · prototype

```
FArchive & FHLODHashBuilder::operator <<(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362265)

<a id="sym-1391332"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 105 · prototype

```
FArchive & FHLODHashBuilder::operator <<(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362266)

<a id="sym-1391333"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 106 · prototype

```
FArchive & FHLODHashBuilder::operator <<(USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362267)

<a id="sym-1391334"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 109 · prototype

```
FArchive & FHLODHashBuilder::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362258)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1391335"></a>

## FHLODHashBuilder::LogContext

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 112 · prototype

```
void FHLODHashBuilder::LogContext(const TCHAR * Context,bool bOutputHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391336"></a>

## FHLODHashBuilder::BuildHashReport

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 117 · prototype

```
FString FHLODHashBuilder::BuildHashReport() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362271)

<a id="sym-1391337"></a>

## FHLODHashBuilder::AddAssetReference

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 120 · prototype

```
uint32 FHLODHashBuilder::AddAssetReference(UObject * Asset,TFunctionRef<uint32 ()> GetHashFunc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362257)

<a id="sym-1391338"></a>

## FHLODHashBuilder::AddField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 123 · function

```
void FHLODHashBuilder::AddField(const FName & InFieldName,const FString & InFieldValue)
```

AST · строки 123–127

```
125 Объявляет — FFieldArray& Fields = ObjectContextStack.IsEmpty() ? GlobalFields : ObjectsHashes.FindOrAdd(ObjectContextStack.Top()).Fields;
126 Вызывает Fields.Emplace(InFieldName, InFieldValue)
```

<a id="sym-1391339"></a>

## FHLODHashBuilder::EnumToPrettyString

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 131 · function

```
FString FHLODHashBuilder::EnumToPrettyString(T InEnumValue)
```

AST · строки 131–146

```
134 Если (const UEnum* EnumType = StaticEnum<T>())
136   Объявляет — const int64 RawValue = static_cast<int64>(InEnumValue);
137   Объявляет — const FString Name = EnumType->GetNameStringByValue(RawValue);
138   Если (!Name.IsEmpty())
140     Возвращает Name + TEXT("(") + LexToString(static_cast<__underlying_type(T)>(InEnumValue)) + TEXT(")")
145 Возвращает LexToString(static_cast<__underlying_type(T)>(InEnumValue))
```

<a id="sym-1391340"></a>

## FHLODHashBuilder::FieldValueToString

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 150 · function

```
FString FHLODHashBuilder::FieldValueToString(const T & InFieldValue)
```

AST · строки 150–186

```
152 Если (std::is_same<T, bool>::value)
154   Возвращает InFieldValue ? TEXT("1") : TEXT("0")
156 Иначе
156   Если (TIsEnum<T>::Value)
158     Возвращает EnumToPrettyString(InFieldValue)
160   Иначе
160     Если (TIsFloatingPoint<T>::Value)
162       Объявляет — static const int32 Precision = 4;
163       Объявляет — FString S = FString::Printf(TEXT("%.*f"), Precision, InFieldValue);
165       Цикл с условием — while (S.Len() && S.EndsWith(TEXT("0")))
167         Вызывает S.LeftChopInline(1)
170       Если (S.Len() && S.EndsWith(TEXT(".")))
172         Вызывает S.LeftChopInline(1)
175       Возвращает S.IsEmpty() ? TEXT("0") : S
177     Иначе
177       Если (TIsIntegral<T>::Value)
179         Возвращает LexToString(InFieldValue)
181       Иначе
183         Операция — static_assert(!sizeof(T), "FieldValueToString only for numeric/enum types");
184         Возвращает FString()
```

<a id="sym-1391341"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 220 · function

```
FArchive & operator <<(FHLODHashBuilder & Ar,const TArray<TElementType,TAllocatorType> & InArray)
```

Границы Ctags · строки 220–225

```
222 Объявляет — TArray<TElementType, TAllocatorType>& ArrayMutable = const_cast<TArray<TElementType, TAllocatorType>&>(InArray);
223 Объявляет — FArchive& Self = Ar;
224 Возвращает Self << ArrayMutable
```

<a id="sym-1391342"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 228 · function

```
FArchive & operator <<(FHLODHashBuilder & Ar,TArray<TElementType,TAllocatorType> & InArray)
```

Границы Ctags · строки 228–232

```
230 Объявляет — FArchive& Self = Ar;
231 Возвращает Self << InArray
```

<a id="sym-1391343"></a>

## FHLODHashScope::FHLODHashScope

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 243 · function

```
FHLODHashScope::FHLODHashScope(FHLODHashBuilder & InBuilder,const UObject * InObjectContext,EFlags InFlags=EFlags::None)
```

AST · строки 243–252

```
244 Инициализирует — : Builder(InBuilder)
246 Вызывает Builder.PushObjectContext(InObjectContext)
248 Если (EnumHasAnyFlags(InFlags, EFlags::ResetHash))
250   Вызывает Builder.Reset()
```

<a id="sym-1391344"></a>

## FHLODHashScope::~FHLODHashScope

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODHashBuilder.h, строка 254 · function

```
FHLODHashScope::~FHLODHashScope()
```

Передаёт управление Builder.PopObjectContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Builder.PopObjectContext()
```

<a id="sym-1391345"></a>

## UHLODInstancedSkinnedMeshComponent::AllocateISMComponentDescriptor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.h, строка 18 · prototype

```
TUniquePtr<FSkinnedMeshComponentDescriptor> UHLODInstancedSkinnedMeshComponent::AllocateISMComponentDescriptor() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362277)

<a id="sym-1391346"></a>

## FHLODSkinnedMeshComponentDescriptor::FHLODSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.h, строка 30 · prototype

```
FHLODSkinnedMeshComponentDescriptor::FHLODSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362278)

<a id="sym-1391347"></a>

## FHLODSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.h, строка 32 · prototype

```
void FHLODSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362279)

<a id="sym-1391348"></a>

## UHLODInstancedStaticMeshComponent::AllocateISMComponentDescriptor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 19 · prototype

```
TUniquePtr<FISMComponentDescriptor> UHLODInstancedStaticMeshComponent::AllocateISMComponentDescriptor() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362281)

<a id="sym-1391349"></a>

## UHLODInstancedStaticMeshComponent::SetSourceComponentsToInstancesMap

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 23 · prototype

```
void UHLODInstancedStaticMeshComponent::SetSourceComponentsToInstancesMap(FSourceComponentsToInstancesMap && InSourceComponentsToInstances)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391350"></a>

## UHLODInstancedStaticMeshComponent::GetSourceComponentsToInstancesMap

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 24 · prototype

```
const FSourceComponentsToInstancesMap & UHLODInstancedStaticMeshComponent::GetSourceComponentsToInstancesMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1391351"></a>

## FHLODISMComponentDescriptor::FHLODISMComponentDescriptor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 40 · prototype

```
FHLODISMComponentDescriptor::FHLODISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362284)

<a id="sym-1391352"></a>

## FHLODISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 42 · prototype

```
void FHLODISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362285)

<a id="sym-1391353"></a>

## FHLODISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.h, строка 43 · prototype

```
void FHLODISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362286)

<a id="sym-1391354"></a>

## UHLODLayer::GetEngineDefaultHLODLayersSetup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 60 · prototype

```
UHLODLayer * UHLODLayer::GetEngineDefaultHLODLayersSetup()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362290)

Комментарий исходника

```
Get the default engine HLOD layers setup
```

<a id="sym-1391355"></a>

## UHLODLayer::DuplicateHLODLayersSetup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 63 · prototype

```
UHLODLayer * UHLODLayer::DuplicateHLODLayersSetup(UHLODLayer * HLODLayer,const FString & DestinationPath,const FString & Prefix)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362291)

Комментарий исходника

```
Duplicate the provided HLOD layers setup
```

<a id="sym-1391356"></a>

## UHLODLayer::GetLayerType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 65 · function

```
EHLODLayerType UHLODLayer::GetLayerType() const
```

AST · строки 65–65

```
65 Возвращает LayerType
```

<a id="sym-1391357"></a>

## UHLODLayer::SetLayerType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 66 · function

```
void UHLODLayer::SetLayerType(EHLODLayerType InLayerType)
```

Выполняет присваивание LayerType из InLayerType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в LayerType значение InLayerType
```

<a id="sym-1391358"></a>

## UHLODLayer::GetHLODBuilderClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 67 · function

```
const TSubclassOf<UHLODBuilder> UHLODLayer::GetHLODBuilderClass() const
```

AST · строки 67–67

```
67 Возвращает HLODBuilderClass
```

<a id="sym-1391359"></a>

## UHLODLayer::GetHLODBuilderSettings

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 68 · function

```
const UHLODBuilderSettings * UHLODLayer::GetHLODBuilderSettings() const
```

AST · строки 68–68

```
68 Возвращает HLODBuilderSettings
```

<a id="sym-1391360"></a>

## UHLODLayer::GetHLODActorClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 69 · function

```
const TSubclassOf<AWorldPartitionHLOD> UHLODLayer::GetHLODActorClass() const
```

AST · строки 69–69

```
69 Возвращает HLODActorClass
```

<a id="sym-1391361"></a>

## UHLODLayer::GetHLODModifierClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 70 · function

```
const TSubclassOf<UWorldPartitionHLODModifier> UHLODLayer::GetHLODModifierClass() const
```

AST · строки 70–70

```
70 Возвращает HLODModifierClass
```

<a id="sym-1391362"></a>

## UHLODLayer::GetForceRayTracingFarField

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 71 · function

```
bool UHLODLayer::GetForceRayTracingFarField() const
```

AST · строки 71–71

```
71 Возвращает bForceRayTracingFarField
```

<a id="sym-1391363"></a>

## UHLODLayer::GetParentLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 72 · function

```
UHLODLayer * UHLODLayer::GetParentLayer() const
```

AST · строки 72–72

```
72 Возвращает ParentLayer
```

<a id="sym-1391364"></a>

## UHLODLayer::SetParentLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 73 · function

```
void UHLODLayer::SetParentLayer(UHLODLayer * InParentLayer)
```

Выполняет присваивание ParentLayer из InParentLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в ParentLayer значение InParentLayer
```

<a id="sym-1391365"></a>

## UHLODLayer::GetLinkedLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 74 · function

```
UHLODLayer * UHLODLayer::GetLinkedLayer() const
```

AST · строки 74–74

```
74 Возвращает LinkedLayer
```

<a id="sym-1391366"></a>

## UHLODLayer::GetEditorLoadingBehavior

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 75 · function

```
EHLODLayerEditorLoadingBehavior UHLODLayer::GetEditorLoadingBehavior() const
```

AST · строки 75–75

```
75 Возвращает EditorLoadingBehavior
```

<a id="sym-1391367"></a>

## UHLODLayer::DoesRequireWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 76 · prototype

```
bool UHLODLayer::DoesRequireWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362289)

<a id="sym-1391368"></a>

## UHLODLayer::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 77 · prototype

```
void UHLODLayer::ComputeHLODHash(FHLODHashBuilder & InHLODHashBuilder) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362299)

<a id="sym-1391369"></a>

## UHLODLayer::MustBeLoadedOnServer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 78 · prototype

```
bool UHLODLayer::MustBeLoadedOnServer() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362300)

<a id="sym-1391370"></a>

## UHLODLayer::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 81 · prototype

```
FName UHLODLayer::GetRuntimeGrid(uint32 InHLODLevel) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362298)

<a id="sym-1391371"></a>

## UHLODLayer::IsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 83 · function

```
bool UHLODLayer::IsSpatiallyLoaded() const
```

AST · строки 83–83

```
83 Возвращает bIsSpatiallyLoaded
```

<a id="sym-1391372"></a>

## UHLODLayer::SetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 85 · function

```
void UHLODLayer::SetIsSpatiallyLoaded(bool bInIsSpatiallyLoaded)
```

Выполняет присваивание bIsSpatiallyLoaded из bInIsSpatiallyLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bIsSpatiallyLoaded значение bInIsSpatiallyLoaded
```

<a id="sym-1391373"></a>

## UHLODLayer::GetCellSize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 87 · function

```
int32 UHLODLayer::GetCellSize() const
```

AST · строки 87–87

```
87 Возвращает !bIsSpatiallyLoaded ? 0 : CellSize
```

<a id="sym-1391374"></a>

## UHLODLayer::GetLoadingRange

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 89 · function

```
double UHLODLayer::GetLoadingRange() const
```

AST · строки 89–89

```
89 Возвращает !bIsSpatiallyLoaded ? WORLD_MAX : LoadingRange
```

<a id="sym-1391375"></a>

## UHLODLayer::GetRuntimeGridName

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 91 · prototype

```
FName UHLODLayer::GetRuntimeGridName(uint32 InLODLevel,int32 InCellSize,double InLoadingRange)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362297)

<a id="sym-1391376"></a>

## UHLODLayer::GetLayerTypePropertyName

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 94 · function

```
const FName UHLODLayer::GetLayerTypePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UHLODLayer, LayerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает GET_MEMBER_NAME_CHECKED(UHLODLayer, LayerType)
```

<a id="sym-1391377"></a>

## UHLODLayer::GetHLODBuilderSettingsPropertyName

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 95 · function

```
const FName UHLODLayer::GetHLODBuilderSettingsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UHLODLayer, HLODBuilderSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает GET_MEMBER_NAME_CHECKED(UHLODLayer, HLODBuilderSettings)
```

<a id="sym-1391378"></a>

## UHLODLayer::PostLoad

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 99 · prototype

```
void UHLODLayer::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362292)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1391379"></a>

## UHLODLayer::DeclareConstructClasses

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 101 · prototype

```
void UHLODLayer::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362293)

<a id="sym-1391380"></a>

## UHLODLayer::PostEditChangeProperty

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 103 · prototype

```
void UHLODLayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362295)

<a id="sym-1391381"></a>

## UHLODLayer::IsDataValid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODLayer.h, строка 104 · prototype

```
EDataValidationResult UHLODLayer::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362296)

<a id="sym-1391382"></a>

## UWorldPartitionHLODModifier::CanModifyHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODModifier.h, строка 24 · prototype

```
bool UWorldPartitionHLODModifier::CanModifyHLOD(TSubclassOf<UHLODBuilder> InHLODBuilderClass) const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391383"></a>

## UWorldPartitionHLODModifier::BeginHLODBuild

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODModifier.h, строка 26 · prototype

```
void UWorldPartitionHLODModifier::BeginHLODBuild(const FHLODBuildContext & InHLODBuildContext)
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391384"></a>

## UWorldPartitionHLODModifier::EndHLODBuild

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODModifier.h, строка 27 · prototype

```
void UWorldPartitionHLODModifier::EndHLODBuild(TArray<UActorComponent * > & InOutComponents)
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391385"></a>

## UWorldPartitionHLODModifier::MustBeLoadedOnServer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODModifier.h, строка 29 · function

```
bool UWorldPartitionHLODModifier::MustBeLoadedOnServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1391386"></a>

## AWorldPartitionHLODOnlyLevelInstance::AWorldPartitionHLODOnlyLevelInstance

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 16 · prototype

```
AWorldPartitionHLODOnlyLevelInstance::AWorldPartitionHLODOnlyLevelInstance(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362302)

<a id="sym-1391387"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceID

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 19 · prototype

```
const FLevelInstanceID & AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362303)

Комментарий исходника

```
~ Begin ILevelInstanceInterface
```

<a id="sym-1391388"></a>

## AWorldPartitionHLODOnlyLevelInstance::HasValidLevelInstanceID

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 20 · prototype

```
bool AWorldPartitionHLODOnlyLevelInstance::HasValidLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362304)

<a id="sym-1391389"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 21 · prototype

```
const FGuid & AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362305)

<a id="sym-1391390"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetWorldAsset

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 22 · prototype

```
const TSoftObjectPtr<UWorld> & AWorldPartitionHLODOnlyLevelInstance::GetWorldAsset() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362306)

<a id="sym-1391391"></a>

## AWorldPartitionHLODOnlyLevelInstance::IsLoadingEnabled

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 23 · prototype

```
bool AWorldPartitionHLODOnlyLevelInstance::IsLoadingEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362307)

<a id="sym-1391392"></a>

## AWorldPartitionHLODOnlyLevelInstance::SetWorldAsset

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 24 · prototype

```
bool AWorldPartitionHLODOnlyLevelInstance::SetWorldAsset(TSoftObjectPtr<UWorld> InWorldAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362308)

<a id="sym-1391393"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceComponent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 27 · prototype

```
ULevelInstanceComponent * AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceComponent() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362309)

<a id="sym-1391394"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 28 · prototype

```
ELevelInstanceRuntimeBehavior AWorldPartitionHLODOnlyLevelInstance::GetDesiredRuntimeBehavior() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362310)

<a id="sym-1391395"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 29 · prototype

```
ELevelInstanceRuntimeBehavior AWorldPartitionHLODOnlyLevelInstance::GetDefaultRuntimeBehavior() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362311)

<a id="sym-1391396"></a>

## AWorldPartitionHLODOnlyLevelInstance::HasStandaloneHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 30 · prototype

```
bool AWorldPartitionHLODOnlyLevelInstance::HasStandaloneHLOD() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362312)

<a id="sym-1391397"></a>

## AWorldPartitionHLODOnlyLevelInstance::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 36 · prototype

```
bool AWorldPartitionHLODOnlyLevelInstance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362313)

<a id="sym-1391398"></a>

## AWorldPartitionHLODOnlyLevelInstance::PostRegisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 41 · prototype

```
void AWorldPartitionHLODOnlyLevelInstance::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362314)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1391399"></a>

## AWorldPartitionHLODOnlyLevelInstance::PostUnregisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 42 · prototype

```
void AWorldPartitionHLODOnlyLevelInstance::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362315)

<a id="sym-1391400"></a>

## AWorldPartitionHLODOnlyLevelInstance::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.h, строка 45 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldPartitionHLODOnlyLevelInstance::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362316)

<a id="sym-1391401"></a>

## IWorldPartitionHLODProvider::BuildHLODActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODProviderInterface.h, строка 42 · prototype

```
bool IWorldPartitionHLODProvider::BuildHLODActor(const FBuildHLODActorParams & BuildHLODActorParams)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391402"></a>

## UHLODRebuildPolicyData::ToString

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 33 · function

```
FString UHLODRebuildPolicyData::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FString()
```

<a id="sym-1391403"></a>

## UHLODRebuildPolicy::ComputeDataForRebuildPolicies

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 47 · prototype

```
FHLODRebuildPolicyDataSet UHLODRebuildPolicy::ComputeDataForRebuildPolicies(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const bool bInForComparison)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362322)

<a id="sym-1391404"></a>

## UHLODRebuildPolicy::Evaluate

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 48 · prototype

```
EHLODRebuildPolicyDecision UHLODRebuildPolicy::Evaluate(const AWorldPartitionHLOD * InHLODActor,const FHLODRebuildPolicyDataSet & InOldData,const FHLODRebuildPolicyDataSet & InNewData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362324)

<a id="sym-1391405"></a>

## UHLODRebuildPolicy::GetRebuildPolicyDataType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 51 · prototype

```
TSubclassOf<UHLODRebuildPolicyData> UHLODRebuildPolicy::GetRebuildPolicyDataType() const
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391406"></a>

## UHLODRebuildPolicy::Evaluate

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 52 · prototype

```
EHLODRebuildPolicyDecision UHLODRebuildPolicy::Evaluate(const AWorldPartitionHLOD * InHLODActor,const UHLODRebuildPolicyData * InOldData,const UHLODRebuildPolicyData * InNewData,FString & OutReason) const
```

Явное объявление · строки 52–52

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391407"></a>

## UHLODRebuildPolicy::ComputeDataForRebuildPolicy

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 53 · prototype

```
UHLODRebuildPolicyData * UHLODRebuildPolicy::ComputeDataForRebuildPolicy(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const UHLODRebuildPolicyData * InExistingPolicyData) const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391408"></a>

## UHLODRebuildPolicy::GetRebuildPoliciesClasses

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRebuildPolicy.h, строка 56 · prototype

```
TArray<TSubclassOf<UHLODRebuildPolicy>> UHLODRebuildPolicy::GetRebuildPoliciesClasses()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362320)

<a id="sym-1391409"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionHLODObjectRegisteredEvent,IWorldPartitionHLODObject *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionHLODObjectRegisteredEvent,IWorldPartitionHLODObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391410"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionHLODObjectUnregisteredEvent,IWorldPartitionHLODObject *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionHLODObjectUnregisteredEvent,IWorldPartitionHLODObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391411"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FWorldPartitionHLODForEachHLODObjectInCellEvent,const UWorldPartitionRuntimeCell *,TFunction<void (IWorldPartitionHLODObject *)>)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionHLODForEachHLODObjectInCellEvent,const UWorldPartitionRuntimeCell *,TFunction<void (IWorldPartitionHLODObject *)>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1391412"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionHLODActorRegisteredEvent,AWorldPartitionHLOD *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionHLODActorRegisteredEvent,AWorldPartitionHLOD *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391413"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionHLODActorUnregisteredEvent,AWorldPartitionHLOD *)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionHLODActorUnregisteredEvent,AWorldPartitionHLOD *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391414"></a>

## UWorldPartitionHLODRuntimeSubsystem::UWorldPartitionHLODRuntimeSubsystem

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 39 · prototype

```
UWorldPartitionHLODRuntimeSubsystem::UWorldPartitionHLODRuntimeSubsystem()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362336)

<a id="sym-1391415"></a>

## UWorldPartitionHLODRuntimeSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 42 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362341)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1391416"></a>

## UWorldPartitionHLODRuntimeSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 43 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362342)

<a id="sym-1391417"></a>

## UWorldPartitionHLODRuntimeSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 47 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362340)

Комментарий исходника

```
~ Begin UWorldSubsystem Interface.
```

<a id="sym-1391418"></a>

## UWorldPartitionHLODRuntimeSubsystem::RegisterHLODObject

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 50 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::RegisterHLODObject(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362356)

<a id="sym-1391419"></a>

## UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODObject

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 51 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODObject(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362357)

<a id="sym-1391420"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCellShown

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 53 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362358)

<a id="sym-1391421"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCellHidden

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 54 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362359)

<a id="sym-1391422"></a>

## UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 56 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362369)

<a id="sym-1391423"></a>

## UWorldPartitionHLODRuntimeSubsystem::CanMakeInvisible

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 57 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::CanMakeInvisible(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362371)

<a id="sym-1391424"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetForEachHLODObjectInCellEvent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 59 · prototype

```
FWorldPartitionHLODForEachHLODObjectInCellEvent & UWorldPartitionHLODRuntimeSubsystem::GetForEachHLODObjectInCellEvent()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362372)

<a id="sym-1391425"></a>

## UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 61 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362338)

<a id="sym-1391426"></a>

## UWorldPartitionHLODRuntimeSubsystem::IsWarmupEnabled

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 62 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::IsWarmupEnabled()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362339)

<a id="sym-1391427"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetHLODObjectsForCell

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 64 · prototype

```
const TArray<IWorldPartitionHLODObject * > & UWorldPartitionHLODRuntimeSubsystem::GetHLODObjectsForCell(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362355)

<a id="sym-1391428"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnHLODObjectRegisteredEvent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 65 · function

```
FWorldPartitionHLODObjectRegisteredEvent & UWorldPartitionHLODRuntimeSubsystem::OnHLODObjectRegisteredEvent()
```

Границы Ctags · строки 65–65

```
65 Возвращает HLODObjectRegisteredEvent
```

<a id="sym-1391429"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnHLODObjectUnregisteredEvent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 66 · function

```
FWorldPartitionHLODObjectUnregisteredEvent & UWorldPartitionHLODRuntimeSubsystem::OnHLODObjectUnregisteredEvent()
```

Границы Ctags · строки 66–66

```
66 Возвращает HLODObjectUnregisteredEvent
```

<a id="sym-1391430"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 68 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362347)

<a id="sym-1391431"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 69 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362349)

<a id="sym-1391432"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCVarsChanged

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 71 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnCVarsChanged()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362366)

<a id="sym-1391433"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetNumOutdatedHLODObjects

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 74 · function

```
uint32 UWorldPartitionHLODRuntimeSubsystem::GetNumOutdatedHLODObjects() const
```

Возвращает результат OutdatedHLODObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает OutdatedHLODObjects.Num()
```

<a id="sym-1391434"></a>

## UWorldPartitionHLODRuntimeSubsystem::RegisterHLODActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 78 · function

```
void UWorldPartitionHLODRuntimeSubsystem::RegisterHLODActor(AWorldPartitionHLOD * InWorldPartitionHLOD)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1391435"></a>

## UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 80 · function

```
void UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODActor(AWorldPartitionHLOD * InWorldPartitionHLOD)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1391436"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetHLODActorsForCell

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 83 · function

```
const TArray<AWorldPartitionHLOD * > & UWorldPartitionHLODRuntimeSubsystem::GetHLODActorsForCell(const UWorldPartitionRuntimeCell * InCell) const
```

Границы Ctags · строки 83–87

```
85 Объявляет — static TArray<AWorldPartitionHLOD*> Empty;
86 Возвращает Empty
```

<a id="sym-1391437"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetNumOutdatedHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 91 · function

```
uint32 UWorldPartitionHLODRuntimeSubsystem::GetNumOutdatedHLODActors() const
```

AST · строки 91–91

```
91 Возвращает 0
```

<a id="sym-1391438"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnHLODActorRegisteredEvent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 96 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FWorldPartitionHLODActorRegisteredEvent & UWorldPartitionHLODRuntimeSubsystem::OnHLODActorRegisteredEvent()
```

Границы Ctags · строки 96–96

```
96 Возвращает HLODActorRegisteredEvent
```

<a id="sym-1391439"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnHLODActorUnregisteredEvent

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 98 · function

```
FWorldPartitionHLODActorUnregisteredEvent & UWorldPartitionHLODRuntimeSubsystem::OnHLODActorUnregisteredEvent()
```

Границы Ctags · строки 98–98

```
98 Возвращает HLODActorUnregisteredEvent
```

<a id="sym-1391440"></a>

## UWorldPartitionHLODRuntimeSubsystem::WriteHLODStatsCSV

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 103 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UWorldPartitionHLODRuntimeSubsystem::WriteHLODStatsCSV(UWorld * InWorld,const FString & InFilename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1391441"></a>

## UWorldPartitionHLODRuntimeSubsystem::SetHLODAlwaysLoadedCullDistance

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 107 · function

```
void UWorldPartitionHLODRuntimeSubsystem::SetHLODAlwaysLoadedCullDistance(int32 InCullDistance)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1391442"></a>

## UWorldPartitionHLODRuntimeSubsystem::ForEachHLODObjectInCell

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 110 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::ForEachHLODObjectInCell(const UWorldPartitionRuntimeCell * InCell,TFunction<void (IWorldPartitionHLODObject *)> InFunc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362373)

<a id="sym-1391443"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 125 · prototype

```
const FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartitionRuntimeCell * InCell) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1391444"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 126 · prototype

```
FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362352)

<a id="sym-1391445"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 127 · prototype

```
FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362353)

<a id="sym-1391446"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 128 · prototype

```
FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartition * InWorldPartition,const FGuid & InCellGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362354)

<a id="sym-1391447"></a>

## UWorldPartitionHLODRuntimeSubsystem::AddHLODObjectToWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 150 · prototype

```
FWorldPartitionHLODWarmupState & UWorldPartitionHLODRuntimeSubsystem::AddHLODObjectToWarmup(IWorldPartitionHLODObject * InHLODObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362362)

<a id="sym-1391448"></a>

## UWorldPartitionHLODRuntimeSubsystem::RemoveHLODObjectFromWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 151 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::RemoveHLODObjectFromWarmup(IWorldPartitionHLODObject * InHLODObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362363)

<a id="sym-1391449"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCleanupLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 152 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnCleanupLevel(ULevel * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362364)

<a id="sym-1391450"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnBeginRenderViews

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 154 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnBeginRenderViews(const FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362377)

<a id="sym-1391451"></a>

## UWorldPartitionHLODRuntimeSubsystem::PrepareToWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 155 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::PrepareToWarmup(const UWorldPartitionRuntimeCell * InCell,IWorldPartitionHLODObject * InHLODObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362365)

<a id="sym-1391452"></a>

## UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 156 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmup() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362367)

<a id="sym-1391453"></a>

## UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmupForCell

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 157 · prototype

```
bool UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmupForCell(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362368)

<a id="sym-1391454"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 168 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362343)

<a id="sym-1391455"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODRuntimeSubsystem.h, строка 169 · prototype

```
void UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362345)

<a id="sym-1391456"></a>

## UWorldPartitionHLODSourceActors::LoadSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 20 · prototype

```
bool UWorldPartitionHLODSourceActors::LoadSourceActors(bool & bOutDirty,UWorld * TargetWorld) const
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391457"></a>

## UWorldPartitionHLODSourceActors::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 21 · prototype

```
void UWorldPartitionHLODSourceActors::ComputeHLODHash(FHLODHashBuilder & HashBuilder) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362379)

<a id="sym-1391458"></a>

## UWorldPartitionHLODSourceActors::IsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 22 · prototype

```
bool UWorldPartitionHLODSourceActors::IsHLODRelevant(AActor * InActor) const
```

Явное объявление · строки 22–22

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391459"></a>

## UWorldPartitionHLODSourceActors::SetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 24 · prototype

```
void UWorldPartitionHLODSourceActors::SetHLODLayer(const UHLODLayer * HLODLayer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362380)

<a id="sym-1391460"></a>

## UWorldPartitionHLODSourceActors::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 25 · prototype

```
const UHLODLayer * UWorldPartitionHLODSourceActors::GetHLODLayer() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362381)

<a id="sym-1391461"></a>

## UWorldPartitionHLODSourceActors::GetHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 28 · function

```
uint32 UWorldPartitionHLODSourceActors::GetHLODHash() const
```

AST · строки 28–28

```
28 Возвращает 0
```

<a id="sym-1391462"></a>

## UWorldPartitionHLODSourceActors::LoadSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActors.h, строка 31 · function

```
ULevelStreaming * UWorldPartitionHLODSourceActors::LoadSourceActors(bool & bOutDirty) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-1391463"></a>

## UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 17 · prototype

```
bool UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors(bool & bOutDirty,UWorld * TargetWorld) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362383)

<a id="sym-1391464"></a>

## UWorldPartitionHLODSourceActorsFromCell::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 18 · prototype

```
void UWorldPartitionHLODSourceActorsFromCell::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362389)

<a id="sym-1391465"></a>

## UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 19 · prototype

```
bool UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362387)

<a id="sym-1391466"></a>

## UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 21 · prototype

```
uint32 UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash(const TArray<FWorldPartitionRuntimeCellObjectMapping> & InSourceActors)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362386)

<a id="sym-1391467"></a>

## UWorldPartitionHLODSourceActorsFromCell::SetActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 23 · prototype

```
void UWorldPartitionHLODSourceActorsFromCell::SetActors(const TArray<FWorldPartitionRuntimeCellObjectMapping> && InSourceActors)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362390)

<a id="sym-1391468"></a>

## UWorldPartitionHLODSourceActorsFromCell::GetActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromCell.h, строка 24 · prototype

```
const TArray<FWorldPartitionRuntimeCellObjectMapping> & UWorldPartitionHLODSourceActorsFromCell::GetActors() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362391)

<a id="sym-1391469"></a>

## UWorldPartitionHLODSourceActorsFromLevel::LoadSourceActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromLevel.h, строка 16 · prototype

```
bool UWorldPartitionHLODSourceActorsFromLevel::LoadSourceActors(bool & bOutDirty,UWorld * TargetWorld) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362393)

<a id="sym-1391470"></a>

## UWorldPartitionHLODSourceActorsFromLevel::ComputeHLODHash

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromLevel.h, строка 17 · prototype

```
void UWorldPartitionHLODSourceActorsFromLevel::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362394)

<a id="sym-1391471"></a>

## UWorldPartitionHLODSourceActorsFromLevel::IsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromLevel.h, строка 18 · prototype

```
bool UWorldPartitionHLODSourceActorsFromLevel::IsHLODRelevant(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362395)

<a id="sym-1391472"></a>

## UWorldPartitionHLODSourceActorsFromLevel::SetSourceLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromLevel.h, строка 20 · prototype

```
void UWorldPartitionHLODSourceActorsFromLevel::SetSourceLevel(const UWorld * InSourceLevel)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362396)

<a id="sym-1391473"></a>

## UWorldPartitionHLODSourceActorsFromLevel::GetSourceLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceActorsFromLevel.h, строка 21 · prototype

```
const TSoftObjectPtr<UWorld> & UWorldPartitionHLODSourceActorsFromLevel::GetSourceLevel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362397)

<a id="sym-1391474"></a>

## AWorldPartitionHLODSourceCellPlaceholder::AWorldPartitionHLODSourceCellPlaceholder

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 27 · prototype

```
AWorldPartitionHLODSourceCellPlaceholder::AWorldPartitionHLODSourceCellPlaceholder(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362398)

<a id="sym-1391475"></a>

## AWorldPartitionHLODSourceCellPlaceholder::InitFrom

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 30 · prototype

```
void AWorldPartitionHLODSourceCellPlaceholder::InitFrom(const FWorldPartitionActorDescInstance * InHLODActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362399)

<a id="sym-1391476"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 31 · prototype

```
void AWorldPartitionHLODSourceCellPlaceholder::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362403)

<a id="sym-1391477"></a>

## AWorldPartitionHLODSourceCellPlaceholder::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 32 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldPartitionHLODSourceCellPlaceholder::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362404)

<a id="sym-1391478"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetHLODActorGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 33 · prototype

```
const FGuid & AWorldPartitionHLODSourceCellPlaceholder::GetHLODActorGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362400)

<a id="sym-1391479"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetPlaceholderType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 34 · prototype

```
EHLODSourceCellPlaceholderType AWorldPartitionHLODSourceCellPlaceholder::GetPlaceholderType() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362402)

<a id="sym-1391480"></a>

## AWorldPartitionHLODSourceCellPlaceholder::SetPlaceholderType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 35 · prototype

```
void AWorldPartitionHLODSourceCellPlaceholder::SetPlaceholderType(EHLODSourceCellPlaceholderType InPlaceholderType)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362401)

<a id="sym-1391481"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetCustomHLODActorGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.h, строка 38 · function

```
const FGuid & AWorldPartitionHLODSourceCellPlaceholder::GetCustomHLODActorGuid() const
```

Возвращает результат GetHLODActorGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–38

```
38 Возвращает GetHLODActorGuid()
```

<a id="sym-1391482"></a>

## FHLODSourceCellPlaceholderActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 12 · prototype

```
void FHLODSourceCellPlaceholderActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362405)

<a id="sym-1391483"></a>

## FHLODSourceCellPlaceholderActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 13 · prototype

```
bool FHLODSourceCellPlaceholderActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362406)

<a id="sym-1391484"></a>

## FHLODSourceCellPlaceholderActorDesc::GetHLODActorGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 14 · prototype

```
const FGuid & FHLODSourceCellPlaceholderActorDesc::GetHLODActorGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362407)

<a id="sym-1391485"></a>

## FHLODSourceCellPlaceholderActorDesc::GetPlaceholderType

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 15 · prototype

```
EHLODSourceCellPlaceholderType FHLODSourceCellPlaceholderActorDesc::GetPlaceholderType() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362408)

<a id="sym-1391486"></a>

## FHLODSourceCellPlaceholderActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 18 · prototype

```
uint32 FHLODSourceCellPlaceholderActorDesc::GetSizeOf() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362409)

<a id="sym-1391487"></a>

## FHLODSourceCellPlaceholderActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.h, строка 19 · prototype

```
void FHLODSourceCellPlaceholderActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362410)

<a id="sym-1391488"></a>

## IWorldPartitionHLODObject::GetUObject

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 16 · prototype

```
UObject * IWorldPartitionHLODObject::GetUObject() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391489"></a>

## IWorldPartitionHLODObject::GetHLODLevel

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 19 · prototype

```
ULevel * IWorldPartitionHLODObject::GetHLODLevel() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391490"></a>

## IWorldPartitionHLODObject::GetHLODNameOrLabel

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 22 · prototype

```
FString IWorldPartitionHLODObject::GetHLODNameOrLabel() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391491"></a>

## IWorldPartitionHLODObject::DoesRequireWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 25 · prototype

```
bool IWorldPartitionHLODObject::DoesRequireWarmup() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391492"></a>

## IWorldPartitionHLODObject::GetAssetsToWarmup

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 28 · prototype

```
TSet<UObject * > IWorldPartitionHLODObject::GetAssetsToWarmup() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391493"></a>

## IWorldPartitionHLODObject::SetVisibility

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 31 · prototype

```
void IWorldPartitionHLODObject::SetVisibility(bool bIsVisible)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391494"></a>

## IWorldPartitionHLODObject::GetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 34 · prototype

```
const FGuid & IWorldPartitionHLODObject::GetSourceCellGuid() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391495"></a>

## IWorldPartitionHLODObject::IsStandalone

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 37 · prototype

```
bool IWorldPartitionHLODObject::IsStandalone() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391496"></a>

## IWorldPartitionHLODObject::GetStandaloneHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 40 · prototype

```
const FGuid & IWorldPartitionHLODObject::GetStandaloneHLODGuid() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391497"></a>

## IWorldPartitionHLODObject::IsCustomHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 43 · prototype

```
bool IWorldPartitionHLODObject::IsCustomHLOD() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391498"></a>

## IWorldPartitionHLODObject::GetCustomHLODGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODObject.h, строка 46 · prototype

```
const FGuid & IWorldPartitionHLODObject::GetCustomHLODGuid() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391499"></a>

## FHLODCreationParams::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 48 · function

```
const UExternalDataLayerAsset * FHLODCreationParams::GetExternalDataLayerAsset() const
```

AST · строки 48–56

```
50 Объявляет — auto IsAnExternalDataLayerPred = [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); };
51 Если (const UDataLayerInstance* const* ExternalDataLayerInstance = DataLayerInstances.FindByPredicate(IsAnExternalDataLayerPred))
53   Возвращает CastChecked<UExternalDataLayerInstance>(*ExternalDataLayerInstance)->GetExternalDataLayerAsset()
55 Возвращает nullptr
```

<a id="sym-1391500"></a>

## FHLODCreationParams::GetExternalDataLayerAsset::__anonfdb9e1f60102

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 50 · function

```
FHLODCreationParams::GetExternalDataLayerAsset::__anonfdb9e1f60102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1391501"></a>

## IWorldPartitionHLODUtilities::~IWorldPartitionHLODUtilities

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 77 · prototype

```
IWorldPartitionHLODUtilities::~IWorldPartitionHLODUtilities()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391502"></a>

## IWorldPartitionHLODUtilities::CreateHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 86 · prototype

```
TArray<AWorldPartitionHLOD * > IWorldPartitionHLODUtilities::CreateHLODActors(FHLODCreationContext & InCreationContext,const FHLODCreationParams & InCreationParams,const TArray<IStreamingGenerationContext::FActorInstance> & InActors)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391503"></a>

## IWorldPartitionHLODUtilities::BuildHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 94 · prototype

```
bool IWorldPartitionHLODUtilities::BuildHLOD(const FHLODBuildParams & InBuildParams)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391504"></a>

## IWorldPartitionHLODUtilities::GetHLODBuilderClass

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 102 · prototype

```
TSubclassOf<UHLODBuilder> IWorldPartitionHLODUtilities::GetHLODBuilderClass(const UHLODLayer * InHLODLayer)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391505"></a>

## IWorldPartitionHLODUtilities::CreateHLODBuilderSettings

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 110 · prototype

```
UHLODBuilderSettings * IWorldPartitionHLODUtilities::CreateHLODBuilderSettings(UHLODLayer * InHLODLayer)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391506"></a>

## IWorldPartitionHLODUtilities::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 119 · prototype

```
IWorldPartitionHLODUtilities::DECLARE_DELEGATE_RetVal_ThreeParams(EHLODRebuildPolicyDecision,FHLODBuildEvaluator,AWorldPartitionHLOD *,const FHLODRebuildPolicyDataSet &,const FHLODRebuildPolicyDataSet &)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (EHLODRebuildPolicyDecision,FHLODBuildEvaluator,AWorldPartitionHLOD *,const FHLODRebuildPolicyDataSet &,const FHLODRebuildPolicyDataSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1391507"></a>

## IWorldPartitionHLODUtilities::SetHLODBuildEvaluator

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 125 · prototype

```
void IWorldPartitionHLODUtilities::SetHLODBuildEvaluator(FHLODBuildEvaluator BuildEvaluatorDelegate)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391508"></a>

## IWorldPartitionHLODUtilities::CreateHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 128 · function

```
TArray<AWorldPartitionHLOD * > IWorldPartitionHLODUtilities::CreateHLODActors(FHLODCreationContext & InCreationContext,const FHLODCreationParams & InCreationParams,const TArray<IStreamingGenerationContext::FActorInstance> & InActors,const TArray<const UDataLayerInstance * > & InDataLayerInstances)
```

AST · строки 128–132

```
130 Записывает в const_cast<FHLODCreationParams&>(InCreationParams).DataLayerInstances значение InDataLayerInstances
131 Возвращает CreateHLODActors(InCreationContext, InCreationParams, InActors)
```

<a id="sym-1391509"></a>

## IWorldPartitionHLODUtilities::BuildHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilities.h, строка 135 · function

```
bool IWorldPartitionHLODUtilities::BuildHLOD(AWorldPartitionHLOD * InHLODActor)
```

AST · строки 135–141

```
137 Объявляет — FHLODBuildParams Params;
138 Записывает в Params.HLODActor значение InHLODActor
139 Записывает в Params.bForceBuild значение false
140 Возвращает BuildHLOD(Params)
```

<a id="sym-1391510"></a>

## IWorldPartitionHLODUtilitiesModule::GetUtilities

Source/Runtime/Engine/Public/WorldPartition/HLOD/IWorldPartitionHLODUtilitiesModule.h, строка 13 · prototype

```
IWorldPartitionHLODUtilities * IWorldPartitionHLODUtilitiesModule::GetUtilities()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391511"></a>

## FHLODModifierScalarParameter::FHLODModifierScalarParameter

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 18 · function

```
GENERATED_USTRUCT_BODY () FHLODModifierScalarParameter::FHLODModifierScalarParameter()
```

AST · строки 18–22

```
19 Инициализирует — : OverrideValue(0.0f)
21 Записывает в ParameterName значение FName("Scalar")
```

<a id="sym-1391512"></a>

## UMaterialParameterCollectionHLODModifier::CanModifyHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 37 · prototype

```
bool UMaterialParameterCollectionHLODModifier::CanModifyHLOD(TSubclassOf<UHLODBuilder> InHLODBuilderClass) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362414)

<a id="sym-1391513"></a>

## UMaterialParameterCollectionHLODModifier::BeginHLODBuild

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 38 · prototype

```
void UMaterialParameterCollectionHLODModifier::BeginHLODBuild(const FHLODBuildContext & InHLODBuildContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362415)

<a id="sym-1391514"></a>

## UMaterialParameterCollectionHLODModifier::EndHLODBuild

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 39 · prototype

```
void UMaterialParameterCollectionHLODModifier::EndHLODBuild(TArray<UActorComponent * > & InOutComponents)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362416)

<a id="sym-1391515"></a>

## UMaterialParameterCollectionHLODModifier::ApplyScalarParameterOverrides

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 49 · prototype

```
void UMaterialParameterCollectionHLODModifier::ApplyScalarParameterOverrides(UMaterialParameterCollectionInstance * Instance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362417)

<a id="sym-1391516"></a>

## UMaterialParameterCollectionHLODModifier::RestoreScalarParameterValues

Source/Runtime/Engine/Public/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.h, строка 50 · prototype

```
void UMaterialParameterCollectionHLODModifier::RestoreScalarParameterValues(UMaterialParameterCollectionInstance * Instance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362418)

<a id="sym-1391517"></a>

## AWorldPartitionStandaloneHLOD::AWorldPartitionStandaloneHLOD

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 16 · prototype

```
AWorldPartitionStandaloneHLOD::AWorldPartitionStandaloneHLOD(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362419)

<a id="sym-1391518"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceID

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 19 · prototype

```
const FLevelInstanceID & AWorldPartitionStandaloneHLOD::GetLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362420)

Комментарий исходника

```
~ Begin ILevelInstanceInterface
```

<a id="sym-1391519"></a>

## AWorldPartitionStandaloneHLOD::HasValidLevelInstanceID

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 20 · prototype

```
bool AWorldPartitionStandaloneHLOD::HasValidLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362421)

<a id="sym-1391520"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 21 · prototype

```
const FGuid & AWorldPartitionStandaloneHLOD::GetLevelInstanceGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362422)

<a id="sym-1391521"></a>

## AWorldPartitionStandaloneHLOD::GetWorldAsset

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 22 · prototype

```
const TSoftObjectPtr<UWorld> & AWorldPartitionStandaloneHLOD::GetWorldAsset() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362423)

<a id="sym-1391522"></a>

## AWorldPartitionStandaloneHLOD::IsLoadingEnabled

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 23 · prototype

```
bool AWorldPartitionStandaloneHLOD::IsLoadingEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362424)

<a id="sym-1391523"></a>

## AWorldPartitionStandaloneHLOD::SetWorldAsset

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 24 · prototype

```
bool AWorldPartitionStandaloneHLOD::SetWorldAsset(TSoftObjectPtr<UWorld> InWorldAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362425)

<a id="sym-1391524"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceComponent

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 27 · prototype

```
ULevelInstanceComponent * AWorldPartitionStandaloneHLOD::GetLevelInstanceComponent() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362426)

<a id="sym-1391525"></a>

## AWorldPartitionStandaloneHLOD::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 28 · prototype

```
ELevelInstanceRuntimeBehavior AWorldPartitionStandaloneHLOD::GetDesiredRuntimeBehavior() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362427)

<a id="sym-1391526"></a>

## AWorldPartitionStandaloneHLOD::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 29 · prototype

```
ELevelInstanceRuntimeBehavior AWorldPartitionStandaloneHLOD::GetDefaultRuntimeBehavior() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362428)

<a id="sym-1391527"></a>

## AWorldPartitionStandaloneHLOD::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 35 · prototype

```
bool AWorldPartitionStandaloneHLOD::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362429)

<a id="sym-1391528"></a>

## AWorldPartitionStandaloneHLOD::CanEditChangeComponent

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 36 · prototype

```
bool AWorldPartitionStandaloneHLOD::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362430)

<a id="sym-1391529"></a>

## AWorldPartitionStandaloneHLOD::PostRegisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 41 · prototype

```
void AWorldPartitionStandaloneHLOD::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362431)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1391530"></a>

## AWorldPartitionStandaloneHLOD::PostUnregisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 42 · prototype

```
void AWorldPartitionStandaloneHLOD::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362432)

<a id="sym-1391531"></a>

## AWorldPartitionStandaloneHLOD::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODActor.h, строка 45 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldPartitionStandaloneHLOD::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362433)

<a id="sym-1391532"></a>

## UWorldPartitionStandaloneHLODSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 32 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362435)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1391533"></a>

## UWorldPartitionStandaloneHLODSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 33 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362436)

<a id="sym-1391534"></a>

## UWorldPartitionStandaloneHLODSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 37 · prototype

```
bool UWorldPartitionStandaloneHLODSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362437)

Комментарий исходника

```
~ Begin UWorldSubsystem Interface.
```

<a id="sym-1391535"></a>

## UWorldPartitionStandaloneHLODSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 38 · prototype

```
bool UWorldPartitionStandaloneHLODSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362438)

<a id="sym-1391536"></a>

## UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 41 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors(FStandaloneHLODActorParams InStandaloneHLODActorParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1363.md#sym-1362439) · [строка 106](symbols-1363.md#sym-1362442) · [строка 234](symbols-1363.md#sym-1362451)

<a id="sym-1391537"></a>

## UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActors

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 42 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActors(FGuid InGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362455)

<a id="sym-1391538"></a>

## UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActorsRecursive

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 44 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActorsRecursive(const FLevelInstanceActorDesc & InLevelInstanceActorDesc,const FTransform InActorTransform,bool bChildrenOnly)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362451)

<a id="sym-1391539"></a>

## UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActorsRecursive

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 45 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActorsRecursive(const FLevelInstanceActorDesc & InLevelInstanceActorDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362454)

<a id="sym-1391540"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActor

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 47 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActor(TFunctionRef<void (AWorldPartitionStandaloneHLOD *)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362456)

<a id="sym-1391541"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorWithLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 48 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorWithLevelInstanceGuid(TFunctionRef<void (AWorldPartitionStandaloneHLOD *,const FGuid & LevelInstanceGuid)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362457)

<a id="sym-1391542"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorFiltered

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 49 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorFiltered(FGuid InGuid,TFunctionRef<void (AWorldPartitionStandaloneHLOD *)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362458)

<a id="sym-1391543"></a>

## UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 51 · prototype

```
bool UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(const FString & InWorldPackageName,FString & OutFolderPath,FString & OutPackagePrefix)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362459)

<a id="sym-1391544"></a>

## UWorldPartitionStandaloneHLODSubsystem::GetChildHLODActorsContainer

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 53 · prototype

```
bool UWorldPartitionStandaloneHLODSubsystem::GetChildHLODActorsContainer(const FActorContainerID & InContainerID,FActorContainerID & OutChildContainerID) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362460)

<a id="sym-1391545"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 56 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362439)

<a id="sym-1391546"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 57 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362441)

<a id="sym-1391547"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorChanged

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 59 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362442)

<a id="sym-1391548"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 60 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362444)

<a id="sym-1391549"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnObjectPropertyChanged

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 61 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362446)

<a id="sym-1391550"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceRegistered

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 63 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceRegistered(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362447)

<a id="sym-1391551"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceUnregistered

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 64 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceUnregistered(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362448)

<a id="sym-1391552"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld

Source/Runtime/Engine/Public/WorldPartition/HLOD/StandaloneHLODSubsystem.h, строка 66 · prototype

```
void UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362449)

<a id="sym-1391553"></a>

## IWorldPartitionEditorModule::~IWorldPartitionEditorModule

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 16 · prototype

```
IWorldPartitionEditorModule::~IWorldPartitionEditorModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391554"></a>

## IWorldPartitionEditorModule::Get

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 18 · prototype

```
IWorldPartitionEditorModule & IWorldPartitionEditorModule::Get()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329141)

<a id="sym-1391555"></a>

## IWorldPartitionEditorModule::ConvertMap

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 20 · prototype

```
bool IWorldPartitionEditorModule::ConvertMap(const FString & InLongPackageName)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391556"></a>

## IWorldPartitionEditorModule::RunBuilder

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 23 · function

```
bool IWorldPartitionEditorModule::RunBuilder(TSubclassOf<UWorldPartitionBuilder> BuilderClass,const FString & InLongPackageName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1391557"></a>

## IWorldPartitionEditorModule::RunBuilder

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 33 · prototype

```
bool IWorldPartitionEditorModule::RunBuilder(TSubclassOf<UWorldPartitionBuilder> BuilderClass,UWorld * InWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391558"></a>

## IWorldPartitionEditorModule::RunBuilder

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 34 · prototype

```
bool IWorldPartitionEditorModule::RunBuilder(const FRunBuilderParams & Params)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391559"></a>

## IWorldPartitionEditorModule::GetPlacementGridSize

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 36 · prototype

```
int32 IWorldPartitionEditorModule::GetPlacementGridSize() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391560"></a>

## IWorldPartitionEditorModule::GetInstancedFoliageGridSize

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 37 · prototype

```
int32 IWorldPartitionEditorModule::GetInstancedFoliageGridSize() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391561"></a>

## IWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 38 · prototype

```
int32 IWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391562"></a>

## IWorldPartitionEditorModule::GetEnableLoadingInEditor

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 40 · prototype

```
bool IWorldPartitionEditorModule::GetEnableLoadingInEditor() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391563"></a>

## IWorldPartitionEditorModule::SetEnableLoadingInEditor

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 41 · prototype

```
void IWorldPartitionEditorModule::SetEnableLoadingInEditor(bool bInEnableLoadingInEditor)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391564"></a>

## IWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 43 · prototype

```
bool IWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391565"></a>

## IWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 44 · prototype

```
void IWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE(bool bInEnableLoadingInEditor)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391566"></a>

## IWorldPartitionEditorModule::GetDisablePIE

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 46 · prototype

```
bool IWorldPartitionEditorModule::GetDisablePIE() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391567"></a>

## IWorldPartitionEditorModule::SetDisablePIE

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 47 · prototype

```
void IWorldPartitionEditorModule::SetDisablePIE(bool bInDisablePIE)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391568"></a>

## IWorldPartitionEditorModule::GetDisableBugIt

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 49 · prototype

```
bool IWorldPartitionEditorModule::GetDisableBugIt() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391569"></a>

## IWorldPartitionEditorModule::SetDisableBugIt

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 50 · prototype

```
void IWorldPartitionEditorModule::SetDisableBugIt(bool bInDisableBugIt)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391570"></a>

## IWorldPartitionEditorModule::GetAdvancedMode

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 52 · prototype

```
bool IWorldPartitionEditorModule::GetAdvancedMode() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391571"></a>

## IWorldPartitionEditorModule::SetAdvancedMode

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 53 · prototype

```
void IWorldPartitionEditorModule::SetAdvancedMode(bool bInAdvancedMode)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391572"></a>

## IWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 55 · prototype

```
bool IWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391573"></a>

## IWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 56 · prototype

```
void IWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation(bool bInRequireExplicitHLODLayerPartitionAssignation)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391574"></a>

## IWorldPartitionEditorModule::IsEditingContentBundle

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 58 · prototype

```
bool IWorldPartitionEditorModule::IsEditingContentBundle() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391575"></a>

## IWorldPartitionEditorModule::IsEditingContentBundle

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 59 · prototype

```
bool IWorldPartitionEditorModule::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391576"></a>

## IWorldPartitionEditorModule::GetShowHLODsInEditor

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 61 · prototype

```
bool IWorldPartitionEditorModule::GetShowHLODsInEditor() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391577"></a>

## IWorldPartitionEditorModule::SetShowHLODsInEditor

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 62 · prototype

```
void IWorldPartitionEditorModule::SetShowHLODsInEditor(bool bInShowHLODsInEditor)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391578"></a>

## IWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 64 · prototype

```
bool IWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391579"></a>

## IWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 65 · prototype

```
void IWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions(bool bInShowHLODsOverLoadedRegions)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391580"></a>

## IWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 67 · prototype

```
double IWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391581"></a>

## IWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 68 · prototype

```
void IWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance(double InMinDrawDistance)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391582"></a>

## IWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 70 · prototype

```
double IWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391583"></a>

## IWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 71 · prototype

```
void IWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance(double InMaxDrawDistance)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391584"></a>

## IWorldPartitionEditorModule::IsHLODInEditorAllowed

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 73 · prototype

```
bool IWorldPartitionEditorModule::IsHLODInEditorAllowed(UWorld * InWorld,FText * OutDisallowedReason=nullptr) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391585"></a>

## IWorldPartitionEditorModule::HasErrors

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 76 · prototype

```
bool IWorldPartitionEditorModule::HasErrors(UWorld * World) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391586"></a>

## IWorldPartitionEditorModule::RepairErrors

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 79 · prototype

```
void IWorldPartitionEditorModule::RepairErrors(UWorld * World)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391587"></a>

## IWorldPartitionEditorModule::WriteHLODStats

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 98 · prototype

```
bool IWorldPartitionEditorModule::WriteHLODStats(const FWriteHLODStatsParams & Params) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391588"></a>

## IWorldPartitionEditorModule::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 101 · prototype

```
IWorldPartitionEditorModule::DECLARE_EVENT_OneParam(IWorldPartitionEditorModule,FWorldPartitionCreated,UWorld *)
```

Явное объявление · строки 101–101

```
Объявляет событие. Аргументы объявления — (IWorldPartitionEditorModule,FWorldPartitionCreated,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1391589"></a>

## IWorldPartitionEditorModule::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 104 · prototype

```
IWorldPartitionEditorModule::DECLARE_EVENT_OneParam(IWorldPartitionEditorModule,FOnPreExecuteCommandlet,FRunBuilderParams &)
```

Явное объявление · строки 104–104

```
Объявляет событие. Аргументы объявления — (IWorldPartitionEditorModule,FOnPreExecuteCommandlet,FRunBuilderParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1391590"></a>

## IWorldPartitionEditorModule::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 107 · prototype

```
IWorldPartitionEditorModule::DECLARE_EVENT_OneParam(IWorldPartitionEditorModule,FOnExecuteCommandlet,TArray<FString> &)
```

Явное объявление · строки 107–107

```
Объявляет событие. Аргументы объявления — (IWorldPartitionEditorModule,FOnExecuteCommandlet,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1391591"></a>

## IWorldPartitionEditorModule::DECLARE_EVENT

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 110 · prototype

```
IWorldPartitionEditorModule::DECLARE_EVENT(IWorldPartitionEditorModule,FOnPostExecuteCommandlet)
```

Явное объявление · строки 110–110

```
Объявляет событие. Аргументы объявления — (IWorldPartitionEditorModule,FOnPostExecuteCommandlet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1391592"></a>

## IWorldPartitionEditorModule::OnWorldPartitionCreated

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 113 · prototype

```
FWorldPartitionCreated & IWorldPartitionEditorModule::OnWorldPartitionCreated()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391593"></a>

## IWorldPartitionEditorModule::OnPreExecuteCommandlet

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 116 · prototype

```
FOnPreExecuteCommandlet & IWorldPartitionEditorModule::OnPreExecuteCommandlet()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391594"></a>

## IWorldPartitionEditorModule::OnExecuteCommandlet

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 119 · prototype

```
FOnExecuteCommandlet & IWorldPartitionEditorModule::OnExecuteCommandlet()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391595"></a>

## IWorldPartitionEditorModule::OnPostExecuteCommandlet

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionEditorModule.h, строка 122 · prototype

```
FOnPostExecuteCommandlet & IWorldPartitionEditorModule::OnPostExecuteCommandlet()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391596"></a>

## FWorldPartitionResolveData::FWorldPartitionResolveData

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 16 · function

```
GENERATED_USTRUCT_BODY () FWorldPartitionResolveData::FWorldPartitionResolveData()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1391597"></a>

## FWorldPartitionResolveData::FWorldPartitionResolveData

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 19 · function

```
FWorldPartitionResolveData::FWorldPartitionResolveData(const FActorContainerID & InContainerID,const FString & InSourceWorldAssetPath)
```

AST · строки 19–20

```
20 Инициализирует — : ContainerID(InContainerID), SourceWorldAssetPath(InSourceWorldAssetPath)
20 Пустое тело функции.
```

<a id="sym-1391598"></a>

## FWorldPartitionResolveData::FWorldPartitionResolveData

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 22 · function

```
FWorldPartitionResolveData::FWorldPartitionResolveData(const FActorContainerID & InContainerID,const FTopLevelAssetPath & InSourceWorldAssetPath)
```

AST · строки 22–23

```
23 Инициализирует — : ContainerID(InContainerID), SourceWorldAssetPath(InSourceWorldAssetPath)
23 Пустое тело функции.
```

<a id="sym-1391599"></a>

## FWorldPartitionResolveData::IsValid

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 25 · function

```
bool FWorldPartitionResolveData::IsValid() const
```

AST · строки 25–25

```
25 Возвращает !ContainerID.IsMainContainer()
```

<a id="sym-1391600"></a>

## FWorldPartitionResolveData::ResolveObject

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 27 · prototype

```
bool FWorldPartitionResolveData::ResolveObject(UWorld * InWorld,const FSoftObjectPath & InObjectPath,UObject * & OutObject) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363371)

<a id="sym-1391601"></a>

## IWorldPartitionObjectResolver::SetWorldPartitionResolveData

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 50 · prototype

```
void IWorldPartitionObjectResolver::SetWorldPartitionResolveData(const FWorldPartitionResolveData & InEmbeddingData)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391602"></a>

## IWorldPartitionObjectResolver::GetWorldPartitionResolveData

Source/Runtime/Engine/Public/WorldPartition/IWorldPartitionObjectResolver.h, строка 52 · prototype

```
const FWorldPartitionResolveData & IWorldPartitionObjectResolver::GetWorldPartitionResolveData() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391603"></a>

## FLandscapeActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/Landscape/LandscapeActorDesc.h, строка 16 · prototype

```
void FLandscapeActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362461)

<a id="sym-1391604"></a>

## FLandscapeActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/Landscape/LandscapeActorDesc.h, строка 17 · prototype

```
bool FLandscapeActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362463)

<a id="sym-1391605"></a>

## FLandscapeActorDesc::GetSceneOutlinerParent

Source/Runtime/Engine/Public/WorldPartition/Landscape/LandscapeActorDesc.h, строка 18 · prototype

```
const FGuid & FLandscapeActorDesc::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362464)

<a id="sym-1391606"></a>

## FLandscapeActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/Landscape/LandscapeActorDesc.h, строка 21 · function

```
uint32 FLandscapeActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FLandscapeActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает sizeof(FLandscapeActorDesc)
```

<a id="sym-1391607"></a>

## FLandscapeActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/Landscape/LandscapeActorDesc.h, строка 22 · prototype

```
void FLandscapeActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362462)

<a id="sym-1391608"></a>

## FLevelInstanceActorDesc::FLevelInstanceActorDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 29 · prototype

```
FLevelInstanceActorDesc::FLevelInstanceActorDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362465)

<a id="sym-1391609"></a>

## FLevelInstanceActorDesc::IsChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 32 · prototype

```
bool FLevelInstanceActorDesc::IsChildContainerInstance() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362476)

<a id="sym-1391610"></a>

## FLevelInstanceActorDesc::GetChildContainerFilterType

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 34 · function

```
EWorldPartitionActorFilterType FLevelInstanceActorDesc::GetChildContainerFilterType() const
```

AST · строки 34–34

```
34 Возвращает IsChildContainerInstance() ? EWorldPartitionActorFilterType::Loading : EWorldPartitionActorFilterType::None
```

<a id="sym-1391611"></a>

## FLevelInstanceActorDesc::GetChildContainerPackage

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 35 · function

```
FName FLevelInstanceActorDesc::GetChildContainerPackage() const
```

Возвращает результат WorldAsset.GetLongPackageFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает WorldAsset.GetLongPackageFName()
```

<a id="sym-1391612"></a>

## FLevelInstanceActorDesc::GetChildContainerName

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 36 · prototype

```
FString FLevelInstanceActorDesc::GetChildContainerName() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362469)

<a id="sym-1391613"></a>

## FLevelInstanceActorDesc::GetChildContainerFilter

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 37 · function

```
const FWorldPartitionActorFilter * FLevelInstanceActorDesc::GetChildContainerFilter() const
```

Применяет унарный оператор & к Filter и возвращает результат.

AST · строки 37–37

```
37 Возвращает &Filter
```

<a id="sym-1391614"></a>

## FLevelInstanceActorDesc::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 39 · prototype

```
void FLevelInstanceActorDesc::CheckForErrors(const IWorldPartitionActorDescInstanceView * InActorDescView,IStreamingGenerationErrorHandler * ErrorHandler) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362480)

<a id="sym-1391615"></a>

## FLevelInstanceActorDesc::GetChildContainerTransform

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 41 · prototype

```
FTransform FLevelInstanceActorDesc::GetChildContainerTransform() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362478)

<a id="sym-1391616"></a>

## FLevelInstanceActorDesc::GetChildContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 42 · function

```
UActorDescContainer * FLevelInstanceActorDesc::GetChildContainer() const
```

AST · строки 42–42

```
42 Вызывает check(IsChildContainerInstance())
42 Возвращает ChildContainer.Get()
```

<a id="sym-1391617"></a>

## FLevelInstanceActorDesc::HasStandaloneHLOD

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 44 · function

```
bool FLevelInstanceActorDesc::HasStandaloneHLOD() const
```

AST · строки 44–44

```
44 Возвращает bHasStandaloneHLOD
```

<a id="sym-1391618"></a>

## FLevelInstanceActorDesc::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 45 · function

```
ELevelInstanceRuntimeBehavior FLevelInstanceActorDesc::GetDesiredRuntimeBehavior() const
```

AST · строки 45–45

```
45 Возвращает DesiredRuntimeBehavior
```

<a id="sym-1391619"></a>

## FLevelInstanceActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 48 · prototype

```
void FLevelInstanceActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362467)

<a id="sym-1391620"></a>

## FLevelInstanceActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 49 · prototype

```
void FLevelInstanceActorDesc::Init(const FWorldPartitionActorDescInitData & DescData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362468)

<a id="sym-1391621"></a>

## FLevelInstanceActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 50 · prototype

```
bool FLevelInstanceActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362470)

<a id="sym-1391622"></a>

## FLevelInstanceActorDesc::TransferFrom

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 51 · prototype

```
void FLevelInstanceActorDesc::TransferFrom(const FWorldPartitionActorDesc * From)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362481)

<a id="sym-1391623"></a>

## FLevelInstanceActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 52 · function

```
uint32 FLevelInstanceActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FLevelInstanceActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает sizeof(FLevelInstanceActorDesc)
```

<a id="sym-1391624"></a>

## FLevelInstanceActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 53 · prototype

```
void FLevelInstanceActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362485)

<a id="sym-1391625"></a>

## FLevelInstanceActorDesc::SetContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 54 · prototype

```
void FLevelInstanceActorDesc::SetContainer(UActorDescContainer * InContainer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362475)

<a id="sym-1391626"></a>

## FLevelInstanceActorDesc::CreateChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 55 · prototype

```
UActorDescContainerInstance * FLevelInstanceActorDesc::CreateChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362484)

<a id="sym-1391627"></a>

## FLevelInstanceActorDesc::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 56 · prototype

```
bool FLevelInstanceActorDesc::GetChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance,FContainerInstance & OutContainerInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362479)

<a id="sym-1391628"></a>

## FLevelInstanceActorDesc::GetLoadedChildWorldPartition

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 57 · prototype

```
UWorldPartition * FLevelInstanceActorDesc::GetLoadedChildWorldPartition(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362482)

<a id="sym-1391629"></a>

## FLevelInstanceActorDesc::GetOverrideDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 58 · function

```
FLevelInstancePropertyOverrideDesc * FLevelInstanceActorDesc::GetOverrideDesc() const
```

Возвращает результат PropertyOverrideDesc.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает PropertyOverrideDesc.Get()
```

<a id="sym-1391630"></a>

## FLevelInstanceActorDesc::ValidateCircularReference

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 59 · prototype

```
bool FLevelInstanceActorDesc::ValidateCircularReference(const UActorDescContainerInstance * InParentContainer,FName InChildContainerPackage)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362483)

<a id="sym-1391631"></a>

## FLevelInstanceActorDesc::IsChildContainerInstanceInternal

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 73 · prototype

```
bool FLevelInstanceActorDesc::IsChildContainerInstanceInternal() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362477)

<a id="sym-1391632"></a>

## FLevelInstanceActorDesc::RegisterChildContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 74 · prototype

```
void FLevelInstanceActorDesc::RegisterChildContainer()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362472)

<a id="sym-1391633"></a>

## FLevelInstanceActorDesc::UnregisterChildContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 75 · prototype

```
void FLevelInstanceActorDesc::UnregisterChildContainer()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362474)

<a id="sym-1391634"></a>

## FLevelInstanceActorDesc::UpdateBounds

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceActorDesc.h, строка 76 · prototype

```
void FLevelInstanceActorDesc::UpdateBounds()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362471)

<a id="sym-1391635"></a>

## ULevelInstanceContainerInstance::ULevelInstanceContainerInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 19 · function

```
ULevelInstanceContainerInstance::ULevelInstanceContainerInstance()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1391636"></a>

## ULevelInstanceContainerInstance::~ULevelInstanceContainerInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 20 · prototype

```
ULevelInstanceContainerInstance::~ULevelInstanceContainerInstance()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391637"></a>

## ULevelInstanceContainerInstance::SetOverrideContainerAndAsset

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 29 · prototype

```
void ULevelInstanceContainerInstance::SetOverrideContainerAndAsset(UActorDescContainer * InOverrideContainer,ULevelInstancePropertyOverrideAsset * InAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362489)

<a id="sym-1391638"></a>

## ULevelInstanceContainerInstance::Initialize

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 31 · prototype

```
void ULevelInstanceContainerInstance::Initialize(const FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362487)

<a id="sym-1391639"></a>

## ULevelInstanceContainerInstance::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 32 · prototype

```
void ULevelInstanceContainerInstance::Uninitialize()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362488)

<a id="sym-1391640"></a>

## ULevelInstanceContainerInstance::GetPropertyOverridesForActor

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 34 · prototype

```
void ULevelInstanceContainerInstance::GetPropertyOverridesForActor(const FActorContainerID & InContainerID,const FGuid & InActorGuid,TArray<FWorldPartitionRuntimeCellPropertyOverride> & OutPropertyOverrides) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362495)

<a id="sym-1391641"></a>

## ULevelInstanceContainerInstance::GetPropertyOverridesForActor

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 35 · prototype

```
void ULevelInstanceContainerInstance::GetPropertyOverridesForActor(const FActorContainerID & InContainerID,const FActorContainerID & InContextContainerID,const FGuid & InActorGuid,TArray<FLevelInstanceActorPropertyOverride> & OutPropertyOverrides) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362496)

<a id="sym-1391642"></a>

## ULevelInstanceContainerInstance::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 37 · prototype

```
void ULevelInstanceContainerInstance::RegisterContainer(const FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362490)

<a id="sym-1391643"></a>

## ULevelInstanceContainerInstance::UnregisterContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 38 · prototype

```
void ULevelInstanceContainerInstance::UnregisterContainer()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362491)

<a id="sym-1391644"></a>

## ULevelInstanceContainerInstance::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 40 · prototype

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetActorDesc(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362493)

<a id="sym-1391645"></a>

## ULevelInstanceContainerInstance::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 41 · prototype

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetActorDescChecked(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362494)

<a id="sym-1391646"></a>

## ULevelInstanceContainerInstance::GetOverrideActorDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 43 · prototype

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & Path=FActorContainerPath ()) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362492)

<a id="sym-1391647"></a>

## ULevelInstanceContainerInstance::CreateActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstanceContainerInstance.h, строка 45 · function

```
FWorldPartitionActorDescInstance ULevelInstanceContainerInstance::CreateActorDescInstance(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 45–45

```
45 Возвращает FWorldPartitionActorDescInstance(this, GetActorDescChecked(InActorDesc->GetGuid()))
```

<a id="sym-1391648"></a>

## FLevelInstancePropertyOverrideDesc::~FLevelInstancePropertyOverrideDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 20 · prototype

```
FLevelInstancePropertyOverrideDesc::~FLevelInstancePropertyOverrideDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362550)

<a id="sym-1391649"></a>

## FLevelInstancePropertyOverrideDesc::GetWorldPackage

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 23 · function

```
FName FLevelInstancePropertyOverrideDesc::GetWorldPackage() const
```

Возвращает результат WorldAsset.GetLongPackageFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает WorldAsset.GetLongPackageFName()
```

<a id="sym-1391650"></a>

## FLevelInstancePropertyOverrideDesc::GetAssetPath

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 24 · function

```
FSoftObjectPath FLevelInstancePropertyOverrideDesc::GetAssetPath() const
```

AST · строки 24–24

```
24 Возвращает AssetPath
```

<a id="sym-1391651"></a>

## FLevelInstancePropertyOverrideDesc::GetAssetPackage

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 25 · function

```
FName FLevelInstancePropertyOverrideDesc::GetAssetPackage() const
```

AST · строки 25–25

```
25 Возвращает PackageName
```

<a id="sym-1391652"></a>

## FLevelInstancePropertyOverrideDesc::Init

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 27 · prototype

```
void FLevelInstancePropertyOverrideDesc::Init(const ULevelInstancePropertyOverrideAsset * InPropertyOverride)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362551)

<a id="sym-1391653"></a>

## FLevelInstancePropertyOverrideDesc::TransferNonEditedContainers

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 29 · prototype

```
void FLevelInstancePropertyOverrideDesc::TransferNonEditedContainers(const FLevelInstancePropertyOverrideDesc * InExistingOverrideDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362552)

<a id="sym-1391654"></a>

## FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 32 · prototype

```
FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362557)

Комментарий исходника

```
Returns the overriden ActorDesc for an Actor part of BaseContainer or any of its Child containers
```

<a id="sym-1391655"></a>

## FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 33 · prototype

```
const FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362558)

<a id="sym-1391656"></a>

## FLevelInstancePropertyOverrideDesc::SetContainerForActorDescs

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 35 · prototype

```
void FLevelInstancePropertyOverrideDesc::SetContainerForActorDescs(UActorDescContainer * InContainer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362553)

<a id="sym-1391657"></a>

## FLevelInstancePropertyOverrideDesc::GetActorDescsPerContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 37 · function

```
const TMap<FActorContainerPath,TMap<FGuid,TSharedPtr<FWorldPartitionActorDesc>>> & FLevelInstancePropertyOverrideDesc::GetActorDescsPerContainer() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ActorDescsPerContainer
```

<a id="sym-1391658"></a>

## FLevelInstancePropertyOverrideDesc::SerializeTo

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 39 · prototype

```
void FLevelInstancePropertyOverrideDesc::SerializeTo(TArray<uint8> & OutPayload)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362561)

<a id="sym-1391659"></a>

## FLevelInstancePropertyOverrideDesc::SerializeFrom

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 40 · prototype

```
void FLevelInstancePropertyOverrideDesc::SerializeFrom(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362562)

<a id="sym-1391660"></a>

## FLevelInstancePropertyOverrideDesc::GetBaseDescByGuid

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 43 · prototype

```
const FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetBaseDescByGuid(const FActorContainerPath & InContainerPath,const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362560)

Комментарий исходника

```
Utility methods to find Base ActorDescs
```

<a id="sym-1391661"></a>

## FLevelInstancePropertyOverrideDesc::GetBaseContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 44 · prototype

```
const UActorDescContainer * FLevelInstancePropertyOverrideDesc::GetBaseContainer(const UActorDescContainer * InContainer,const FActorContainerPath & InContainerPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362559)

<a id="sym-1391662"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerName

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 46 · prototype

```
FString FLevelInstancePropertyOverrideDesc::GetContainerName() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362554)

<a id="sym-1391663"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerNameFromAssetPath

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 47 · prototype

```
FString FLevelInstancePropertyOverrideDesc::GetContainerNameFromAssetPath(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362555)

<a id="sym-1391664"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerNameFromAsset

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 48 · prototype

```
FString FLevelInstancePropertyOverrideDesc::GetContainerNameFromAsset(ULevelInstancePropertyOverrideAsset * InAsset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362556)

<a id="sym-1391665"></a>

## FLevelInstancePropertyOverrideDesc::GetBaseContainer

Source/Runtime/Engine/Public/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.h, строка 50 · function

```
UActorDescContainer * FLevelInstancePropertyOverrideDesc::GetBaseContainer() const
```

AST · строки 50–50

```
50 Возвращает BaseContainer
```

<a id="sym-1391666"></a>

## FLoaderAdapterActor::FLoaderAdapterActor

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActor.h, строка 12 · prototype

```
FLoaderAdapterActor::FLoaderAdapterActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362564)

<a id="sym-1391667"></a>

## FLoaderAdapterActor::GetBoundingBox

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActor.h, строка 15 · prototype

```
TOptional<FBox> FLoaderAdapterActor::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362565)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface::ILoader interface
```

<a id="sym-1391668"></a>

## FLoaderAdapterActor::GetLabel

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActor.h, строка 16 · prototype

```
TOptional<FString> FLoaderAdapterActor::GetLabel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362566)

<a id="sym-1391669"></a>

## FLoaderAdapterActor::Intersect

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActor.h, строка 21 · prototype

```
bool FLoaderAdapterActor::Intersect(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362567)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface::ILoaderAdapterSpatial interface
```

<a id="sym-1391670"></a>

## FLoaderAdapterActorList::FLoaderAdapterActorList

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 12 · prototype

```
FLoaderAdapterActorList::FLoaderAdapterActorList(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362568)

<a id="sym-1391671"></a>

## FLoaderAdapterActorList::AddActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 14 · prototype

```
void FLoaderAdapterActorList::AddActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362569)

<a id="sym-1391672"></a>

## FLoaderAdapterActorList::AddActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 15 · prototype

```
void FLoaderAdapterActorList::AddActors(const TArray<FWorldPartitionHandle> & ActorHandles)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362570)

<a id="sym-1391673"></a>

## FLoaderAdapterActorList::RemoveActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 17 · prototype

```
void FLoaderAdapterActorList::RemoveActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362571)

<a id="sym-1391674"></a>

## FLoaderAdapterActorList::RemoveActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 18 · prototype

```
void FLoaderAdapterActorList::RemoveActors(const TArray<FWorldPartitionHandle> & ActorHandles)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362572)

<a id="sym-1391675"></a>

## FLoaderAdapterActorList::ContainsActor

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 20 · prototype

```
bool FLoaderAdapterActorList::ContainsActor(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362573)

<a id="sym-1391676"></a>

## FLoaderAdapterActorList::ContainsActor

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 21 · prototype

```
bool FLoaderAdapterActorList::ContainsActor(const FWorldPartitionHandle & ActorHandle) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362574)

<a id="sym-1391677"></a>

## FLoaderAdapterActorList::PassActorDescFilter

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterActorList.h, строка 25 · prototype

```
bool FLoaderAdapterActorList::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362575)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface::ILoaderAdapterList interface
```

<a id="sym-1391678"></a>

## FLoaderAdapterList::FLoaderAdapterList

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterList.h, строка 12 · prototype

```
FLoaderAdapterList::FLoaderAdapterList(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362576)

<a id="sym-1391679"></a>

## FLoaderAdapterList::~FLoaderAdapterList

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterList.h, строка 13 · prototype

```
FLoaderAdapterList::~FLoaderAdapterList()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391680"></a>

## FLoaderAdapterList::GetActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterList.h, строка 15 · function

```
const TSet<FWorldPartitionHandle> & FLoaderAdapterList::GetActors() const
```

Границы Ctags · строки 15–15

```
15 Возвращает Actors
```

<a id="sym-1391681"></a>

## FLoaderAdapterList::ForEachActor

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterList.h, строка 19 · prototype

```
void FLoaderAdapterList::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362577)

Комментарий исходника

```
~ Begin ILoaderAdapter interface
```

<a id="sym-1391682"></a>

## FLoaderAdapterList::HandleActorContainer

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterList.h, строка 23 · prototype

```
void FLoaderAdapterList::HandleActorContainer(const FWorldPartitionHandle & InActor,TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362578)

<a id="sym-1391683"></a>

## FLoaderAdapterPinnedActors::FLoaderAdapterPinnedActors

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.h, строка 15 · function

```
FLoaderAdapterPinnedActors::FLoaderAdapterPinnedActors(UWorld * InWorld)
```

AST · строки 15–17

```
16 Инициализирует — : FLoaderAdapterActorList(InWorld)
17 Пустое тело функции.
```

<a id="sym-1391684"></a>

## FLoaderAdapterPinnedActors::SupportsPinning

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.h, строка 20 · function

```
bool FLoaderAdapterPinnedActors::SupportsPinning(FWorldPartitionActorDesc * InActorDesc)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1391685"></a>

## FLoaderAdapterPinnedActors::SupportsPinning

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.h, строка 22 · prototype

```
bool FLoaderAdapterPinnedActors::SupportsPinning(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362581)

<a id="sym-1391686"></a>

## FLoaderAdapterPinnedActors::SupportsPinning

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.h, строка 23 · prototype

```
bool FLoaderAdapterPinnedActors::SupportsPinning(AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362582)

<a id="sym-1391687"></a>

## FLoaderAdapterPinnedActors::PassActorDescFilter

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.h, строка 26 · prototype

```
bool FLoaderAdapterPinnedActors::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362580)

<a id="sym-1391688"></a>

## FLoaderAdapterShape::FLoaderAdapterShape

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterShape.h, строка 12 · prototype

```
FLoaderAdapterShape::FLoaderAdapterShape(UWorld * InWorld,const FBox & InBoundingBox,const FString & InLabel)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362583)

<a id="sym-1391689"></a>

## FLoaderAdapterShape::GetBoundingBox

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterShape.h, строка 15 · prototype

```
TOptional<FBox> FLoaderAdapterShape::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362584)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface::ILoader interface
```

<a id="sym-1391690"></a>

## FLoaderAdapterShape::GetLabel

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterShape.h, строка 16 · prototype

```
TOptional<FString> FLoaderAdapterShape::GetLabel() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362585)

<a id="sym-1391691"></a>

## FLoaderAdapterShape::Intersect

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterShape.h, строка 21 · prototype

```
bool FLoaderAdapterShape::Intersect(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362586)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface::ILoaderAdapterSpatial interface
```

<a id="sym-1391692"></a>

## ILoaderAdapterSpatial::ILoaderAdapterSpatial

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.h, строка 14 · prototype

```
ILoaderAdapterSpatial::ILoaderAdapterSpatial(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362587)

<a id="sym-1391693"></a>

## ILoaderAdapterSpatial::~ILoaderAdapterSpatial

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.h, строка 15 · prototype

```
ILoaderAdapterSpatial::~ILoaderAdapterSpatial()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391694"></a>

## ILoaderAdapterSpatial::ForEachActor

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.h, строка 19 · prototype

```
void ILoaderAdapterSpatial::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362588)

Комментарий исходника

```
~ Begin ILoaderAdapter interface
```

<a id="sym-1391695"></a>

## ILoaderAdapterSpatial::Intersect

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.h, строка 23 · prototype

```
bool ILoaderAdapterSpatial::Intersect(const FBox & Box) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391696"></a>

## ILoaderAdapterSpatial::HandleIntersectingContainer

Source/Runtime/Engine/Public/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.h, строка 26 · prototype

```
void ILoaderAdapterSpatial::HandleIntersectingContainer(UWorldPartition * InWorldPartition,const FBox & InBoundingBox,TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362589)

<a id="sym-1391697"></a>

## ANavigationDataChunkActor::PostLoad

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 20 · prototype

```
void ANavigationDataChunkActor::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362592)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1391698"></a>

## ANavigationDataChunkActor::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 21 · prototype

```
void ANavigationDataChunkActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362593)

<a id="sym-1391699"></a>

## ANavigationDataChunkActor::GetDefaultGridSize

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 25 · prototype

```
uint32 ANavigationDataChunkActor::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362594)

Комментарий исходника

```
~ Begin APartitionActor Interface
```

<a id="sym-1391700"></a>

## ANavigationDataChunkActor::AddNavigationDataChunkInEditor

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 28 · prototype

```
void ANavigationDataChunkActor::AddNavigationDataChunkInEditor(const UNavigationSystemBase & NavSys)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362595)

<a id="sym-1391701"></a>

## ANavigationDataChunkActor::GetNavDataChunk

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 31 · function

```
const TArray<UNavigationDataChunk * > & ANavigationDataChunkActor::GetNavDataChunk() const
```

Границы Ctags · строки 31–31

```
31 Возвращает NavDataChunks
```

<a id="sym-1391702"></a>

## ANavigationDataChunkActor::GetMutableNavDataChunk

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 32 · function

```
TArray<TObjectPtr<UNavigationDataChunk>> & ANavigationDataChunkActor::GetMutableNavDataChunk()
```

Границы Ctags · строки 32–32

```
32 Возвращает NavDataChunks
```

<a id="sym-1391703"></a>

## ANavigationDataChunkActor::CollectNavData

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 34 · prototype

```
void ANavigationDataChunkActor::CollectNavData(const FBox & QueryBounds,FBox & OutTilesBounds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362596)

<a id="sym-1391704"></a>

## ANavigationDataChunkActor::SetDataChunkActorBounds

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 37 · prototype

```
void ANavigationDataChunkActor::SetDataChunkActorBounds(const FBox & InBounds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362597)

<a id="sym-1391705"></a>

## ANavigationDataChunkActor::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 40 · function

```
bool ANavigationDataChunkActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1391706"></a>

## ANavigationDataChunkActor::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 41 · prototype

```
void ANavigationDataChunkActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362604)

<a id="sym-1391707"></a>

## ANavigationDataChunkActor::GetBounds

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 45 · function

```
FBox ANavigationDataChunkActor::GetBounds() const
```

AST · строки 45–45

```
45 Возвращает DataChunkActorBounds
```

<a id="sym-1391708"></a>

## ANavigationDataChunkActor::BeginPlay

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 49 · prototype

```
void ANavigationDataChunkActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362598)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1391709"></a>

## ANavigationDataChunkActor::EndPlay

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 50 · prototype

```
void ANavigationDataChunkActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362599)

<a id="sym-1391710"></a>

## ANavigationDataChunkActor::GetActorBounds

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 51 · prototype

```
void ANavigationDataChunkActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & OutOrigin,FVector & OutBoxExtent,bool bIncludeFromChildActors) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362603)

<a id="sym-1391711"></a>

## ANavigationDataChunkActor::AddNavigationDataChunkToWorld

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 54 · prototype

```
void ANavigationDataChunkActor::AddNavigationDataChunkToWorld()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362600)

<a id="sym-1391712"></a>

## ANavigationDataChunkActor::RemoveNavigationDataChunkFromWorld

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 55 · prototype

```
void ANavigationDataChunkActor::RemoveNavigationDataChunkFromWorld()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362601)

<a id="sym-1391713"></a>

## ANavigationDataChunkActor::Log

Source/Runtime/Engine/Public/WorldPartition/NavigationData/NavigationDataChunkActor.h, строка 56 · prototype

```
void ANavigationDataChunkActor::Log(const TCHAR * FunctionName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362602)

<a id="sym-1391714"></a>

## FPackedLevelActorDesc::FPackedLevelActorDesc

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 14 · function

```
FPackedLevelActorDesc::FPackedLevelActorDesc()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1391715"></a>

## FPackedLevelActorDesc::~FPackedLevelActorDesc

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 15 · prototype

```
FPackedLevelActorDesc::~FPackedLevelActorDesc()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391716"></a>

## FPackedLevelActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 18 · prototype

```
void FPackedLevelActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362605)

<a id="sym-1391717"></a>

## FPackedLevelActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 19 · prototype

```
void FPackedLevelActorDesc::Init(const FWorldPartitionActorDescInitData & DescData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362606)

<a id="sym-1391718"></a>

## FPackedLevelActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 20 · prototype

```
void FPackedLevelActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362608)

<a id="sym-1391719"></a>

## FPackedLevelActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 21 · prototype

```
bool FPackedLevelActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362607)

<a id="sym-1391720"></a>

## FPackedLevelActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/PackedLevelActor/PackedLevelActorDesc.h, строка 22 · function

```
uint32 FPackedLevelActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FPackedLevelActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает sizeof(FPackedLevelActorDesc)
```

<a id="sym-1391721"></a>

## URuntimePartition::PostEditChangeProperty

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 28 · prototype

```
UE_API void URuntimePartition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362612)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1391722"></a>

## URuntimePartition::CreateHLODRuntimePartition

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 31 · prototype

```
UE_API URuntimePartition * URuntimePartition::CreateHLODRuntimePartition(int32 InHLODIndex) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362613)

<a id="sym-1391723"></a>

## URuntimePartition::FCellDescInstance::FCellDescInstance

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 59 · prototype

```
URuntimePartition::FCellDescInstance::FCellDescInstance(const FCellDesc & InCellDesc,URuntimePartition * InSourcePartition,const TArray<const UDataLayerInstance * > & InDataLayerInstances,const FGuid & InContentBundleID)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362615)

<a id="sym-1391724"></a>

## URuntimePartition::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 76 · prototype

```
UE_API void URuntimePartition::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362610)

<a id="sym-1391725"></a>

## URuntimePartition::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 77 · prototype

```
bool URuntimePartition::SupportsHLODs() const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391726"></a>

## URuntimePartition::GetFixedGridInfo

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 78 · function

```
TOptional<FFixedGridInfo> URuntimePartition::GetFixedGridInfo() const
```

AST · строки 78–78

```
78 Возвращает {}
```

<a id="sym-1391727"></a>

## URuntimePartition::InitHLODRuntimePartitionFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 79 · prototype

```
UE_API void URuntimePartition::InitHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition,int32 InHLODIndex)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362611)

<a id="sym-1391728"></a>

## URuntimePartition::UpdateHLODRuntimePartitionFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 80 · function

```
void URuntimePartition::UpdateHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1391729"></a>

## URuntimePartition::IsValidPartitionTokens

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 82 · prototype

```
bool URuntimePartition::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

Явное объявление · строки 82–82

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391730"></a>

## URuntimePartition::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 84 · prototype

```
bool URuntimePartition::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

Явное объявление · строки 84–84

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1391731"></a>

## URuntimePartition::AppendCellGuid

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 85 · function

```
FArchive & URuntimePartition::AppendCellGuid(FArchive & InAr)
```

Границы Ctags · строки 85–85

```
85 Возвращает InAr << Name << HLODIndex
```

<a id="sym-1391732"></a>

## URuntimePartition::CreateCellDesc

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartition.h, строка 114 · prototype

```
UE_API FCellDesc URuntimePartition::CreateCellDesc(const FString & InName,bool bInIsSpatiallyLoaded,int32 InLevel,const TArray<const IStreamingGenerationContext::FActorSetInstance * > & InActorSetInstances)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362614)

<a id="sym-1391733"></a>

## URuntimePartitionLHGrid::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 29 · prototype

```
UE_API bool URuntimePartitionLHGrid::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362624)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1391734"></a>

## URuntimePartitionLHGrid::PreEditChange

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 30 · prototype

```
UE_API void URuntimePartitionLHGrid::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362625)

<a id="sym-1391735"></a>

## URuntimePartitionLHGrid::PostEditChangeProperty

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 31 · prototype

```
UE_API void URuntimePartitionLHGrid::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362626)

<a id="sym-1391736"></a>

## URuntimePartitionLHGrid::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 35 · function

```
bool URuntimePartitionLHGrid::SupportsHLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1391737"></a>

## URuntimePartitionLHGrid::InitHLODRuntimePartitionFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 36 · prototype

```
UE_API void URuntimePartitionLHGrid::InitHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition,int32 InHLODIndex)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362627)

<a id="sym-1391738"></a>

## URuntimePartitionLHGrid::UpdateHLODRuntimePartitionFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 37 · prototype

```
UE_API void URuntimePartitionLHGrid::UpdateHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362628)

<a id="sym-1391739"></a>

## URuntimePartitionLHGrid::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 38 · prototype

```
UE_API void URuntimePartitionLHGrid::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362629)

<a id="sym-1391740"></a>

## URuntimePartitionLHGrid::IsValidPartitionTokens

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 40 · prototype

```
UE_API bool URuntimePartitionLHGrid::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362630)

<a id="sym-1391741"></a>

## URuntimePartitionLHGrid::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 42 · prototype

```
UE_API bool URuntimePartitionLHGrid::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362631)

<a id="sym-1391742"></a>

## URuntimePartitionLHGrid::AppendCellGuid

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 43 · prototype

```
UE_API FArchive & URuntimePartitionLHGrid::AppendCellGuid(FArchive & InAr)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362632)

<a id="sym-1391743"></a>

## URuntimePartitionLHGrid::GetCellSize

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 46 · function

```
uint32 URuntimePartitionLHGrid::GetCellSize() const
```

AST · строки 46–49

```
48 Возвращает CellSize
```

<a id="sym-1391744"></a>

## URuntimePartitionLHGrid::GetFixedGridInfo

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.h, строка 51 · prototype

```
UE_API TOptional<FFixedGridInfo> URuntimePartitionLHGrid::GetFixedGridInfo() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362633)

<a id="sym-1391745"></a>

## URuntimePartitionLevelStreaming::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLevelStreaming.h, строка 16 · function

```
bool URuntimePartitionLevelStreaming::SupportsHLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1391746"></a>

## URuntimePartitionLevelStreaming::IsValidPartitionTokens

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLevelStreaming.h, строка 18 · prototype

```
bool URuntimePartitionLevelStreaming::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362634)

<a id="sym-1391747"></a>

## URuntimePartitionLevelStreaming::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionLevelStreaming.h, строка 20 · prototype

```
bool URuntimePartitionLevelStreaming::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362635)

<a id="sym-1391748"></a>

## URuntimePartitionPersistent::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionPersistent.h, строка 16 · function

```
bool URuntimePartitionPersistent::SupportsHLODs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1391749"></a>

## URuntimePartitionPersistent::IsValidPartitionTokens

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionPersistent.h, строка 18 · function

```
bool URuntimePartitionPersistent::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1391750"></a>

## URuntimePartitionPersistent::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/RuntimePartitionPersistent.h, строка 20 · prototype

```
bool URuntimePartitionPersistent::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362636)

<a id="sym-1391751"></a>

## UWorldPartitionRuntimeCellDataHashSet::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeCellDataHashSet.h, строка 15 · prototype

```
void UWorldPartitionRuntimeCellDataHashSet::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362637)

<a id="sym-1391752"></a>

## FRuntimePartitionHLODSetup::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 31 · prototype

```
FRuntimePartitionHLODSetup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391753"></a>

## FRuntimePartitionDesc::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 59 · prototype

```
FRuntimePartitionDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391754"></a>

## FRuntimePartitionDesc::~FRuntimePartitionDesc

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 63 · prototype

```
FRuntimePartitionDesc::~FRuntimePartitionDesc()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391755"></a>

## FRuntimePartitionDesc::FRuntimePartitionDesc

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 64 · prototype

```
FRuntimePartitionDesc::FRuntimePartitionDesc(const FRuntimePartitionDesc &)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391756"></a>

## FRuntimePartitionDesc::FRuntimePartitionDesc

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 65 · prototype

```
FRuntimePartitionDesc::FRuntimePartitionDesc(FRuntimePartitionDesc &&)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1391757"></a>

## FRuntimePartitionDesc::operator =

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 66 · prototype

```
FRuntimePartitionDesc & FRuntimePartitionDesc::operator =(const FRuntimePartitionDesc &)
```

Явное объявление · строки 66–66

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1391758"></a>

## FRuntimePartitionDesc::operator =

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 67 · prototype

```
FRuntimePartitionDesc & FRuntimePartitionDesc::operator =(FRuntimePartitionDesc &&)
```

Явное объявление · строки 67–67

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1391759"></a>

## FRuntimePartitionDesc::GetFirstSpatiallyLoadedHLODPartitionAncestor

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 88 · prototype

```
TObjectPtr<URuntimePartition> FRuntimePartitionDesc::GetFirstSpatiallyLoadedHLODPartitionAncestor(int32 HLODSetupsIndex)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362638)

<a id="sym-1391760"></a>

## FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 101 · prototype

```
void FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362639)

<a id="sym-1391761"></a>

## FRuntimePartitionStreamingData::DestroyPartitionsSpatialIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 102 · prototype

```
void FRuntimePartitionStreamingData::DestroyPartitionsSpatialIndex() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362643)

<a id="sym-1391762"></a>

## FRuntimePartitionStreamingData::HasSpatialIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 103 · function

```
bool FRuntimePartitionStreamingData::HasSpatialIndex() const
```

AST · строки 103–103

```
103 Возвращает SpatialIndex.IsValid() || SpatialIndexForce2D.IsValid() || SpatialIndex2D.IsValid()
```

<a id="sym-1391763"></a>

## FRuntimePartitionStreamingData::GetLoadingRange

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 105 · prototype

```
int32 FRuntimePartitionStreamingData::GetLoadingRange() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362644)

<a id="sym-1391764"></a>

## URuntimeHashSetExternalStreamingObject::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 144 · prototype

```
UE_API void URuntimeHashSetExternalStreamingObject::DumpStateLog(FHierarchicalLogArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362647)

<a id="sym-1391765"></a>

## URuntimeHashSetExternalStreamingObject::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 149 · prototype

```
UE_API void URuntimeHashSetExternalStreamingObject::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362650)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1391766"></a>

## URuntimeHashSetExternalStreamingObject::CreatePartitionsSpatialIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 152 · prototype

```
UE_API void URuntimeHashSetExternalStreamingObject::CreatePartitionsSpatialIndex() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362645)

<a id="sym-1391767"></a>

## URuntimeHashSetExternalStreamingObject::DestroyPartitionsSpatialIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 153 · prototype

```
UE_API void URuntimeHashSetExternalStreamingObject::DestroyPartitionsSpatialIndex() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362646)

<a id="sym-1391768"></a>

## UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 170 · prototype

```
void UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362693)

<a id="sym-1391769"></a>

## UWorldPartitionRuntimeHashSet::PostDuplicate

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 171 · prototype

```
void UWorldPartitionRuntimeHashSet::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362696)

<a id="sym-1391770"></a>

## UWorldPartitionRuntimeHashSet::PostLoad

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 172 · prototype

```
void UWorldPartitionRuntimeHashSet::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362698)

<a id="sym-1391771"></a>

## UWorldPartitionRuntimeHashSet::Draw2D

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 177 · prototype

```
bool UWorldPartitionRuntimeHashSet::Draw2D(FWorldPartitionDraw2DContext & DrawContext) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362722)

<a id="sym-1391772"></a>

## UWorldPartitionRuntimeHashSet::Draw3D

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 178 · prototype

```
void UWorldPartitionRuntimeHashSet::Draw3D(const TArray<FWorldPartitionStreamingSource> & Sources) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362730)

<a id="sym-1391773"></a>

## UWorldPartitionRuntimeHashSet::ContainsRuntimeHash

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 179 · prototype

```
bool UWorldPartitionRuntimeHashSet::ContainsRuntimeHash(const FString & Name) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362736)

<a id="sym-1391774"></a>

## UWorldPartitionRuntimeHashSet::GetStandaloneHLODActorSourceCellOverride

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 180 · prototype

```
const FGuid * UWorldPartitionRuntimeHashSet::GetStandaloneHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362713)

<a id="sym-1391775"></a>

## UWorldPartitionRuntimeHashSet::GetCustomHLODActorSourceCellOverride

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 181 · prototype

```
const FGuid * UWorldPartitionRuntimeHashSet::GetCustomHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362714)

<a id="sym-1391776"></a>

## UWorldPartitionRuntimeHashSet::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 185 · prototype

```
void UWorldPartitionRuntimeHashSet::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362655)

Комментарий исходника

```
Streaming generation interface
```

<a id="sym-1391777"></a>

## UWorldPartitionRuntimeHashSet::SupportsHLODs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 186 · prototype

```
bool UWorldPartitionRuntimeHashSet::SupportsHLODs() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362753)

<a id="sym-1391778"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 187 · prototype

```
bool UWorldPartitionRuntimeHashSet::SetupHLODActors(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362754)

<a id="sym-1391779"></a>

## UWorldPartitionRuntimeHashSet::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 188 · prototype

```
bool UWorldPartitionRuntimeHashSet::GenerateStreaming(class UWorldPartitionStreamingPolicy * StreamingPolicy,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FString> * OutPackagesToGenerate)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362762)

<a id="sym-1391780"></a>

## UWorldPartitionRuntimeHashSet::GetDefaultGrid

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 189 · prototype

```
FName UWorldPartitionRuntimeHashSet::GetDefaultGrid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362657)

<a id="sym-1391781"></a>

## UWorldPartitionRuntimeHashSet::IsValidGrid

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 190 · prototype

```
bool UWorldPartitionRuntimeHashSet::IsValidGrid(FName GridName,const UClass * ActorClass) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362658)

<a id="sym-1391782"></a>

## UWorldPartitionRuntimeHashSet::IsValidHLODLayer

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 191 · prototype

```
bool UWorldPartitionRuntimeHashSet::IsValidHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362662)

<a id="sym-1391783"></a>

## UWorldPartitionRuntimeHashSet::GetFixedGridInfo

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 192 · prototype

```
TOptional<FFixedGridInfo> UWorldPartitionRuntimeHashSet::GetFixedGridInfo(FName InGridName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362663)

<a id="sym-1391784"></a>

## UWorldPartitionRuntimeHashSet::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 193 · prototype

```
void UWorldPartitionRuntimeHashSet::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362766)

<a id="sym-1391785"></a>

## UWorldPartitionRuntimeHashSet::ForEachHLODLayer

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 194 · prototype

```
void UWorldPartitionRuntimeHashSet::ForEachHLODLayer(TFunctionRef<bool (FName,FName,int32)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362702)

<a id="sym-1391786"></a>

## UWorldPartitionRuntimeHashSet::ComputeHLODHierarchyDepth

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 195 · prototype

```
int32 UWorldPartitionRuntimeHashSet::ComputeHLODHierarchyDepth() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362703)

<a id="sym-1391787"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimeGridNameForHLODLayer

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 196 · prototype

```
FName UWorldPartitionRuntimeHashSet::ResolveRuntimeGridNameForHLODLayer(FName RuntimeGrid,const FSoftObjectPath & HLODLayerPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362704)

<a id="sym-1391788"></a>

## UWorldPartitionRuntimeHashSet::CopyGridSetupFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 197 · prototype

```
bool UWorldPartitionRuntimeHashSet::CopyGridSetupFrom(const UWorldPartitionRuntimeHash * Other)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362705)

<a id="sym-1391789"></a>

## UWorldPartitionRuntimeHashSet::ParseGridName

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 201 · prototype

```
bool UWorldPartitionRuntimeHashSet::ParseGridName(FName GridName,TArray<FName> & MainPartitionTokens,TArray<FName> & HLODPartitionTokens)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362666)

Комментарий исходника

```
Helpers
```

<a id="sym-1391790"></a>

## UWorldPartitionRuntimeHashSet::CreateFrom

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 205 · prototype

```
UWorldPartitionRuntimeHashSet * UWorldPartitionRuntimeHashSet::CreateFrom(const UWorldPartitionRuntimeHash * SrcHash)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362715)

Комментарий исходника

```
Conversions
```

<a id="sym-1391791"></a>

## UWorldPartitionRuntimeHashSet::GetExternalStreamingObjectClass

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 210 · function

```
TSubclassOf<URuntimeHashExternalStreamingObjectBase> UWorldPartitionRuntimeHashSet::GetExternalStreamingObjectClass() const
```

Возвращает результат URuntimeHashSetExternalStreamingObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает URuntimeHashSetExternalStreamingObject::StaticClass()
```

<a id="sym-1391792"></a>

## UWorldPartitionRuntimeHashSet::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 212 · prototype

```
bool UWorldPartitionRuntimeHashSet::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362670)

<a id="sym-1391793"></a>

## UWorldPartitionRuntimeHashSet::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 213 · prototype

```
bool UWorldPartitionRuntimeHashSet::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362671)

<a id="sym-1391794"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 216 · prototype

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCells(TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362672)

Комментарий исходника

```
Streaming interface
```

<a id="sym-1391795"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 217 · prototype

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery(const FWorldPartitionStreamingQuerySource & QuerySource,TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func,FWorldPartitionQueryCache * QueryCache) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362675)

<a id="sym-1391796"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 218 · prototype

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources(const TArray<FWorldPartitionStreamingSource> & Sources,TFunctionRef<bool (const UWorldPartitionRuntimeCell *,EStreamingSourceTargetState)> Func,const FWorldPartitionStreamingContext & Context=FWorldPartitionStreamingContext ()) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362682)

<a id="sym-1391797"></a>

## UWorldPartitionRuntimeHashSet::SupportsWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 221 · prototype

```
bool UWorldPartitionRuntimeHashSet::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362685)

<a id="sym-1391798"></a>

## UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 222 · prototype

```
FGuid UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming(const UWorldPartition::FRegisterWorldAssetStreamingParams & InParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362686)

<a id="sym-1391799"></a>

## UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 223 · prototype

```
bool UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362688)

<a id="sym-1391800"></a>

## UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 224 · prototype

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362691)

<a id="sym-1391801"></a>

## UWorldPartitionRuntimeHashSet::OnBeginPlay

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 227 · prototype

```
void UWorldPartitionRuntimeHashSet::OnBeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362653)

<a id="sym-1391802"></a>

## UWorldPartitionRuntimeHashSet::HasStreamingContent

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 230 · prototype

```
bool UWorldPartitionRuntimeHashSet::HasStreamingContent() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362668)

<a id="sym-1391803"></a>

## UWorldPartitionRuntimeHashSet::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 231 · prototype

```
void UWorldPartitionRuntimeHashSet::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * OutExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362669)

<a id="sym-1391804"></a>

## UWorldPartitionRuntimeHashSet::FlushStreamingContent

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 232 · prototype

```
void UWorldPartitionRuntimeHashSet::FlushStreamingContent()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362656)

<a id="sym-1391805"></a>

## UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 235 · prototype

```
bool UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs(const IStreamingGenerationContext * StreamingGenerationContext,TMap<URuntimePartition *,TArray<URuntimePartition::FCellDescInstance>> & OutRuntimeCellDescs) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362760)

Комментарий исходника

```
Generate the runtime partitions streaming descs.
```

<a id="sym-1391806"></a>

## UWorldPartitionRuntimeHashSet::GetCellUniqueId

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 244 · prototype

```
FCellUniqueId UWorldPartitionRuntimeHashSet::GetCellUniqueId(const URuntimePartition::FCellDescInstance & InCellDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362706)

<a id="sym-1391807"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingData

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 247 · prototype

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingData(TFunctionRef<bool (const FRuntimePartitionStreamingData &)> Func) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362707)

<a id="sym-1391808"></a>

## UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 249 · prototype

```
void UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362711)

<a id="sym-1391809"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartition

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 252 · prototype

```
const URuntimePartition * UWorldPartitionRuntimeHashSet::ResolveRuntimePartition(FName GridName,bool bMainPartitionLayer=false) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362659)

<a id="sym-1391810"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 254 · prototype

```
const URuntimePartition * UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362664)

<a id="sym-1391811"></a>

## UWorldPartitionRuntimeHashSet::FixupHLODSetup

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 257 · prototype

```
void UWorldPartitionRuntimeHashSet::FixupHLODSetup(FRuntimePartitionDesc & RuntimePartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362699)

<a id="sym-1391812"></a>

## UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.h, строка 259 · prototype

```
void UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells(FRuntimePartitionStreamingData & StreamingData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362708)

<a id="sym-1391813"></a>

## FSquare2DGridHelper::FGrid2D::FGrid2D

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 34 · function

```
FSquare2DGridHelper::FGrid2D::FGrid2D(const FVector2D & InOrigin,int64 InCellSize,int64 InGridSize)
```

AST · строки 34–38

```
35 Инициализирует — : Origin(InOrigin) , CellSize(InCellSize) , GridSize(InGridSize)
38 Пустое тело функции.
```

<a id="sym-1391814"></a>

## FSquare2DGridHelper::FGrid2D::IsValidCoords

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 45 · function

```
bool FSquare2DGridHelper::FGrid2D::IsValidCoords(const FGridCellCoord2 & InCoords) const
```

AST · строки 45–56

```
47 Если ((InCoords.X >= 0) && (InCoords.X < GridSize) && (InCoords.Y >= 0) && (InCoords.Y < GridSize))
49   Объявляет — int64 Index = (InCoords.Y * GridSize) + InCoords.X;
50   Если (ensureMsgf(Index >= 0, TEXT("World Partition reached the current limit of large world coordinates.")))
52     Возвращает true
55 Возвращает false
```

<a id="sym-1391815"></a>

## FSquare2DGridHelper::FGrid2D::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 63 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellBounds(int64 InIndex,FBox2D & OutBounds) const
```

AST · строки 63–72

```
65 Если (InIndex >= 0 && InIndex <= (GridSize * GridSize))
67   Объявляет — const FGridCellCoord2 Coords(InIndex % GridSize, InIndex / GridSize);
68   Возвращает GetCellBounds(Coords, OutBounds)
71 Возвращает false
```

<a id="sym-1391816"></a>

## FSquare2DGridHelper::FGrid2D::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 79 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellBounds(const FGridCellCoord2 & InCoords,FBox2D & OutBounds,bool bCheckIsValidCoord=true) const
```

AST · строки 79–90

```
81 Если (!bCheckIsValidCoord || IsValidCoords(InCoords))
83   Объявляет — const FVector2D Min = (FVector2D(Origin) - FVector2D(GridSize * CellSize * 0.5)) + FVector2D(InCoords.X * CellSize, InCoords.Y * CellSize);
84   Объявляет — const FVector2D Max = Min + FVector2D(CellSize, CellSize);
85   Записывает в OutBounds значение FBox2D(Min, Max)
86   Возвращает true
89 Возвращает false
```

<a id="sym-1391817"></a>

## FSquare2DGridHelper::FGrid2D::GetCellCoords

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 97 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellCoords(const FVector2D & InPos,FGridCellCoord2 & OutCoords) const
```

AST · строки 97–105

```
99 Записывает в OutCoords значение FGridCellCoord2( FMath::FloorToInt(((InPos.X - Origin.X) / CellSize) + GridSize * 0.5), FMath::FloorToInt(((InPos.Y - Origin.Y) / CellSize) + GridSize * 0.5) )
104 Возвращает IsValidCoords(OutCoords)
```

<a id="sym-1391818"></a>

## FSquare2DGridHelper::FGrid2D::GetCellCoords

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 112 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellCoords(const FBox2D & InBounds2D,FGridCellCoord2 & OutMinCellCoords,FGridCellCoord2 & OutMaxCellCoords) const
```

AST · строки 112–131

```
114 Вызывает GetCellCoords(InBounds2D.Min, OutMinCellCoords)
115 Если ((OutMinCellCoords.X >= GridSize) || (OutMinCellCoords.Y >= GridSize))
117   Возвращает false
120 Вызывает GetCellCoords(InBounds2D.Max, OutMaxCellCoords)
121 Если ((OutMaxCellCoords.X < 0) || (OutMaxCellCoords.Y < 0))
123   Возвращает false
126 Записывает в OutMinCellCoords.X значение FMath::Clamp(OutMinCellCoords.X, 0LL, GridSize - 1)
127 Записывает в OutMinCellCoords.Y значение FMath::Clamp(OutMinCellCoords.Y, 0LL, GridSize - 1)
128 Записывает в OutMaxCellCoords.X значение FMath::Clamp(OutMaxCellCoords.X, 0LL, GridSize - 1)
129 Записывает в OutMaxCellCoords.Y значение FMath::Clamp(OutMaxCellCoords.Y, 0LL, GridSize - 1)
130 Возвращает true
```

<a id="sym-1391819"></a>

## FSquare2DGridHelper::FGrid2D::GetCellIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 138 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellIndex(const FGridCellCoord2 & InCoords,uint64 & OutIndex) const
```

AST · строки 138–146

```
140 Если (IsValidCoords(InCoords))
142   Записывает в OutIndex значение (InCoords.Y * GridSize) + InCoords.X
143   Возвращает true
145 Возвращает false
```

<a id="sym-1391820"></a>

## FSquare2DGridHelper::FGrid2D::GetCellIndex

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 153 · function

```
bool FSquare2DGridHelper::FGrid2D::GetCellIndex(const FVector & InPos,uint64 & OutIndex) const
```

AST · строки 153–161

```
155 Объявляет — FGridCellCoord2 Coords = FGridCellCoord2( FMath::FloorToInt(((InPos.X - Origin.X) / CellSize) + GridSize * 0.5), FMath::FloorToInt(((InPos.Y - Origin.Y) / CellSize) + GridSize * 0.5) );
160 Возвращает GetCellIndex(Coords, OutIndex)
```

<a id="sym-1391821"></a>

## FSquare2DGridHelper::FGrid2D::GetNumIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 168 · function

```
int32 FSquare2DGridHelper::FGrid2D::GetNumIntersectingCells(const FBox & InBox) const
```

AST · строки 168–180

```
170 Объявляет — FGridCellCoord2 MinCellCoords;
171 Объявляет — FGridCellCoord2 MaxCellCoords;
172 Объявляет — const FBox2D Bounds2D(FVector2D(InBox.Min), FVector2D(InBox.Max));
174 Если (GetCellCoords(Bounds2D, MinCellCoords, MaxCellCoords))
176   Возвращает (MaxCellCoords.X - MinCellCoords.X + 1) * (MaxCellCoords.Y - MinCellCoords.Y + 1)
179 Возвращает 0
```

<a id="sym-1391822"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCellsBreakable

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 187 · function

```
int32 FSquare2DGridHelper::FGrid2D::ForEachIntersectingCellsBreakable(const FBox & InBox,TFunctionRef<bool (const FGridCellCoord2 &)> InOperation) const
```

AST · строки 187–216

```
189 Объявляет — int32 NumCells = 0;
191 Объявляет — FGridCellCoord2 MinCellCoords;
192 Объявляет — FGridCellCoord2 MaxCellCoords;
193 Объявляет — const FBox2D Bounds2D(FVector2D(InBox.Min), FVector2D(InBox.Max));
195 Если (GetCellCoords(Bounds2D, MinCellCoords, MaxCellCoords))
197   Цикл — for (int64 y = MinCellCoords.Y; y <= MaxCellCoords.Y; y++)
199     Цикл — for (int64 x = MinCellCoords.X; x <= MaxCellCoords.X; x++)
201       Объявляет — const FGridCellCoord2 Coord(x, y);
203       Если (IsValidCoords(Coord))
205         Если (!InOperation(Coord))
207           Возвращает NumCells
209         Операция — ++NumCells
215 Возвращает NumCells
```

<a id="sym-1391823"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 218 · function

```
int32 FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells(const FBox & InBox,TFunctionRef<void (const FGridCellCoord2 &)> InOperation) const
```

AST · строки 218–221

```
220 Возвращает ForEachIntersectingCellsBreakable(InBox, [InOperation](const FGridCellCoord2& Vector) { InOperation(Vector); return true; })
```

<a id="sym-1391824"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon528a2b330102

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 220 · function

```
FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon528a2b330102(const FGridCellCoord2& Vector)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [InOperation]
220 Вызывает InOperation(Vector)
220 Возвращает true
```

<a id="sym-1391825"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 228 · function

```
int32 FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells(const FSphere & InSphere,TFunctionRef<void (const FGridCellCoord2 &)> InOperation) const
```

AST · строки 228–253

```
230 Объявляет — int32 NumCells = 0;
233 Объявляет — const FBox Box(InSphere.Center - FVector(InSphere.W), InSphere.Center + FVector(InSphere.W));
234 Объявляет — const double SquareDistance = InSphere.W * InSphere.W;
235 Объявляет — const FVector2D SphereCenter(InSphere.Center);
237 Вызывает ForEachIntersectingCells(Box, [this, SquareDistance, &SphereCenter, &InOperation, &NumCells](const FGridCellCoord2& Coords) { // No need to check validity of coords as it's already done const bool bCheckIsValidCoords = false; FBox2D CellBounds; GetCellBounds(Coords, CellBounds, bCheckIsValidCoords); FVector2D Delta = SphereCenter - FVector2D::Max(CellBounds.Min, FVector2D::Min(SphereCenter, CellBounds.Max)); if ((Delta.X * Delta.X + Delta.Y * Delta.Y) < SquareDistance) { InOperation(Coords); NumCells++; } })
252 Возвращает NumCells
```

<a id="sym-1391826"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon528a2b330202

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 238 · function

```
FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon528a2b330202(const FGridCellCoord2& Coords)
```

Лямбда AST · строки 238–250

```
237 Захват лямбды — [this, SquareDistance, &SphereCenter, &InOperation, &NumCells]
240 Объявляет — const bool bCheckIsValidCoords = false;
241 Объявляет — FBox2D CellBounds;
242 Вызывает GetCellBounds(Coords, CellBounds, bCheckIsValidCoords)
244 Объявляет — FVector2D Delta = SphereCenter - FVector2D::Max(CellBounds.Min, FVector2D::Min(SphereCenter, CellBounds.Max));
245 Если ((Delta.X * Delta.X + Delta.Y * Delta.Y) < SquareDistance)
247   Вызывает InOperation(Coords)
248   Операция — NumCells++
```

<a id="sym-1391827"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 260 · prototype

```
int32 FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells(const FSphericalSector & InShape,TFunctionRef<void (const FGridCellCoord2 &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362784)

Комментарий исходника

```
Runs a function on all intersecting cells for the provided spherical sector

@return the number of intersecting cells
```

<a id="sym-1391828"></a>

## FSquare2DGridHelper::FGrid2D::DoesCircleSectorIntersectsCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 264 · prototype

```
bool FSquare2DGridHelper::FGrid2D::DoesCircleSectorIntersectsCell(const FGridCellCoord2 & Coords,const FSphericalSector & InShape) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362783)

<a id="sym-1391829"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 272 · function

```
FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk(const TArray<const UDataLayerInstance * > & InDataLayers,const FGuid & InContentBundleID)
```

AST · строки 272–277

```
274 Вызывает Algo::TransformIf(InDataLayers, DataLayers, [](const UDataLayerInstance* DataLayer) { return DataLayer->IsRuntime(); }, [](const UDataLayerInstance* DataLayer) { return DataLayer; })
275 Записывает в DataLayersID значение FDataLayersID(DataLayers)
276 Записывает в ContentBundleID значение InContentBundleID
```

<a id="sym-1391830"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk::__anon528a2b330302

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 274 · function

```
FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk::__anon528a2b330302(const UDataLayerInstance* DataLayer)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1391830)

<a id="sym-1391831"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk::__anon528a2b330402

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 274 · function

```
FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::FGridCellDataChunk::__anon528a2b330402(const UDataLayerInstance* DataLayer)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1391831)

<a id="sym-1391832"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::AddActorSetInstance

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 279 · function

```
void FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::AddActorSetInstance(const IStreamingGenerationContext::FActorSetInstance * ActorSetInstance)
```

Передаёт управление ActorSetInstances.Add с аргументами ActorSetInstance. Сам вызов записан как отдельная инструкция.

AST · строки 279–279

```
279 Вызывает ActorSetInstances.Add(ActorSetInstance)
```

<a id="sym-1391833"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetActorSetInstances

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 280 · function

```
const TArray<const IStreamingGenerationContext::FActorSetInstance * > & FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetActorSetInstances() const
```

Границы Ctags · строки 280–280

```
280 Возвращает ActorSetInstances
```

<a id="sym-1391834"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::HasDataLayers

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 281 · function

```
bool FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::HasDataLayers() const
```

AST · строки 281–281

```
281 Возвращает !DataLayers.IsEmpty()
```

<a id="sym-1391835"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 282 · function

```
const TArray<const UDataLayerInstance * > & FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetDataLayers() const
```

Границы Ctags · строки 282–282

```
282 Возвращает DataLayers
```

<a id="sym-1391836"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetDataLayersID

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 283 · function

```
const FDataLayersID & FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetDataLayersID() const
```

Границы Ctags · строки 283–283

```
283 Возвращает DataLayersID
```

<a id="sym-1391837"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetContentBundleID

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 284 · function

```
FGuid FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::GetContentBundleID() const
```

AST · строки 284–284

```
284 Возвращает ContentBundleID
```

<a id="sym-1391838"></a>

## FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::operator ==

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 285 · function

```
bool FSquare2DGridHelper::FGridLevel::FGridCellDataChunk::operator ==(const FGridCellDataChunk & InGridCellDataChunk) const
```

Результат определяет оператор == для левого операнда DataLayersID и правого операнда InGridCellDataChunk.DataLayersID.

AST · строки 285–285

```
285 Возвращает DataLayersID == InGridCellDataChunk.DataLayersID
```

<a id="sym-1391839"></a>

## FSquare2DGridHelper::FGridLevel::GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 286 · function

```
uint32 FSquare2DGridHelper::FGridLevel::GetTypeHash(const FGridCellDataChunk & InGridCellDataChunk)
```

Возвращает результат GetTypeHash с аргументами InGridCellDataChunk.DataLayersID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает GetTypeHash(InGridCellDataChunk.DataLayersID)
```

<a id="sym-1391840"></a>

## FSquare2DGridHelper::FGridLevel::FGridCell::FGridCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 298 · function

```
FSquare2DGridHelper::FGridLevel::FGridCell::FGridCell(const FGridCellCoord & InCoords)
```

AST · строки 298–300

```
299 Инициализирует — : Coords(InCoords)
300 Пустое тело функции.
```

<a id="sym-1391841"></a>

## FSquare2DGridHelper::FGridLevel::FGridCell::AddActorSetInstance

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 303 · function

```
void FSquare2DGridHelper::FGridLevel::FGridCell::AddActorSetInstance(const IStreamingGenerationContext::FActorSetInstance * ActorSetInstance)
```

AST · строки 303–308

```
305 Объявляет — const FDataLayersID DataLayersID = FDataLayersID(ActorSetInstance->DataLayers);
306 Объявляет — FGridCellDataChunk& ActorDataChunk = DataChunks.FindOrAddByHash(DataLayersID.GetHash(), FGridCellDataChunk(ActorSetInstance->DataLayers, ActorSetInstance->ContentBundleID));
307 Вызывает ActorDataChunk.AddActorSetInstance(ActorSetInstance)
```

<a id="sym-1391842"></a>

## FSquare2DGridHelper::FGridLevel::FGridCell::GetDataChunks

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 310 · function

```
const TSet<FGridCellDataChunk> & FSquare2DGridHelper::FGridLevel::FGridCell::GetDataChunks() const
```

Границы Ctags · строки 310–313

```
312 Возвращает DataChunks
```

<a id="sym-1391843"></a>

## FSquare2DGridHelper::FGridLevel::FGridCell::GetNoDataLayersDataChunk

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 315 · function

```
const FGridCellDataChunk * FSquare2DGridHelper::FGridLevel::FGridCell::GetNoDataLayersDataChunk() const
```

AST · строки 315–325

```
317 Перебор — for (const FGridCellDataChunk& DataChunk : DataChunks)
319   Если (!DataChunk.HasDataLayers())
321     Возвращает &DataChunk
324 Возвращает nullptr
```

<a id="sym-1391844"></a>

## FSquare2DGridHelper::FGridLevel::FGridCell::GetCoords

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 328 · function

```
FGridCellCoord FSquare2DGridHelper::FGridLevel::FGridCell::GetCoords() const
```

AST · строки 328–331

```
330 Возвращает Coords
```

<a id="sym-1391845"></a>

## FSquare2DGridHelper::FGridLevel::FGridLevel

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 340 · function

```
FSquare2DGridHelper::FGridLevel::FGridLevel(const FVector2D & InOrigin,int64 InCellSize,int64 InGridSize,int32 InLevel)
```

AST · строки 340–343

```
341 Инициализирует — : FGrid2D(InOrigin, InCellSize, InGridSize) , Level(InLevel)
343 Пустое тело функции.
```

<a id="sym-1391846"></a>

## FSquare2DGridHelper::FGridLevel::GetCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 350 · function

```
FGridCell & FSquare2DGridHelper::FGridLevel::GetCell(const FGridCellCoord2 & InCoords)
```

Границы Ctags · строки 350–370

```
352 Вызывает check(IsValidCoords(InCoords))
354 Объявляет — uint64 CellIndex;
355 Вызывает verify(GetCellIndex(InCoords, CellIndex))
357 Объявляет — int64 CellIndexMapping;
358 Объявляет — int64* CellIndexMappingPtr = CellsMapping.Find(CellIndex);
359 Если (CellIndexMappingPtr)
361   Записывает в CellIndexMapping значение *CellIndexMappingPtr
363 Иначе
365   Записывает в CellIndexMapping значение Cells.Emplace(FGridCellCoord(InCoords.X, InCoords.Y, Level))
366   Вызывает CellsMapping.Add(CellIndex, CellIndexMapping)
369 Возвращает Cells[CellIndexMapping]
```

<a id="sym-1391847"></a>

## FSquare2DGridHelper::FGridLevel::GetCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 377 · function

```
const FGridCell & FSquare2DGridHelper::FGridLevel::GetCell(const FGridCellCoord2 & InCoords) const
```

Границы Ctags · строки 377–389

```
379 Вызывает check(IsValidCoords(InCoords))
381 Объявляет — uint64 CellIndex;
382 Вызывает verify(GetCellIndex(InCoords, CellIndex))
384 Объявляет — int64 CellIndexMapping = CellsMapping.FindChecked(CellIndex);
386 Объявляет — const FGridCell& Cell = Cells[CellIndexMapping];
387 Вызывает check(Cell.GetCoords() == FGridCellCoord(InCoords.X, InCoords.Y, Level))
388 Возвращает Cell
```

<a id="sym-1391848"></a>

## FSquare2DGridHelper::FSquare2DGridHelper

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 396 · prototype

```
FSquare2DGridHelper::FSquare2DGridHelper(const FBox & InWorldBounds,const FVector & InOrigin,int64 InCellSize,bool bUseAlignedGridLevels)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362769)

<a id="sym-1391849"></a>

## FSquare2DGridHelper::GetLowestLevel

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 399 · function

```
FGridLevel & FSquare2DGridHelper::GetLowestLevel()
```

Возвращает результат индексирования Levels значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Levels.

Границы Ctags · строки 399–399

```
399 Возвращает Levels[0]
```

<a id="sym-1391850"></a>

## FSquare2DGridHelper::GetAlwaysLoadedCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 402 · function

```
FGridLevel::FGridCell & FSquare2DGridHelper::GetAlwaysLoadedCell()
```

Границы Ctags · строки 402–402

```
402 Возвращает Levels.Last().GetCell(FGridCellCoord2(0,0))
```

<a id="sym-1391851"></a>

## FSquare2DGridHelper::GetAlwaysLoadedCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 405 · function

```
const FGridLevel::FGridCell & FSquare2DGridHelper::GetAlwaysLoadedCell() const
```

Границы Ctags · строки 405–405

```
405 Возвращает Levels.Last().GetCell(FGridCellCoord2(0,0))
```

<a id="sym-1391852"></a>

## FSquare2DGridHelper::GetCell

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 408 · function

```
const FGridLevel::FGridCell & FSquare2DGridHelper::GetCell(const FGridCellCoord & InCoords) const
```

Границы Ctags · строки 408–408

```
408 Возвращает Levels[InCoords.Z].GetCell(FGridCellCoord2(InCoords.X, InCoords.Y))
```

<a id="sym-1391853"></a>

## FSquare2DGridHelper::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 415 · function

```
bool FSquare2DGridHelper::GetCellBounds(const FGridCellCoord & InCoords,FBox2D & OutBounds) const
```

AST · строки 415–422

```
417 Если (Levels.IsValidIndex(InCoords.Z))
419   Возвращает Levels[InCoords.Z].GetCellBounds(FGridCellCoord2(InCoords.X, InCoords.Y), OutBounds)
421 Возвращает false
```

<a id="sym-1391854"></a>

## FSquare2DGridHelper::GetCellGlobalCoords

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 429 · function

```
bool FSquare2DGridHelper::GetCellGlobalCoords(const FGridCellCoord & InCoords,FGridCellCoord & OutGlobalCoords) const
```

AST · строки 429–444

```
431 Если (Levels.IsValidIndex(InCoords.Z))
433   Объявляет — const FGridLevel& GridLevel = Levels[InCoords.Z];
434   Если (GridLevel.IsValidCoords(FGridCellCoord2(InCoords.X, InCoords.Y)))
436     Объявляет — int64 CoordOffset = Levels[InCoords.Z].GridSize >> 1;
437     Записывает в OutGlobalCoords значение InCoords
438     Обновляет OutGlobalCoords.X операцией -= с CoordOffset
439     Обновляет OutGlobalCoords.Y операцией -= с CoordOffset
440     Возвращает true
443 Возвращает false
```

<a id="sym-1391855"></a>

## FSquare2DGridHelper::ForEachCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 447 · prototype

```
void FSquare2DGridHelper::ForEachCells(TFunctionRef<void (const FSquare2DGridHelper::FGridLevel::FGridCell &)> InOperation) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362770)

Комментарий исходника

```
Runs a function on all cells
```

<a id="sym-1391856"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 454 · prototype

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FBox & InBox,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel=0) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362771)

Комментарий исходника

```
Runs a function on all intersecting cells for the provided box

@return the number of intersecting cells
```

<a id="sym-1391857"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 461 · prototype

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FSphere & InSphere,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel=0) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362773)

Комментарий исходника

```
Runs a function on all intersecting cells for the provided sphere

@return the number of intersecting cells
```

<a id="sym-1391858"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 468 · prototype

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FSphericalSector & InShape,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel=0) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362775)

Комментарий исходника

```
Runs a function on all intersecting cells for the provided spherical sector

@return the number of intersecting cells
```

<a id="sym-1391859"></a>

## GetGridHelper

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 479 · prototype

```
FSquare2DGridHelper GetGridHelper(const FBox & WorldBounds,const FVector & GridOrigin,int64 GridCellSize,bool bUseAlignedGridLevels)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362777)

<a id="sym-1391860"></a>

## GetPartitionedActors

Source/Runtime/Engine/Public/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.h, строка 480 · prototype

```
FSquare2DGridHelper GetPartitionedActors(const FBox & WorldBounds,const FSpatialHashRuntimeGrid & Grid,const TArray<const IStreamingGenerationContext::FActorSetInstance * > & ActorSetInstances,const FSpatialHashSettings & Settings)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362778)

<a id="sym-1391861"></a>

## AMapBuildDataActor::SetCellPackage

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 21 · function

```
void AMapBuildDataActor::SetCellPackage(FName InCellPackage)
```

Выполняет присваивание CellPackage из InCellPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в CellPackage значение InCellPackage
```

<a id="sym-1391862"></a>

## AMapBuildDataActor::SetBounds

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 22 · prototype

```
UE_API void AMapBuildDataActor::SetBounds(FBox & Bounds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362828)

<a id="sym-1391863"></a>

## AMapBuildDataActor::SetActorInstances

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 25 · function

```
void AMapBuildDataActor::SetActorInstances(TArray<FGuid> & InActorInstances)
```

Выполняет присваивание ActorInstances из InActorInstances. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в ActorInstances значение InActorInstances
```

<a id="sym-1391864"></a>

## AMapBuildDataActor::GetBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 28 · prototype

```
UE_API UMapBuildDataRegistry * AMapBuildDataActor::GetBuildData(bool bCreateIfNotFound=false)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362822)

<a id="sym-1391865"></a>

## AMapBuildDataActor::SetBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 29 · prototype

```
UE_API void AMapBuildDataActor::SetBuildData(UMapBuildDataRegistry * MapBuildData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362823)

<a id="sym-1391866"></a>

## AMapBuildDataActor::LinkToActor

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 31 · prototype

```
UE_API void AMapBuildDataActor::LinkToActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362821)

<a id="sym-1391867"></a>

## AMapBuildDataActor::PostLoad

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 35 · prototype

```
UE_API void AMapBuildDataActor::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362813)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1391868"></a>

## AMapBuildDataActor::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 36 · prototype

```
UE_API void AMapBuildDataActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362815)

<a id="sym-1391869"></a>

## AMapBuildDataActor::GetActorBounds

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 40 · prototype

```
UE_API void AMapBuildDataActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & OutOrigin,FVector & OutBoxExtent,bool bIncludeFromChildActors) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362820)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1391870"></a>

## AMapBuildDataActor::PreRegisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 41 · prototype

```
UE_API void AMapBuildDataActor::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362817)

<a id="sym-1391871"></a>

## AMapBuildDataActor::PostUnregisterAllComponents

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 42 · prototype

```
UE_API void AMapBuildDataActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362814)

<a id="sym-1391872"></a>

## AMapBuildDataActor::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 44 · prototype

```
UE_API TUniquePtr<class FWorldPartitionActorDesc> AMapBuildDataActor::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362826)

<a id="sym-1391873"></a>

## AMapBuildDataActor::PreDuplicateFromRoot

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 45 · prototype

```
UE_API void AMapBuildDataActor::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362816)

<a id="sym-1391874"></a>

## AMapBuildDataActor::GetStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 46 · prototype

```
UE_API void AMapBuildDataActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362827)

<a id="sym-1391875"></a>

## AMapBuildDataActor::AddToWorldMapBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 72 · prototype

```
UE_API void AMapBuildDataActor::AddToWorldMapBuildData()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362818)

<a id="sym-1391876"></a>

## AMapBuildDataActor::RemoveFromWorldMapBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 73 · prototype

```
UE_API void AMapBuildDataActor::RemoveFromWorldMapBuildData()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362819)

<a id="sym-1391877"></a>

## AMapBuildDataActor::InitializeRenderingResources

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 75 · prototype

```
UE_API void AMapBuildDataActor::InitializeRenderingResources()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362824)

<a id="sym-1391878"></a>

## AMapBuildDataActor::ReleaseRenderingResources

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 76 · prototype

```
UE_API void AMapBuildDataActor::ReleaseRenderingResources()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362825)

<a id="sym-1391879"></a>

## FMapBuildDataActorDesc::FMapBuildDataActorDesc

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 92 · prototype

```
FMapBuildDataActorDesc::FMapBuildDataActorDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362829)

<a id="sym-1391880"></a>

## FMapBuildDataActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 95 · prototype

```
void FMapBuildDataActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362830)

Комментарий исходника

```
~ Begin FWorldPartitionActorDesc Interface.
```

<a id="sym-1391881"></a>

## FMapBuildDataActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 96 · prototype

```
bool FMapBuildDataActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362831)

<a id="sym-1391882"></a>

## FMapBuildDataActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 97 · function

```
uint32 FMapBuildDataActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FMapBuildDataActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает sizeof(FMapBuildDataActorDesc)
```

<a id="sym-1391883"></a>

## FMapBuildDataActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 98 · prototype

```
void FMapBuildDataActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362832)

<a id="sym-1391884"></a>

## FMapBuildDataActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 99 · prototype

```
bool FMapBuildDataActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362833)

<a id="sym-1391885"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/MapBuildDataActor.h, строка 103 · prototype

```
DEFINE_ACTORDESC_TYPE(AMapBuildDataActor,FMapBuildDataActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1391886"></a>

## FStaticLightingDescriptors::InitializeFromWorld

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 58 · prototype

```
void FStaticLightingDescriptors::InitializeFromWorld(UWorld * World)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391887"></a>

## FStaticLightingDescriptors::GetOrCreateRegistryForActor

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 60 · prototype

```
UMapBuildDataRegistry * FStaticLightingDescriptors::GetOrCreateRegistryForActor(AActor * Actor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391888"></a>

## FStaticLightingDescriptors::GetRegistryForActor

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 61 · prototype

```
UMapBuildDataRegistry * FStaticLightingDescriptors::GetRegistryForActor(AActor * Actor,bool bCreateIfNotFound=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391889"></a>

## FStaticLightingDescriptors::GetAllMapBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 63 · prototype

```
TArray<UMapBuildDataRegistry * > FStaticLightingDescriptors::GetAllMapBuildData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1391890"></a>

## FStaticLightingDescriptors::CreateAndUpdateActors

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 65 · prototype

```
bool FStaticLightingDescriptors::CreateAndUpdateActors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1391891"></a>

## FStaticLightingDescriptors::Set

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 67 · prototype

```
void FStaticLightingDescriptors::Set(FStaticLightingDescriptors *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391892"></a>

## FStaticLightingDescriptors::Get

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/StaticLightingDescriptors.h, строка 68 · prototype

```
FStaticLightingDescriptors * FStaticLightingDescriptors::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1391893"></a>

## FVolumetricLightMapGridCell::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 17 · prototype

```
FVolumetricLightMapGridCell::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391894"></a>

## FVolumetricLightMapGridDesc::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 37 · prototype

```
FVolumetricLightMapGridDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1391895"></a>

## FVolumetricLightMapGridDesc::IsValid

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 57 · function

```
bool FVolumetricLightMapGridDesc::IsValid() const
```

Возвращает результат Guid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Guid.IsValid()
```

<a id="sym-1391896"></a>

## FVolumetricLightMapGridDesc::GetCellGuid

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 59 · prototype

```
FGuid FVolumetricLightMapGridDesc::GetCellGuid(uint32 CellID) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362837)

<a id="sym-1391897"></a>

## FVolumetricLightMapGridDesc::GetCellDesc

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 60 · prototype

```
FString FVolumetricLightMapGridDesc::GetCellDesc(FGuid LevelId) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362844)

<a id="sym-1391898"></a>

## FVolumetricLightMapGridDesc::GetCell

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 62 · prototype

```
FVolumetricLightMapGridCell * FVolumetricLightMapGridDesc::GetCell(FGuid LevelId) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362835)

<a id="sym-1391899"></a>

## FVolumetricLightMapGridDesc::GetCell

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 63 · prototype

```
FVolumetricLightMapGridCell * FVolumetricLightMapGridDesc::GetCell(const FVector & InPosition) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362836)

<a id="sym-1391900"></a>

## FVolumetricLightMapGridDesc::GetIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 65 · prototype

```
TArray<FVolumetricLightMapGridCell * > FVolumetricLightMapGridDesc::GetIntersectingCells(const FBox & InBounds,bool bInWithData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362840)

<a id="sym-1391901"></a>

## FVolumetricLightMapGridDesc::LoadVolumetricLightMapCell

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 67 · prototype

```
void FVolumetricLightMapGridDesc::LoadVolumetricLightMapCell(FVolumetricLightMapGridCell & Cell,FPrecomputedVolumetricLightmapData * & OutData)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362843)

<a id="sym-1391902"></a>

## FVolumetricLightMapGridDesc::GetPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 69 · prototype

```
FPrecomputedVolumetricLightmapData * FVolumetricLightMapGridDesc::GetPrecomputedVolumetricLightmapBuildData(FGuid LevelId) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362838)

<a id="sym-1391903"></a>

## FVolumetricLightMapGridDesc::GetOrCreatePrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 70 · prototype

```
FPrecomputedVolumetricLightmapData * FVolumetricLightMapGridDesc::GetOrCreatePrecomputedVolumetricLightmapBuildData(FGuid LevelId)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362839)

<a id="sym-1391904"></a>

## FVolumetricLightMapGridDesc::InitializeBulkData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 73 · prototype

```
void FVolumetricLightMapGridDesc::InitializeBulkData()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362842)

<a id="sym-1391905"></a>

## FVolumetricLightMapGridDesc::Initialize

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 74 · prototype

```
void FVolumetricLightMapGridDesc::Initialize(UWorld * InWorld,const FBox & InBounds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362834)

<a id="sym-1391906"></a>

## FVolumetricLightMapGridDesc::SerializeBulkData

Source/Runtime/Engine/Public/WorldPartition/StaticLightingData/VolumetricLightmapGrid.h, строка 77 · prototype

```
void FVolumetricLightMapGridDesc::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362841)

<a id="sym-1391907"></a>

## IWorldPartitionEditor::Refresh

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 101 · function

```
void IWorldPartitionEditor::Refresh()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1391908"></a>

## IWorldPartitionEditor::Reconstruct

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 102 · function

```
void IWorldPartitionEditor::Reconstruct()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1391909"></a>

## IWorldPartitionEditor::FocusBox

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 103 · function

```
void IWorldPartitionEditor::FocusBox(const FBox & Box) const
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1391910"></a>

## ISourceControlHelper::GetFilename

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 109 · prototype

```
FString ISourceControlHelper::GetFilename(const FString & PackageName) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391911"></a>

## ISourceControlHelper::GetFilename

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 110 · prototype

```
FString ISourceControlHelper::GetFilename(UPackage * Package) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391912"></a>

## ISourceControlHelper::Checkout

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 111 · prototype

```
bool ISourceControlHelper::Checkout(UPackage * Package) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391913"></a>

## ISourceControlHelper::Add

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 112 · prototype

```
bool ISourceControlHelper::Add(UPackage * Package) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391914"></a>

## ISourceControlHelper::Delete

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 113 · prototype

```
bool ISourceControlHelper::Delete(const FString & PackageName) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391915"></a>

## ISourceControlHelper::Delete

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 114 · prototype

```
bool ISourceControlHelper::Delete(const TArray<FString> & PackageNames) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391916"></a>

## ISourceControlHelper::Delete

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 115 · prototype

```
bool ISourceControlHelper::Delete(UPackage * Package) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391917"></a>

## ISourceControlHelper::Delete

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 116 · prototype

```
bool ISourceControlHelper::Delete(const TArray<UPackage * > & Packages) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391918"></a>

## ISourceControlHelper::Save

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 117 · prototype

```
bool ISourceControlHelper::Save(UPackage * Package) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391919"></a>

## ISourceControlHelper::Save

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 118 · prototype

```
bool ISourceControlHelper::Save(const TArray<UPackage * > & Packages) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391920"></a>

## ISourceControlHelper::Copy

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 119 · prototype

```
bool ISourceControlHelper::Copy(const FString & SrcFilePath,const FString & DstFilePath) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1391921"></a>

## FRuntimeCellTransformerInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 127 · function

```
FRuntimeCellTransformerInstance::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 127–130

```
130 Если (CanTransform(InLevel))
130   Вызывает Instance->PreTransform(InLevel)
```

<a id="sym-1391922"></a>

## FRuntimeCellTransformerInstance::Transform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 131 · function

```
void FRuntimeCellTransformerInstance::Transform(ULevel * InLevel) const
```

AST · строки 131–131

```
131 Если (CanTransform(InLevel))
131   Вызывает Instance->Transform(InLevel)
```

<a id="sym-1391923"></a>

## FRuntimeCellTransformerInstance::PostTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 132 · function

```
void FRuntimeCellTransformerInstance::PostTransform(ULevel * InLevel) const
```

AST · строки 132–132

```
132 Если (CanTransform(InLevel))
132   Вызывает Instance->PostTransform(InLevel)
```

<a id="sym-1391924"></a>

## FRuntimeCellTransformerInstance::ShouldStripRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 134 · function

```
bool FRuntimeCellTransformerInstance::ShouldStripRuntimeCell(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 134–134

```
134 Если (CanTransform(InCell))
134   Возвращает Instance->ShouldStripRuntimeCell(InCell)
134 Возвращает false
```

<a id="sym-1391925"></a>

## FRuntimeCellTransformerInstance::TransformRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 135 · function

```
void FRuntimeCellTransformerInstance::TransformRuntimeCell(UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 135–135

```
135 Если (CanTransform(InCell))
135   Вызывает Instance->TransformRuntimeCell(InCell)
```

<a id="sym-1391926"></a>

## FRuntimeCellTransformerInstance::CanTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 146 · function

```
bool FRuntimeCellTransformerInstance::CanTransform(ULevel * InLevel) const
```

AST · строки 146–146

```
146 Возвращает Instance && Instance->IsEnabled() && Instance->IsLevelTransformable(InLevel)
```

<a id="sym-1391927"></a>

## FRuntimeCellTransformerInstance::CanTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 147 · function

```
bool FRuntimeCellTransformerInstance::CanTransform(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 147–147

```
147 Возвращает Instance && Instance->IsEnabled() && Instance->IsCellTransformable(InCell)
```

<a id="sym-1391928"></a>

## UWorldPartition::CreateOrRepairWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 167 · prototype

```
UWorldPartition * UWorldPartition::CreateOrRepairWorldPartition(AWorldSettings * WorldSettings,TSubclassOf<UWorldPartitionEditorHash> EditorHashClass={},TSubclassOf<UWorldPartitionRuntimeHash> RuntimeHashClass={})
```

[Разбор связанной реализации](symbols-1363.md#sym-1362904)

<a id="sym-1391929"></a>

## UWorldPartition::RemoveWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 168 · prototype

```
bool UWorldPartition::RemoveWorldPartition(AWorldSettings * WorldSettings)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362905)

<a id="sym-1391930"></a>

## UWorldPartition::GetUserLoadedEditorRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 172 · prototype

```
TArray<FBox> UWorldPartition::GetUserLoadedEditorRegions() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362955)

<a id="sym-1391931"></a>

## UWorldPartition::SetEnableStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 175 · prototype

```
void UWorldPartition::SetEnableStreaming(bool bInEnableStreaming)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362923)

<a id="sym-1391932"></a>

## UWorldPartition::OnEnableStreamingChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 177 · prototype

```
void UWorldPartition::OnEnableStreamingChanged()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362924)

<a id="sym-1391933"></a>

## UWorldPartition::OnEnableLoadingInEditorChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 178 · prototype

```
void UWorldPartition::OnEnableLoadingInEditorChanged()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362925)

<a id="sym-1391934"></a>

## UWorldPartition::IsStreamingEnabledInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 180 · prototype

```
bool UWorldPartition::IsStreamingEnabledInEditor() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362928)

<a id="sym-1391935"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 182 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionEditorGameWorldEvent,UWorldPartition *)
```

Явное объявление · строки 182–182

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionEditorGameWorldEvent,UWorldPartition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391936"></a>

## UWorldPartition::SavePerUserSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 187 · prototype

```
void UWorldPartition::SavePerUserSettings()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362956)

<a id="sym-1391937"></a>

## UWorldPartition::OnPackageDirtyStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 189 · prototype

```
void UWorldPartition::OnPackageDirtyStateChanged(UPackage * Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1391938"></a>

## UWorldPartition::OnPreBeginPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 192 · prototype

```
void UWorldPartition::OnPreBeginPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362867)

Комментарий исходника

```
PIE/Game
```

<a id="sym-1391939"></a>

## UWorldPartition::OnPrePIEEnded

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 193 · prototype

```
void UWorldPartition::OnPrePIEEnded(bool bWasSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362868)

<a id="sym-1391940"></a>

## UWorldPartition::OnCancelPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 194 · prototype

```
void UWorldPartition::OnCancelPIE()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362869)

<a id="sym-1391941"></a>

## UWorldPartition::PrepareEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 196 · prototype

```
void UWorldPartition::PrepareEditorGameWorld()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362870)

<a id="sym-1391942"></a>

## UWorldPartition::ShutdownEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 197 · prototype

```
void UWorldPartition::ShutdownEditorGameWorld()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362871)

<a id="sym-1391943"></a>

## UWorldPartition::OnWorldRenamed

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 200 · prototype

```
void UWorldPartition::OnWorldRenamed(UWorld * RenamedWorld)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362975)

Комментарий исходника

```
WorldDeletegates Events
```

<a id="sym-1391944"></a>

## UWorldPartition::OnActorDescInstanceAdded

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 203 · prototype

```
void UWorldPartition::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * NewActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362915)

Комментарий исходника

```
ActorDescContainerInstance Events
```

<a id="sym-1391945"></a>

## UWorldPartition::OnActorDescInstanceRemoved

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 204 · prototype

```
void UWorldPartition::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362916)

<a id="sym-1391946"></a>

## UWorldPartition::OnActorDescInstanceUpdating

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 205 · prototype

```
void UWorldPartition::OnActorDescInstanceUpdating(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362917)

<a id="sym-1391947"></a>

## UWorldPartition::OnActorDescInstanceUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 206 · prototype

```
void UWorldPartition::OnActorDescInstanceUpdated(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362918)

<a id="sym-1391948"></a>

## UWorldPartition::ShouldHashUnhashActorDescInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 208 · prototype

```
bool UWorldPartition::ShouldHashUnhashActorDescInstances() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362919)

<a id="sym-1391949"></a>

## UWorldPartition::InitializeActorDescContainerEditorStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 209 · prototype

```
void UWorldPartition::InitializeActorDescContainerEditorStreaming(UActorDescContainerInstance * InActorDescContainer)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362920)

<a id="sym-1391950"></a>

## UWorldPartition::OnBeginPlay

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 212 · prototype

```
void UWorldPartition::OnBeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362921)

<a id="sym-1391951"></a>

## UWorldPartition::GetInstanceTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 215 · prototype

```
const FTransform & UWorldPartition::GetInstanceTransform() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362922)

<a id="sym-1391952"></a>

## UWorldPartition::HasInstanceTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 218 · function

```
bool UWorldPartition::HasInstanceTransform() const
```

Возвращает результат InstanceTransform.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает InstanceTransform.IsSet()
```

<a id="sym-1391953"></a>

## UWorldPartition::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 222 · prototype

```
bool UWorldPartition::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362872)

<a id="sym-1391954"></a>

## UWorldPartition::PostEditChangeChainProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 223 · prototype

```
void UWorldPartition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362873)

<a id="sym-1391955"></a>

## UWorldPartition::PostDuplicate

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 224 · prototype

```
void UWorldPartition::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362874)

<a id="sym-1391956"></a>

## UWorldPartition::OnCookEvent

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 225 · prototype

```
void UWorldPartition::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362878)

<a id="sym-1391957"></a>

## UWorldPartition::PreSave

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 226 · prototype

```
void UWorldPartition::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362879)

<a id="sym-1391958"></a>

## UWorldPartition::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 228 · prototype

```
void UWorldPartition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362929)

<a id="sym-1391959"></a>

## UWorldPartition::PostLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 229 · prototype

```
void UWorldPartition::PostLoad()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362930)

<a id="sym-1391960"></a>

## UWorldPartition::GetWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 230 · prototype

```
UWorld * UWorldPartition::GetWorld() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362931)

<a id="sym-1391961"></a>

## UWorldPartition::ResolveSubobject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 231 · prototype

```
bool UWorldPartition::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362932)

<a id="sym-1391962"></a>

## UWorldPartition::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 232 · prototype

```
void UWorldPartition::BeginDestroy()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362933)

<a id="sym-1391963"></a>

## UWorldPartition::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 233 · prototype

```
void UWorldPartition::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362934)

<a id="sym-1391964"></a>

## UWorldPartition::ConvertEditorPathToRuntimePath

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 237 · prototype

```
bool UWorldPartition::ConvertEditorPathToRuntimePath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362953)

Комментарий исходника

```
Editor/Runtime conversions
```

<a id="sym-1391965"></a>

## UWorldPartition::ConvertContainerPathToEditorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 240 · prototype

```
bool UWorldPartition::ConvertContainerPathToEditorPath(const FActorContainerID & InContainerID,const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362977)

<a id="sym-1391966"></a>

## UWorldPartition::SetInstanceTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 242 · function

```
void UWorldPartition::SetInstanceTransform(const FTransform & InInstanceTransform)
```

Выполняет присваивание InstanceTransform из InInstanceTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в InstanceTransform значение InInstanceTransform
```

<a id="sym-1391967"></a>

## UWorldPartition::GetWorldPartitionEditorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 243 · prototype

```
FName UWorldPartition::GetWorldPartitionEditorName() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362880)

<a id="sym-1391968"></a>

## UWorldPartition::CanGenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 246 · function

```
bool UWorldPartition::CanGenerateStreaming() const
```

Возвращает результат применения оператора ! к StreamingPolicy.

AST · строки 246–246

```
246 Возвращает !StreamingPolicy
```

<a id="sym-1391969"></a>

## UWorldPartition::FGenerateStreamingParams::FGenerateStreamingParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 250 · function

```
UWorldPartition::FGenerateStreamingParams::FGenerateStreamingParams()
```

AST · строки 250–252

```
251 Инициализирует — : ErrorHandler(nullptr)
252 Пустое тело функции.
```

<a id="sym-1391970"></a>

## UWorldPartition::FGenerateStreamingParams::SetContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 254 · function

```
FGenerateStreamingParams & UWorldPartition::FGenerateStreamingParams::SetContainerInstanceCollection(const FActorDescContainerInstanceCollection & InContainerInstanceCollection,const FStreamingGenerationContainerInstanceCollection::ECollectionType & InCollectionType)
```

Границы Ctags · строки 254–260

```
256 Вызывает check(ContainerInstanceCollection.IsEmpty())
257 Вызывает ContainerInstanceCollection.SetCollectionType(InCollectionType)
258 Вызывает ContainerInstanceCollection.Append(InContainerInstanceCollection)
259 Возвращает *this
```

<a id="sym-1391971"></a>

## UWorldPartition::FGenerateStreamingParams::SetErrorHandler

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 261 · function

```
FGenerateStreamingParams & UWorldPartition::FGenerateStreamingParams::SetErrorHandler(IStreamingGenerationErrorHandler * InErrorHandler)
```

Границы Ctags · строки 261–261

```
261 Записывает в ErrorHandler значение InErrorHandler
261 Возвращает *this
```

<a id="sym-1391972"></a>

## UWorldPartition::FGenerateStreamingParams::SetOutputLogType

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 262 · function

```
FGenerateStreamingParams & UWorldPartition::FGenerateStreamingParams::SetOutputLogType(const FString & InOutputLogType)
```

Границы Ctags · строки 262–262

```
262 Записывает в OutputLogType значение InOutputLogType
262 Возвращает *this
```

<a id="sym-1391973"></a>

## UWorldPartition::FGenerateStreamingParams::SetFilteredClasses

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 263 · function

```
FGenerateStreamingParams & UWorldPartition::FGenerateStreamingParams::SetFilteredClasses(const TArray<TSubclassOf<AActor>> & InFilteredClasses)
```

Границы Ctags · строки 263–263

```
263 Записывает в FilteredClasses значение InFilteredClasses
263 Возвращает *this
```

<a id="sym-1391974"></a>

## UWorldPartition::FGenerateStreamingContext::FGenerateStreamingContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 277 · function

```
UWorldPartition::FGenerateStreamingContext::FGenerateStreamingContext()
```

AST · строки 277–278

```
278 Пустое тело функции.
```

<a id="sym-1391975"></a>

## UWorldPartition::FGenerateStreamingContext::SetLevelPackagesToGenerate

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 288 · function

```
FGenerateStreamingContext & UWorldPartition::FGenerateStreamingContext::SetLevelPackagesToGenerate(TArray<FString> * InLevelPackagesToGenerate)
```

Границы Ctags · строки 288–288

```
288 Записывает в PackagesToGenerate значение InLevelPackagesToGenerate
288 Возвращает *this
```

<a id="sym-1391976"></a>

## UWorldPartition::FGenerateStreamingContext::SetGeneratedExternalStreamingObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 289 · function

```
FGenerateStreamingContext & UWorldPartition::FGenerateStreamingContext::SetGeneratedExternalStreamingObjects(TArray<URuntimeHashExternalStreamingObjectBase * > * InGeneratedExternalStreamingObjects)
```

Границы Ctags · строки 289–289

```
289 Записывает в GeneratedExternalStreamingObjects значение InGeneratedExternalStreamingObjects
289 Возвращает *this
```

<a id="sym-1391977"></a>

## UWorldPartition::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 292 · prototype

```
bool UWorldPartition::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingContext & InContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363965)

<a id="sym-1391978"></a>

## UWorldPartition::GenerateContainerStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 293 · prototype

```
bool UWorldPartition::GenerateContainerStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingContext & InContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363966)

<a id="sym-1391979"></a>

## UWorldPartition::GenerateStreamingGenerationContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 294 · prototype

```
TUniquePtr<IStreamingGenerationContext> UWorldPartition::GenerateStreamingGenerationContext(const FGenerateStreamingParams & InParams,FGenerateStreamingContext & InContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363973)

<a id="sym-1391980"></a>

## UWorldPartition::FlushStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 296 · prototype

```
void UWorldPartition::FlushStreaming()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363976)

<a id="sym-1391981"></a>

## UWorldPartition::FlushStreamingToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 297 · prototype

```
URuntimeHashExternalStreamingObjectBase * UWorldPartition::FlushStreamingToExternalStreamingObject()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363978)

<a id="sym-1391982"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 300 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionChangedEvent,UWorld *)
```

Явное объявление · строки 300–300

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionChangedEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391983"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 303 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionGenerateStreamingDelegate,TArray<FString> *)
```

Явное объявление · строки 303–303

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionGenerateStreamingDelegate,TArray<FString> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391984"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 309 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_TwoParams(FWorldPartitionGenerateStreamingActorDescsMutatePhase,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FActorDescViewMutatorInstance> & ActorDescsMutatorsInstances)
```

Явное объявление · строки 309–309

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionGenerateStreamingActorDescsMutatePhase,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FActorDescViewMutatorInstance> & ActorDescsMutatorsInstances). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1391985"></a>

## UWorldPartition::RemapSoftObjectPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 312 · prototype

```
void UWorldPartition::RemapSoftObjectPath(FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362976)

<a id="sym-1391986"></a>

## UWorldPartition::IsValidPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 313 · prototype

```
bool UWorldPartition::IsValidPackageName(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362866)

<a id="sym-1391987"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 316 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPartitionCookEventDelegate,IWorldPartitionCookPackageContext &)
```

Явное объявление · строки 316–316

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPartitionCookEventDelegate,IWorldPartitionCookPackageContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1391988"></a>

## UWorldPartition::BeginCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 318 · prototype

```
void UWorldPartition::BeginCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361566)

<a id="sym-1391989"></a>

## UWorldPartition::EndCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 319 · prototype

```
void UWorldPartition::EndCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361567)

<a id="sym-1391990"></a>

## UWorldPartition::GatherPackagesToCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 325 · prototype

```
bool UWorldPartition::GatherPackagesToCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361568)

Комментарий исходника

```
~ Begin IWorldPartitionCookPackageGenerator Interface
```

<a id="sym-1391991"></a>

## UWorldPartition::PrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 326 · prototype

```
bool UWorldPartition::PrepareGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361570)

<a id="sym-1391992"></a>

## UWorldPartition::PopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 327 · prototype

```
bool UWorldPartition::PopulateGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,const TArray<FWorldPartitionCookPackage * > & InPackagesToCook,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361572)

<a id="sym-1391993"></a>

## UWorldPartition::PopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 328 · prototype

```
bool UWorldPartition::PopulateGeneratedPackageForCook(IWorldPartitionCookPackageContext & CookContext,const FWorldPartitionCookPackage & InPackagesToCool,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361574)

<a id="sym-1391994"></a>

## UWorldPartition::GetCellForPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 329 · prototype

```
UWorldPartitionRuntimeCell * UWorldPartition::GetCellForPackage(const FWorldPartitionCookPackage & InPackageToCook) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361577)

<a id="sym-1391995"></a>

## UWorldPartition::GetEditorWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 333 · prototype

```
FBox UWorldPartition::GetEditorWorldBounds() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362978)

<a id="sym-1391996"></a>

## UWorldPartition::GetRuntimeWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 334 · prototype

```
FBox UWorldPartition::GetRuntimeWorldBounds() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362979)

<a id="sym-1391997"></a>

## UWorldPartition::GetRuntimeCellsTransformerStack

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 336 · function

```
TConstArrayView<FRuntimeCellTransformerInstance> UWorldPartition::GetRuntimeCellsTransformerStack() const
```

AST · строки 336–336

```
336 Возвращает RuntimeCellsTransformerStack
```

<a id="sym-1391998"></a>

## UWorldPartition::ShouldStripRuntimeCellByTransformerStack

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 337 · prototype

```
bool UWorldPartition::ShouldStripRuntimeCellByTransformerStack(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362980)

<a id="sym-1391999"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 338 · prototype

```
void UWorldPartition::ApplyRuntimeCellsTransformerStack(UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362981)

<a id="sym-1392000"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 339 · prototype

```
void UWorldPartition::ApplyRuntimeCellsTransformerStack(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362982)

