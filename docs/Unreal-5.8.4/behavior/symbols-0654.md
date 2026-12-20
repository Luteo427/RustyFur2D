# Записи 653001–654000

[По модулям](README.md) · [Предыдущий том](symbols-0653.md) · [Следующий том](symbols-0655.md)

<a id="sym-653001"></a>

## FHairStrandsLODRestRootResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 412 · prototype

```
void FHairStrandsLODRestRootResource::InternalResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651244)

<a id="sym-653002"></a>

## FHairStrandsLODRestRootResource::InternalGetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 413 · function

```
FHairStrandsBulkCommon * FHairStrandsLODRestRootResource::InternalGetBulkData()
```

AST · строки 413–413

```
413 Возвращает &GetBulkData()
```

<a id="sym-653003"></a>

## FHairStrandsLODRestRootResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 416 · function

```
FString FHairStrandsLODRestRootResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsLODRestRootResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает TEXT("FHairStrandsLODRestRootResource")
```

<a id="sym-653004"></a>

## FHairStrandsLODRestRootResource::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 419 · prototype

```
void FHairStrandsLODRestRootResource::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651240)

Комментарий исходника

```
Populate GPU LOD data from RootData (this function doesn't initialize resources)
```

<a id="sym-653005"></a>

## FHairStrandsLODRestRootResource::GetRootCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 422 · function

```
uint32 FHairStrandsLODRestRootResource::GetRootCount() const
```

AST · строки 422–422

```
422 Возвращает GetBulkData().GetRootCount()
```

<a id="sym-653006"></a>

## FHairStrandsLODRestRootResource::IsBulkDataValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 425 · function

```
bool FHairStrandsLODRestRootResource::IsBulkDataValid() const
```

Возвращает результат BulkDataArray.IsValidIndex с аргументами BulkDataIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает BulkDataArray.IsValidIndex(BulkDataIndex)
```

<a id="sym-653007"></a>

## FHairStrandsLODRestRootResource::GetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 427 · function

```
const FHairStrandsRootBulkData & FHairStrandsLODRestRootResource::GetBulkData() const
```

Границы Ctags · строки 427–431

```
429 Вызывает check(BulkDataArray.IsValidIndex(BulkDataIndex))
430 Возвращает BulkDataArray[BulkDataIndex]
```

<a id="sym-653008"></a>

## FHairStrandsLODRestRootResource::GetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 433 · function

```
FHairStrandsRootBulkData & FHairStrandsLODRestRootResource::GetBulkData()
```

Границы Ctags · строки 433–437

```
435 Вызывает check(BulkDataArray.IsValidIndex(BulkDataIndex))
436 Возвращает BulkDataArray[BulkDataIndex]
```

<a id="sym-653009"></a>

## FHairStrandsLODRestRootResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 440 · function

```
uint32 FHairStrandsLODRestRootResource::GetResourcesSize() const
```

AST · строки 440–451

```
442 Объявляет — uint32 Total = 0;
443 Обновляет Total операцией += с GetBufferTotalNumBytes(UniqueTriangleIndexBuffer)
444 Обновляет Total операцией += с GetBufferTotalNumBytes(RootToUniqueTriangleIndexBuffer)
445 Обновляет Total операцией += с GetBufferTotalNumBytes(RootBarycentricBuffer)
446 Обновляет Total операцией += с GetBufferTotalNumBytes(RestUniqueTrianglePositionBuffer)
447 Обновляет Total операцией += с GetBufferTotalNumBytes(MeshInterpolationWeightsBuffer)
448 Обновляет Total операцией += с GetBufferTotalNumBytes(MeshSampleIndicesAndSectionsBuffer)
449 Обновляет Total операцией += с GetBufferTotalNumBytes(RestSamplePositionsBuffer)
450 Возвращает Total
```

<a id="sym-653010"></a>

## FHairStrandsLODRestRootResource::IsDataValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 455 · function

```
const bool FHairStrandsLODRestRootResource::IsDataValid() const
```

AST · строки 455–455

```
455 Возвращает GetBulkData().Header.RootCount > 0 && GetBulkData().Header.LODIndex >= 0
```

<a id="sym-653011"></a>

## FHairStrandsLODRestRootResource::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 456 · function

```
const bool FHairStrandsLODRestRootResource::IsValid() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EStatus::Completed.

AST · строки 456–456

```
456 Возвращает Status == EStatus::Completed
```

<a id="sym-653012"></a>

## FHairStrandsRestRootResource::FHairStrandsRestRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 492 · prototype

```
FHairStrandsRestRootResource::FHairStrandsRestRootResource(TArray<FHairStrandsRootBulkData> & BulkData,EHairStrandsResourcesType CurveType,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651245)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653013"></a>

## FHairStrandsRestRootResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 494 · prototype

```
void FHairStrandsRestRootResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651247)

<a id="sym-653014"></a>

## FHairStrandsRestRootResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 495 · prototype

```
void FHairStrandsRestRootResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status,uint32 InRequestedCurveCount,uint32 InRequestedPointCount,bool bAllowDeallocation,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651248)

<a id="sym-653015"></a>

## FHairStrandsRestRootResource::StreamInData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 496 · prototype

```
void FHairStrandsRestRootResource::StreamInData(int32 MeshLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651246)

<a id="sym-653016"></a>

## FHairStrandsRestRootResource::BeginInitResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 499 · prototype

```
void FHairStrandsRestRootResource::BeginInitResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651251)

Комментарий исходника

```
Forward call to each mesh LOD version
```

<a id="sym-653017"></a>

## FHairStrandsRestRootResource::BeginUpdateResourceRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 500 · prototype

```
void FHairStrandsRestRootResource::BeginUpdateResourceRHI()
```

[Разбор связанной реализации](symbols-0652.md#sym-651252)

<a id="sym-653018"></a>

## FHairStrandsRestRootResource::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 501 · prototype

```
void FHairStrandsRestRootResource::ReleaseResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651249)

<a id="sym-653019"></a>

## FHairStrandsRestRootResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 502 · prototype

```
void FHairStrandsRestRootResource::InternalResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651250)

<a id="sym-653020"></a>

## FHairStrandsRestRootResource::IsDataValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 505 · function

```
bool FHairStrandsRestRootResource::IsDataValid(int32 InMeshLODIndex) const
```

AST · строки 505–505

```
505 Возвращает LODs.IsValidIndex(InMeshLODIndex) && LODs[InMeshLODIndex]->IsDataValid()
```

<a id="sym-653021"></a>

## FHairStrandsRestRootResource::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 506 · function

```
bool FHairStrandsRestRootResource::IsValid(int32 InMeshLODIndex) const
```

AST · строки 506–506

```
506 Возвращает LODs.IsValidIndex(InMeshLODIndex) && LODs[InMeshLODIndex]->IsValid()
```

<a id="sym-653022"></a>

## FHairStrandsRestRootResource::GetLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 507 · function

```
FHairStrandsLODRestRootResource * FHairStrandsRestRootResource::GetLOD(int32 InMeshLODIndex)
```

AST · строки 507–507

```
507 Вызывает check(LODs.IsValidIndex(InMeshLODIndex))
507 Возвращает LODs[InMeshLODIndex]
```

<a id="sym-653023"></a>

## FHairStrandsRestRootResource::GetLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 508 · function

```
const FHairStrandsLODRestRootResource * FHairStrandsRestRootResource::GetLOD(int32 InMeshLODIndex) const
```

AST · строки 508–508

```
508 Вызывает check(LODs.IsValidIndex(InMeshLODIndex))
508 Возвращает LODs[InMeshLODIndex]
```

<a id="sym-653024"></a>

## FHairStrandsRestRootResource::GetLODCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 510 · function

```
uint32 FHairStrandsRestRootResource::GetLODCount() const
```

Возвращает результат LODs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–510

```
510 Возвращает LODs.Num()
```

<a id="sym-653025"></a>

## FHairStrandsRestRootResource::GetRootCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 511 · function

```
uint32 FHairStrandsRestRootResource::GetRootCount() const
```

AST · строки 511–527

```
514 Перебор — for (const FHairStrandsLODRestRootResource* LOD : LODs)
516   Если (LOD)
518     Объявляет — const uint32 RootCount = LOD->GetRootCount();
519     Если (RootCount > 0)
521       Возвращает RootCount
526 Возвращает 0u
```

<a id="sym-653026"></a>

## FHairStrandsRestRootResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 530 · function

```
uint32 FHairStrandsRestRootResource::GetResourcesSize() const
```

AST · строки 530–538

```
532 Объявляет — uint32 Total = 0;
533 Перебор — for (const FHairStrandsLODRestRootResource* LOD : LODs)
535   Обновляет Total операцией += с LOD->GetResourcesSize()
537 Возвращает Total
```

<a id="sym-653027"></a>

## FHairStrandsLODDeformedRootResource::FHairStrandsLODDeformedRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 551 · prototype

```
FHairStrandsLODDeformedRootResource::FHairStrandsLODDeformedRootResource(FHairStrandsRestRootResource * InRestResources,EHairStrandsResourcesType CurveType,const uint32 MeshLODIndex,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651253)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653028"></a>

## FHairStrandsLODDeformedRootResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 554 · prototype

```
void FHairStrandsLODDeformedRootResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651254)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-653029"></a>

## FHairStrandsLODDeformedRootResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 555 · prototype

```
void FHairStrandsLODDeformedRootResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651255)

<a id="sym-653030"></a>

## FHairStrandsLODDeformedRootResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 558 · function

```
FString FHairStrandsLODDeformedRootResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsLODDeformedRootResource ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает TEXT("FHairStrandsLODDeformedRootResource ")
```

<a id="sym-653031"></a>

## FHairStrandsLODDeformedRootResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 561 · function

```
uint32 FHairStrandsLODDeformedRootResource::GetResourcesSize() const
```

AST · строки 561–576

```
563 Объявляет — uint32 Total = 0;
564 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedUniqueTrianglePositionBuffer[0])
565 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedSamplePositionsBuffer[0])
566 Обновляет Total операцией += с GetBufferTotalNumBytes(MeshSampleWeightsBuffer[0])
569 Если (IsHairStrandContinuousDecimationReorderingEnabled())
571   Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedUniqueTrianglePositionBuffer[1])
572   Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedSamplePositionsBuffer[1])
573   Обновляет Total операцией += с GetBufferTotalNumBytes(MeshSampleWeightsBuffer[1])
575 Возвращает Total
```

<a id="sym-653032"></a>

## FHairStrandsLODDeformedRootResource::IsDataValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 583 · function

```
bool FHairStrandsLODDeformedRootResource::IsDataValid() const
```

AST · строки 583–583

```
583 Возвращает RootCount > 0 && MeshLODIndex >= 0
```

<a id="sym-653033"></a>

## FHairStrandsLODDeformedRootResource::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 584 · function

```
bool FHairStrandsLODDeformedRootResource::IsValid() const
```

AST · строки 584–584

```
584 Возвращает Status == EStatus::Initialized || Status == EStatus::Completed
```

<a id="sym-653034"></a>

## FHairStrandsLODDeformedRootResource::GetIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 606 · function

```
uint32 FHairStrandsLODDeformedRootResource::GetIndex(EFrameType T) const
```

AST · строки 606–606

```
606 Возвращает T == EFrameType::Current ? CurrentIndex : 1u - CurrentIndex
```

<a id="sym-653035"></a>

## FHairStrandsLODDeformedRootResource::GetDeformedUniqueTrianglePositionBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 607 · function

```
const FRDGExternalBuffer & FHairStrandsLODDeformedRootResource::GetDeformedUniqueTrianglePositionBuffer(EFrameType T) const
```

Границы Ctags · строки 607–607

```
607 Возвращает IsHairStrandContinuousDecimationReorderingEnabled() ? DeformedUniqueTrianglePositionBuffer[GetIndex(T)] : DeformedUniqueTrianglePositionBuffer[0]
```

<a id="sym-653036"></a>

## FHairStrandsLODDeformedRootResource::GetDeformedSamplePositionsBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 608 · function

```
const FRDGExternalBuffer & FHairStrandsLODDeformedRootResource::GetDeformedSamplePositionsBuffer(EFrameType T) const
```

Границы Ctags · строки 608–608

```
608 Возвращает IsHairStrandContinuousDecimationReorderingEnabled() ? DeformedSamplePositionsBuffer[GetIndex(T)] : DeformedSamplePositionsBuffer[0]
```

<a id="sym-653037"></a>

## FHairStrandsLODDeformedRootResource::GetMeshSampleWeightsBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 609 · function

```
const FRDGExternalBuffer & FHairStrandsLODDeformedRootResource::GetMeshSampleWeightsBuffer(EFrameType T) const
```

Границы Ctags · строки 609–609

```
609 Возвращает IsHairStrandContinuousDecimationReorderingEnabled() ? MeshSampleWeightsBuffer[GetIndex(T)] : MeshSampleWeightsBuffer[0]
```

<a id="sym-653038"></a>

## FHairStrandsLODDeformedRootResource::SwapBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 610 · function

```
void FHairStrandsLODDeformedRootResource::SwapBuffer()
```

AST · строки 610–610

```
610 Записывает в CurrentIndex значение 1u - CurrentIndex
```

<a id="sym-653039"></a>

## FHairStrandsDeformedRootResource::FHairStrandsDeformedRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 627 · prototype

```
FHairStrandsDeformedRootResource::FHairStrandsDeformedRootResource(FHairStrandsRestRootResource * InRestResources,EHairStrandsResourcesType CurveType,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651256)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653040"></a>

## FHairStrandsDeformedRootResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 630 · prototype

```
void FHairStrandsDeformedRootResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651257)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-653041"></a>

## FHairStrandsDeformedRootResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 631 · prototype

```
void FHairStrandsDeformedRootResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status,uint32 InRequestedCurveCount,uint32 InRequestedPointCount,bool bAllowDeallocation,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651258)

<a id="sym-653042"></a>

## FHairStrandsDeformedRootResource::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 632 · prototype

```
void FHairStrandsDeformedRootResource::ReleaseResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651259)

<a id="sym-653043"></a>

## FHairStrandsDeformedRootResource::SwapBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 634 · prototype

```
void FHairStrandsDeformedRootResource::SwapBuffer()
```

[Разбор связанной реализации](symbols-0652.md#sym-651260)

Комментарий исходника

```
void InternalRelease();
```

<a id="sym-653044"></a>

## FHairStrandsDeformedRootResource::IsDataValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 637 · function

```
bool FHairStrandsDeformedRootResource::IsDataValid(int32 InMeshLODIndex) const
```

AST · строки 637–637

```
637 Возвращает LODs.IsValidIndex(InMeshLODIndex) && LODs[InMeshLODIndex]->IsDataValid()
```

<a id="sym-653045"></a>

## FHairStrandsDeformedRootResource::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 638 · function

```
bool FHairStrandsDeformedRootResource::IsValid(int32 InMeshLODIndex) const
```

AST · строки 638–638

```
638 Возвращает LODs.IsValidIndex(InMeshLODIndex) && LODs[InMeshLODIndex]->IsValid()
```

<a id="sym-653046"></a>

## FHairStrandsDeformedRootResource::GetLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 639 · function

```
FHairStrandsLODDeformedRootResource * FHairStrandsDeformedRootResource::GetLOD(int32 InMeshLODIndex)
```

AST · строки 639–639

```
639 Вызывает check(LODs.IsValidIndex(InMeshLODIndex))
639 Возвращает LODs[InMeshLODIndex]
```

<a id="sym-653047"></a>

## FHairStrandsDeformedRootResource::GetLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 640 · function

```
const FHairStrandsLODDeformedRootResource * FHairStrandsDeformedRootResource::GetLOD(int32 InMeshLODIndex) const
```

AST · строки 640–640

```
640 Вызывает check(LODs.IsValidIndex(InMeshLODIndex))
640 Возвращает LODs[InMeshLODIndex]
```

<a id="sym-653048"></a>

## FHairStrandsDeformedRootResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 643 · function

```
uint32 FHairStrandsDeformedRootResource::GetResourcesSize() const
```

AST · строки 643–651

```
645 Объявляет — uint32 Total = 0;
646 Перебор — for (const FHairStrandsLODDeformedRootResource* LOD : LODs)
648   Обновляет Total операцией += с LOD->GetResourcesSize()
650 Возвращает Total
```

<a id="sym-653049"></a>

## FHairStrandsRaytracingResource::FHairStrandsRaytracingResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 664 · prototype

```
FHairStrandsRaytracingResource::FHairStrandsRaytracingResource(const FHairStrandsBulkData & InData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651275)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653050"></a>

## FHairStrandsRaytracingResource::FHairStrandsRaytracingResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 665 · prototype

```
FHairStrandsRaytracingResource::FHairStrandsRaytracingResource(const FHairCardsBulkData & InData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651276)

<a id="sym-653051"></a>

## FHairStrandsRaytracingResource::FHairStrandsRaytracingResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 666 · prototype

```
FHairStrandsRaytracingResource::FHairStrandsRaytracingResource(const FHairMeshesBulkData & InData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651277)

<a id="sym-653052"></a>

## FHairStrandsRaytracingResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 669 · prototype

```
void FHairStrandsRaytracingResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651278)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-653053"></a>

## FHairStrandsRaytracingResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 670 · prototype

```
void FHairStrandsRaytracingResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651279)

<a id="sym-653054"></a>

## FHairStrandsRaytracingResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 673 · function

```
FString FHairStrandsRaytracingResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsRaytracingResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–673

```
673 Возвращает TEXT("FHairStrandsRaytracingResource")
```

<a id="sym-653055"></a>

## FHairStrandsRaytracingResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 676 · function

```
uint32 FHairStrandsRaytracingResource::GetResourcesSize() const
```

AST · строки 676–682

```
678 Объявляет — uint32 Total = 0;
679 Обновляет Total операцией += с GetBufferTotalNumBytes(PositionBuffer)
680 Обновляет Total операцией += с GetBufferTotalNumBytes(IndexBuffer)
681 Возвращает Total
```

<a id="sym-653056"></a>

## FHairCardsVertexBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 701 · function

```
void FHairCardsVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-653057"></a>

## FHairCardIndexBuffer::FHairCardIndexBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 708 · prototype

```
FHairCardIndexBuffer::FHairCardIndexBuffer(const TArray<FHairCardsIndexFormat::Type> & InIndices,const FName & InOwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651200)

<a id="sym-653058"></a>

## FHairCardIndexBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 709 · prototype

```
void FHairCardIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651201)

<a id="sym-653059"></a>

## FHairCardsRestResource::FHairCardsRestResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 716 · prototype

```
FHairCardsRestResource::FHairCardsRestResource(const FHairCardsBulkData & InBulkData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651202)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653060"></a>

## FHairCardsRestResource::InitResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 718 · prototype

```
void FHairCardsRestResource::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651205)

<a id="sym-653061"></a>

## FHairCardsRestResource::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 719 · prototype

```
void FHairCardsRestResource::ReleaseResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651206)

<a id="sym-653062"></a>

## FHairCardsRestResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 722 · prototype

```
void FHairCardsRestResource::InternalAllocate()
```

[Разбор связанной реализации](symbols-0652.md#sym-651203)

Комментарий исходника

```
Init/release buffers
```

<a id="sym-653063"></a>

## FHairCardsRestResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 723 · prototype

```
void FHairCardsRestResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651204)

<a id="sym-653064"></a>

## FHairCardsRestResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 726 · function

```
FString FHairCardsRestResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairCardsResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает TEXT("FHairCardsResource")
```

<a id="sym-653065"></a>

## FHairCardsRestResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 729 · function

```
uint32 FHairCardsRestResource::GetResourcesSize() const
```

AST · строки 729–738

```
731 Объявляет — uint32 Total = 0;
732 Обновляет Total операцией += с BulkData.Positions.GetAllocatedSize()
733 Обновляет Total операцией += с BulkData.Normals.GetAllocatedSize()
734 Обновляет Total операцией += с BulkData.Indices.GetAllocatedSize()
735 Обновляет Total операцией += с BulkData.UVs.GetAllocatedSize()
736 Обновляет Total операцией += с BulkData.Materials.GetAllocatedSize()
737 Возвращает Total
```

<a id="sym-653066"></a>

## FHairCardsRestResource::GetVertexCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 740 · function

```
uint32 FHairCardsRestResource::GetVertexCount() const
```

Возвращает результат BulkData.GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–740

```
740 Возвращает BulkData.GetNumVertices()
```

<a id="sym-653067"></a>

## FHairCardsRestResource::GetPrimitiveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 741 · function

```
uint32 FHairCardsRestResource::GetPrimitiveCount() const
```

Возвращает результат BulkData.GetNumTriangles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает BulkData.GetNumTriangles()
```

<a id="sym-653068"></a>

## FHairCardsDeformedResource::FHairCardsDeformedResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 764 · prototype

```
FHairCardsDeformedResource::FHairCardsDeformedResource(const FHairCardsBulkData & BulkData,bool bInitializeData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651207)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653069"></a>

## FHairCardsDeformedResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 767 · prototype

```
void FHairCardsDeformedResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651208)

Комментарий исходника

```
Init/release buffers
```

<a id="sym-653070"></a>

## FHairCardsDeformedResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 768 · prototype

```
void FHairCardsDeformedResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651209)

<a id="sym-653071"></a>

## FHairCardsDeformedResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 771 · function

```
FString FHairCardsDeformedResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairCardsDeformedResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает TEXT("FHairCardsDeformedResource")
```

<a id="sym-653072"></a>

## FHairCardsDeformedResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 774 · function

```
uint32 FHairCardsDeformedResource::GetResourcesSize() const
```

AST · строки 774–780

```
776 Объявляет — uint32 Total = 0;
777 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[0])
778 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[1])
779 Возвращает Total
```

<a id="sym-653073"></a>

## FHairCardsDeformedResource::GetIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 799 · function

```
uint32 FHairCardsDeformedResource::GetIndex(EFrameType T)
```

AST · строки 799–799

```
799 Возвращает T == EFrameType::Current ? 0u : 1u
```

<a id="sym-653074"></a>

## FHairCardsDeformedResource::GetBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 800 · function

```
FRDGExternalBuffer & FHairCardsDeformedResource::GetBuffer(EFrameType T)
```

Границы Ctags · строки 800–800

```
800 Возвращает DeformedPositionBuffer[GetIndex(T)]
```

<a id="sym-653075"></a>

## FHairCardsInterpolationResource::FHairCardsInterpolationResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 806 · prototype

```
FHairCardsInterpolationResource::FHairCardsInterpolationResource(FHairCardsInterpolationBulkData & InBulkData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651266)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653076"></a>

## FHairCardsInterpolationResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 809 · prototype

```
void FHairCardsInterpolationResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651267)

Комментарий исходника

```
Init/release buffers
```

<a id="sym-653077"></a>

## FHairCardsInterpolationResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 810 · prototype

```
void FHairCardsInterpolationResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651268)

<a id="sym-653078"></a>

## FHairCardsInterpolationResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 813 · function

```
FString FHairCardsInterpolationResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairCardsInterplationResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–813

```
813 Возвращает TEXT("FHairCardsInterplationResource")
```

<a id="sym-653079"></a>

## FHairCardsInterpolationResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 816 · function

```
uint32 FHairCardsInterpolationResource::GetResourcesSize() const
```

AST · строки 816–821

```
818 Объявляет — uint32 Total = 0;
819 Обновляет Total операцией += с GetBufferTotalNumBytes(InterpolationBuffer)
820 Возвращает Total
```

<a id="sym-653080"></a>

## FHairMeshesRestResource::FHairMeshesRestResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 836 · prototype

```
FHairMeshesRestResource::FHairMeshesRestResource(const FHairMeshesBulkData & BulkData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651210)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653081"></a>

## FHairMeshesRestResource::InitResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 838 · prototype

```
void FHairMeshesRestResource::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651213)

<a id="sym-653082"></a>

## FHairMeshesRestResource::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 839 · prototype

```
void FHairMeshesRestResource::ReleaseResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651214)

<a id="sym-653083"></a>

## FHairMeshesRestResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 842 · prototype

```
void FHairMeshesRestResource::InternalAllocate()
```

[Разбор связанной реализации](symbols-0652.md#sym-651211)

Комментарий исходника

```
Init/release buffers
```

<a id="sym-653084"></a>

## FHairMeshesRestResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 843 · prototype

```
void FHairMeshesRestResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651212)

<a id="sym-653085"></a>

## FHairMeshesRestResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 846 · function

```
FString FHairMeshesRestResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairMeshesRestResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–846

```
846 Возвращает TEXT("FHairMeshesRestResource")
```

<a id="sym-653086"></a>

## FHairMeshesRestResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 849 · function

```
uint32 FHairMeshesRestResource::GetResourcesSize() const
```

AST · строки 849–858

```
851 Объявляет — uint32 Total = 0;
852 Обновляет Total операцией += с BulkData.Positions.GetAllocatedSize()
853 Обновляет Total операцией += с BulkData.Normals.GetAllocatedSize()
854 Обновляет Total операцией += с BulkData.Indices.GetAllocatedSize()
855 Обновляет Total операцией += с BulkData.UVs.GetAllocatedSize()
856 Обновляет Total операцией += с BulkData.VertexColors.GetAllocatedSize()
857 Возвращает Total
```

<a id="sym-653087"></a>

## FHairMeshesRestResource::GetVertexCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 860 · function

```
uint32 FHairMeshesRestResource::GetVertexCount() const
```

Возвращает результат BulkData.GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–860

```
860 Возвращает BulkData.GetNumVertices()
```

<a id="sym-653088"></a>

## FHairMeshesRestResource::GetPrimitiveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 861 · function

```
uint32 FHairMeshesRestResource::GetPrimitiveCount() const
```

Возвращает результат BulkData.GetNumTriangles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–861

```
861 Возвращает BulkData.GetNumTriangles()
```

<a id="sym-653089"></a>

## FHairMeshesDeformedResource::FHairMeshesDeformedResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 885 · prototype

```
FHairMeshesDeformedResource::FHairMeshesDeformedResource(const FHairMeshesBulkData & InBulkData,bool bInInitializedData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651215)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-653090"></a>

## FHairMeshesDeformedResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 888 · prototype

```
void FHairMeshesDeformedResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651216)

Комментарий исходника

```
Init/release buffers
```

<a id="sym-653091"></a>

## FHairMeshesDeformedResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 889 · prototype

```
void FHairMeshesDeformedResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651217)

<a id="sym-653092"></a>

## FHairMeshesDeformedResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 892 · function

```
FString FHairMeshesDeformedResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairMeshesDeformedResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–892

```
892 Возвращает TEXT("FHairMeshesDeformedResource")
```

<a id="sym-653093"></a>

## FHairMeshesDeformedResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 895 · function

```
uint32 FHairMeshesDeformedResource::GetResourcesSize() const
```

AST · строки 895–901

```
897 Объявляет — uint32 Total = 0;
898 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[0])
899 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[1])
900 Возвращает Total
```

<a id="sym-653094"></a>

## FHairMeshesDeformedResource::GetIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 922 · function

```
uint32 FHairMeshesDeformedResource::GetIndex(EFrameType T)
```

AST · строки 922–922

```
922 Возвращает T == EFrameType::Current ? CurrentIndex : 1u - CurrentIndex
```

<a id="sym-653095"></a>

## FHairMeshesDeformedResource::GetBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 923 · function

```
FRDGExternalBuffer & FHairMeshesDeformedResource::GetBuffer(EFrameType T)
```

Границы Ctags · строки 923–923

```
923 Возвращает DeformedPositionBuffer[GetIndex(T)]
```

<a id="sym-653096"></a>

## FHairMeshesDeformedResource::SwapBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 924 · function

```
void FHairMeshesDeformedResource::SwapBuffer()
```

AST · строки 924–924

```
924 Записывает в CurrentIndex значение 1u - CurrentIndex
```

<a id="sym-653097"></a>

## CreateHairStrandsDebugDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 929 · prototype

```
void CreateHairStrandsDebugDatas(const FHairStrandsDatas & InData,FHairStrandsDebugDatas & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651282)

Комментарий исходника

```

Debug data (used for debug visalization but also for texture generation)
```

<a id="sym-653098"></a>

## CreateHairStrandsDebugResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 930 · prototype

```
void CreateHairStrandsDebugResources(class FRDGBuilder & GraphBuilder,const FHairStrandsDebugDatas * In,FHairStrandsDebugResources * Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651283)

<a id="sym-653099"></a>

## FGroomConversionSettings::FGroomConversionSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomSettings.h, строка 14 · function

```
GENERATED_USTRUCT_BODY () FGroomConversionSettings::FGroomConversionSettings()
```

AST · строки 14–17

```
15 Инициализирует — : Rotation(FVector::ZeroVector) , Scale(FVector(1.0f, 1.0f, 1.0f))
17 Пустое тело функции.
```

<a id="sym-653100"></a>

## FGroomBuildSettings::FGroomBuildSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomSettings.h, строка 51 · function

```
GENERATED_USTRUCT_BODY () FGroomBuildSettings::FGroomBuildSettings()
```

AST · строки 51–58

```
52 Инициализирует — : bOverrideGuides(false) , HairToGuideDensity(0.1f) , InterpolationQuality(EGroomInterpolationQuality::High) , InterpolationDistance(EGroomInterpolationWeight::Parametric) , bRandomizeGuide(false) , bUseUniqueGuide(false)
58 Пустое тело функции.
```

<a id="sym-653101"></a>

## FStrandsTexturesOutput::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 56 · function

```
bool FStrandsTexturesOutput::IsValid() const
```

AST · строки 56–56

```
56 Возвращает Textures.Num() > 0
```

<a id="sym-653102"></a>

## FGroomTextureBuilder::CreateGroomFollicleMaskTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 65 · prototype

```
UE_API UTexture2D * FGroomTextureBuilder::CreateGroomFollicleMaskTexture(const UGroomAsset * GroomAsset,uint32 Resolution)
```

[Разбор связанной реализации](symbols-0652.md#sym-651288)

<a id="sym-653103"></a>

## FGroomTextureBuilder::AllocateFollicleTextureResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 67 · prototype

```
UE_API void FGroomTextureBuilder::AllocateFollicleTextureResources(UTexture2D * OuTexture)
```

[Разбор связанной реализации](symbols-0652.md#sym-651286)

<a id="sym-653104"></a>

## FGroomTextureBuilder::AllocateFollicleTextureResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 68 · prototype

```
UE_API void FGroomTextureBuilder::AllocateFollicleTextureResources(UTexture2D * OuTexture,const FIntPoint & Resolution,uint32 MipCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651287)

<a id="sym-653105"></a>

## FGroomTextureBuilder::BuildFollicleTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 69 · prototype

```
UE_API void FGroomTextureBuilder::BuildFollicleTexture(const TArray<FFollicleInfo> & InInfos,UTexture2D * OutFollicleTexture,bool bUseGPU)
```

[Разбор связанной реализации](symbols-0652.md#sym-651299)

<a id="sym-653106"></a>

## FGroomTextureBuilder::CreateGroomStrandsTexturesTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 73 · prototype

```
UE_API FStrandsTexturesOutput FGroomTextureBuilder::CreateGroomStrandsTexturesTexture(const UGroomAsset * GroomAsset,uint32 Resolution,EHairTextureLayout InLayout)
```

[Разбор связанной реализации](symbols-0652.md#sym-651318)

<a id="sym-653107"></a>

## FGroomTextureBuilder::BuildStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomTextureBuilder.h, строка 74 · prototype

```
UE_API void FGroomTextureBuilder::BuildStrandsTextures(const FStrandsTexturesInfo & InInfo,const FStrandsTexturesOutput & Output)
```

[Разбор связанной реализации](symbols-0652.md#sym-651345)

<a id="sym-653108"></a>

## HasHairAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairAttributes.h, строка 62 · prototype

```
bool HasHairAttribute(uint32 In,EHairAttribute InAttribute)
```

[Разбор связанной реализации](symbols-0652.md#sym-651347)

<a id="sym-653109"></a>

## SetHairAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairAttributes.h, строка 63 · prototype

```
void SetHairAttribute(uint32 & Out,EHairAttribute InAttribute)
```

[Разбор связанной реализации](symbols-0652.md#sym-651348)

<a id="sym-653110"></a>

## HasHairAttributeFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairAttributes.h, строка 70 · prototype

```
bool HasHairAttributeFlags(uint32 In,EHairAttributeFlags InFlag)
```

[Разбор связанной реализации](symbols-0652.md#sym-651349)

<a id="sym-653111"></a>

## SetHairAttributeFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairAttributes.h, строка 71 · prototype

```
void SetHairAttributeFlags(uint32 & Out,EHairAttributeFlags InFlag)
```

[Разбор связанной реализации](symbols-0652.md#sym-651350)

<a id="sym-653112"></a>

## FHairCardsBuilder::ImportGeometry

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 24 · prototype

```
bool FHairCardsBuilder::ImportGeometry(const UStaticMesh * StaticMesh,const FHairStrandsDatas & InGuidesData,const FHairStrandsDatas & InStrandsData,const FHairStrandsVoxelData & InStrandsVoxelData,const bool bGenerateGuidesFromCardGeometry,FHairCardsBulkData & OutBulk,FHairStrandsDatas & OutCardGuides,FHairCardsInterpolationBulkData & OutInterpolationBulkData)
```

[Разбор связанной реализации](symbols-0652.md#sym-651380)

<a id="sym-653113"></a>

## FHairCardsBuilder::ExtractCardsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 34 · prototype

```
bool FHairCardsBuilder::ExtractCardsData(const UStaticMesh * StaticMesh,const FHairStrandsDatas & InStrandsData,FHairCardsDatas & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651381)

<a id="sym-653114"></a>

## FHairCardsBuilder::GetVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 39 · prototype

```
FString FHairCardsBuilder::GetVersion()
```

[Разбор связанной реализации](symbols-0652.md#sym-651362)

<a id="sym-653115"></a>

## FHairMeshesBuilder::BuildGeometry

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 44 · prototype

```
void FHairMeshesBuilder::BuildGeometry(const FBox & InBox,FHairMeshesBulkData & OutBulk)
```

[Разбор связанной реализации](symbols-0652.md#sym-651383)

<a id="sym-653116"></a>

## FHairMeshesBuilder::ImportGeometry

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 48 · prototype

```
void FHairMeshesBuilder::ImportGeometry(const UStaticMesh * StaticMesh,FHairMeshesBulkData & OutBulk)
```

[Разбор связанной реализации](symbols-0652.md#sym-651384)

<a id="sym-653117"></a>

## FHairMeshesBuilder::GetVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsBuilder.h, строка 52 · prototype

```
FString FHairMeshesBuilder::GetVersion()
```

[Разбор связанной реализации](symbols-0652.md#sym-651382)

<a id="sym-653118"></a>

## operator <<

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 70 · prototype

```
FArchive & operator <<(FArchive & Ar,FHairCardsInterpolationVertex & Vertex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651410)

<a id="sym-653119"></a>

## FHairCardsGeometry::FUVChannel::GetCardUVIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 90 · function

```
uint32 FHairCardsGeometry::FUVChannel::GetCardUVIndex()
```

AST · строки 90–90

```
90 Возвращает 1u
```

<a id="sym-653120"></a>

## FHairCardsGeometry::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 109 · function

```
void FHairCardsGeometry::Reset()
```

AST · строки 109–124

```
111 Вызывает UVs.Reset()
112 Вызывает Normals.Reset()
113 Вызывает Tangents.Reset()
114 Вызывает Positions.Reset()
115 Вызывает Indices.Reset()
116 Вызывает CoordU.Reset()
117 Вызывает LocalUVs.Reset()
118 Вызывает VertexColors.Reset()
120 Вызывает IndexOffsets.Reset()
121 Вызывает IndexCounts.Reset()
123 Вызывает BoundingBox.Init()
```

<a id="sym-653121"></a>

## FHairCardsGeometry::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 126 · function

```
void FHairCardsGeometry::SetNum(uint32 Count)
```

AST · строки 126–140

```
129 Вызывает UVs.Empty()
130 Вызывает Normals.Empty()
131 Вызывает Tangents.Empty()
132 Вызывает Positions.Empty()
133 Вызывает Indices.Empty()
134 Вызывает CoordU.Reset()
135 Вызывает VertexColors.Empty()
138 Вызывает IndexOffsets.SetNum(Count)
139 Вызывает IndexCounts.SetNum(Count)
```

<a id="sym-653122"></a>

## FHairCardsGeometry::GetNumTriangles

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 142 · function

```
uint32 FHairCardsGeometry::GetNumTriangles() const
```

AST · строки 142–145

```
144 Возвращает Indices.Num() / 3
```

<a id="sym-653123"></a>

## FHairCardsGeometry::GetNumVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 147 · function

```
uint32 FHairCardsGeometry::GetNumVertices() const
```

Возвращает результат Positions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Positions.Num()
```

<a id="sym-653124"></a>

## FHairCardsGeometry::GetNumCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 152 · function

```
uint32 FHairCardsGeometry::GetNumCards() const
```

Возвращает результат IndexOffsets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает IndexOffsets.Num()
```

<a id="sym-653125"></a>

## FHairCardsDatas::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 160 · function

```
bool FHairCardsDatas::IsValid() const
```

AST · строки 160–160

```
160 Возвращает Cards.Positions.Num() > 0
```

<a id="sym-653126"></a>

## FHairCardsBulkData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 167 · function

```
bool FHairCardsBulkData::IsValid() const
```

AST · строки 167–167

```
167 Возвращает Positions.Num() > 0
```

<a id="sym-653127"></a>

## FHairCardsBulkData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 168 · function

```
void FHairCardsBulkData::Reset()
```

AST · строки 168–182

```
170 Записывает в DepthTexture значение nullptr
171 Записывает в TangentTexture значение nullptr
172 Записывает в CoverageTexture значение nullptr
173 Записывает в AttributeTexture значение nullptr
175 Вызывает Positions.Empty()
176 Вызывает Normals.Empty()
177 Вызывает UVs.Empty()
178 Вызывает Materials.Empty()
179 Вызывает VertexColors.Empty()
180 Вызывает Indices.Empty()
181 Записывает в Header значение FHeader()
```

<a id="sym-653128"></a>

## FHairCardsBulkData::GetNumTriangles

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 184 · function

```
uint32 FHairCardsBulkData::GetNumTriangles() const
```

AST · строки 184–184

```
184 Возвращает Indices.Num() / 3
```

<a id="sym-653129"></a>

## FHairCardsBulkData::GetNumVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 185 · function

```
uint32 FHairCardsBulkData::GetNumVertices() const
```

Возвращает результат Positions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает Positions.Num()
```

<a id="sym-653130"></a>

## FHairCardsBulkData::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 186 · function

```
const FBox & FHairCardsBulkData::GetBounds() const
```

Границы Ctags · строки 186–186

```
186 Возвращает Header.BoundingBox
```

<a id="sym-653131"></a>

## FHairCardsBulkData::GetNumUVs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 187 · function

```
uint32 FHairCardsBulkData::GetNumUVs() const
```

AST · строки 187–187

```
187 Возвращает Header.NumUVs
```

<a id="sym-653132"></a>

## FHairCardsBulkData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 208 · prototype

```
void FHairCardsBulkData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0652.md#sym-651409)

<a id="sym-653133"></a>

## FHairCardsInterpolationDatas::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 218 · prototype

```
UE_API void FHairCardsInterpolationDatas::SetNum(const uint32 NumPoints)
```

[Разбор связанной реализации](symbols-0652.md#sym-651412)

Комментарий исходника

```
Set the number of interpolated points
```

<a id="sym-653134"></a>

## FHairCardsInterpolationDatas::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 221 · prototype

```
UE_API void FHairCardsInterpolationDatas::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651413)

Комментарий исходника

```
Reset the interpolated points to 0
```

<a id="sym-653135"></a>

## FHairCardsInterpolationDatas::Num

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 224 · function

```
uint32 FHairCardsInterpolationDatas::Num() const
```

Возвращает результат PointsSimCurvesVertexIndex.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает PointsSimCurvesVertexIndex.Num()
```

<a id="sym-653136"></a>

## FHairCardsInterpolationBulkData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 240 · prototype

```
UE_API void FHairCardsInterpolationBulkData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0652.md#sym-651414)

<a id="sym-653137"></a>

## FHairMeshes::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 263 · function

```
void FHairMeshes::SetNum(uint32 Count)
```

AST · строки 263–274

```
266 Вызывает UVs.Empty()
267 Вызывает VertexColors.Empty()
268 Вызывает Normals.Empty()
269 Вызывает Tangents.Empty()
270 Вызывает Positions.Empty()
271 Вызывает Indices.Empty()
273 Вызывает BoundingBox.Init()
```

<a id="sym-653138"></a>

## FHairMeshes::GetNumTriangles

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 276 · function

```
uint32 FHairMeshes::GetNumTriangles() const
```

AST · строки 276–276

```
276 Возвращает Indices.Num() / 3
```

<a id="sym-653139"></a>

## FHairMeshes::GetNumVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 277 · function

```
uint32 FHairMeshes::GetNumVertices() const
```

Возвращает результат Positions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает Positions.Num()
```

<a id="sym-653140"></a>

## FHairMeshesDatas::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 282 · function

```
bool FHairMeshesDatas::IsValid() const
```

AST · строки 282–282

```
282 Возвращает Meshes.Positions.Num() > 0
```

<a id="sym-653141"></a>

## FHairMeshesBulkData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 289 · function

```
bool FHairMeshesBulkData::IsValid() const
```

AST · строки 289–289

```
289 Возвращает Positions.Num() > 0
```

<a id="sym-653142"></a>

## FHairMeshesBulkData::GetNumTriangles

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 291 · function

```
uint32 FHairMeshesBulkData::GetNumTriangles() const
```

AST · строки 291–291

```
291 Возвращает Indices.Num() / 3
```

<a id="sym-653143"></a>

## FHairMeshesBulkData::GetNumVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 292 · function

```
uint32 FHairMeshesBulkData::GetNumVertices() const
```

Возвращает результат Positions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает Positions.Num()
```

<a id="sym-653144"></a>

## FHairMeshesBulkData::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 293 · function

```
const FBox & FHairMeshesBulkData::GetBounds() const
```

Границы Ctags · строки 293–293

```
293 Возвращает Header.BoundingBox
```

<a id="sym-653145"></a>

## FHairMeshesBulkData::GetNumUVs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 294 · function

```
uint32 FHairMeshesBulkData::GetNumUVs() const
```

AST · строки 294–294

```
294 Возвращает Header.NumUVs
```

<a id="sym-653146"></a>

## FHairMeshesBulkData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsDatas.h, строка 309 · prototype

```
void FHairMeshesBulkData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0652.md#sym-651411)

<a id="sym-653147"></a>

## FRDGWrapperVertexBuffer::FRDGWrapperVertexBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 24 · function

```
FRDGWrapperVertexBuffer::FRDGWrapperVertexBuffer()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-653148"></a>

## FRDGWrapperVertexBuffer::FRDGWrapperVertexBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 25 · function

```
FRDGWrapperVertexBuffer::FRDGWrapperVertexBuffer(FRDGExternalBuffer & In)
```

AST · строки 25–25

```
25 Инициализирует — : ExternalBuffer(In)
25 Вызывает check(ExternalBuffer.Buffer)
```

<a id="sym-653149"></a>

## FRDGWrapperVertexBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 26 · function

```
void FRDGWrapperVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 26–30

```
28 Вызывает check(ExternalBuffer.Buffer && ExternalBuffer.Buffer->GetRHI())
29 Записывает в VertexBufferRHI значение ExternalBuffer.Buffer->GetRHI()
```

<a id="sym-653150"></a>

## FRDGWrapperVertexBuffer::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 32 · function

```
void FRDGWrapperVertexBuffer::ReleaseRHI()
```

Выполняет присваивание VertexBufferRHI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в VertexBufferRHI значение nullptr
```

<a id="sym-653151"></a>

## FHairCardsVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 45 · prototype

```
FHairCardsVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FHairCardsVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-653152"></a>

## FHairCardsVertexFactory::FHairCardsVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 54 · prototype

```
UE_API FHairCardsVertexFactory::FHairCardsVertexFactory(FHairGroupInstance * Instance,uint32 LODIndex,EHairGeometryType GeometryType,EShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,const char * InDebugName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651423)

<a id="sym-653153"></a>

## FHairCardsVertexFactory::ShouldCompilePermutation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 59 · prototype

```
UE_API bool FHairCardsVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0652.md#sym-651424)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-653154"></a>

## FHairCardsVertexFactory::ModifyCompilationEnvironment

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 60 · prototype

```
UE_API void FHairCardsVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0652.md#sym-651425)

<a id="sym-653155"></a>

## FHairCardsVertexFactory::ValidateCompiledResult

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 61 · prototype

```
UE_API void FHairCardsVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0652.md#sym-651426)

<a id="sym-653156"></a>

## FHairCardsVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 62 · prototype

```
UE_API void FHairCardsVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0652.md#sym-651427)

<a id="sym-653157"></a>

## FHairCardsVertexFactory::GetPrimitiveIdMode

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 65 · prototype

```
UE_API EPrimitiveIdMode FHairCardsVertexFactory::GetPrimitiveIdMode(ERHIFeatureLevel::Type In) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651428)

Комментарий исходника

```
Return the primitive id supported by the VF
```

<a id="sym-653158"></a>

## FHairCardsVertexFactory::SetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 70 · prototype

```
UE_API void FHairCardsVertexFactory::SetData(const FDataType & InData)
```

[Разбор связанной реализации](symbols-0652.md#sym-651429)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-653159"></a>

## FHairCardsVertexFactory::Copy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 76 · prototype

```
UE_API void FHairCardsVertexFactory::Copy(const FHairCardsVertexFactory & Other)
```

[Разбор связанной реализации](symbols-0652.md#sym-651430)

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-653160"></a>

## FHairCardsVertexFactory::InitResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 78 · prototype

```
UE_API void FHairCardsVertexFactory::InitResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651432)

<a id="sym-653161"></a>

## FHairCardsVertexFactory::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 79 · prototype

```
UE_API void FHairCardsVertexFactory::ReleaseResource()
```

[Разбор связанной реализации](symbols-0652.md#sym-651436)

<a id="sym-653162"></a>

## FHairCardsVertexFactory::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 82 · prototype

```
UE_API void FHairCardsVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651437)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-653163"></a>

## FHairCardsVertexFactory::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 83 · prototype

```
UE_API void FHairCardsVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0652.md#sym-651442)

<a id="sym-653164"></a>

## FHairCardsVertexFactory::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 84 · function

```
const FDataType & FHairCardsVertexFactory::GetData() const
```

Границы Ctags · строки 84–84

```
84 Возвращает Data
```

<a id="sym-653165"></a>

## FHairCardsVertexFactory::FDebugName::FDebugName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairCardsVertexFactory.h, строка 95 · function

```
FHairCardsVertexFactory::FDebugName::FDebugName(const char * InDebugName)
```

Границы Ctags · строки 95–99

```
99 Пустое тело функции.
```

<a id="sym-653166"></a>

## FStrandID::FStrandID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 19 · function

```
FStrandID::FStrandID()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-653167"></a>

## FStrandID::FStrandID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 23 · function

```
FStrandID::FStrandID(const FElementID InitElementID)
```

AST · строки 23–26

```
24 Инициализирует — : FElementID(InitElementID.GetValue())
25 Пустое тело функции.
```

<a id="sym-653168"></a>

## FStrandID::FStrandID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 28 · function

```
FStrandID::FStrandID(const int32 InitIDValue)
```

AST · строки 28–31

```
29 Инициализирует — : FElementID(InitIDValue)
30 Пустое тело функции.
```

<a id="sym-653169"></a>

## GetTypeHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 33 · function

```
uint32 GetTypeHash(const FStrandID & Other)
```

Возвращает результат GetTypeHash с аргументами Other.IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetTypeHash(Other.IDValue)
```

<a id="sym-653170"></a>

## FGroomID::FGroomID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 43 · function

```
FGroomID::FGroomID()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-653171"></a>

## FGroomID::FGroomID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 47 · function

```
FGroomID::FGroomID(const FElementID InitElementID)
```

AST · строки 47–50

```
48 Инициализирует — : FElementID(InitElementID.GetValue())
49 Пустое тело функции.
```

<a id="sym-653172"></a>

## FGroomID::FGroomID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 52 · function

```
FGroomID::FGroomID(const int32 InitIDValue)
```

AST · строки 52–55

```
53 Инициализирует — : FElementID(InitIDValue)
54 Пустое тело функции.
```

<a id="sym-653173"></a>

## GetTypeHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 57 · function

```
uint32 GetTypeHash(const FGroomID & Other)
```

Возвращает результат GetTypeHash с аргументами Other.IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GetTypeHash(Other.IDValue)
```

<a id="sym-653174"></a>

## FHairDescription::FHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 68 · prototype

```
FHairDescription::FHairDescription()
```

[Разбор связанной реализации](symbols-0652.md#sym-651446)

<a id="sym-653175"></a>

## FHairDescription::~FHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 70 · prototype

```
FHairDescription::~FHairDescription()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-653176"></a>

## FHairDescription::FHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 71 · prototype

```
FHairDescription::FHairDescription(const FHairDescription &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-653177"></a>

## FHairDescription::FHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 72 · prototype

```
FHairDescription::FHairDescription(FHairDescription &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-653178"></a>

## FHairDescription::operator =

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 73 · prototype

```
FHairDescription & FHairDescription::operator =(const FHairDescription &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-653179"></a>

## FHairDescription::operator =

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 74 · prototype

```
FHairDescription & FHairDescription::operator =(FHairDescription &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-653180"></a>

## FHairDescription::InitializeVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 76 · prototype

```
void FHairDescription::InitializeVertices(int32 InNumVertices)
```

[Разбор связанной реализации](symbols-0652.md#sym-651447)

<a id="sym-653181"></a>

## FHairDescription::InitializeStrands

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 77 · prototype

```
void FHairDescription::InitializeStrands(int32 InNumStrands)
```

[Разбор связанной реализации](symbols-0652.md#sym-651448)

<a id="sym-653182"></a>

## FHairDescription::AddVertex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 79 · prototype

```
FVertexID FHairDescription::AddVertex()
```

[Разбор связанной реализации](symbols-0652.md#sym-651449)

<a id="sym-653183"></a>

## FHairDescription::AddStrand

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 80 · prototype

```
FStrandID FHairDescription::AddStrand()
```

[Разбор связанной реализации](symbols-0652.md#sym-651450)

<a id="sym-653184"></a>

## FHairDescription::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 82 · prototype

```
void FHairDescription::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651451)

<a id="sym-653185"></a>

## FHairDescription::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 83 · prototype

```
bool FHairDescription::IsValid() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651452)

<a id="sym-653186"></a>

## FHairDescription::VertexAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 85 · function

```
TAttributesSet<FVertexID> & FHairDescription::VertexAttributes()
```

Границы Ctags · строки 85–85

```
85 Возвращает VertexAttributesSet
```

<a id="sym-653187"></a>

## FHairDescription::VertexAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 86 · function

```
const TAttributesSet<FVertexID> & FHairDescription::VertexAttributes() const
```

Границы Ctags · строки 86–86

```
86 Возвращает VertexAttributesSet
```

<a id="sym-653188"></a>

## FHairDescription::StrandAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 88 · function

```
TAttributesSet<FStrandID> & FHairDescription::StrandAttributes()
```

Границы Ctags · строки 88–88

```
88 Возвращает StrandAttributesSet
```

<a id="sym-653189"></a>

## FHairDescription::StrandAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 89 · function

```
const TAttributesSet<FStrandID> & FHairDescription::StrandAttributes() const
```

Границы Ctags · строки 89–89

```
89 Возвращает StrandAttributesSet
```

<a id="sym-653190"></a>

## FHairDescription::GroomAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 91 · function

```
TAttributesSet<FGroomID> & FHairDescription::GroomAttributes()
```

Границы Ctags · строки 91–91

```
91 Возвращает GroomAttributesSet
```

<a id="sym-653191"></a>

## FHairDescription::GroomAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 92 · function

```
const TAttributesSet<FGroomID> & FHairDescription::GroomAttributes() const
```

Границы Ctags · строки 92–92

```
92 Возвращает GroomAttributesSet
```

<a id="sym-653192"></a>

## FHairDescription::GetNumVertices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 94 · function

```
int32 FHairDescription::GetNumVertices() const
```

AST · строки 94–94

```
94 Возвращает NumVertices
```

<a id="sym-653193"></a>

## FHairDescription::GetNumStrands

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 95 · function

```
int32 FHairDescription::GetNumStrands() const
```

AST · строки 95–95

```
95 Возвращает NumStrands
```

<a id="sym-653194"></a>

## FHairDescription::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 97 · prototype

```
void FHairDescription::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0652.md#sym-651460)

<a id="sym-653195"></a>

## FHairDescription::HasAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 100 · prototype

```
bool FHairDescription::HasAttribute(EHairAttribute InAttribute) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651453)

Комментарий исходника

```
#ueent_todo: Expose "remove" operations to allow editing HairDescription
```

<a id="sym-653196"></a>

## FHairDescription::HasRootUV

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 103 · prototype

```
bool FHairDescription::HasRootUV() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651454)

<a id="sym-653197"></a>

## FHairDescription::HasClumpID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 105 · prototype

```
bool FHairDescription::HasClumpID() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651455)

<a id="sym-653198"></a>

## FHairDescription::HasGuideWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 107 · prototype

```
bool FHairDescription::HasGuideWeights() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651456)

<a id="sym-653199"></a>

## FHairDescription::HasColorAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 109 · prototype

```
bool FHairDescription::HasColorAttributes() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651457)

<a id="sym-653200"></a>

## FHairDescription::HasRoughnessAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 111 · prototype

```
bool FHairDescription::HasRoughnessAttributes() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651458)

<a id="sym-653201"></a>

## FHairDescription::HasAOAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 113 · prototype

```
bool FHairDescription::HasAOAttributes() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651459)

<a id="sym-653202"></a>

## FHairDescriptionVersion::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 130 · function

```
bool FHairDescriptionVersion::IsValid() const
```

AST · строки 130–130

```
130 Возвращает bIsValid
```

<a id="sym-653203"></a>

## FHairDescriptionVersion::CopyVersionsFromArchive

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 131 · prototype

```
void FHairDescriptionVersion::CopyVersionsFromArchive(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0652.md#sym-651462)

<a id="sym-653204"></a>

## FHairDescriptionVersion::CopyVersionsToArchive

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 132 · prototype

```
void FHairDescriptionVersion::CopyVersionsToArchive(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651463)

<a id="sym-653205"></a>

## operator <<

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 134 · prototype

```
FArchive & operator <<(FArchive & Ar,FHairDescriptionVersion & Version)
```

[Разбор связанной реализации](symbols-0652.md#sym-651461)

<a id="sym-653206"></a>

## FHairDescriptionBulkData::FHairDescriptionBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 142 · function

```
FHairDescriptionBulkData::FHairDescriptionBulkData()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-653207"></a>

## FHairDescriptionBulkData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 145 · prototype

```
void FHairDescriptionBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651464)

<a id="sym-653208"></a>

## FHairDescriptionBulkData::SaveHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 148 · prototype

```
void FHairDescriptionBulkData::SaveHairDescription(FHairDescription & HairDescription)
```

[Разбор связанной реализации](symbols-0652.md#sym-651465)

Комментарий исходника

```
Stores a new hair description in the bulk data
```

<a id="sym-653209"></a>

## FHairDescriptionBulkData::LoadHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 151 · prototype

```
void FHairDescriptionBulkData::LoadHairDescription(FHairDescription & HairDescription)
```

[Разбор связанной реализации](symbols-0652.md#sym-651466)

Комментарий исходника

```
Loads the hair description from the bulk data
```

<a id="sym-653210"></a>

## FHairDescriptionBulkData::Empty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 154 · prototype

```
void FHairDescriptionBulkData::Empty()
```

[Разбор связанной реализации](symbols-0652.md#sym-651467)

Комментарий исходника

```
Empties the bulk data
```

<a id="sym-653211"></a>

## FHairDescriptionBulkData::IsEmpty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 157 · function

```
bool FHairDescriptionBulkData::IsEmpty() const
```

AST · строки 157–157

```
157 Возвращает !BulkData.HasPayloadData()
```

<a id="sym-653212"></a>

## FHairDescriptionBulkData::GetIdString

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 160 · prototype

```
FString FHairDescriptionBulkData::GetIdString() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651468)

Комментарий исходника

```
Returns unique ID string for this bulk data
```

<a id="sym-653213"></a>

## SetHairVertexAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 181 · function

```
void SetHairVertexAttribute(FHairDescription & HairDescription,FVertexID VertexID,FName AttributeName,AttributeType AttributeValue)
```

AST · строки 181–190

```
183 Объявляет — TVertexAttributesRef<AttributeType> VertexAttributeRef = HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName);
184 Если (!VertexAttributeRef.IsValid())
186   Вызывает HairDescription.VertexAttributes().RegisterAttribute<AttributeType>(AttributeName)
187   Записывает в VertexAttributeRef значение HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName)
189 Записывает в VertexAttributeRef[VertexID] значение AttributeValue
```

<a id="sym-653214"></a>

## SetHairStrandAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 193 · function

```
void SetHairStrandAttribute(FHairDescription & HairDescription,FStrandID StrandID,FName AttributeName,AttributeType AttributeValue)
```

AST · строки 193–202

```
195 Объявляет — TStrandAttributesRef<AttributeType> StrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName);
196 Если (!StrandAttributeRef.IsValid())
198   Вызывает HairDescription.StrandAttributes().RegisterAttribute<AttributeType>(AttributeName)
199   Записывает в StrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName)
201 Записывает в StrandAttributeRef[StrandID] значение AttributeValue
```

<a id="sym-653215"></a>

## SetGroomAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairDescription.h, строка 205 · function

```
void SetGroomAttribute(FHairDescription & HairDescription,FGroomID GroomID,FName AttributeName,AttributeType AttributeValue)
```

AST · строки 205–214

```
207 Объявляет — TGroomAttributesRef<AttributeType> GroomAttributeRef = HairDescription.GroomAttributes().GetAttributesRef<AttributeType>(AttributeName);
208 Если (!GroomAttributeRef.IsValid())
210   Вызывает HairDescription.GroomAttributes().RegisterAttribute<AttributeType>(AttributeName)
211   Записывает в GroomAttributeRef значение HairDescription.GroomAttributes().GetAttributesRef<AttributeType>(AttributeName)
213 Записывает в GroomAttributeRef[GroomID] значение AttributeValue
```

<a id="sym-653216"></a>

## FHairStrandsCore::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 41 · prototype

```
void FHairStrandsCore::StartupModule()
```

[Разбор связанной реализации](symbols-0652.md#sym-651489)

<a id="sym-653217"></a>

## FHairStrandsCore::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 42 · prototype

```
void FHairStrandsCore::ShutdownModule()
```

[Разбор связанной реализации](symbols-0652.md#sym-651490)

<a id="sym-653218"></a>

## FHairStrandsCore::SupportsDynamicReloading

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 43 · function

```
bool FHairStrandsCore::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-653219"></a>

## FHairStrandsCore::RegisterAssetHelper

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 45 · prototype

```
void FHairStrandsCore::RegisterAssetHelper(const FHairAssetHelper & Helper)
```

[Разбор связанной реализации](symbols-0652.md#sym-651491)

<a id="sym-653220"></a>

## FHairStrandsCore::CreateTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 48 · prototype

```
UTexture2D * FHairStrandsCore::CreateTexture(const FString & PackgeName,const FIntPoint & Resolution,const FString & Suffix,TTextureAllocation TextureAllocation)
```

[Разбор связанной реализации](symbols-0652.md#sym-651493)

<a id="sym-653221"></a>

## FHairStrandsCore::ResizeTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 49 · prototype

```
void FHairStrandsCore::ResizeTexture(UTexture2D * InTexture,const FIntPoint & Resolution,TTextureAllocation TextureAllocation)
```

[Разбор связанной реализации](symbols-0652.md#sym-651494)

<a id="sym-653222"></a>

## FHairStrandsCore::CreateStaticMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 50 · prototype

```
UStaticMesh * FHairStrandsCore::CreateStaticMesh(const FString & InPackageName,const FString & Suffix)
```

[Разбор связанной реализации](symbols-0652.md#sym-651495)

<a id="sym-653223"></a>

## FHairStrandsCore::CreateGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 54 · prototype

```
UGroomBindingAsset * FHairStrandsCore::CreateGroomBindingAsset(UGroomAsset * GroomAsset,USkeletalMesh * SourceSkelMesh,USkeletalMesh * TargetSkelMesh,const int32 NumInterpolationPoints,const int32 MatchingSection)
```

[Разбор связанной реализации](symbols-0652.md#sym-651499)

Комментарий исходника

```
Create binding asset from groom asset and skeletal asset. These functions are only valid when build with the editor. They will return null asset otherwise
```

<a id="sym-653224"></a>

## FHairStrandsCore::CreateGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 56 · prototype

```
UGroomBindingAsset * FHairStrandsCore::CreateGroomBindingAsset(const FString & InPackageName,UObject * InParent,UGroomAsset * GroomAsset,USkeletalMesh * SourceSkelMesh,USkeletalMesh * TargetSkelMesh,const int32 NumInterpolationPoints,const int32 MatchingSection)
```

[Разбор связанной реализации](symbols-0652.md#sym-651496)

<a id="sym-653225"></a>

## FHairStrandsCore::CreateGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 59 · prototype

```
UGroomBindingAsset * FHairStrandsCore::CreateGroomBindingAsset(EGroomBindingMeshType BindingType,UGroomAsset * GroomAsset,UObject * Source,UObject * Target,const int32 NumInterpolationPoints,const int32 MatchingSection,const FName TargetMeshAttribute=NAME_None)
```

[Разбор связанной реализации](symbols-0652.md#sym-651498)

Комментарий исходника

```
Create binding asset from groom asset and assets of specified groom binding type
```

<a id="sym-653226"></a>

## FHairStrandsCore::CreateGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 60 · prototype

```
UGroomBindingAsset * FHairStrandsCore::CreateGroomBindingAsset(EGroomBindingMeshType BindingType,const FString & InPackageName,UObject * InParent,UGroomAsset * GroomAsset,UObject * Source,UObject * Target,const int32 NumInterpolationPoints,const int32 MatchingSection,const FName TargetMeshAttribute=NAME_None)
```

[Разбор связанной реализации](symbols-0652.md#sym-651497)

<a id="sym-653227"></a>

## FHairStrandsCore::SaveAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 62 · prototype

```
void FHairStrandsCore::SaveAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0652.md#sym-651500)

<a id="sym-653228"></a>

## FHairStrandsCore::AssetHelper

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsCore.h, строка 64 · prototype

```
FHairAssetHelper & FHairStrandsCore::AssetHelper()
```

[Разбор связанной реализации](symbols-0652.md#sym-651492)

<a id="sym-653229"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHairStrands,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-653230"></a>

## GetHairStrandsMaxLength

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 26 · prototype

```
float GetHairStrandsMaxLength(const FHairStrandsDatas & In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651501)

<a id="sym-653231"></a>

## GetHairStrandsMaxRadius

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 27 · prototype

```
float GetHairStrandsMaxRadius(const FHairStrandsDatas & In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651503)

<a id="sym-653232"></a>

## operator <<

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 116 · prototype

```
FArchive & operator <<(FArchive & Ar,FVector4_16 & Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-653233"></a>

## FHairStrandsRootUtils::PackTriangleIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 300 · prototype

```
uint32 FHairStrandsRootUtils::PackTriangleIndex(uint32 TriangleIndex,uint32 SectionIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650369)

<a id="sym-653234"></a>

## FHairStrandsRootUtils::UnpackTriangleIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 301 · prototype

```
void FHairStrandsRootUtils::UnpackTriangleIndex(uint32 Encoded,uint32 & OutTriangleIndex,uint32 & OutSectionIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650370)

<a id="sym-653235"></a>

## FHairStrandsRootUtils::PackBarycentrics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 302 · prototype

```
uint32 FHairStrandsRootUtils::PackBarycentrics(const FVector2f & B)
```

[Разбор связанной реализации](symbols-0651.md#sym-650371)

<a id="sym-653236"></a>

## FHairStrandsRootUtils::UnpackBarycentrics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 303 · prototype

```
FVector2f FHairStrandsRootUtils::UnpackBarycentrics(uint32 B)
```

[Разбор связанной реализации](symbols-0651.md#sym-650372)

<a id="sym-653237"></a>

## FHairStrandsRootUtils::PackUVs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 304 · prototype

```
uint32 FHairStrandsRootUtils::PackUVs(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0651.md#sym-650373)

<a id="sym-653238"></a>

## FHairStrandsRootUtils::PackUVsToFloat

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 305 · prototype

```
float FHairStrandsRootUtils::PackUVsToFloat(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0651.md#sym-650374)

<a id="sym-653239"></a>

## FHairClusterInfo::FHairClusterInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 324 · function

```
FHairClusterInfo::FHairClusterInfo()
```

AST · строки 324–332

```
326 Цикл — for (uint32 LODIt = 0; LODIt < MaxLOD; ++LODIt)
328   Записывает в ScreenSize[LODIt] значение 0
329   Записывает в RadiusScale[LODIt] значение 1.f
330   Записывает в bIsVisible[LODIt] значение true
```

<a id="sym-653240"></a>

## FHairStreamingRequest::FChunk::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 397 · prototype

```
const uint8 * FHairStreamingRequest::FChunk::GetData() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651529)

<a id="sym-653241"></a>

## FHairStreamingRequest::FChunk::Release

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 398 · prototype

```
void FHairStreamingRequest::FChunk::Release()
```

[Разбор связанной реализации](symbols-0652.md#sym-651530)

<a id="sym-653242"></a>

## FHairStreamingRequest::Request

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 401 · prototype

```
void FHairStreamingRequest::Request(uint32 InRequestedCurveCount,uint32 InRequestedPointCount,FHairStrandsBulkCommon & In,bool bWait=false,bool bFillBulkData=false,bool bWarmCache=false,const FName & InOwnerName=NAME_None,bool * bWaitResult=nullptr)
```

[Разбор связанной реализации](symbols-0652.md#sym-651527)

<a id="sym-653243"></a>

## FHairStreamingRequest::IsNone

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 404 · prototype

```
bool FHairStreamingRequest::IsNone() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651521)

<a id="sym-653244"></a>

## FHairStreamingRequest::IsCompleted

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 405 · prototype

```
bool FHairStreamingRequest::IsCompleted()
```

[Разбор связанной реализации](symbols-0652.md#sym-651522)

<a id="sym-653245"></a>

## FHairStreamingRequest::IsUnloading

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 406 · prototype

```
bool FHairStreamingRequest::IsUnloading() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651523)

<a id="sym-653246"></a>

## FHairStreamingRequest::WarmCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 409 · prototype

```
bool FHairStreamingRequest::WarmCache(uint32 InRequestedCurveCount,uint32 InRequestedPointCount,FHairStrandsBulkCommon & In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651526)

<a id="sym-653247"></a>

## FHairBulkContainer::IsBulkDataLoaded

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 441 · function

```
bool FHairBulkContainer::IsBulkDataLoaded() const
```

Возвращает результат Data.IsBulkDataLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает Data.IsBulkDataLoaded()
```

<a id="sym-653248"></a>

## FHairBulkContainer::GetBulkDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 442 · function

```
int64 FHairBulkContainer::GetBulkDataSize() const
```

Возвращает результат Data.GetBulkDataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает Data.GetBulkDataSize()
```

<a id="sym-653249"></a>

## FHairBulkContainer::GetDebugName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 443 · function

```
FString FHairBulkContainer::GetDebugName() const
```

Возвращает результат Data.GetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает Data.GetDebugName()
```

<a id="sym-653250"></a>

## FHairBulkContainer::SetBulkDataFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 444 · function

```
void FHairBulkContainer::SetBulkDataFlags(uint32 Flags)
```

Передаёт управление Data.SetBulkDataFlags с аргументами Flags. Сам вызов записан как отдельная инструкция.

AST · строки 444–444

```
444 Вызывает Data.SetBulkDataFlags(Flags)
```

<a id="sym-653251"></a>

## FHairBulkContainer::RemoveBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 445 · function

```
void FHairBulkContainer::RemoveBulkData()
```

Передаёт управление Data.RemoveBulkData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–445

```
445 Вызывает Data.RemoveBulkData()
```

<a id="sym-653252"></a>

## FHairBulkContainer::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 446 · function

```
void FHairBulkContainer::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex,bool bAttemptFileMapping)
```

Передаёт управление Data.Serialize с аргументами Ar, Owner, ChunkIndex, bAttemptFileMapping. Сам вызов записан как отдельная инструкция.

AST · строки 446–446

```
446 Вызывает Data.Serialize(Ar, Owner, ChunkIndex, bAttemptFileMapping)
```

<a id="sym-653253"></a>

## FHairBulkContainer::IsBulkDataEmptyOrLoaded

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 449 · function

```
bool FHairBulkContainer::IsBulkDataEmptyOrLoaded() const
```

AST · строки 449–449

```
449 Возвращает Data.GetBulkDataSize() == 0 || Data.IsBulkDataLoaded()
```

<a id="sym-653254"></a>

## FHairStrandsBulkCommon::~FHairStrandsBulkCommon

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 454 · prototype

```
FHairStrandsBulkCommon::~FHairStrandsBulkCommon()
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-653255"></a>

## FHairStrandsBulkCommon::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 455 · prototype

```
UE_API void FHairStrandsBulkCommon::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651518)

<a id="sym-653256"></a>

## FHairStrandsBulkCommon::SerializeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 456 · prototype

```
void FHairStrandsBulkCommon::SerializeHeader(FArchive & Ar,UObject * Owner)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-653257"></a>

## FHairStrandsBulkCommon::SerializeData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 457 · prototype

```
UE_API void FHairStrandsBulkCommon::SerializeData(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651519)

<a id="sym-653258"></a>

## FHairStrandsBulkCommon::Write_DDC

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 459 · prototype

```
UE_API void FHairStrandsBulkCommon::Write_DDC(UObject * Owner,TArray<UE::DerivedData::FCachePutValueRequest> & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651513)

<a id="sym-653259"></a>

## FHairStrandsBulkCommon::Read_DDC

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 460 · prototype

```
UE_API void FHairStrandsBulkCommon::Read_DDC(FHairStreamingRequest * In,TArray<UE::DerivedData::FCacheGetChunkRequest> & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651514)

<a id="sym-653260"></a>

## FHairStrandsBulkCommon::Write_IO

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 461 · prototype

```
UE_API void FHairStrandsBulkCommon::Write_IO(UObject * Owner,FArchive & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651516)

<a id="sym-653261"></a>

## FHairStrandsBulkCommon::Read_IO

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 462 · prototype

```
UE_API void FHairStrandsBulkCommon::Read_IO(FHairStreamingRequest * In,FBulkDataBatchRequest & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651515)

<a id="sym-653262"></a>

## FHairStrandsBulkCommon::Unload

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 463 · prototype

```
UE_API void FHairStrandsBulkCommon::Unload(FHairStreamingRequest * In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651517)

<a id="sym-653263"></a>

## FHairStrandsBulkCommon::FQuery::Add

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 467 · prototype

```
void FHairStrandsBulkCommon::FQuery::Add(FHairBulkContainer & In,const TCHAR * InSuffix,uint32 & InOffset,uint32 InSize=0)
```

[Разбор связанной реализации](symbols-0652.md#sym-651520)

<a id="sym-653264"></a>

## FHairStrandsBulkCommon::FQuery::GetCurveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 468 · function

```
uint32 FHairStrandsBulkCommon::FQuery::GetCurveCount() const
```

AST · строки 468–468

```
468 Вызывает check(StreamingRequest)
468 Возвращает StreamingRequest->CurveCount
```

<a id="sym-653265"></a>

## FHairStrandsBulkCommon::FQuery::GetPointCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 469 · function

```
uint32 FHairStrandsBulkCommon::FQuery::GetPointCount() const
```

AST · строки 469–469

```
469 Вызывает check(StreamingRequest)
469 Возвращает StreamingRequest->PointCount
```

<a id="sym-653266"></a>

## FHairStrandsBulkCommon::GetResourceCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 483 · prototype

```
uint32 FHairStrandsBulkCommon::GetResourceCount() const
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-653267"></a>

## FHairStrandsBulkCommon::GetResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 484 · prototype

```
void FHairStrandsBulkCommon::GetResources(FQuery & Out)
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-653268"></a>

## FHairStrandsBulkCommon::GetResourceVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 485 · function

```
void FHairStrandsBulkCommon::GetResourceVersion(FArchive & Ar) const
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-653269"></a>

## FHairStrandsBulkCommon::ResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 486 · prototype

```
void FHairStrandsBulkCommon::ResetLoadedSize()
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-653270"></a>

## FHairStrandsPoints::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 512 · prototype

```
UE_API void FHairStrandsPoints::SetNum(const uint32 NumPoints,uint32 InAttributes,bool bHasMapping=false)
```

[Разбор связанной реализации](symbols-0652.md#sym-651507)

Комментарий исходника

```
Set the number of points
```

<a id="sym-653271"></a>

## FHairStrandsPoints::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 515 · prototype

```
UE_API void FHairStrandsPoints::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651506)

Комментарий исходника

```
Reset the points to 0
```

<a id="sym-653272"></a>

## FHairStrandsPoints::Num

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 518 · function

```
uint32 FHairStrandsPoints::Num() const
```

Возвращает результат PointsPosition.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает PointsPosition.Num()
```

<a id="sym-653273"></a>

## FHairStrandsPoints::HasAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 520 · prototype

```
UE_API bool FHairStrandsPoints::HasAttribute(EHairAttribute In) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651352)

<a id="sym-653274"></a>

## FHairStrandsCurves::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 551 · prototype

```
UE_API void FHairStrandsCurves::SetNum(const uint32 NumPoints,uint32 InAttributes,bool bHasMapping=false)
```

[Разбор связанной реализации](symbols-0652.md#sym-651505)

Комментарий исходника

```
Set the number of Curves
```

<a id="sym-653275"></a>

## FHairStrandsCurves::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 554 · prototype

```
UE_API void FHairStrandsCurves::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651504)

Комментарий исходника

```
Reset the curves to 0
```

<a id="sym-653276"></a>

## FHairStrandsCurves::Num

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 557 · function

```
uint32 FHairStrandsCurves::Num() const
```

Возвращает результат CurvesCount.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает CurvesCount.Num()
```

<a id="sym-653277"></a>

## FHairStrandsCurves::HasPrecomputedWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 559 · prototype

```
UE_API bool FHairStrandsCurves::HasPrecomputedWeights() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651354)

<a id="sym-653278"></a>

## FHairStrandsCurves::HasAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 561 · prototype

```
UE_API bool FHairStrandsCurves::HasAttribute(EHairAttribute In) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651353)

<a id="sym-653279"></a>

## FHairStrandsCommonDatas::FHash::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 609 · function

```
bool FHairStrandsCommonDatas::FHash::operator ==(const FHash & In) const
```

AST · строки 609–615

```
611 Возвращает In.PositionHash == PositionHash && In.CurveCountHash == CurveCountHash && In.CurveOffsetHash == CurveOffsetHash
```

<a id="sym-653280"></a>

## FHairStrandsCommonDatas::GetNumPoints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 619 · function

```
uint32 FHairStrandsCommonDatas::GetNumPoints() const
```

Возвращает результат StrandsPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает StrandsPoints.Num()
```

<a id="sym-653281"></a>

## FHairStrandsCommonDatas::GetNumCurves

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 622 · function

```
uint32 FHairStrandsCommonDatas::GetNumCurves() const
```

Возвращает результат StrandsCurves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–622

```
622 Возвращает StrandsCurves.Num()
```

<a id="sym-653282"></a>

## FHairStrandsCommonDatas::GetAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 624 · prototype

```
UE_API uint32 FHairStrandsCommonDatas::GetAttributes() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651355)

<a id="sym-653283"></a>

## FHairStrandsCommonDatas::GetAttributeFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 625 · prototype

```
UE_API uint32 FHairStrandsCommonDatas::GetAttributeFlags() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651356)

<a id="sym-653284"></a>

## FHairStrandsCommonDatas::HasFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 626 · function

```
bool FHairStrandsCommonDatas::HasFlags(EHairStrandsFlags In) const
```

AST · строки 626–626

```
626 Возвращает !!(Flags & uint32(In))
```

<a id="sym-653285"></a>

## FHairStrandsCommonDatas::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 628 · prototype

```
UE_API void FHairStrandsCommonDatas::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-653286"></a>

## FHairStrandsCommonDatas::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 630 · function

```
bool FHairStrandsCommonDatas::IsValid() const
```

AST · строки 630–630

```
630 Возвращает StrandsCurves.Num() > 0 && StrandsPoints.Num() > 0
```

<a id="sym-653287"></a>

## FHairStrandsCommonDatas::GetHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 632 · prototype

```
FHash FHairStrandsCommonDatas::GetHash() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651360)

<a id="sym-653288"></a>

## FHairStrandsRawDatas::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 648 · prototype

```
UE_API void FHairStrandsRawDatas::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651508)

<a id="sym-653289"></a>

## FHairStrandsDatas::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 654 · prototype

```
UE_API void FHairStrandsDatas::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651509)

<a id="sym-653290"></a>

## FHairStrandsDatas::CopyCurve

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 657 · prototype

```
UE_API void FHairStrandsDatas::CopyCurve(const FHairStrandsDatas & In,FHairStrandsDatas & Out,uint32 InAttributes,uint32 InIndex,uint32 OutIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651359)

Комментарий исходника

```
Copy a point or a curve from In to Out data
```

<a id="sym-653291"></a>

## FHairStrandsDatas::CopyPoint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 658 · prototype

```
UE_API void FHairStrandsDatas::CopyPoint(const FHairStrandsDatas & In,FHairStrandsDatas & Out,uint32 InAttributes,uint32 InIndex,uint32 OutIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651357)

<a id="sym-653292"></a>

## FHairStrandsDatas::CopyPointLerp

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 659 · prototype

```
UE_API void FHairStrandsDatas::CopyPointLerp(const FHairStrandsDatas & In,FHairStrandsDatas & Out,uint32 InAttributes,uint32 InIndex0,uint32 InIndex1,float InAlpha,uint32 OutIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651358)

<a id="sym-653293"></a>

## FHairStrandsBulkData::ConvertDataFlagsToHairStrandsFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 683 · prototype

```
uint32 FHairStrandsBulkData::ConvertDataFlagsToHairStrandsFlags(uint32 In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651531)

<a id="sym-653294"></a>

## FHairStrandsBulkData::ConvertDataFlagsFromHairStrandsFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 684 · prototype

```
uint32 FHairStrandsBulkData::ConvertDataFlagsFromHairStrandsFlags(uint32 In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651532)

<a id="sym-653295"></a>

## FHairStrandsBulkData::SerializeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 686 · prototype

```
UE_API void FHairStrandsBulkData::SerializeHeader(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651533)

<a id="sym-653296"></a>

## FHairStrandsBulkData::GetResourceCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 687 · prototype

```
UE_API uint32 FHairStrandsBulkData::GetResourceCount() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651535)

<a id="sym-653297"></a>

## FHairStrandsBulkData::GetResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 688 · prototype

```
UE_API void FHairStrandsBulkData::GetResources(FQuery & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-653298"></a>

## FHairStrandsBulkData::GetResourceVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 689 · prototype

```
UE_API void FHairStrandsBulkData::GetResourceVersion(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651534)

<a id="sym-653299"></a>

## FHairStrandsBulkData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 691 · function

```
bool FHairStrandsBulkData::IsValid() const
```

AST · строки 691–691

```
691 Возвращает Header.CurveCount > 0 && Header.PointCount > 0
```

<a id="sym-653300"></a>

## FHairStrandsBulkData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 692 · prototype

```
UE_API void FHairStrandsBulkData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651538)

<a id="sym-653301"></a>

## FHairStrandsBulkData::ResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 693 · prototype

```
UE_API void FHairStrandsBulkData::ResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651539)

<a id="sym-653302"></a>

## FHairStrandsBulkData::GetCoverageScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 694 · prototype

```
UE_API float FHairStrandsBulkData::GetCoverageScale(float InCurvePercentage) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651540)

<a id="sym-653303"></a>

## FHairStrandsBulkData::IsCookedBulkDataLoadedForCPUAccess

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 696 · prototype

```
UE_API bool FHairStrandsBulkData::IsCookedBulkDataLoadedForCPUAccess() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651541)

<a id="sym-653304"></a>

## FHairStrandsBulkData::GetNumCurves

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 699 · function

```
uint32 FHairStrandsBulkData::GetNumCurves() const
```

AST · строки 699–699

```
699 Возвращает Header.CurveCount
```

<a id="sym-653305"></a>

## FHairStrandsBulkData::GetNumPoints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 700 · function

```
uint32 FHairStrandsBulkData::GetNumPoints() const
```

AST · строки 700–700

```
700 Возвращает Header.PointCount
```

<a id="sym-653306"></a>

## FHairStrandsBulkData::GetNumSourceCurves

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 701 · function

```
uint32 FHairStrandsBulkData::GetNumSourceCurves() const
```

AST · строки 701–701

```
701 Возвращает Header.SourceCurveCount
```

<a id="sym-653307"></a>

## FHairStrandsBulkData::GetNumSourcePoints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 702 · function

```
uint32 FHairStrandsBulkData::GetNumSourcePoints() const
```

AST · строки 702–702

```
702 Возвращает Header.SourcePointCount
```

<a id="sym-653308"></a>

## FHairStrandsBulkData::GetMaxLength

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 703 · function

```
float FHairStrandsBulkData::GetMaxLength() const
```

AST · строки 703–703

```
703 Возвращает Header.MaxLength
```

<a id="sym-653309"></a>

## FHairStrandsBulkData::GetMaxRadius

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 704 · function

```
float FHairStrandsBulkData::GetMaxRadius() const
```

AST · строки 704–704

```
704 Возвращает Header.MaxRadius
```

<a id="sym-653310"></a>

## FHairStrandsBulkData::GetPositionOffset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 705 · function

```
FVector FHairStrandsBulkData::GetPositionOffset() const
```

Возвращает результат Header.BoundingBox.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–705

```
705 Возвращает Header.BoundingBox.GetCenter()
```

<a id="sym-653311"></a>

## FHairStrandsBulkData::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 706 · function

```
const FBox & FHairStrandsBulkData::GetBounds() const
```

Границы Ctags · строки 706–706

```
706 Возвращает Header.BoundingBox
```

<a id="sym-653312"></a>

## FHairStrandsBulkData::GetSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 707 · prototype

```
UE_API uint32 FHairStrandsBulkData::GetSize() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651537)

<a id="sym-653313"></a>

## FHairStrandsBulkData::HasFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 708 · function

```
bool FHairStrandsBulkData::HasFlags(EDataFlags In) const
```

AST · строки 708–708

```
708 Возвращает !!(Header.Flags & In)
```

<a id="sym-653314"></a>

## FHairStrandsBulkData::GetCurveAttributeSizeInBytes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 710 · function

```
uint32 FHairStrandsBulkData::GetCurveAttributeSizeInBytes(uint32 InCurveCount=HAIR_MAX_NUM_CURVE_PER_GROUP) const
```

AST · строки 710–710

```
710 Возвращает InCurveCount > 0 ? FMath::DivideAndRoundUp(FMath::Min(Header.CurveCount, InCurveCount), Header.Strides.CurveAttributeChunkElementCount) * Header.Strides.CurveAttributeChunkStride : 0
```

<a id="sym-653315"></a>

## FHairStrandsBulkData::GetPointAttributeSizeInBytes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 711 · function

```
uint32 FHairStrandsBulkData::GetPointAttributeSizeInBytes(uint32 InPointCount=HAIR_MAX_NUM_POINT_PER_GROUP) const
```

AST · строки 711–711

```
711 Возвращает InPointCount > 0 ? FMath::DivideAndRoundUp(FMath::Min(Header.PointCount, InPointCount), Header.Strides.PointAttributeChunkElementCount) * Header.Strides.PointAttributeChunkStride : 0
```

<a id="sym-653316"></a>

## FHairStrandsBulkData::GetPointToCurveSizeInBytes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 712 · function

```
uint32 FHairStrandsBulkData::GetPointToCurveSizeInBytes(uint32 InPointCount=HAIR_MAX_NUM_POINT_PER_GROUP) const
```

AST · строки 712–712

```
712 Возвращает InPointCount > 0 ? FMath::DivideAndRoundUp(FMath::Min(Header.PointCount, InPointCount), Header.Strides.PointToCurveChunkElementCount) * Header.Strides.PointToCurveChunkStride : 0
```

<a id="sym-653317"></a>

## FHairStrandsBulkData::GetTranscodedPositionSizeInBytes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 713 · function

```
uint32 FHairStrandsBulkData::GetTranscodedPositionSizeInBytes(uint32 InPointCount=HAIR_MAX_NUM_POINT_PER_GROUP) const
```

AST · строки 713–713

```
713 Возвращает InPointCount > 0 ? FMath::DivideAndRoundUp(FMath::Min(Header.PointCount, InPointCount), Header.Strides.TranscodedPositionChunkElementCount) * Header.Strides.TranscodedPositionChunkStride : 0
```

<a id="sym-653318"></a>

## FHairStrandsInterpolationDatas::SetNum

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 792 · prototype

```
UE_API void FHairStrandsInterpolationDatas::SetNum(const uint32 InCurveCount,const uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651511)

Комментарий исходника

```
Set the number of interpolated points
```

<a id="sym-653319"></a>

## FHairStrandsInterpolationDatas::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 795 · prototype

```
UE_API void FHairStrandsInterpolationDatas::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651510)

Комментарий исходника

```
Reset the interpolated points to 0
```

<a id="sym-653320"></a>

## FHairStrandsInterpolationDatas::GetPointCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 798 · function

```
uint32 FHairStrandsInterpolationDatas::GetPointCount() const
```

Возвращает результат PointSimIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–798

```
798 Возвращает PointSimIndices.Num()
```

<a id="sym-653321"></a>

## FHairStrandsInterpolationDatas::GetCurveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 799 · function

```
uint32 FHairStrandsInterpolationDatas::GetCurveCount() const
```

Возвращает результат CurveSimIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–799

```
799 Возвращает CurveSimIndices.Num()
```

<a id="sym-653322"></a>

## FHairStrandsInterpolationDatas::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 801 · function

```
bool FHairStrandsInterpolationDatas::IsValid() const
```

AST · строки 801–801

```
801 Возвращает CurveSimIndices.Num() > 0
```

<a id="sym-653323"></a>

## FHairStrandsInterpolationBulkData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 830 · prototype

```
UE_API void FHairStrandsInterpolationBulkData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651542)

<a id="sym-653324"></a>

## FHairStrandsInterpolationBulkData::ResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 831 · prototype

```
UE_API void FHairStrandsInterpolationBulkData::ResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651548)

<a id="sym-653325"></a>

## FHairStrandsInterpolationBulkData::SerializeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 832 · prototype

```
UE_API void FHairStrandsInterpolationBulkData::SerializeHeader(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651543)

<a id="sym-653326"></a>

## FHairStrandsInterpolationBulkData::GetResourceCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 834 · prototype

```
UE_API uint32 FHairStrandsInterpolationBulkData::GetResourceCount() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651544)

<a id="sym-653327"></a>

## FHairStrandsInterpolationBulkData::GetResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 835 · prototype

```
UE_API void FHairStrandsInterpolationBulkData::GetResources(FQuery & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-653328"></a>

## FHairStrandsInterpolationBulkData::GetPointCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 836 · function

```
uint32 FHairStrandsInterpolationBulkData::GetPointCount() const
```

AST · строки 836–836

```
836 Возвращает Header.PointCount
```

<a id="sym-653329"></a>

## FHairStrandsInterpolationBulkData::GetSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 837 · prototype

```
UE_API uint32 FHairStrandsInterpolationBulkData::GetSize() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651546)

<a id="sym-653330"></a>

## FHairStrandsInterpolationBulkData::IsCookedBulkDataLoadedForCPUAccess

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 839 · prototype

```
UE_API bool FHairStrandsInterpolationBulkData::IsCookedBulkDataLoadedForCPUAccess() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651547)

<a id="sym-653331"></a>

## FHairStrandsClusterData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 867 · prototype

```
UE_API void FHairStrandsClusterData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651512)

<a id="sym-653332"></a>

## FHairStrandsClusterData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 868 · function

```
bool FHairStrandsClusterData::IsValid() const
```

AST · строки 868–868

```
868 Возвращает ClusterCount > 0 && PointCount > 0
```

<a id="sym-653333"></a>

## FHairStrandsClusterBulkData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 884 · prototype

```
UE_API void FHairStrandsClusterBulkData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651549)

<a id="sym-653334"></a>

## FHairStrandsClusterBulkData::ResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 885 · prototype

```
UE_API void FHairStrandsClusterBulkData::ResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651550)

<a id="sym-653335"></a>

## FHairStrandsClusterBulkData::SerializeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 887 · prototype

```
UE_API void FHairStrandsClusterBulkData::SerializeHeader(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651551)

<a id="sym-653336"></a>

## FHairStrandsClusterBulkData::GetResourceCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 888 · prototype

```
UE_API uint32 FHairStrandsClusterBulkData::GetResourceCount() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651552)

<a id="sym-653337"></a>

## FHairStrandsClusterBulkData::GetResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 889 · prototype

```
UE_API void FHairStrandsClusterBulkData::GetResources(FQuery & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-653338"></a>

## FHairStrandsClusterBulkData::GetCurveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 890 · prototype

```
UE_API uint32 FHairStrandsClusterBulkData::GetCurveCount(float InLODIndex) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651557)

<a id="sym-653339"></a>

## FHairStrandsClusterBulkData::GetSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 891 · prototype

```
UE_API uint32 FHairStrandsClusterBulkData::GetSize() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651555)

<a id="sym-653340"></a>

## FHairStrandsClusterBulkData::IsCookedBulkDataLoadedForCPUAccess

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 893 · prototype

```
UE_API bool FHairStrandsClusterBulkData::IsCookedBulkDataLoadedForCPUAccess() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651556)

<a id="sym-653341"></a>

## FHairStrandsClusterBulkData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 896 · function

```
bool FHairStrandsClusterBulkData::IsValid() const
```

AST · строки 896–896

```
896 Возвращает Header.ClusterCount > 0 && Header.PointCount > 0
```

<a id="sym-653342"></a>

## FHairStrandsRootData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 932 · prototype

```
void FHairStrandsRootData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651559)

<a id="sym-653343"></a>

## FHairStrandsRootData::HasProjectionData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 933 · prototype

```
bool FHairStrandsRootData::HasProjectionData() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651558)

<a id="sym-653344"></a>

## FHairStrandsRootData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 934 · function

```
bool FHairStrandsRootData::IsValid() const
```

Результат определяет оператор > для левого операнда RootCount и правого операнда 0.

AST · строки 934–934

```
934 Возвращает RootCount > 0
```

<a id="sym-653345"></a>

## FHairStrandsRootBulkData::SerializeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 990 · prototype

```
void FHairStrandsRootBulkData::SerializeHeader(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0652.md#sym-651560)

<a id="sym-653346"></a>

## FHairStrandsRootBulkData::GetResourceCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 991 · prototype

```
uint32 FHairStrandsRootBulkData::GetResourceCount() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651562)

<a id="sym-653347"></a>

## FHairStrandsRootBulkData::GetResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 992 · prototype

```
void FHairStrandsRootBulkData::GetResources(FQuery & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651563)

<a id="sym-653348"></a>

## FHairStrandsRootBulkData::GetSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 993 · prototype

```
uint32 FHairStrandsRootBulkData::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-653349"></a>

## FHairStrandsRootBulkData::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 995 · prototype

```
void FHairStrandsRootBulkData::Reset()
```

[Разбор связанной реализации](symbols-0652.md#sym-651566)

<a id="sym-653350"></a>

## FHairStrandsRootBulkData::ResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 996 · prototype

```
void FHairStrandsRootBulkData::ResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651567)

<a id="sym-653351"></a>

## FHairStrandsRootBulkData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 997 · function

```
bool FHairStrandsRootBulkData::IsValid() const
```

Результат определяет оператор > для левого операнда Header.RootCount и правого операнда 0.

AST · строки 997–997

```
997 Возвращает Header.RootCount > 0
```

<a id="sym-653352"></a>

## FHairStrandsRootBulkData::GetValidSectionIndices

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 998 · prototype

```
const TArray<uint32> & FHairStrandsRootBulkData::GetValidSectionIndices() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651561)

<a id="sym-653353"></a>

## FHairStrandsRootBulkData::GetRootCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 999 · function

```
uint32 FHairStrandsRootBulkData::GetRootCount() const
```

AST · строки 999–999

```
999 Возвращает Header.RootCount
```

<a id="sym-653354"></a>

## FHairStrandsRootBulkData::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 1000 · prototype

```
uint32 FHairStrandsRootBulkData::GetDataSize() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651564)

<a id="sym-653355"></a>

## FHairStrandsRootBulkData::IsCookedBulkDataLoadedForCPUAccess

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 1002 · prototype

```
bool FHairStrandsRootBulkData::IsCookedBulkDataLoadedForCPUAccess() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651565)

<a id="sym-653356"></a>

## FHairStrandsRootBulkData::HasFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 1004 · function

```
bool FHairStrandsRootBulkData::HasFlags(FHairStrandsBulkData::EDataFlags In) const
```

AST · строки 1004–1004

```
1004 Возвращает !!(Header.Flags & In)
```

<a id="sym-653357"></a>

## FHairStrandsDebugDatas::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsDatas.h, строка 1052 · function

```
bool FHairStrandsDebugDatas::IsValid() const
```

AST · строки 1052–1052

```
1052 Возвращает VoxelData.Num() > 0
```

<a id="sym-653358"></a>

## AddDeformSimHairStrandsPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 36 · prototype

```
void AddDeformSimHairStrandsPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const uint32 InstanceRegisteredIndex,const uint32 MeshLODIndex,const uint32 VertexCount,FHairStrandsRestRootResource * SimRestRootResources,FHairStrandsDeformedRootResource * SimDeformedRootResources,FRDGBufferSRVRef SimRestPosePositionBuffer,FRDGBufferSRVRef SimPointToCurveBuffer,FRDGImportedBuffer & OutSimDeformedPositionBuffer,const FVector & SimRestOffset,FRDGBufferSRVRef SimDeformedOffsetBuffer,const bool bHasGlobalInterpolation,FRHIShaderResourceView * BoneBufferSRV)
```

[Разбор связанной реализации](symbols-0652.md#sym-651596)

Комментарий исходника

```
Reset the interpolation data. This needs to be called prior to ComputeHairStrandsInterpolation
and prior to the actual hair simulation in order to insure that:
1) when hair simulation is enabled, the first frame is correct
2) when hair simulation is enabled/disabled (i.e., toggle/change)
we reset to deform buffer to rest state)
```

<a id="sym-653359"></a>

## ComputeHairStrandsInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 52 · prototype

```
void ComputeHairStrandsInterpolation(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const uint32 ViewUniqueID,const uint32 ViewRayTracingMask,const EGroomViewMode ViewMode,const FVector & TranslatedWorldOffset,const FShaderPrintData * ShaderPrintData,FHairGroupInstance * Instance,int32 LODIndex,FHairStrandClusterData * ClusterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-653360"></a>

## CreateGroomCacheBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 70 · prototype

```
FGroomCacheResources CreateGroomCacheBuffer(FRDGBuilder & GraphBuilder,FGroomCacheVertexData & InVertexData)
```

[Разбор связанной реализации](symbols-0652.md#sym-651578)

<a id="sym-653361"></a>

## AddGroomCacheUpdatePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 72 · prototype

```
void AddGroomCacheUpdatePass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,uint32 InstanceRegisteredIndex,uint32 PointCount,uint32 CurveCount,float InterpolationFactor,float InMaxHairRadius,bool bAllowAddedControlPoint,FGroomCacheResources CacheResources0,FGroomCacheResources CacheResources1,FRDGBufferSRVRef InRestPositionBuffer,FRDGBufferSRVRef InRestCurveBuffer,FRDGBufferSRVRef InRestPointToCurveBuffer,FRDGBufferSRVRef InDeformedOffsetBuffer,FRDGBufferUAVRef OutBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651590)

<a id="sym-653362"></a>

## ComputeInterpolationWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 89 · prototype

```
void ComputeInterpolationWeights(UGroomBindingAsset * BindingAsset,FSkeletalMeshRenderData * TargetRenderData,TArray<FRWBuffer> & TransferedPositions)
```

Реализация для этой записи пока не установлена.

<a id="sym-653363"></a>

## ComputeHairStrandsVertexInputData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 91 · prototype

```
FHairGroupPublicData::FVertexFactoryInput ComputeHairStrandsVertexInputData(const FHairGroupInstance * Instance,EGroomViewMode ViewMode)
```

[Разбор связанной реализации](symbols-0652.md#sym-651656)

<a id="sym-653364"></a>

## ImportCullingData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 100 · prototype

```
FRDGHairStrandsCullingData ImportCullingData(FRDGBuilder & GraphBuilder,FHairGroupPublicData * In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651597)

<a id="sym-653365"></a>

## AddClearAABBPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 108 · prototype

```
void AddClearAABBPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,uint32 AABBCount,FRDGBufferUAVRef & OutAABBUAV)
```

[Разбор связанной реализации](symbols-0652.md#sym-651643)

<a id="sym-653366"></a>

## AddHairStrandsInterpolationPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 114 · prototype

```
void AddHairStrandsInterpolationPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,EShaderPlatform InPlatform,const FShaderPrintData * ShaderPrintData,const FHairGroupInstance * Instance,const uint32 VertexCount,const uint32 CurveCount,const FHairStrandsRestResource * RenRestResource,const FHairStrandsRestResource * SimRestResource,const bool bSimDataValid,const uint32 MaxPointPerCurve,const int32 MeshLODIndex,const float HairLengthScale,const EHairInterpolationType HairInterpolationType,const EHairGeometryType InstanceGeometryType,const FRDGHairStrandsCullingData & CullingData,const FVector & InRenHairWorldOffset,const FVector & InSimHairWorldOffset,const FRDGBufferSRVRef & OutRenHairPositionOffsetBuffer,const FRDGBufferSRVRef & OutSimHairPositionOffsetBuffer,const FHairStrandsRestRootResource * RenRestRootResources,const FHairStrandsRestRootResource * SimRestRootResources,const FHairStrandsDeformedRootResource * RenDeformedRootResources,const FHairStrandsDeformedRootResource * SimDeformedRootResources,const FRDGBufferSRVRef & RenRestPosePositionBuffer,const FRDGBufferSRVRef & RenCurveBuffer,const bool bUseSingleGuide,const FRDGBufferSRVRef & CurveInterpolationBuffer,const FRDGBufferSRVRef & PoinInterpolationBuffer,const FRDGBufferSRVRef & SimRestPosePositionBuffer,const FRDGBufferSRVRef & SimDeformedPositionBuffer,const FRDGBufferSRVRef & RenDeformerPositionBuffer,FRDGBufferUAVRef & OutRenPositionBuffer,const FHairStrandsLODDeformedRootResource::EFrameType DeformedFrame)
```

[Разбор связанной реализации](symbols-0652.md#sym-651606)

<a id="sym-653367"></a>

## AddHairTangentPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 152 · prototype

```
void AddHairTangentPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,uint32 PointCount,FHairGroupPublicData * HairGroupPublicData,FRDGBufferSRVRef PositionBuffer,FRDGBufferUAVRef OutTangentBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651631)

<a id="sym-653368"></a>

## AddPatchAttributePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 168 · prototype

```
void AddPatchAttributePass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const uint32 CurveCount,const EHairPatchAttribute Mode,const bool bSimulation,const bool bUseSingleGuide,const FHairStrandsBulkData & RenBulkData,const FRDGBufferRef & RenAttributeBuffer,const FRDGBufferSRVRef & RenCurveBuffer,const FRDGBufferSRVRef & RenCurveToClusterIdBuffer,const FRDGBufferSRVRef & CurveInterpolationBuffer,const FRDGBufferSRVRef & PointInterpolationBuffer,FRDGImportedBuffer & OutRenAttributeBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651612)

<a id="sym-653369"></a>

## AddTransferPositionPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 183 · prototype

```
void AddTransferPositionPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const uint32 PointOffset,const uint32 PointCount,const uint32 TotalPointCount,FRDGBufferSRVRef InBuffer,FRDGBufferUAVRef OutBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651584)

<a id="sym-653370"></a>

## AddGenerateRaytracingGeometryPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 193 · prototype

```
void AddGenerateRaytracingGeometryPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const FShaderPrintData * ShaderPrintData,uint32 InstanceRegisteredIndex,uint32 ActivePointCount,uint32 TotalPointCount,EHairStrandsRayTracingPrimitiveType RayTracingPrimitiveType,int ProceduralSplits,float HairRadius,float RootScale,float TipScale,const FRDGBufferSRVRef & HairWorldOffsetBuffer,FRDGHairStrandsCullingData & CullingData,const FRDGBufferSRVRef & PositionBuffer,const FRDGBufferSRVRef & TangentBuffer,const FRDGBufferUAVRef & OutPositionBuffer,const FRDGBufferUAVRef & OutIndexBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651638)

<a id="sym-653371"></a>

## AddBuildStrandsAccelerationStructurePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 212 · prototype

```
void AddBuildStrandsAccelerationStructurePass(FRDGBuilder & GraphBuilder,FHairGroupInstance * Instance,uint32 ProceduralSplits,bool bNeedUpdate,FRDGBufferRef Raytracing_PositionBuffer,FRDGBufferRef Raytracing_IndexBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651648)

<a id="sym-653372"></a>

## AddBuildHairCardAccelerationStructurePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 220 · prototype

```
void AddBuildHairCardAccelerationStructurePass(FRDGBuilder & GraphBuilder,FHairGroupInstance * Instance,int32 HairLODIndex,bool bNeedUpdate)
```

[Разбор связанной реализации](symbols-0652.md#sym-651650)

<a id="sym-653373"></a>

## AddBuildHairMeshAccelerationStructurePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 226 · prototype

```
void AddBuildHairMeshAccelerationStructurePass(FRDGBuilder & GraphBuilder,FHairGroupInstance * Instance,int32 HairLODIndex,bool bNeedUpdate)
```

[Разбор связанной реализации](symbols-0652.md#sym-651652)

<a id="sym-653374"></a>

## AddHairCardsDeformationPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsInterpolation.h, строка 233 · prototype

```
void AddHairCardsDeformationPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const ERHIFeatureLevel::Type FeatureLevel,const FShaderPrintData * ShaderPrintData,FHairGroupInstance * Instance,const int32 HairLODIndex,const int32 MeshLODIndex,ERHIPipeline CardPositionExternalAccessPipeline)
```

[Разбор связанной реализации](symbols-0652.md#sym-651624)

<a id="sym-653375"></a>

## GetHairStrandsMaxSectionCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 23 · prototype

```
uint32 GetHairStrandsMaxSectionCount()
```

[Разбор связанной реализации](symbols-0652.md#sym-651659)

Комментарий исходника

```
Return the max number of section/triangle a skeletal mesh can have. After this count, binding will be disabled
```

<a id="sym-653376"></a>

## GetHairStrandsMaxTriangleCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 24 · prototype

```
uint32 GetHairStrandsMaxTriangleCount()
```

[Разбор связанной реализации](symbols-0652.md#sym-651660)

<a id="sym-653377"></a>

## AddHairStrandUpdateMeshTrianglesPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 27 · prototype

```
void AddHairStrandUpdateMeshTrianglesPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const int32 MeshLODIndex,const FCachedGeometry & MeshLODData,FHairStrandsRestRootResource * RestResources,FHairStrandsDeformedRootResource * DeformedResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651675)

Комментарий исходника

```
Update the triangles information on which hair stands have been projected
```

<a id="sym-653378"></a>

## AddHairStrandInitMeshSamplesPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 36 · prototype

```
void AddHairStrandInitMeshSamplesPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const int32 MeshLODIndex,const FCachedGeometry & MeshLODData,FHairStrandsRestRootResource * RestResources,FHairStrandsDeformedRootResource * DeformedResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651688)

Комментарий исходника

```
Init the samples information to be used for interpolation
```

<a id="sym-653379"></a>

## AddHairStrandUpdateMeshSamplesPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 45 · prototype

```
void AddHairStrandUpdateMeshSamplesPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const int32 MeshLODIndex,const FCachedGeometry & MeshLODData,FHairStrandsRestRootResource * RestResources,FHairStrandsDeformedRootResource * DeformedResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651693)

Комментарий исходника

```
Update the samples information to be used for interpolation
```

<a id="sym-653380"></a>

## GenerateFolliculeMask

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 53 · prototype

```
void GenerateFolliculeMask(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const EPixelFormat Format,const FIntPoint Resolution,const uint32 MipCount,const uint32 KernelSizeInPixels,const uint32 Channel,const int32 LODIndex,FHairStrandsRestRootResource * RestResources,FRDGTextureRef & OutTexture)
```

[Разбор связанной реализации](symbols-0652.md#sym-651706)

<a id="sym-653381"></a>

## GenerateFolliculeMask

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 65 · prototype

```
void GenerateFolliculeMask(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const EPixelFormat Format,const FIntPoint Resolution,const uint32 MipCount,const uint32 KernelSizeInPixels,const uint32 Channel,const TArray<FRDGBufferRef> & RootUVBuffers,FRDGTextureRef & OutTexture)
```

[Разбор связанной реализации](symbols-0652.md#sym-651707)

<a id="sym-653382"></a>

## AddComputeMipsPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 76 · prototype

```
void AddComputeMipsPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,FRDGTextureRef & OutTexture)
```

[Разбор связанной реализации](symbols-0652.md#sym-651712)

<a id="sym-653383"></a>

## AddSkinUpdatePass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 92 · prototype

```
void AddSkinUpdatePass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,FSkeletalMeshLODRenderData & RenderData,const TArray<FSkinUpdateSection> & Sections,FRDGBufferRef OutDeformedPositionBuffer,FRDGBufferRef OutPrevDeformedPositionBuffer,FRDGBufferRef OutTangentBuffer)
```

[Разбор связанной реализации](symbols-0652.md#sym-651666)

<a id="sym-653384"></a>

## AddHairMeshesRBFInterpolationPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 101 · prototype

```
void AddHairMeshesRBFInterpolationPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const int32 MeshLODIndex,FHairMeshesRestResource * RestResources,FHairMeshesDeformedResource * DeformedResources,FHairStrandsRestRootResource * RestRootResources,FHairStrandsDeformedRootResource * DeformedRootResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651681)

<a id="sym-653385"></a>

## AddHairCardsRBFInterpolationPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 110 · prototype

```
void AddHairCardsRBFInterpolationPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const int32 MeshLODIndex,FHairCardsRestResource * RestResources,FHairCardsDeformedResource * DeformedResources,FHairStrandsRestRootResource * RestRootResources,FHairStrandsDeformedRootResource * DeformedRootResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651682)

<a id="sym-653386"></a>

## AddHairStrandUpdatePositionOffsetPass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsMeshProjection.h, строка 126 · prototype

```
void AddHairStrandUpdatePositionOffsetPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,EHairPositionUpdateType UpdateType,const int32 InstanceRegisteredIndex,const int32 HairLODIndex,const int32 MeshLODIndex,FHairStrandsDeformedRootResource * DeformedRootResources,FHairStrandsDeformedResource * DeformedResources)
```

[Разбор связанной реализации](symbols-0652.md#sym-651718)

<a id="sym-653387"></a>

## THairStrandsVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 29 · prototype

```
THairStrandsVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(THairStrandsVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-653388"></a>

## THairStrandsVertexFactory::THairStrandsVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 37 · function

```
THairStrandsVertexFactory::THairStrandsVertexFactory(FHairGroupInstance * Instance,ERHIFeatureLevel::Type InFeatureLevel,const char * InDebugName)
```

AST · строки 37–42

```
38 Инициализирует — : FVertexFactory(InFeatureLevel) , DebugName(InDebugName)
41 Записывает в Data.Instance значение Instance
```

<a id="sym-653389"></a>

## THairStrandsVertexFactory::ShouldCompilePermutation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 47 · prototype

```
UE_API bool THairStrandsVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0652.md#sym-651733)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-653390"></a>

## THairStrandsVertexFactory::ModifyCompilationEnvironment

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 48 · prototype

```
UE_API void THairStrandsVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0652.md#sym-651734)

<a id="sym-653391"></a>

## THairStrandsVertexFactory::ValidateCompiledResult

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 49 · prototype

```
UE_API void THairStrandsVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0652.md#sym-651735)

<a id="sym-653392"></a>

## THairStrandsVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 50 · prototype

```
UE_API void THairStrandsVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0652.md#sym-651740)

<a id="sym-653393"></a>

## THairStrandsVertexFactory::GetPrimitiveIdMode

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 53 · prototype

```
UE_API EPrimitiveIdMode THairStrandsVertexFactory::GetPrimitiveIdMode(ERHIFeatureLevel::Type In) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651741)

Комментарий исходника

```
Return the primitive id supported by the VF
```

<a id="sym-653394"></a>

## THairStrandsVertexFactory::SetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 58 · prototype

```
UE_API void THairStrandsVertexFactory::SetData(const FDataType & InData)
```

[Разбор связанной реализации](symbols-0652.md#sym-651736)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-653395"></a>

## THairStrandsVertexFactory::Copy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 64 · prototype

```
UE_API void THairStrandsVertexFactory::Copy(const THairStrandsVertexFactory & Other)
```

[Разбор связанной реализации](symbols-0652.md#sym-651737)

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-653396"></a>

## THairStrandsVertexFactory::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 67 · prototype

```
UE_API void THairStrandsVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651750)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-653397"></a>

## THairStrandsVertexFactory::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 68 · prototype

```
UE_API void THairStrandsVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0652.md#sym-651751)

<a id="sym-653398"></a>

## THairStrandsVertexFactory::InitResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 69 · prototype

```
UE_API void THairStrandsVertexFactory::InitResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651739)

<a id="sym-653399"></a>

## THairStrandsVertexFactory::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 71 · function

```
const FDataType & THairStrandsVertexFactory::GetData() const
```

Границы Ctags · строки 71–71

```
71 Возвращает Data
```

<a id="sym-653400"></a>

## THairStrandsVertexFactory::FDebugName::FDebugName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/HairStrandsVertexFactory.h, строка 78 · function

```
THairStrandsVertexFactory::FDebugName::FDebugName(const char * InDebugName)
```

Границы Ctags · строки 78–82

```
82 Пустое тело функции.
```

<a id="sym-653401"></a>

## FMovieSceneGroomCacheParams::FMovieSceneGroomCacheParams

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 15 · prototype

```
UE_API FMovieSceneGroomCacheParams::FMovieSceneGroomCacheParams()
```

[Разбор связанной реализации](symbols-0652.md#sym-651752)

<a id="sym-653402"></a>

## FMovieSceneGroomCacheParams::GetSequenceLength

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 18 · prototype

```
UE_API float FMovieSceneGroomCacheParams::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651762)

Комментарий исходника

```
Gets the animation sequence length, not modified by play rate
```

<a id="sym-653403"></a>

## UMovieSceneGroomCacheSection::MapTimeToAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 59 · prototype

```
float UMovieSceneGroomCacheSection::MapTimeToAnimation(float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651759)

Комментарий исходника

```
Get Frame Time as Animation Time
```

<a id="sym-653404"></a>

## UMovieSceneGroomCacheSection::GetAutoSizeRange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 63 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneGroomCacheSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651755)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-653405"></a>

## UMovieSceneGroomCacheSection::TrimSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 64 · prototype

```
void UMovieSceneGroomCacheSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0652.md#sym-651756)

<a id="sym-653406"></a>

## UMovieSceneGroomCacheSection::SplitSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 65 · prototype

```
UMovieSceneSection * UMovieSceneGroomCacheSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0652.md#sym-651757)

<a id="sym-653407"></a>

## UMovieSceneGroomCacheSection::GetSnapTimes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 66 · prototype

```
void UMovieSceneGroomCacheSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651758)

<a id="sym-653408"></a>

## UMovieSceneGroomCacheSection::GetOffsetTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 67 · prototype

```
TOptional<FFrameTime> UMovieSceneGroomCacheSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651754)

<a id="sym-653409"></a>

## UMovieSceneGroomCacheSection::PreEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 73 · prototype

```
void UMovieSceneGroomCacheSection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0652.md#sym-651760)

<a id="sym-653410"></a>

## UMovieSceneGroomCacheSection::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheSection.h, строка 74 · prototype

```
void UMovieSceneGroomCacheSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0652.md#sym-651761)

<a id="sym-653411"></a>

## UMovieSceneGroomCacheTrack::AddNewAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 22 · prototype

```
UMovieSceneSection * UMovieSceneGroomCacheTrack::AddNewAnimation(FFrameNumber KeyTime,class UGroomComponent * GroomComp)
```

[Разбор связанной реализации](symbols-0652.md#sym-651781)

Комментарий исходника

```
Adds a new animation to this track
```

<a id="sym-653412"></a>

## UMovieSceneGroomCacheTrack::GetAnimSectionsAtTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 25 · prototype

```
TArray<UMovieSceneSection * > UMovieSceneGroomCacheTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0652.md#sym-651782)

Комментарий исходника

```
Gets the animation sections at a certain time
```

<a id="sym-653413"></a>

## UMovieSceneGroomCacheTrack::RemoveAllAnimationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 30 · prototype

```
void UMovieSceneGroomCacheTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0652.md#sym-651787)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-653414"></a>

## UMovieSceneGroomCacheTrack::HasSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 31 · prototype

```
bool UMovieSceneGroomCacheTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651788)

<a id="sym-653415"></a>

## UMovieSceneGroomCacheTrack::AddSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 32 · prototype

```
void UMovieSceneGroomCacheTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0652.md#sym-651789)

<a id="sym-653416"></a>

## UMovieSceneGroomCacheTrack::RemoveSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 33 · prototype

```
void UMovieSceneGroomCacheTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0652.md#sym-651790)

<a id="sym-653417"></a>

## UMovieSceneGroomCacheTrack::RemoveSectionAt

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 34 · prototype

```
void UMovieSceneGroomCacheTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651791)

<a id="sym-653418"></a>

## UMovieSceneGroomCacheTrack::IsEmpty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 35 · prototype

```
bool UMovieSceneGroomCacheTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651792)

<a id="sym-653419"></a>

## UMovieSceneGroomCacheTrack::GetAllSections

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 36 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneGroomCacheTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651784)

<a id="sym-653420"></a>

## UMovieSceneGroomCacheTrack::SupportsType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 37 · prototype

```
bool UMovieSceneGroomCacheTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651785)

<a id="sym-653421"></a>

## UMovieSceneGroomCacheTrack::CreateNewSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 38 · prototype

```
UMovieSceneSection * UMovieSceneGroomCacheTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0652.md#sym-651786)

<a id="sym-653422"></a>

## UMovieSceneGroomCacheTrack::CreateTemplateForSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 41 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneGroomCacheTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651783)

Комментарий исходника

```
~IMovieSceneTrackTemplateProducer interface
```

<a id="sym-653423"></a>

## UMovieSceneGroomCacheTrack::GetDefaultDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/MovieSceneGroomCacheTrack.h, строка 44 · prototype

```
FText UMovieSceneGroomCacheTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651793)

<a id="sym-653424"></a>

## UsesNanite

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 27 · prototype

```
bool UsesNanite(const UGroomComponent * In)
```

[Разбор связанной реализации](symbols-0652.md#sym-651879)

<a id="sym-653425"></a>

## GetHairGroupInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 28 · prototype

```
FHairGroupInstance * GetHairGroupInstance(UGroomComponent * In,int32 InGroupIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-653426"></a>

## FNDIHairStrandsBuffer::Initialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 34 · prototype

```
void FNDIHairStrandsBuffer::Initialize(const FNDIHairStrandsInfo & In,const TStaticArray<float,32* NumScales> & InParamsScale)
```

[Разбор связанной реализации](symbols-0652.md#sym-651887)

Комментарий исходника

```
Set the asset that will be used to affect the buffer
```

<a id="sym-653427"></a>

## FNDIHairStrandsBuffer::Transfer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 39 · prototype

```
void FNDIHairStrandsBuffer::Transfer(FRDGBuilder & GraphBuilder,const TStaticArray<float,32* NumScales> & InParamsScale)
```

[Разбор связанной реализации](symbols-0652.md#sym-651888)

Комментарий исходника

```
Transfer CPU datas to GPU
```

<a id="sym-653428"></a>

## FNDIHairStrandsBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 42 · prototype

```
void FNDIHairStrandsBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651889)

Комментарий исходника

```
Init the buffer
```

<a id="sym-653429"></a>

## FNDIHairStrandsBuffer::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 45 · prototype

```
void FNDIHairStrandsBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0652.md#sym-651890)

Комментарий исходника

```
Release the buffer
```

<a id="sym-653430"></a>

## FNDIHairStrandsBuffer::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 48 · function

```
FString FNDIHairStrandsBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FNDIHairStrandsBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("FNDIHairStrandsBuffer")
```

<a id="sym-653431"></a>

## FNDIHairStrandsData::FNDIHairStrandsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 84 · function

```
FNDIHairStrandsData::FNDIHairStrandsData()
```

Передаёт управление ResetDatas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ResetDatas()
```

<a id="sym-653432"></a>

## FNDIHairStrandsData::Init

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 89 · prototype

```
bool FNDIHairStrandsData::Init(class UNiagaraDataInterfaceHairStrands * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651895)

Комментарий исходника

```
Initialize the buffers
```

<a id="sym-653433"></a>

## FNDIHairStrandsData::Release

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 92 · prototype

```
void FNDIHairStrandsData::Release()
```

[Разбор связанной реализации](symbols-0652.md#sym-651892)

Комментарий исходника

```
Release the buffers
```

<a id="sym-653434"></a>

## FNDIHairStrandsData::Update

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 95 · prototype

```
void FNDIHairStrandsData::Update(UNiagaraDataInterfaceHairStrands * Interface,const FNDIHairStrandsInfo & InData,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0652.md#sym-651894)

Комментарий исходника

```
Update the buffers
```

<a id="sym-653435"></a>

## FNDIHairStrandsData::ResetDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 100 · function

```
void FNDIHairStrandsData::ResetDatas()
```

AST · строки 100–165

```
102 Вызывает WorldTransform.SetIdentity()
103 Вызывает BoneTransform.SetIdentity()
104 Записывает в BoneLinearVelocity значение FVector3f::Zero()
105 Записывает в BoneAngularVelocity значение FVector3f::Zero()
107 Записывает в BoneLinearAcceleration значение FVector3f::Zero()
108 Записывает в BoneAngularAcceleration значение FVector3f::Zero()
110 Вызывает PreviousBoneTransform.SetIdentity()
111 Записывает в PreviousBoneLinearVelocity значение FVector3f::Zero()
112 Записывает в PreviousBoneAngularVelocity значение FVector3f::Zero()
114 Записывает в GlobalInterpolation значение false
115 Записывает в bSkinningTransfer значение false
116 Записывает в HairGroupInstSource значение nullptr
117 Записывает в HairGroupInstance значение nullptr
118 Записывает в HairGroupIndex значение -1
120 Записывает в ForceReset значение true
122 Записывает в NumStrands значение 0
123 Записывает в StrandsSize значение 0
125 Записывает в SubSteps значение 5
126 Записывает в IterationCount значение 20
128 Записывает в GravityVector значение FVector(0.0, 0.0, -981.0)
129 Записывает в GravityPreloading значение 0.0
130 Записывает в AirDrag значение 0.1f
131 Записывает в AirVelocity значение FVector(0, 0, 0)
133 Записывает в SolveBend значение true
134 Записывает в ProjectBend значение false
135 Записывает в BendDamping значение 0.01f
136 Записывает в BendStiffness значение 0.01f
138 Записывает в SolveStretch значение true
139 Записывает в ProjectStretch значение false
140 Записывает в StretchDamping значение 0.01f
141 Записывает в StretchStiffness значение 1.0f
143 Записывает в SolveCollision значение true
144 Записывает в ProjectCollision значение true
145 Записывает в KineticFriction значение 0.1f
146 Записывает в StaticFriction значение 0.1f
147 Записывает в StrandsViscosity значение 1.0f
148 Записывает в GridDimension значение FIntVector(30,30,30)
149 Записывает в CollisionRadius значение 1.0f
151 Записывает в StrandsDensity значение 1.0f
152 Записывает в StrandsSmoothing значение 0.1f
153 Записывает в StrandsThickness значение 0.01f
155 Записывает в TickingGroup значение NiagaraFirstTickGroup
157 Цикл — for (int32 i = 0; i < 32 * NumScales; ++i)
159   Записывает в ParamsScale[i] значение 1.0
161 Записывает в SkeletalMeshes значение 0
162 Записывает в LocalSimulation значение false
163 Записывает в TimeDilation значение 1.0f
164 Записывает в bUsesNanite значение false
```

<a id="sym-653436"></a>

## FNDIHairStrandsData::CopyDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 167 · function

```
void FNDIHairStrandsData::CopyDatas(const FNDIHairStrandsData * OtherDatas)
```

AST · строки 167–246

```
169 Если (OtherDatas != nullptr)
171   Записывает в HairStrandsBuffer значение OtherDatas->HairStrandsBuffer
173   Записывает в WorldTransform значение OtherDatas->WorldTransform
174   Записывает в BoneTransform значение OtherDatas->BoneTransform
175   Записывает в BoneLinearVelocity значение OtherDatas->BoneLinearVelocity
176   Записывает в BoneAngularVelocity значение OtherDatas->BoneAngularVelocity
178   Записывает в BoneLinearAcceleration значение OtherDatas->BoneLinearAcceleration
179   Записывает в BoneAngularAcceleration значение OtherDatas->BoneAngularAcceleration
181   Записывает в PreviousBoneTransform значение OtherDatas->PreviousBoneTransform
182   Записывает в PreviousBoneLinearVelocity значение OtherDatas->PreviousBoneLinearVelocity
183   Записывает в PreviousBoneAngularVelocity значение OtherDatas->PreviousBoneAngularVelocity
185   Записывает в GlobalInterpolation значение OtherDatas->GlobalInterpolation
186   Записывает в bSkinningTransfer значение OtherDatas->bSkinningTransfer
187   Записывает в BindingType значение OtherDatas->BindingType
188   Записывает в HairGroupInstSource значение OtherDatas->HairGroupInstSource
189   Записывает в HairGroupInstance значение nullptr
190   Записывает в HairGroupIndex значение OtherDatas->HairGroupIndex
192   Записывает в bUsesNanite значение false
193   Если (HairGroupInstSource != nullptr)
195     Записывает в bUsesNanite значение UsesNanite(HairGroupInstSource.Get())
196     Если (!bUsesNanite)
198       Записывает в HairGroupInstance значение GetHairGroupInstance(HairGroupInstSource.Get(), HairGroupIndex)
203   Записывает в ForceReset значение OtherDatas->ForceReset
205   Записывает в NumStrands значение OtherDatas->NumStrands
206   Записывает в StrandsSize значение OtherDatas->StrandsSize
208   Записывает в SubSteps значение OtherDatas->SubSteps
209   Записывает в IterationCount значение OtherDatas->IterationCount
211   Записывает в GravityVector значение OtherDatas->GravityVector
212   Записывает в GravityPreloading значение OtherDatas->GravityPreloading
213   Записывает в AirDrag значение OtherDatas->AirDrag
214   Записывает в AirVelocity значение OtherDatas->AirVelocity
216   Записывает в SolveBend значение OtherDatas->SolveBend
217   Записывает в ProjectBend значение OtherDatas->ProjectBend
218   Записывает в BendDamping значение OtherDatas->BendDamping
219   Записывает в BendStiffness значение OtherDatas->BendStiffness
221   Записывает в SolveStretch значение OtherDatas->SolveStretch
222   Записывает в ProjectStretch значение OtherDatas->ProjectStretch
223   Записывает в StretchDamping значение OtherDatas->StretchDamping
224   Записывает в StretchStiffness значение OtherDatas->StretchStiffness
226   Записывает в SolveCollision значение OtherDatas->SolveCollision
227   Записывает в ProjectCollision значение OtherDatas->ProjectCollision
228   Записывает в StaticFriction значение OtherDatas->StaticFriction
229   Записывает в KineticFriction значение OtherDatas->KineticFriction
230   Записывает в StrandsViscosity значение OtherDatas->StrandsViscosity
231   Записывает в GridDimension значение OtherDatas->GridDimension
232   Записывает в CollisionRadius значение OtherDatas->CollisionRadius
234   Записывает в StrandsDensity значение OtherDatas->StrandsDensity
235   Записывает в StrandsSmoothing значение OtherDatas->StrandsSmoothing
236   Записывает в StrandsThickness значение OtherDatas->StrandsThickness
238   Записывает в ParamsScale значение OtherDatas->ParamsScale
240   Записывает в SkeletalMeshes значение OtherDatas->SkeletalMeshes
242   Записывает в TickingGroup значение OtherDatas->TickingGroup
243   Записывает в LocalSimulation значение OtherDatas->LocalSimulation
244   Записывает в TimeDilation значение OtherDatas->TimeDilation
```

<a id="sym-653437"></a>

## UNiagaraDataInterfaceHairStrands::PostInitProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 415 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::PostInitProperties()
```

[Разбор связанной реализации](symbols-0652.md#sym-651921)

Комментарий исходника

```
UObject Interface
```

<a id="sym-653438"></a>

## UNiagaraDataInterfaceHairStrands::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 418 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0653.md#sym-652006)

Комментарий исходника

```
Begin UNiagaraDataInterface Interface
```

<a id="sym-653439"></a>

## UNiagaraDataInterfaceHairStrands::CanExecuteOnTarget

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 419 · function

```
bool UNiagaraDataInterfaceHairStrands::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 419–419

```
419 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-653440"></a>

## UNiagaraDataInterfaceHairStrands::InitPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 420 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651905)

<a id="sym-653441"></a>

## UNiagaraDataInterfaceHairStrands::DestroyPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 421 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651906)

<a id="sym-653442"></a>

## UNiagaraDataInterfaceHairStrands::PerInstanceTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 422 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0652.md#sym-651908)

<a id="sym-653443"></a>

## UNiagaraDataInterfaceHairStrands::PerInstanceDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 423 · function

```
int32 UNiagaraDataInterfaceHairStrands::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIHairStrandsData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает sizeof(FNDIHairStrandsData)
```

<a id="sym-653444"></a>

## UNiagaraDataInterfaceHairStrands::Equals

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 424 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651920)

<a id="sym-653445"></a>

## UNiagaraDataInterfaceHairStrands::HasPreSimulateTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 425 · function

```
bool UNiagaraDataInterfaceHairStrands::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 425–425

```
425 Возвращает true
```

<a id="sym-653446"></a>

## UNiagaraDataInterfaceHairStrands::HasTickGroupPrereqs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 426 · function

```
bool UNiagaraDataInterfaceHairStrands::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 426–426

```
426 Возвращает true
```

<a id="sym-653447"></a>

## UNiagaraDataInterfaceHairStrands::CalculateTickGroup

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 427 · prototype

```
UE_API ETickingGroup UNiagaraDataInterfaceHairStrands::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651904)

<a id="sym-653448"></a>

## UNiagaraDataInterfaceHairStrands::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 431 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652092)

<a id="sym-653449"></a>

## UNiagaraDataInterfaceHairStrands::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 432 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652094)

<a id="sym-653450"></a>

## UNiagaraDataInterfaceHairStrands::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 433 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652091)

<a id="sym-653451"></a>

## UNiagaraDataInterfaceHairStrands::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 434 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652093)

<a id="sym-653452"></a>

## UNiagaraDataInterfaceHairStrands::BuildShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 436 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652095)

<a id="sym-653453"></a>

## UNiagaraDataInterfaceHairStrands::SetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 437 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652096)

<a id="sym-653454"></a>

## UNiagaraDataInterfaceHairStrands::ProvidePerInstanceDataForRenderThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 439 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652097)

<a id="sym-653455"></a>

## UNiagaraDataInterfaceHairStrands::SimCachePostReadFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 443 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SimCachePostReadFrame(void * OptionalPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651916)

Комментарий исходника

```
Begin INiagaraSimCacheCustomStorageInterface Interface
```

<a id="sym-653456"></a>

## UNiagaraDataInterfaceHairStrands::GetSimCacheRendererAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 444 · prototype

```
UE_API TArray<FNiagaraVariableBase> UNiagaraDataInterfaceHairStrands::GetSimCacheRendererAttributes(const UObject * UsageContext) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651918)

<a id="sym-653457"></a>

## UNiagaraDataInterfaceHairStrands::ExtractSourceComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 448 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ExtractSourceComponent(FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651902)

Комментарий исходника

```
Update the source component
```

<a id="sym-653458"></a>

## UNiagaraDataInterfaceHairStrands::IsComponentValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 451 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::IsComponentValid() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651901)

Комментарий исходника

```
Check if the component is Valid
```

<a id="sym-653459"></a>

## UNiagaraDataInterfaceHairStrands::ExtractDatasAndResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 454 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ExtractDatasAndResources(FNiagaraSystemInstance * SystemInstance,FNDIHairStrandsInfo & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651903)

Комментарий исходника

```
Extract datas and resources
```

<a id="sym-653460"></a>

## UNiagaraDataInterfaceHairStrands::GetNumStrands

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 459 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetNumStrands(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652008)

Комментарий исходника

```
Get the number of strands
```

<a id="sym-653461"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 462 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStrandSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652009)

Комментарий исходника

```
Get the groom asset datas
```

<a id="sym-653462"></a>

## UNiagaraDataInterfaceHairStrands::GetSubSteps

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 464 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetSubSteps(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652010)

<a id="sym-653463"></a>

## UNiagaraDataInterfaceHairStrands::GetIterationCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 466 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetIterationCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652011)

<a id="sym-653464"></a>

## UNiagaraDataInterfaceHairStrands::GetGravityVector

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 468 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetGravityVector(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652012)

<a id="sym-653465"></a>

## UNiagaraDataInterfaceHairStrands::GetGravityPreloading

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 470 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetGravityPreloading(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652013)

<a id="sym-653466"></a>

## UNiagaraDataInterfaceHairStrands::GetAirDrag

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 472 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetAirDrag(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652014)

<a id="sym-653467"></a>

## UNiagaraDataInterfaceHairStrands::GetAirVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 474 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetAirVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652015)

<a id="sym-653468"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveBend

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 476 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetSolveBend(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652016)

<a id="sym-653469"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectBend

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 478 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetProjectBend(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652017)

<a id="sym-653470"></a>

## UNiagaraDataInterfaceHairStrands::GetBendDamping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 480 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetBendDamping(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652018)

<a id="sym-653471"></a>

## UNiagaraDataInterfaceHairStrands::GetBendStiffness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 482 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetBendStiffness(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652019)

<a id="sym-653472"></a>

## UNiagaraDataInterfaceHairStrands::GetBendScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 484 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetBendScale(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652020)

<a id="sym-653473"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveStretch

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 486 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetSolveStretch(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652021)

<a id="sym-653474"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectStretch

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 488 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetProjectStretch(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652022)

<a id="sym-653475"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchDamping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 490 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStretchDamping(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652023)

<a id="sym-653476"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchStiffness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 492 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStretchStiffness(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652024)

<a id="sym-653477"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 494 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStretchScale(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652025)

<a id="sym-653478"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveCollision

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 496 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetSolveCollision(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652026)

<a id="sym-653479"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectCollision

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 498 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetProjectCollision(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652027)

<a id="sym-653480"></a>

## UNiagaraDataInterfaceHairStrands::GetStaticFriction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 500 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStaticFriction(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652028)

<a id="sym-653481"></a>

## UNiagaraDataInterfaceHairStrands::GetKineticFriction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 502 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetKineticFriction(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652029)

<a id="sym-653482"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsViscosity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 504 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStrandsViscosity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652030)

<a id="sym-653483"></a>

## UNiagaraDataInterfaceHairStrands::GetGridDimension

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 506 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetGridDimension(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652031)

<a id="sym-653484"></a>

## UNiagaraDataInterfaceHairStrands::GetCollisionRadius

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 508 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetCollisionRadius(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652032)

<a id="sym-653485"></a>

## UNiagaraDataInterfaceHairStrands::GetRadiusScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 510 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetRadiusScale(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652033)

<a id="sym-653486"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsSmoothing

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 512 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStrandsSmoothing(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652034)

<a id="sym-653487"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsDensity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 514 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStrandsDensity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652035)

<a id="sym-653488"></a>

## UNiagaraDataInterfaceHairStrands::GetTimeDilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 516 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetTimeDilation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652036)

<a id="sym-653489"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsThickness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 518 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetStrandsThickness(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652037)

<a id="sym-653490"></a>

## UNiagaraDataInterfaceHairStrands::GetThicknessScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 520 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetThicknessScale(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652038)

<a id="sym-653491"></a>

## UNiagaraDataInterfaceHairStrands::GetWorldTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 523 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetWorldTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652039)

Комментарий исходника

```
Get the world transform
```

<a id="sym-653492"></a>

## UNiagaraDataInterfaceHairStrands::GetWorldInverse

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 526 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetWorldInverse(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652040)

Комментарий исходника

```
Get the world inverse
```

<a id="sym-653493"></a>

## UNiagaraDataInterfaceHairStrands::GetPointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 529 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetPointPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652044)

Комментарий исходника

```
Get the strand vertex position in world space
```

<a id="sym-653494"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 532 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeNodePosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652045)

Комментарий исходника

```
Get the strand node position in world space
```

<a id="sym-653495"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 535 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652046)

Комментарий исходника

```
Get the strand node orientation in world space
```

<a id="sym-653496"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeMass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 538 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeNodeMass(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652047)

Комментарий исходника

```
Get the strand node mass
```

<a id="sym-653497"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeInertia

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 541 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeNodeInertia(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652048)

Комментарий исходника

```
Get the strand node inertia
```

<a id="sym-653498"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeLength

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 544 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeEdgeLength(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652049)

Комментарий исходника

```
Compute the edge length (diff between 2 nodes positions)
```

<a id="sym-653499"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeRotation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 547 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeEdgeRotation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652050)

Комментарий исходника

```
Compute the edge orientation (diff between 2 nodes orientations)
```

<a id="sym-653500"></a>

## UNiagaraDataInterfaceHairStrands::ComputeRestPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 550 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeRestPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652051)

Комментарий исходника

```
Compute the rest local position
```

<a id="sym-653501"></a>

## UNiagaraDataInterfaceHairStrands::ComputeRestOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 553 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeRestOrientation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652052)

Комментарий исходника

```
Compute the rest local orientation
```

<a id="sym-653502"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 556 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::AttachNodePosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652056)

Комментарий исходника

```
Update the root node orientation based on the current transform
```

<a id="sym-653503"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 559 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::AttachNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652058)

Комментарий исходника

```
Update the root node position based on the current transform
```

<a id="sym-653504"></a>

## UNiagaraDataInterfaceHairStrands::UpdatePointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 562 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::UpdatePointPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652054)

Комментарий исходника

```
Report the node displacement onto the points position
```

<a id="sym-653505"></a>

## UNiagaraDataInterfaceHairStrands::ResetPointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 565 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ResetPointPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652055)

Комментарий исходника

```
Reset the point position to be the rest one
```

<a id="sym-653506"></a>

## UNiagaraDataInterfaceHairStrands::AdvectNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 568 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::AdvectNodePosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652061)

Комментарий исходника

```
Add external force to the linear velocity and advect node position
```

<a id="sym-653507"></a>

## UNiagaraDataInterfaceHairStrands::AdvectNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 571 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::AdvectNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652062)

Комментарий исходника

```
Add external torque to the angular velocity and advect node orientation
```

<a id="sym-653508"></a>

## UNiagaraDataInterfaceHairStrands::UpdateLinearVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 574 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::UpdateLinearVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652063)

Комментарий исходника

```
Update the node linear velocity based on the node position difference
```

<a id="sym-653509"></a>

## UNiagaraDataInterfaceHairStrands::UpdateAngularVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 577 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::UpdateAngularVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652064)

Комментарий исходника

```
Update the node angular velocity based on the node orientation difference
```

<a id="sym-653510"></a>

## UNiagaraDataInterfaceHairStrands::GetBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 580 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetBoundingBox(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652041)

Комментарий исходника

```
Get the bounding box center
```

<a id="sym-653511"></a>

## UNiagaraDataInterfaceHairStrands::ResetBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 583 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ResetBoundingBox(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652042)

Комментарий исходника

```
Reset the bounding box extent
```

<a id="sym-653512"></a>

## UNiagaraDataInterfaceHairStrands::BuildBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 586 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::BuildBoundingBox(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652043)

Комментарий исходника

```
Build the groom bounding box
```

<a id="sym-653513"></a>

## UNiagaraDataInterfaceHairStrands::SetupDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 589 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetupDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652065)

Комментарий исходника

```
Setup the distance spring material
```

<a id="sym-653514"></a>

## UNiagaraDataInterfaceHairStrands::SolveDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 592 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652066)

Комментарий исходника

```
Solve the distance spring material
```

<a id="sym-653515"></a>

## UNiagaraDataInterfaceHairStrands::ProjectDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 595 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652067)

Комментарий исходника

```
Project the distance spring material
```

<a id="sym-653516"></a>

## UNiagaraDataInterfaceHairStrands::SetupAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 598 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetupAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652068)

Комментарий исходника

```
Setup the angular spring material
```

<a id="sym-653517"></a>

## UNiagaraDataInterfaceHairStrands::SolveAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 601 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652069)

Комментарий исходника

```
Solve the angular spring material
```

<a id="sym-653518"></a>

## UNiagaraDataInterfaceHairStrands::ProjectAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 604 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652070)

Комментарий исходника

```
Project the angular spring material
```

<a id="sym-653519"></a>

## UNiagaraDataInterfaceHairStrands::SetupStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 607 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetupStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652071)

Комментарий исходника

```
Setup the stretch rod material
```

<a id="sym-653520"></a>

## UNiagaraDataInterfaceHairStrands::SolveStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 610 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652072)

Комментарий исходника

```
Solve the stretch rod material
```

<a id="sym-653521"></a>

## UNiagaraDataInterfaceHairStrands::ProjectStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 613 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652073)

Комментарий исходника

```
Project the stretch rod material
```

<a id="sym-653522"></a>

## UNiagaraDataInterfaceHairStrands::SetupBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 616 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetupBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652074)

Комментарий исходника

```
Setup the bend rod material
```

<a id="sym-653523"></a>

## UNiagaraDataInterfaceHairStrands::SolveBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 619 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652075)

Комментарий исходника

```
Solve the bend rod material
```

<a id="sym-653524"></a>

## UNiagaraDataInterfaceHairStrands::ProjectBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 622 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652076)

Комментарий исходника

```
Project the bend rod material
```

<a id="sym-653525"></a>

## UNiagaraDataInterfaceHairStrands::SolveHardCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 625 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveHardCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652080)

Комментарий исходника

```
Solve the static collision constraint
```

<a id="sym-653526"></a>

## UNiagaraDataInterfaceHairStrands::ProjectHardCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 628 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectHardCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652081)

Комментарий исходника

```
Project the static collision constraint
```

<a id="sym-653527"></a>

## UNiagaraDataInterfaceHairStrands::SolveSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 631 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SolveSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652082)

Комментарий исходника

```
Solve the soft collision constraint
```

<a id="sym-653528"></a>

## UNiagaraDataInterfaceHairStrands::ProjectSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 634 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ProjectSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652083)

Комментарий исходника

```
Project the soft collision constraint
```

<a id="sym-653529"></a>

## UNiagaraDataInterfaceHairStrands::SetupSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 637 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::SetupSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652084)

Комментарий исходника

```
Setup the soft collision constraint
```

<a id="sym-653530"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeDirection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 640 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeEdgeDirection(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652077)

Комментарий исходника

```
Compute the rest direction
```

<a id="sym-653531"></a>

## UNiagaraDataInterfaceHairStrands::UpdateMaterialFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 643 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::UpdateMaterialFrame(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652078)

Комментарий исходника

```
Update the strands material frame
```

<a id="sym-653532"></a>

## UNiagaraDataInterfaceHairStrands::ComputeMaterialFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 646 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeMaterialFrame(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652079)

Комментарий исходника

```
Compute the strands material frame
```

<a id="sym-653533"></a>

## UNiagaraDataInterfaceHairStrands::ComputeAirDragForce

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 649 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeAirDragForce(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652085)

Комментарий исходника

```
Compute the air drag force
```

<a id="sym-653534"></a>

## UNiagaraDataInterfaceHairStrands::ComputeLocalState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 652 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::ComputeLocalState(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652053)

Комментарий исходника

```
Get the rest position and orientation relative to the transform or to the skin cache
```

<a id="sym-653535"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodeState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 655 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::AttachNodeState(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652059)

Комментарий исходника

```
Attach the node position and orientation to the transform or to the skin cache
```

<a id="sym-653536"></a>

## UNiagaraDataInterfaceHairStrands::UpdateNodeState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 658 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::UpdateNodeState(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652060)

Комментарий исходника

```
Update the node position and orientation based on rbf transfer
```

<a id="sym-653537"></a>

## UNiagaraDataInterfaceHairStrands::NeedSimulationReset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 661 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::NeedSimulationReset(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652086)

Комментарий исходника

```
Check if we need or not a simulation reset
```

<a id="sym-653538"></a>

## UNiagaraDataInterfaceHairStrands::HasGlobalInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 664 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::HasGlobalInterpolation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652089)

Комментарий исходника

```
Check if we have a global interpolation
```

<a id="sym-653539"></a>

## UNiagaraDataInterfaceHairStrands::NeedRestUpdate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 667 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::NeedRestUpdate(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652090)

Комментарий исходника

```
Check if we need a rest pose update
```

<a id="sym-653540"></a>

## UNiagaraDataInterfaceHairStrands::EvalSkinnedPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 670 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::EvalSkinnedPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652057)

Комментарий исходника

```
Eval the skinned position given a rest position
```

<a id="sym-653541"></a>

## UNiagaraDataInterfaceHairStrands::InitGridSamples

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 673 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::InitGridSamples(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652087)

Комментарий исходника

```
Init the samples along the strands that will be used to transfer informations to the grid
```

<a id="sym-653542"></a>

## UNiagaraDataInterfaceHairStrands::GetSampleState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 676 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetSampleState(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652088)

Комментарий исходника

```
Get the sample state given an index
```

<a id="sym-653543"></a>

## UNiagaraDataInterfaceHairStrands::GetFunctionsInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 680 · prototype

```
UE_API void UNiagaraDataInterfaceHairStrands::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-653544"></a>

## UNiagaraDataInterfaceHairStrands::CopyToInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 683 · prototype

```
UE_API bool UNiagaraDataInterfaceHairStrands::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651919)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-653545"></a>

## FNDIHairStrandsProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 690 · function

```
int32 FNDIHairStrandsProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIHairStrandsData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–690

```
690 Возвращает sizeof(FNDIHairStrandsData)
```

<a id="sym-653546"></a>

## FNDIHairStrandsProxy::ConsumePerInstanceDataFromGameThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 693 · prototype

```
void FNDIHairStrandsProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651896)

Комментарий исходника

```
Get the data that will be passed to render
```

<a id="sym-653547"></a>

## FNDIHairStrandsProxy::InitializePerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 696 · prototype

```
void FNDIHairStrandsProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651897)

Комментарий исходника

```
Initialize the Proxy data strands buffer
```

<a id="sym-653548"></a>

## FNDIHairStrandsProxy::DestroyPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 699 · prototype

```
void FNDIHairStrandsProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0652.md#sym-651898)

Комментарий исходника

```
Destroy the proxy data if necessary
```

<a id="sym-653549"></a>

## FNDIHairStrandsProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 702 · prototype

```
void FNDIHairStrandsProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652098)

Комментарий исходника

```
Launch all pre stage functions
```

<a id="sym-653550"></a>

## FNDIHairStrandsProxy::PostSimulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceHairStrands.h, строка 705 · prototype

```
void FNDIHairStrandsProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652099)

Комментарий исходника

```
MGPU buffer copy after simulation
```

<a id="sym-653551"></a>

## UNiagaraDataInterfacePressureGrid::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 22 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0653.md#sym-652112)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-653552"></a>

## UNiagaraDataInterfacePressureGrid::HasPreSimulateTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 23 · function

```
bool UNiagaraDataInterfacePressureGrid::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-653553"></a>

## UNiagaraDataInterfacePressureGrid::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 27 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652125)

<a id="sym-653554"></a>

## UNiagaraDataInterfacePressureGrid::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 28 · prototype

```
UE_API bool UNiagaraDataInterfacePressureGrid::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652122)

<a id="sym-653555"></a>

## UNiagaraDataInterfacePressureGrid::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 29 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652123)

<a id="sym-653556"></a>

## UNiagaraDataInterfacePressureGrid::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 30 · prototype

```
UE_API bool UNiagaraDataInterfacePressureGrid::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652124)

<a id="sym-653557"></a>

## UNiagaraDataInterfacePressureGrid::BuildDistanceField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 34 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::BuildDistanceField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652113)

Комментарий исходника

```
Build the velocity field
```

<a id="sym-653558"></a>

## UNiagaraDataInterfacePressureGrid::SolveGridPressure

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 37 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::SolveGridPressure(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652115)

Комментарий исходника

```
Project the velocity field to be divergence free
```

<a id="sym-653559"></a>

## UNiagaraDataInterfacePressureGrid::ScaleCellFields

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 40 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::ScaleCellFields(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652118)

Комментарий исходника

```
Scale Cell Fields
```

<a id="sym-653560"></a>

## UNiagaraDataInterfacePressureGrid::SetSolidBoundary

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 43 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::SetSolidBoundary(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652117)

Комментарий исходника

```
Set the solid boundary
```

<a id="sym-653561"></a>

## UNiagaraDataInterfacePressureGrid::ComputeBoundaryWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 46 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::ComputeBoundaryWeights(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652116)

Комментарий исходника

```
Compute the solid weights
```

<a id="sym-653562"></a>

## UNiagaraDataInterfacePressureGrid::GetNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 49 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetNodePosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652119)

Комментарий исходника

```
Get Node Position
```

<a id="sym-653563"></a>

## UNiagaraDataInterfacePressureGrid::GetDensityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 52 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetDensityField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652120)

Комментарий исходника

```
Get Density Field
```

<a id="sym-653564"></a>

## UNiagaraDataInterfacePressureGrid::BuildDensityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 55 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::BuildDensityField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652114)

Комментарий исходника

```
Build the Density Field
```

<a id="sym-653565"></a>

## UNiagaraDataInterfacePressureGrid::UpdateDeformationGradient

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 58 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::UpdateDeformationGradient(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652121)

Комментарий исходника

```
Update the deformation gradient
```

<a id="sym-653566"></a>

## UNiagaraDataInterfacePressureGrid::GetFunctionsInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 62 · prototype

```
UE_API void UNiagaraDataInterfacePressureGrid::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652102)

<a id="sym-653567"></a>

## FNDIPressureGridProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfacePressureGrid.h, строка 70 · prototype

```
void FNDIPressureGridProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652129)

Комментарий исходника

```
Launch all pre stage functions
```

<a id="sym-653568"></a>

## FNDIVelocityGridBuffer::Initialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 19 · prototype

```
void FNDIVelocityGridBuffer::Initialize(const FIntVector GridSize,const int32 NumAttributes)
```

[Разбор связанной реализации](symbols-0653.md#sym-652132)

Комментарий исходника

```
Set the grid size
```

<a id="sym-653569"></a>

## FNDIVelocityGridBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 22 · prototype

```
void FNDIVelocityGridBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0653.md#sym-652133)

Комментарий исходника

```
Init the buffer
```

<a id="sym-653570"></a>

## FNDIVelocityGridBuffer::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 25 · prototype

```
void FNDIVelocityGridBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0653.md#sym-652134)

Комментарий исходника

```
Release the buffer
```

<a id="sym-653571"></a>

## FNDIVelocityGridBuffer::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 28 · function

```
FString FNDIVelocityGridBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FNDIVelocityGridBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FNDIVelocityGridBuffer")
```

<a id="sym-653572"></a>

## FNDIVelocityGridData::Swap

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 44 · prototype

```
void FNDIVelocityGridData::Swap()
```

[Разбор связанной реализации](symbols-0653.md#sym-652135)

Комментарий исходника

```
Swap the current and the destination data
```

<a id="sym-653573"></a>

## FNDIVelocityGridData::Init

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 47 · prototype

```
bool FNDIVelocityGridData::Init(const FIntVector & InGridSize,const int32 InNumAttributes,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652140)

Комментарий исходника

```
Initialize the buffers
```

<a id="sym-653574"></a>

## FNDIVelocityGridData::Release

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 50 · prototype

```
void FNDIVelocityGridData::Release()
```

[Разбор связанной реализации](symbols-0653.md#sym-652136)

Комментарий исходника

```
Release the buffers
```

<a id="sym-653575"></a>

## FNDIVelocityGridData::Resize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 53 · prototype

```
void FNDIVelocityGridData::Resize()
```

[Разбор связанной реализации](symbols-0653.md#sym-652139)

Комментарий исходника

```
Resize the buffers
```

<a id="sym-653576"></a>

## UNiagaraDataInterfaceVelocityGrid::PostInitProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 92 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::PostInitProperties()
```

[Разбор связанной реализации](symbols-0653.md#sym-652149)

Комментарий исходника

```
UObject Interface
```

<a id="sym-653577"></a>

## UNiagaraDataInterfaceVelocityGrid::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 95 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0653.md#sym-652156)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-653578"></a>

## UNiagaraDataInterfaceVelocityGrid::CanExecuteOnTarget

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 96 · function

```
bool UNiagaraDataInterfaceVelocityGrid::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 96–96

```
96 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-653579"></a>

## UNiagaraDataInterfaceVelocityGrid::InitPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 97 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652142)

<a id="sym-653580"></a>

## UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 98 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652143)

<a id="sym-653581"></a>

## UNiagaraDataInterfaceVelocityGrid::PerInstanceTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 99 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0653.md#sym-652145)

<a id="sym-653582"></a>

## UNiagaraDataInterfaceVelocityGrid::PerInstanceDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 100 · function

```
int32 UNiagaraDataInterfaceVelocityGrid::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIVelocityGridData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает sizeof(FNDIVelocityGridData)
```

<a id="sym-653583"></a>

## UNiagaraDataInterfaceVelocityGrid::Equals

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 101 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652147)

<a id="sym-653584"></a>

## UNiagaraDataInterfaceVelocityGrid::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 105 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652148)

<a id="sym-653585"></a>

## UNiagaraDataInterfaceVelocityGrid::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 106 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652163)

<a id="sym-653586"></a>

## UNiagaraDataInterfaceVelocityGrid::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 107 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652164)

<a id="sym-653587"></a>

## UNiagaraDataInterfaceVelocityGrid::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 108 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0653.md#sym-652162)

<a id="sym-653588"></a>

## UNiagaraDataInterfaceVelocityGrid::BuildShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 110 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652165)

<a id="sym-653589"></a>

## UNiagaraDataInterfaceVelocityGrid::SetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 111 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652166)

<a id="sym-653590"></a>

## UNiagaraDataInterfaceVelocityGrid::ProvidePerInstanceDataForRenderThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 113 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652167)

<a id="sym-653591"></a>

## UNiagaraDataInterfaceVelocityGrid::BuildVelocityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 116 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::BuildVelocityField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652157)

Комментарий исходника

```
Build the velocity field
```

<a id="sym-653592"></a>

## UNiagaraDataInterfaceVelocityGrid::SampleVelocityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 119 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::SampleVelocityField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652158)

Комментарий исходника

```
Sample the grid
```

<a id="sym-653593"></a>

## UNiagaraDataInterfaceVelocityGrid::ComputeGridSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 122 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::ComputeGridSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652159)

Комментарий исходника

```
Compute the grid Size (Origin and length)
```

<a id="sym-653594"></a>

## UNiagaraDataInterfaceVelocityGrid::UpdateGridTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 125 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::UpdateGridTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652161)

Комментарий исходника

```
Update the grid transform
```

<a id="sym-653595"></a>

## UNiagaraDataInterfaceVelocityGrid::SetGridDimension

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 128 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::SetGridDimension(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652160)

Комментарий исходника

```
Set the grid dimension
```

<a id="sym-653596"></a>

## UNiagaraDataInterfaceVelocityGrid::GetFunctionsInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 132 · prototype

```
UE_API void UNiagaraDataInterfaceVelocityGrid::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652150)

<a id="sym-653597"></a>

## UNiagaraDataInterfaceVelocityGrid::CopyToInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 135 · prototype

```
UE_API bool UNiagaraDataInterfaceVelocityGrid::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0653.md#sym-652146)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-653598"></a>

## FNDIVelocityGridProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 142 · function

```
int32 FNDIVelocityGridProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIVelocityGridData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает sizeof(FNDIVelocityGridData)
```

<a id="sym-653599"></a>

## FNDIVelocityGridProxy::ConsumePerInstanceDataFromGameThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 145 · prototype

```
void FNDIVelocityGridProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0653.md#sym-652168)

Комментарий исходника

```
Get the data that will be passed to render
```

<a id="sym-653600"></a>

## FNDIVelocityGridProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 148 · prototype

```
void FNDIVelocityGridProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652175)

Комментарий исходника

```
Launch all pre stage functions
```

<a id="sym-653601"></a>

## FNDIVelocityGridProxy::PostStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 151 · prototype

```
void FNDIVelocityGridProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652176)

Комментарий исходника

```
Launch all post stage functions
```

<a id="sym-653602"></a>

## FNDIVelocityGridProxy::PostSimulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 154 · prototype

```
void FNDIVelocityGridProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652177)

Комментарий исходника

```
Called at the end of each simulate tick.
```

<a id="sym-653603"></a>

## FNDIVelocityGridProxy::ResetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 157 · prototype

```
void FNDIVelocityGridProxy::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652178)

Комментарий исходника

```
Reset the buffers
```

<a id="sym-653604"></a>

## FNDIVelocityGridProxy::GetDispatchArgs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/Niagara/NiagaraDataInterfaceVelocityGrid.h, строка 160 · prototype

```
void FNDIVelocityGridProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0653.md#sym-652179)

Комментарий исходника

```
Get the dispatch arguments for this instance
```

<a id="sym-653605"></a>

## FAttachGuidesRootsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 10 · function

```
void FAttachGuidesRootsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 10–24

```
12 Если (Out->IsA<FManagedArrayCollection>(&Collection))
14   Вызывает SafeForwardInput(Context, &Collection, &Collection)
16 Иначе
16   Если (Out->IsA<FCollectionAttributeKey>(&KinematicWeightsKey))
18     Объявляет — FCollectionAttributeKey Key;
19     Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
20     Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::KinematicWeightAttributeName.ToString()
22     Вызывает SetValue(Context, Key, &KinematicWeightsKey)
```

<a id="sym-653606"></a>

## FAttachCurveRootsDataflowNode::FAttachCurveRootsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 26 · function

```
FAttachCurveRootsDataflowNode::FAttachCurveRootsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 26–33

```
27 Инициализирует — : FDataflowNode(InParam, InGuid)
29 Вызывает RegisterInputConnection(&Collection)
30 Вызывает RegisterInputConnection(&CurveSelection)
31 Вызывает RegisterOutputConnection(&Collection, &Collection)
32 Вызывает RegisterOutputConnection(&KinematicWeightsKey)
```

<a id="sym-653607"></a>

## FAttachCurveRootsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 35 · function

```
void FAttachCurveRootsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–79

```
37 Если (Out->IsA<FManagedArrayCollection>(&Collection))
39   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
40   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GeometryCollection);
42   Если (CurvesFacade.IsValid())
44     Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection, false);
45     Вызывает SkinningFacade.DefineSchema()
47     Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
49     Объявляет — const FDataflowCurveSelection& DataflowSelection = GetValue<FDataflowCurveSelection>(Context, &CurveSelection);
51     Вызывает ParallelFor(CurvesFacade.GetNumCurves(), [&SkinningFacade, &CurvesFacade, DataflowSelection, bValidSelection](int32 CurveIndex) { int32 PointIndex = (CurveIndex == 0) ? 0 : CurvesFacade.GetCurvePointOffsets()[CurveIndex-1]; if(!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex))) { SkinningFacade.ModifyKinematicWeight(2*PointIndex,1.0f); SkinningFacade.ModifyKinematicWeight(2*PointIndex+1, 1.0f); } PointIndex += 1; if(!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex))) { SkinningFacade.ModifyKinematicWeight(2*PointIndex, 1.0f); SkinningFacade.ModifyKinematicWeight(2*PointIndex+1, 1.0f); } }, EParallelForFlags::None)
69   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
71 Иначе
71   Если (Out->IsA<FCollectionAttributeKey>(&KinematicWeightsKey))
73     Объявляет — FCollectionAttributeKey Key;
74     Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
75     Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::KinematicWeightAttributeName.ToString()
77     Вызывает SetValue(Context, Key, &KinematicWeightsKey)
```

<a id="sym-653608"></a>

## FAttachCurveRootsDataflowNode::Evaluate::__anond187754d0102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 52 · function

```
FAttachCurveRootsDataflowNode::Evaluate::__anond187754d0102(int32 CurveIndex)
```

Лямбда AST · строки 52–66

```
51 Захват лямбды — [&SkinningFacade, &CurvesFacade, DataflowSelection, bValidSelection]
53 Объявляет — int32 PointIndex = (CurveIndex == 0) ? 0 : CurvesFacade.GetCurvePointOffsets()[CurveIndex-1];
54 Если (!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex)))
56   Вызывает SkinningFacade.ModifyKinematicWeight(2*PointIndex,1.0f)
57   Вызывает SkinningFacade.ModifyKinematicWeight(2*PointIndex+1, 1.0f)
60 Обновляет PointIndex операцией += с 1
61 Если (!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex)))
63   Вызывает SkinningFacade.ModifyKinematicWeight(2*PointIndex, 1.0f)
64   Вызывает SkinningFacade.ModifyKinematicWeight(2*PointIndex+1, 1.0f)
```

<a id="sym-653609"></a>

## FBuildCurveWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 81 · function

```
void FBuildCurveWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 81–116

```
83 Если (Out->IsA<FManagedArrayCollection>(&Collection))
85   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
86   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GeometryCollection);
88   Если (CurvesFacade.IsValid())
90     Объявляет — const FCollectionAttributeKey WeightKey = GetValue<FCollectionAttributeKey>(Context, &WeightsAttribute);
91     Объявляет — const FDataflowCurveSelection& DataflowSelection = GetValue<FDataflowCurveSelection>(Context, &CurveSelection);
93     Если (TManagedArray<float>* WeightsValue = GeometryCollection.FindAttribute<float>(FName(WeightKey.Attribute), FName(WeightKey.Group)))
95       Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
95       Операция — ;
97       Вызывает ParallelFor(CurvesFacade.GetNumPoints(), [this, &WeightsValue, &CurvesFacade, &DataflowSelection, bValidSelection](int32 PointIndex) { const int32 CurveIndex = CurvesFacade.GetPointCurveIndices()[PointIndex]; if(!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex))) { const int32 NextPoint = CurvesFacade.GetCurvePointOffsets()[CurveIndex]; const int32 PrevPoint = (CurveIndex == 0) ? 0 : CurvesFacade.GetCurvePointOffsets()[CurveIndex-1]; const float PointCoord = static_cast<float>(PointIndex - PrevPoint) / (NextPoint - 1 - PrevPoint); (*WeightsValue)[2 * PointIndex] = CurveWeights.GetRichCurveConst()->Eval(PointCoord); (*WeightsValue)[2 * PointIndex + 1] = (*WeightsValue)[2 * PointIndex]; } }, EParallelForFlags::None)
114   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
```

<a id="sym-653610"></a>

## FBuildCurveWeightsDataflowNode::Evaluate::__anond187754d0202

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AttachGuidesRootsNode.cpp, строка 98 · function

```
FBuildCurveWeightsDataflowNode::Evaluate::__anond187754d0202(int32 PointIndex)
```

Лямбда AST · строки 98–110

```
97 Захват лямбды — [this, &WeightsValue, &CurvesFacade, &DataflowSelection, bValidSelection]
99 Объявляет — const int32 CurveIndex = CurvesFacade.GetPointCurveIndices()[PointIndex];
100 Если (!bValidSelection || (bValidSelection && DataflowSelection.IsSelected(CurveIndex)))
102   Объявляет — const int32 NextPoint = CurvesFacade.GetCurvePointOffsets()[CurveIndex];
103   Объявляет — const int32 PrevPoint = (CurveIndex == 0) ? 0 : CurvesFacade.GetCurvePointOffsets()[CurveIndex-1];
105   Объявляет — const float PointCoord = static_cast<float>(PointIndex - PrevPoint) / (NextPoint - 1 - PrevPoint);
107   Записывает в (*WeightsValue)[2 * PointIndex] значение CurveWeights.GetRichCurveConst()->Eval(PointCoord)
108   Записывает в (*WeightsValue)[2 * PointIndex + 1] значение (*WeightsValue)[2 * PointIndex]
```

<a id="sym-653611"></a>

## FDataflowAverageCurves::FDataflowAverageCurves

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AverageCurvesNode.cpp, строка 11 · function

```
FDataflowAverageCurves::FDataflowAverageCurves(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–18

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает RegisterInputConnection(&Collection)
15 Вызывает RegisterInputConnection(&CurveSelection)
16 Вызывает RegisterInputConnection(&NumSamples)
17 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-653612"></a>

## FDataflowAverageCurves::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AverageCurvesNode.cpp, строка 20 · function

```
void FDataflowAverageCurves::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 20–96

```
22 Если (Out->IsA(&Collection))
24   Объявляет — FManagedArrayCollection OutCollection;
26   Объявляет — const int32 InNumSamples = GetValue(Context, &NumSamples);
27   Если (InNumSamples < 2)
29     Вызывает Context.Error(LOCTEXT("InvalidCollection", "Collection does not contain curves, result collection will be empty"), this, Out)
30     Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
31     Завершает вызов без значения
34   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
35   Объявляет — const FDataflowCurveSelection& InCurveSelection = GetValue(Context, &CurveSelection);
36   Если (!InCurveSelection.IsValidForCollection(InCollection))
38     Вызывает Context.Error(LOCTEXT("InvalidCollection", "Collection does not contain curves, result collection will be empty"), this, Out)
39     Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
40     Завершает вызов без значения
43   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(InCollection);
44   Если (!CurvesFacade.IsValid())
46     Вызывает Context.Error(LOCTEXT("InvalidCollection", "Collection does not contain curves, result collection will be empty"), this, Out)
47     Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
48     Завершает вызов без значения
51   Объявляет — TArray<FVector3f> AveragedCurve;
52   Вызывает AveragedCurve.Init(FVector3f::ZeroVector, InNumSamples)
53   Объявляет — int32 NumProcessedCurves = 0;
55   Объявляет — TArray<FVector3f> ResampledCurve;
56   Объявляет — const int32 NumCurves = CurvesFacade.GetNumCurves();
57   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
59     Если (InCurveSelection.IsSelected(CurveIndex))
61       Вызывает CurvesFacade.GetCurveResampledPositions(CurveIndex, InNumSamples, ResampledCurve)
62       Объявляет — const int32 MaxIndex = FMath::Min(ResampledCurve.Num(), InNumSamples);
63       Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
65         Обновляет AveragedCurve[Index] операцией += с ResampledCurve[Index]
67       Операция — ++NumProcessedCurves
71   Если (NumProcessedCurves == 0)
73     Вызывает Context.Error(LOCTEXT("NoCurveSelected", "Selection seems empty, result collection will be empty"), this, Out)
74     Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
75     Завершает вызов без значения
78   Объявляет — const float InvNumProcessedCurves = 1.0f / (float)NumProcessedCurves;
79   Цикл — for (int32 Index = 0; Index < AveragedCurve.Num(); ++Index)
81     Обновляет AveragedCurve[Index] операцией *= с InvNumProcessedCurves
85   Объявляет — const TArray<int32> CurvePointOffsets = { AveragedCurve.Num() };
86   Объявляет — const TArray<int32> GeometryCurveOffsets = { 1 };
87   Объявляет — const TArray<FString> GeometryGroupNames = { TEXT("AverageCurve") };
88   Объявляет — const TArray<float> GeometryCurveThickness = { 0.5f };
89   Объявляет — const TArray<int32> CurveSourceIndices = { 0 };
91   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade OutCurvesFacade(OutCollection);
92   Вызывает OutCurvesFacade.InitCurvesCollection(AveragedCurve, CurvePointOffsets, GeometryCurveOffsets, GeometryGroupNames, GeometryCurveThickness, CurveSourceIndices)
94   Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
```

<a id="sym-653613"></a>

## FDataflowAverageCurves::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/AverageCurvesNode.h, строка 26 · prototype

```
void FDataflowAverageCurves::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653612)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653614"></a>

## UE::Groom::Private::SkeletalMeshToDynamicMesh

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 19 · function

```
bool UE::Groom::Private::SkeletalMeshToDynamicMesh(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,UE::Geometry::FDynamicMesh3 & ToDynamicMesh)
```

AST · строки 19–57

```
21 Если (SkeletalMesh->HasMeshDescription(LodIndex))
23   Объявляет — const FMeshDescription* SourceMesh = SkeletalMesh->GetMeshDescription(LodIndex);
24   Если (!SourceMesh)
26     Возвращает false
29   Объявляет — FMeshDescriptionToDynamicMesh Converter;
30   Вызывает Converter.Convert(SourceMesh, ToDynamicMesh)
32 Иначе
34   Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
35   Если (!RenderData)
37     Возвращает false
40   Если (!RenderData->LODRenderData.IsValidIndex(LodIndex))
42     Возвращает false
45   Объявляет — const FSkeletalMeshLODRenderData* SkeletalMeshLODRenderData = &(RenderData->LODRenderData[LodIndex]);
47   Объявляет — UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::ConversionOptions ConversionOptions;
48   Записывает в ConversionOptions.bWantUVs значение false
49   Записывает в ConversionOptions.bWantVertexColors значение false
50   Записывает в ConversionOptions.bWantMaterialIDs значение false
51   Записывает в ConversionOptions.bWantSkinWeights значение true
53   Вызывает UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert(SkeletalMeshLODRenderData, SkeletalMesh->GetRefSkeleton(), ConversionOptions, ToDynamicMesh)
56 Возвращает true
```

<a id="sym-653615"></a>

## UE::Groom::Private::BuildGeometrySkinWeights

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 59 · function

```
void UE::Groom::Private::BuildGeometrySkinWeights(GeometryCollection::Facades::FCollectionMeshFacade & MeshFacade,GeometryCollection::Facades::FVertexBoneWeightsFacade & SkinningFacade,const FDataflowVertexSelection & VertexSelection,const TObjectPtr<USkeletalMesh> SkeletalMesh,const int32 LODIndex,const FTransform & RelativeTransform)
```

AST · строки 59–110

```
62 Если (MeshFacade.IsValid() && SkeletalMesh && SkeletalMesh->IsValidLODIndex(LODIndex))
64   Объявляет — const bool bValidSelection = VertexSelection.IsValidForCollection(SkinningFacade.GetManagedArrayCollection());
66   Объявляет — TMap<FName, FBoneIndexType> TargetBoneToIndex;
67   Вызывает TargetBoneToIndex.Reserve(SkeletalMesh->GetRefSkeleton().GetRawBoneNum())
68   Цикл — for (int32 BoneIdx = 0; BoneIdx < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++BoneIdx)
70     Вызывает TargetBoneToIndex.Add(SkeletalMesh->GetRefSkeleton().GetRawRefBoneInfo()[BoneIdx].Name, BoneIdx)
72   Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
73   Если (UE::Groom::Private::SkeletalMeshToDynamicMesh(SkeletalMesh, LODIndex, DynamicMesh))
75     Вызывает MeshTransforms::ApplyTransform(DynamicMesh, RelativeTransform, true)
77     Объявляет — UE::Geometry::FTransferBoneWeights TransferBoneWeights(&DynamicMesh, FSkeletalMeshAttributes::DefaultSkinWeightProfileName);
78     Записывает в TransferBoneWeights.bUseParallel значение true
79     Записывает в TransferBoneWeights.MaxNumInfluences значение 4
80     Записывает в TransferBoneWeights.TransferMethod значение UE::Geometry::FTransferBoneWeights::ETransferBoneWeightsMethod::ClosestPointOnSurface
82     Если (TransferBoneWeights.Validate() == UE::Geometry::EOperationValidationResult::Ok)
84       Цикл — for(int32 GeometryIndex = 0; GeometryIndex < SkinningFacade.NumGeometry(); ++GeometryIndex)
86         Вызывает SkinningFacade.ModifyGeometryBinding(GeometryIndex, SkeletalMesh, LODIndex)
88         Объявляет — const TArrayView<const FVector3f> VertexPositions = MeshFacade.GetVertexPositions(GeometryIndex);
89         Объявляет — const TArray<int32> VertexIndices = MeshFacade.GetVertexIndices(GeometryIndex);
91         Объявляет — const int32 NumVertices = VertexPositions.Num();
92         Вызывает ParallelFor(NumVertices, [&TransferBoneWeights, &TargetBoneToIndex, &VertexPositions, &VertexIndices, &SkinningFacade, &VertexSelection, bValidSelection](const int32 LocalIndex) { const int32 VertexIndex = VertexIndices[LocalIndex]; if(!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(VertexIndex)))) { TArray<int32> BoneIndices; TArray<float> BoneWeights; TransferBoneWeights.TransferWeightsToPoint(BoneIndices, BoneWeights,VertexPositions[LocalIndex], &TargetBoneToIndex); SkinningFacade.ModifyBoneWeight(VertexIndex, BoneIndices, BoneWeights); } }, TransferBoneWeights.bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
```

<a id="sym-653616"></a>

## UE::Groom::Private::BuildGeometrySkinWeights::__anondda74d880102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 94 · function

```
UE::Groom::Private::BuildGeometrySkinWeights::__anondda74d880102(const int32 LocalIndex)
```

Лямбда AST · строки 94–105

```
92 Захват лямбды — [&TransferBoneWeights, &TargetBoneToIndex, &VertexPositions, &VertexIndices, &SkinningFacade, &VertexSelection, bValidSelection]
95 Объявляет — const int32 VertexIndex = VertexIndices[LocalIndex];
97 Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(VertexIndex))))
99   Объявляет — TArray<int32> BoneIndices;
100   Объявляет — TArray<float> BoneWeights;
102   Вызывает TransferBoneWeights.TransferWeightsToPoint(BoneIndices, BoneWeights,VertexPositions[LocalIndex], &TargetBoneToIndex)
103   Вызывает SkinningFacade.ModifyBoneWeight(VertexIndex, BoneIndices, BoneWeights)
```

<a id="sym-653617"></a>

## UE::Groom::Private::GetBoneIndicesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 112 · function

```
FCollectionAttributeKey UE::Groom::Private::GetBoneIndicesKey()
```

AST · строки 112–119

```
114 Объявляет — FCollectionAttributeKey Key;
115 Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
116 Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneIndicesAttributeName.ToString()
118 Возвращает Key
```

<a id="sym-653618"></a>

## UE::Groom::Private::GetBoneWeightsKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 121 · function

```
FCollectionAttributeKey UE::Groom::Private::GetBoneWeightsKey()
```

AST · строки 121–127

```
123 Объявляет — FCollectionAttributeKey Key;
124 Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
125 Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneWeightsAttributeName.ToString()
126 Возвращает Key
```

<a id="sym-653619"></a>

## FTransferSkinWeightsGroomNode::FTransferSkinWeightsGroomNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 130 · function

```
FTransferSkinWeightsGroomNode::FTransferSkinWeightsGroomNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 130–139

```
131 Инициализирует — : FDataflowNode(InParam, InGuid)
133 Вызывает RegisterInputConnection(&Collection)
134 Вызывает RegisterInputConnection(&SkeletalMesh)
135 Вызывает RegisterOutputConnection(&Collection, &Collection)
136 Вызывает RegisterOutputConnection(&BoneIndicesKey)
137 Вызывает RegisterOutputConnection(&BoneWeightsKey)
138 Вызывает RegisterOutputConnection(&SkeletalMesh, &SkeletalMesh)
```

<a id="sym-653620"></a>

## FTransferSkinWeightsGroomNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 141 · function

```
void FTransferSkinWeightsGroomNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 141–159

```
143 Если (Out->IsA(&Collection))
145   Вызывает SafeForwardInput(Context, &Collection, &Collection)
147 Иначе
147   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
149     Вызывает SetValue(Context, UE::Groom::Private::GetBoneIndicesKey(), &BoneIndicesKey)
151   Иначе
151     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
153       Вызывает SetValue(Context, UE::Groom::Private::GetBoneWeightsKey(), &BoneWeightsKey)
155     Иначе
155       Если (Out->IsA<TObjectPtr<USkeletalMesh>>(&SkeletalMesh))
157         Вызывает SafeForwardInput(Context, &SkeletalMesh, &SkeletalMesh)
```

<a id="sym-653621"></a>

## FTransferGeometrySkinWeightsDataflowNode::FTransferGeometrySkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 161 · function

```
FTransferGeometrySkinWeightsDataflowNode::FTransferGeometrySkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 161–173

```
162 Инициализирует — : FDataflowNode(InParam, InGuid)
164 Вызывает RegisterInputConnection(&Collection)
165 Вызывает RegisterInputConnection(&VertexSelection)
166 Вызывает RegisterInputConnection(&SkeletalMesh)
167 Вызывает RegisterInputConnection(&LODIndex).SetCanHidePin(true).SetPinIsHidden(true)
168 Вызывает RegisterInputConnection(&RelativeTransform).SetCanHidePin(true).SetPinIsHidden(true)
170 Вызывает RegisterOutputConnection(&Collection, &Collection)
171 Вызывает RegisterOutputConnection(&BoneIndicesKey)
172 Вызывает RegisterOutputConnection(&BoneWeightsKey)
```

<a id="sym-653622"></a>

## FTransferGeometrySkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSkinningNodes.cpp, строка 175 · function

```
void FTransferGeometrySkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 175–202

```
177 Если (Out->IsA(&Collection))
179   Объявляет — FManagedArrayCollection GeometryCollection = GetValue(Context, &Collection);
180   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(GeometryCollection);
182   Если (MeshFacade.IsValid())
184     Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection, false);
185     Вызывает SkinningFacade.DefineSchema()
187     Вызывает UE::Groom::Private::BuildGeometrySkinWeights(MeshFacade, SkinningFacade, GetValue<FDataflowVertexSelection>(Context, &VertexSelection), GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMesh), GetValue<int32>(Context, &LODIndex), GetValue<FTransform>(Context, &RelativeTransform))
192   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
194 Иначе
194   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
196     Вызывает SetValue(Context, UE::Groom::Private::GetBoneIndicesKey(), &BoneIndicesKey)
198   Иначе
198     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
200       Вызывает SetValue(Context, UE::Groom::Private::GetBoneWeightsKey(), &BoneWeightsKey)
```

<a id="sym-653623"></a>

## UE::Groom::Private::GetSplineParamKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 19 · function

```
FCollectionAttributeKey UE::Groom::Private::GetSplineParamKey()
```

AST · строки 19–26

```
21 Объявляет — FCollectionAttributeKey Key;
22 Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
23 Записывает в Key.Attribute значение UE::Groom::Private::FCollectionSplineAttributes::VertexSplineParamAttribute.ToString()
25 Возвращает Key
```

<a id="sym-653624"></a>

## UE::Groom::Private::GetSplineBonesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 28 · function

```
FCollectionAttributeKey UE::Groom::Private::GetSplineBonesKey()
```

AST · строки 28–34

```
30 Объявляет — FCollectionAttributeKey Key;
31 Записывает в Key.Group значение FGeometryCollection::VerticesGroup.ToString()
32 Записывает в Key.Attribute значение UE::Groom::Private::FCollectionSplineAttributes::VertexSplineBonesAttribute.ToString()
33 Возвращает Key
```

<a id="sym-653625"></a>

## UE::Groom::Private::FCatmullRomSpline::ClosestParam

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 42 · prototype

```
void UE::Groom::Private::FCatmullRomSpline::ClosestParam(const FVector & Position,float & Param,float & ClosestDistance) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653629)

<a id="sym-653626"></a>

## UE::Groom::Private::FCatmullRomSpline::Init

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 43 · prototype

```
void UE::Groom::Private::FCatmullRomSpline::Init(FReferenceSkeleton & Skeleton,int32 RootIndex,int32 NumSamplesPerSegment)
```

[Разбор связанной реализации](symbols-0654.md#sym-653627)

<a id="sym-653627"></a>

## UE::Groom::Private::FCatmullRomSpline::Init

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 47 · function

```
void UE::Groom::Private::FCatmullRomSpline::Init(FReferenceSkeleton & Skeleton,int32 RootIndex,int32 NumSamplesPerSegment)
```

AST · строки 47–131

```
50 Объявляет — const float Alpha = 0.5f;
52 Объявляет — auto GetT = [](float T, float Alpha, const FVector& P0, const FVector& P1) { const FVector P1P0 = P1 - P0; const float Dot = P1P0 | P1P0; const float Pow = FMath::Pow(Dot, Alpha * .5f); return Pow + T; };
60 Объявляет — TArray<int32> BoneIndices;
61 Вызывает BoneIndices.SetNum(0)
62 Вызывает BoneIndices.Add(RootIndex)
63 Объявляет — TArray<int32> Children;
64 Объявляет — int32 ParentIndex = RootIndex;
65 Цикл с условием — while (Skeleton.GetDirectChildBones(BoneIndices.Last(), Children))
67   Если (Children.Num() > 0)
69     Вызывает BoneIndices.Add(Children[0])
71   Иначе
77 Записывает в Bones[0] значение RootIndex
78 Записывает в Bones[1] значение BoneIndices.Last()
80 Объявляет — TArray<FTransform> BoneTransforms;
81 Вызывает Skeleton.GetRawBoneAbsoluteTransforms(BoneTransforms)
83 Объявляет — const int32 NumSegments = BoneIndices.Num() - 1;
85 Вызывает CVs.SetNum(NumSegments * NumSamplesPerSegment + 1)
86 Вызывает Params.SetNum(NumSegments * NumSamplesPerSegment + 1)
88 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumSegments; ++BoneIndex)
90   Объявляет — const FVector P0 = BoneTransforms[BoneIndices[FMath::Max(BoneIndex - 1, 0) ]].GetTranslation();
91   Объявляет — const FVector P1 = BoneTransforms[BoneIndices[BoneIndex ]].GetTranslation();
92   Объявляет — const FVector P2 = BoneTransforms[BoneIndices[BoneIndex + 1 ]].GetTranslation();
93   Объявляет — const FVector P3 = BoneTransforms[BoneIndices[FMath::Min(BoneIndex + 2, NumSegments)]].GetTranslation();
95   Объявляет — const float T0 = 0.0f;
96   Объявляет — const float T1 = GetT(T0, Alpha, P0, P1);
97   Объявляет — const float T2 = GetT(T1, Alpha, P1, P2);
98   Объявляет — const float T3 = GetT(T2, Alpha, P2, P3);
100   Объявляет — const float T1T0 = T1 - T0;
101   Объявляет — const float T2T1 = T2 - T1;
102   Объявляет — const float T3T2 = T3 - T2;
103   Объявляет — const float T2T0 = T2 - T0;
104   Объявляет — const float T3T1 = T3 - T1;
106   Объявляет — const bool bIsNearlyZeroT1T0 = FMath::IsNearlyZero(T1T0, UE_KINDA_SMALL_NUMBER);
107   Объявляет — const bool bIsNearlyZeroT2T1 = FMath::IsNearlyZero(T2T1, UE_KINDA_SMALL_NUMBER);
108   Объявляет — const bool bIsNearlyZeroT3T2 = FMath::IsNearlyZero(T3T2, UE_KINDA_SMALL_NUMBER);
109   Объявляет — const bool bIsNearlyZeroT2T0 = FMath::IsNearlyZero(T2T0, UE_KINDA_SMALL_NUMBER);
110   Объявляет — const bool bIsNearlyZeroT3T1 = FMath::IsNearlyZero(T3T1, UE_KINDA_SMALL_NUMBER);
112   Цикл — for (int SampleIndex = 0; SampleIndex < NumSamplesPerSegment; ++SampleIndex)
114     Объявляет — const float ParametricDistance = float(SampleIndex) / float(NumSamplesPerSegment);
116     Объявляет — const float T = FMath::Lerp(T1, T2, ParametricDistance);
118     Объявляет — const FVector A1 = bIsNearlyZeroT1T0 ? P0 : (T1 - T) / T1T0 * P0 + (T - T0) / T1T0 * P1;
119     Объявляет — const FVector A2 = bIsNearlyZeroT2T1 ? P1 : (T2 - T) / T2T1 * P1 + (T - T1) / T2T1 * P2;
120     Объявляет — const FVector A3 = bIsNearlyZeroT3T2 ? P2 : (T3 - T) / T3T2 * P2 + (T - T2) / T3T2 * P3;
121     Объявляет — const FVector B1 = bIsNearlyZeroT2T0 ? A1 : (T2 - T) / T2T0 * A1 + (T - T0) / T2T0 * A2;
122     Объявляет — const FVector B2 = bIsNearlyZeroT3T1 ? A2 : (T3 - T) / T3T1 * A2 + (T - T1) / T3T1 * A3;
124     Записывает в CVs[BoneIndex * NumSamplesPerSegment + SampleIndex] значение bIsNearlyZeroT2T1 ? B1 : (T2 - T) / T2T1 * B1 + (T - T1) / T2T1 * B2
125     Записывает в Params[BoneIndex * NumSamplesPerSegment + SampleIndex] значение float(BoneIndices[BoneIndex]) + ParametricDistance
129 Записывает в CVs.Last() значение BoneTransforms[BoneIndices.Last()].GetTranslation()
130 Записывает в Params.Last() значение BoneIndices.Last()
```

<a id="sym-653628"></a>

## UE::Groom::Private::FCatmullRomSpline::Init::__anonddc679a00102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 53 · function

```
UE::Groom::Private::FCatmullRomSpline::Init::__anonddc679a00102(float T, float Alpha, const FVector& P0, const FVector& P1)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — []
54 Объявляет — const FVector P1P0 = P1 - P0;
55 Объявляет — const float Dot = P1P0 | P1P0;
56 Объявляет — const float Pow = FMath::Pow(Dot, Alpha * .5f);
57 Возвращает Pow + T
```

<a id="sym-653629"></a>

## UE::Groom::Private::FCatmullRomSpline::ClosestParam

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 133 · function

```
void UE::Groom::Private::FCatmullRomSpline::ClosestParam(const FVector & Position,float & Param,float & ClosestDistance) const
```

AST · строки 133–148

```
135 Записывает в ClosestDistance значение UE_MAX_FLT
136 Записывает в Param значение 0
138 Цикл — for (int32 SampleIndex = 0; SampleIndex < CVs.Num(); ++SampleIndex)
140   Объявляет — double Distance = FVector::DistSquared(Position, CVs[SampleIndex]);
142   Если (Distance < ClosestDistance)
144     Записывает в Param значение Params[SampleIndex]
145     Записывает в ClosestDistance значение Distance
```

<a id="sym-653630"></a>

## UE::Groom::Private::BuildSplines

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 150 · function

```
void UE::Groom::Private::BuildSplines(const TObjectPtr<USkeletalMesh> SkeletalMesh,const TArray<FString> & RootBones,int32 SamplesPerSegment,TArray<UE::Groom::Private::FCatmullRomSpline> & Splines)
```

AST · строки 150–176

```
152 Если (SkeletalMesh)
154   Если (RootBones.Num() > 0)
156     Цикл — for (int32 BoneIndex = 0; BoneIndex < RootBones.Num(); ++BoneIndex)
158       Объявляет — int32 RootBoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(FName(*RootBones[BoneIndex]));
159       Если (RootBoneIndex != INDEX_NONE)
161         Объявляет — UE::Groom::Private::FCatmullRomSpline Spline;
162         Вызывает Spline.Init(SkeletalMesh->GetRefSkeleton(), RootBoneIndex, SamplesPerSegment)
163         Вызывает Splines.Add(Spline)
169   Если (Splines.IsEmpty())
171     Объявляет — UE::Groom::Private::FCatmullRomSpline Spline;
172     Вызывает Spline.Init(SkeletalMesh->GetRefSkeleton(), 0, SamplesPerSegment)
173     Вызывает Splines.Add(Spline)
```

<a id="sym-653631"></a>

## UE::Groom::Private::BuildSplineSkinningWeights

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 178 · function

```
void UE::Groom::Private::BuildSplineSkinningWeights(FManagedArrayCollection & GeometryCollection,const GeometryCollection::Facades::FCollectionMeshFacade & MeshFacade,const GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurveFacade,const FDataflowVertexSelection & VertexSelection,const TArray<UE::Groom::Private::FCatmullRomSpline> & Splines,const FCollectionAttributeKey & SplineParamKey,const FCollectionAttributeKey & SplineBonesKey)
```

AST · строки 178–270

```
182 Если (MeshFacade.IsValid() && CurveFacade.IsValid() && !SplineParamKey.Attribute.IsEmpty() && !SplineBonesKey.Attribute.IsEmpty())
184   Объявляет — const bool bValidSelection = VertexSelection.IsValidForCollection(GeometryCollection);
186   Объявляет — const bool ExistingSplineParams = GeometryCollection.HasAttribute(FName(SplineParamKey.Attribute), FName(SplineParamKey.Group)) && GeometryCollection.HasAttribute(FName(SplineBonesKey.Attribute), FName(SplineBonesKey.Group));
189   Объявляет — TManagedArray<float>& SplineParams = GeometryCollection.AddAttribute<float>(FName(SplineParamKey.Attribute), FName(SplineParamKey.Group));
190   Объявляет — TManagedArray<FIntVector2>& SplineBones = GeometryCollection.AddAttribute<FIntVector2>(FName(SplineBonesKey.Attribute), FName(SplineBonesKey.Group));
192   Если (!ExistingSplineParams)
194     Цикл — for (int32 VertexIndex = 0; VertexIndex < SplineParams.Num(); ++VertexIndex)
196       Записывает в SplineParams[VertexIndex] значение 0
197       Записывает в SplineBones[VertexIndex] значение FIntVector2(INDEX_NONE, INDEX_NONE)
201   Объявляет — const int32 NumCurves = CurveFacade.GetNumCurves();
202   Вызывает ParallelFor(NumCurves, [&Splines, &SplineParams, &SplineBones, &CurveFacade, &VertexSelection, bValidSelection](int32 CurveIndex) { TArray<int32> SplineCounts; SplineCounts.Init(0, Splines.Num()); const int32 FirstPoint = CurveIndex > 0 ? CurveFacade.GetCurvePointOffsets()[CurveIndex-1] : 0; const int32 LastPoint = CurveFacade.GetCurvePointOffsets()[CurveIndex]; for (int32 PointIndex = FirstPoint; PointIndex < LastPoint; ++PointIndex) { if(!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(2*PointIndex) || VertexSelection.IsSelected(2*PointIndex+1)))) { const FVector PointPosition = FVector(CurveFacade.GetPointRestPositions()[PointIndex]); int32 ClosestSplineIndex = 0; float MinDistance = UE_MAX_FLT; float MinParam = 0.0f; for (int32 SplineIndex = 0; SplineIndex < Splines.Num(); ++SplineIndex) { float Param, Distance; Splines[SplineIndex].ClosestParam(PointPosition, Param, Distance); if (Distance < MinDistance) { MinParam = Param; MinDistance = Distance; ClosestSplineIndex = SplineIndex; } } SplineParams[PointIndex * 2] = MinParam; SplineParams[PointIndex * 2 + 1] = MinParam; SplineBones[PointIndex * 2] = Splines[ClosestSplineIndex].Bones; SplineBones[PointIndex * 2 + 1] = Splines[ClosestSplineIndex].Bones; ++SplineCounts[ClosestSplineIndex]; } } // Ensure that all CVs on a strand are bound to the same spline if (Algo::Count(SplineCounts, 0) < SplineCounts.Num() - 1) { // Use the most commonly bound spline const int32 SplineIndex = Algo::MaxElement(SplineCounts) - &SplineCounts[0]; for (int32 PointIndex = FirstPoint; PointIndex < LastPoint; ++PointIndex) { if(!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(2*PointIndex) || VertexSelection.IsSelected(2*PointIndex+1)))) { if (SplineBones[PointIndex * 2] != Splines[SplineIndex].Bones) { const FVector PointPosition = FVector(CurveFacade.GetPointRestPositions()[PointIndex]); float MinDistance = UE_MAX_FLT; float MinParam = 0.0f; Splines[SplineIndex].ClosestParam(PointPosition, MinParam, MinDistance); SplineParams[PointIndex * 2] = MinParam; SplineParams[PointIndex * 2 + 1] = MinParam; SplineBones[PointIndex * 2] = Splines[SplineIndex].Bones; SplineBones[PointIndex * 2 + 1] = Splines[SplineIndex].Bones; } } } } })
```

<a id="sym-653632"></a>

## UE::Groom::Private::BuildSplineSkinningWeights::__anonddc679a00202

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 203 · function

```
UE::Groom::Private::BuildSplineSkinningWeights::__anonddc679a00202(int32 CurveIndex)
```

Лямбда AST · строки 203–268

```
202 Захват лямбды — [&Splines, &SplineParams, &SplineBones, &CurveFacade, &VertexSelection, bValidSelection]
204 Объявляет — TArray<int32> SplineCounts;
205 Вызывает SplineCounts.Init(0, Splines.Num())
207 Объявляет — const int32 FirstPoint = CurveIndex > 0 ? CurveFacade.GetCurvePointOffsets()[CurveIndex-1] : 0;
208 Объявляет — const int32 LastPoint = CurveFacade.GetCurvePointOffsets()[CurveIndex];
210 Цикл — for (int32 PointIndex = FirstPoint; PointIndex < LastPoint; ++PointIndex)
212   Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(2*PointIndex) || VertexSelection.IsSelected(2*PointIndex+1))))
214     Объявляет — const FVector PointPosition = FVector(CurveFacade.GetPointRestPositions()[PointIndex]);
215     Объявляет — int32 ClosestSplineIndex = 0;
217     Объявляет — float MinDistance = UE_MAX_FLT;
218     Объявляет — float MinParam = 0.0f;
220     Цикл — for (int32 SplineIndex = 0; SplineIndex < Splines.Num(); ++SplineIndex)
222       Объявляет — float Param, Distance;
223       Вызывает Splines[SplineIndex].ClosestParam(PointPosition, Param, Distance)
225       Если (Distance < MinDistance)
227         Записывает в MinParam значение Param
228         Записывает в MinDistance значение Distance
229         Записывает в ClosestSplineIndex значение SplineIndex
234     Записывает в SplineParams[PointIndex * 2] значение MinParam
235     Записывает в SplineParams[PointIndex * 2 + 1] значение MinParam
236     Записывает в SplineBones[PointIndex * 2] значение Splines[ClosestSplineIndex].Bones
237     Записывает в SplineBones[PointIndex * 2 + 1] значение Splines[ClosestSplineIndex].Bones
239     Операция — ++SplineCounts[ClosestSplineIndex]
244 Если (Algo::Count(SplineCounts, 0) < SplineCounts.Num() - 1)
247   Объявляет — const int32 SplineIndex = Algo::MaxElement(SplineCounts) - &SplineCounts[0];
249   Цикл — for (int32 PointIndex = FirstPoint; PointIndex < LastPoint; ++PointIndex)
251     Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(2*PointIndex) || VertexSelection.IsSelected(2*PointIndex+1))))
253       Если (SplineBones[PointIndex * 2] != Splines[SplineIndex].Bones)
255         Объявляет — const FVector PointPosition = FVector(CurveFacade.GetPointRestPositions()[PointIndex]);
256         Объявляет — float MinDistance = UE_MAX_FLT;
257         Объявляет — float MinParam = 0.0f;
258         Вызывает Splines[SplineIndex].ClosestParam(PointPosition, MinParam, MinDistance)
260         Записывает в SplineParams[PointIndex * 2] значение MinParam
261         Записывает в SplineParams[PointIndex * 2 + 1] значение MinParam
262         Записывает в SplineBones[PointIndex * 2] значение Splines[SplineIndex].Bones
263         Записывает в SplineBones[PointIndex * 2 + 1] значение Splines[SplineIndex].Bones
```

<a id="sym-653633"></a>

## UE::Groom::Private::ConvertFromSplineToLinearWeights

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 272 · function

```
void UE::Groom::Private::ConvertFromSplineToLinearWeights(FManagedArrayCollection & GeometryCollection,const GeometryCollection::Facades::FCollectionMeshFacade & MeshFacade,GeometryCollection::Facades::FVertexBoneWeightsFacade & SkinningFacade,const FDataflowVertexSelection & VertexSelection,const FCollectionAttributeKey & SplineParamKey,const FCollectionAttributeKey & SplineBonesKey)
```

AST · строки 272–318

```
275 Если (MeshFacade.IsValid() && SkinningFacade.IsValid() && !SplineParamKey.Attribute.IsEmpty() && !SplineBonesKey.Attribute.IsEmpty())
277   Объявляет — const bool bValidSelection = VertexSelection.IsValidForCollection(SkinningFacade.GetManagedArrayCollection());
279   Объявляет — const TManagedArray<float>* SplineParams = GeometryCollection.FindAttributeTyped<float>(FName(SplineParamKey.Attribute), FName(SplineParamKey.Group));
280   Объявляет — const TManagedArray<FIntVector2>* SplineBones = GeometryCollection.FindAttributeTyped<FIntVector2>(FName(SplineBonesKey.Attribute), FName(SplineBonesKey.Group));
282   Если (SplineParams && SplineBones)
284     Объявляет — TArray<int32> BoneIndices;
285     Объявляет — TArray<float> BoneWeights;
287     Цикл — for(int32 GeometryIndex = 0; GeometryIndex < SkinningFacade.NumGeometry(); ++GeometryIndex)
289       Объявляет — const TArray<int32> VertexIndices = MeshFacade.GetVertexIndices(GeometryIndex);
290       Перебор — for (const int32& VertexIndex : VertexIndices)
292         Если ((*SplineBones)[VertexIndex][0] != INDEX_NONE && (*SplineBones)[VertexIndex][1] != INDEX_NONE)
294           Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(VertexIndex))))
296             Объявляет — const float SplineParam = (*SplineParams)[VertexIndex];
297             Объявляет — const int32 SegmentIndex = trunc(SplineParam);
298             Объявляет — const float SegmentParam = SplineParam - SegmentIndex;
300             Если (SegmentIndex < (*SplineBones)[VertexIndex][1])
302               Записывает в BoneIndices значение {SegmentIndex, SegmentIndex + 1}
303               Записывает в BoneWeights значение {1.0f - SegmentParam, SegmentParam}
305             Иначе
307               Записывает в BoneIndices значение {SegmentIndex}
308               Записывает в BoneWeights значение {1.0f}
311             Вызывает SkinningFacade.ModifyBoneWeight(VertexIndex, BoneIndices, BoneWeights)
```

<a id="sym-653634"></a>

## UE::Groom::Private::ConvertFromLinearToSplineWeights

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 320 · function

```
void UE::Groom::Private::ConvertFromLinearToSplineWeights(FManagedArrayCollection & GeometryCollection,GeometryCollection::Facades::FCollectionMeshFacade & MeshFacade,GeometryCollection::Facades::FVertexBoneWeightsFacade & SkinningFacade,const FDataflowVertexSelection & VertexSelection,const FCollectionAttributeKey & SplineParamKey,const FCollectionAttributeKey & SplineBonesKey)
```

AST · строки 320–471

```
324 Если (MeshFacade.IsValid() && SkinningFacade.IsValid() && !SplineParamKey.Attribute.IsEmpty() && !SplineBonesKey.Attribute.IsEmpty())
326   Объявляет — const bool bValidSelection = VertexSelection.IsValidForCollection(SkinningFacade.GetManagedArrayCollection());
328   Объявляет — const TArray<TObjectPtr<UObject>>& SkeletalMeshs = SkinningFacade.GetSkeletalMeshes().GetConstArray();
329   Объявляет — const TArray<int32>& GeometryLods = SkinningFacade.GetGeometryLODs().GetConstArray();
331   Объявляет — const TArray<TArray<int32>>& BoneIndices = SkinningFacade.GetBoneIndices().GetConstArray();
332   Объявляет — const TArray<TArray<float>>& BoneWeights = SkinningFacade.GetBoneWeights().GetConstArray();
334   Объявляет — const bool ExistingSplineParams = GeometryCollection.HasAttribute(FName(SplineParamKey.Attribute), FName(SplineParamKey.Group)) && GeometryCollection.HasAttribute(FName(SplineBonesKey.Attribute), FName(SplineBonesKey.Group));
337   Объявляет — TManagedArray<float>& SplineParams = GeometryCollection.AddAttribute<float>(FName(SplineParamKey.Attribute), FName(SplineParamKey.Group));
338   Объявляет — TManagedArray<FIntVector2>& SplineBones = GeometryCollection.AddAttribute<FIntVector2>(FName(SplineBonesKey.Attribute), FName(SplineBonesKey.Group));
340   Если (!ExistingSplineParams)
342     Цикл — for (int32 VertexIndex = 0; VertexIndex < SplineParams.Num(); ++VertexIndex)
344       Записывает в SplineParams[VertexIndex] значение 0
345       Записывает в SplineBones[VertexIndex] значение FIntVector2(INDEX_NONE, INDEX_NONE)
349   Цикл — for(int32 GeometryIndex = 0; GeometryIndex < SkinningFacade.NumGeometry(); ++GeometryIndex)
351     Если (SkeletalMeshs.IsValidIndex(GeometryIndex) && GeometryLods.IsValidIndex(GeometryIndex))
353       Если (TObjectPtr<USkeletalMesh> SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshs[GeometryIndex]))
355         Объявляет — const TArray<int32> VertexIndices = MeshFacade.GetVertexIndices(GeometryIndex);
358         Объявляет — TSet<int32> UsedBoneIndices;
359         Перебор — for (const int32& VertexIndex : VertexIndices)
361           Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(VertexIndex))))
363             Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < BoneIndices[VertexIndex].Num(); ++InfluenceIndex)
365               Если (BoneIndices[VertexIndex][InfluenceIndex] != INDEX_NONE)
367                 Вызывает UsedBoneIndices.Add(BoneIndices[VertexIndex][InfluenceIndex])
374         Объявляет — TArray<int32> RootBones;
375         Объявляет — TMap<int32, int32> BoneSplineMap;
377         Объявляет — const FReferenceSkeleton& Skeleton = SkeletalMesh->GetRefSkeleton();
378         Перебор — for (int32 BoneIndex : UsedBoneIndices)
380           Объявляет — int32 ParentIndex = Skeleton.GetParentIndex(BoneIndex);
381           Если (ParentIndex == INDEX_NONE || !UsedBoneIndices.Contains(ParentIndex))
383             Вызывает RootBones.Add(BoneIndex)
388         Объявляет — TArray<int32> EndBones;
389         Объявляет — TArray<int32> Children;
391         Цикл — for (int32 SplineIndex = 0; SplineIndex < RootBones.Num(); ++SplineIndex)
393           Вызывает BoneSplineMap.Add(RootBones[SplineIndex], SplineIndex)
394           Объявляет — int32 BoneIndex = RootBones[SplineIndex];
396           Цикл с условием — while (Skeleton.GetDirectChildBones(BoneIndex, Children))
398             Вызывает BoneSplineMap.Add(Children[0], SplineIndex)
399             Записывает в BoneIndex значение Children[0]
400             Если (Children.Num() > 1)
405           Вызывает EndBones.Add(BoneIndex)
408         Перебор — for (const int32& VertexIndex : VertexIndices)
410           Если (!bValidSelection || (bValidSelection && (VertexSelection.IsSelected(VertexIndex))))
412             Объявляет — const TArray<int32>& VertexBones = BoneIndices[VertexIndex];
413             Объявляет — const TArray<float>& VertexWeights = BoneWeights[VertexIndex];
415             Объявляет — int32 MaxWeightIndex = INDEX_NONE;
416             Объявляет — float MaxWeight = 0;
417             Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneIndices[VertexIndex].Num(); ++BoneIndex)
419               Если (VertexWeights[BoneIndex] > MaxWeight)
421                 Записывает в MaxWeight значение VertexWeights[BoneIndex]
422                 Записывает в MaxWeightIndex значение BoneIndex
426             Если (MaxWeight > 0)
428               Объявляет — const int32 SplineIndex = BoneSplineMap[VertexBones[MaxWeightIndex]];
429               Объявляет — float ParentWeight = 0, ChildWeight = 0;
431               Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < VertexBones.Num(); ++InfluenceIndex)
433                 Если (VertexBones[MaxWeightIndex] > RootBones[SplineIndex] && VertexBones[InfluenceIndex] == VertexBones[MaxWeightIndex] - 1)
435                   Записывает в ParentWeight значение VertexWeights[InfluenceIndex]
438                 Если (VertexBones[MaxWeightIndex] < EndBones[SplineIndex] && VertexBones[InfluenceIndex] == VertexBones[MaxWeightIndex] + 1)
440                   Записывает в ChildWeight значение VertexWeights[InfluenceIndex]
444               Если (ParentWeight > ChildWeight)
446                 Объявляет — int Segment = VertexBones[MaxWeightIndex] - 1;
447                 Объявляет — float SegmentParam = MaxWeight / (MaxWeight + ParentWeight);
448                 Записывает в SplineParams[VertexIndex] значение Segment + SegmentParam
450               Иначе
452                 Объявляет — int Segment = VertexBones[MaxWeightIndex];
453                 Объявляет — float SegmentParam = (1 - MaxWeight) / (MaxWeight + ChildWeight);
454                 Записывает в SplineParams[VertexIndex] значение Segment + SegmentParam
457               Записывает в SplineBones[VertexIndex] значение FIntVector2(RootBones[SplineIndex], EndBones[SplineIndex])
459             Иначе
459               Если (!RootBones.IsEmpty())
462                 Записывает в SplineBones[VertexIndex] значение FIntVector2(RootBones[0], EndBones[0])
463                 Записывает в SplineParams[VertexIndex] значение 0
```

<a id="sym-653635"></a>

## FBuildGroomSplineSkinWeightsNode::FBuildGroomSplineSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 474 · function

```
FBuildGroomSplineSkinWeightsNode::FBuildGroomSplineSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 474–483

```
475 Инициализирует — : FDataflowNode(InParam, InGuid)
477 Вызывает RegisterInputConnection(&Collection)
478 Вызывает RegisterInputConnection(&SkeletalMesh)
480 Вызывает RegisterOutputConnection(&Collection, &Collection)
481 Вызывает RegisterOutputConnection(&SplineParamKey)
482 Вызывает RegisterOutputConnection(&SplineBoneKey)
```

<a id="sym-653636"></a>

## FBuildGroomSplineSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 485 · function

```
void FBuildGroomSplineSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 485–499

```
487 Если (Out->IsA(&Collection))
489   Вызывает SafeForwardInput(Context, &Collection, &Collection)
491 Иначе
491   Если (Out->IsA<FCollectionAttributeKey>(&SplineParamKey))
493     Вызывает SetValue(Context, UE::Groom::Private::GetSplineParamKey(), &SplineParamKey)
495   Иначе
495     Если (Out->IsA<FCollectionAttributeKey>(&SplineBoneKey))
497       Вызывает SetValue(Context, UE::Groom::Private::GetSplineBonesKey(), &SplineBoneKey)
```

<a id="sym-653637"></a>

## FConvertSplineToLinearSkinWeightsNode::FConvertSplineToLinearSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 501 · function

```
FConvertSplineToLinearSkinWeightsNode::FConvertSplineToLinearSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 501–510

```
502 Инициализирует — : FDataflowNode(InParam, InGuid)
504 Вызывает RegisterInputConnection(&Collection)
505 Вызывает RegisterInputConnection(&SplineParamKey)
506 Вызывает RegisterInputConnection(&SplineBonesKey)
507 Вызывает RegisterOutputConnection(&Collection, &Collection)
508 Вызывает RegisterOutputConnection(&BoneIndicesKey)
509 Вызывает RegisterOutputConnection(&BoneWeightsKey)
```

<a id="sym-653638"></a>

## FConvertSplineToLinearSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 512 · function

```
void FConvertSplineToLinearSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 512–526

```
514 Если (Out->IsA(&Collection))
516   Вызывает SafeForwardInput(Context, &Collection, &Collection)
518 Иначе
518   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
520     Вызывает SetValue(Context, UE::Groom::Private::GetBoneIndicesKey(), &BoneIndicesKey)
522   Иначе
522     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
524       Вызывает SetValue(Context, UE::Groom::Private::GetBoneWeightsKey(), &BoneWeightsKey)
```

<a id="sym-653639"></a>

## FConvertLinearToSplineSkinWeightsNode::FConvertLinearToSplineSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 528 · function

```
FConvertLinearToSplineSkinWeightsNode::FConvertLinearToSplineSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 528–535

```
529 Инициализирует — : FDataflowNode(InParam, InGuid)
531 Вызывает RegisterInputConnection(&Collection)
532 Вызывает RegisterOutputConnection(&Collection, &Collection)
533 Вызывает RegisterOutputConnection(&SplineParamKey)
534 Вызывает RegisterOutputConnection(&SplineBoneKey)
```

<a id="sym-653640"></a>

## FConvertLinearToSplineSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 537 · function

```
void FConvertLinearToSplineSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 537–551

```
539 Если (Out->IsA<FManagedArrayCollection>(&Collection))
541   Вызывает SafeForwardInput(Context, &Collection, &Collection)
543 Иначе
543   Если (Out->IsA<FCollectionAttributeKey>(&SplineParamKey))
545     Вызывает SetValue(Context, UE::Groom::Private::GetSplineParamKey(), &SplineParamKey)
547   Иначе
547     Если (Out->IsA<FCollectionAttributeKey>(&SplineBoneKey))
549       Вызывает SetValue(Context, UE::Groom::Private::GetSplineBonesKey(), &SplineBoneKey)
```

<a id="sym-653641"></a>

## FBuildSplineSkinWeightsDataflowNode::FBuildSplineSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 553 · function

```
FBuildSplineSkinWeightsDataflowNode::FBuildSplineSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 553–566

```
554 Инициализирует — : FDataflowNode(InParam, InGuid)
556 Вызывает RegisterInputConnection(&Collection)
557 Вызывает RegisterInputConnection(&VertexSelection)
558 Вызывает RegisterInputConnection(&SkeletalMesh)
559 Вызывает RegisterInputConnection(&LODIndex).SetCanHidePin(true).SetPinIsHidden(true)
560 Вызывает RegisterInputConnection(&RootBones).SetCanHidePin(true).SetPinIsHidden(true)
561 Вызывает RegisterInputConnection(&SamplesPerSegment).SetCanHidePin(true).SetPinIsHidden(true)
563 Вызывает RegisterOutputConnection(&Collection, &Collection)
564 Вызывает RegisterOutputConnection(&SplineParamKey)
565 Вызывает RegisterOutputConnection(&SplineBonesKey)
```

<a id="sym-653642"></a>

## FBuildSplineSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 568 · function

```
void FBuildSplineSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 568–625

```
570 Если (Out->IsA<FManagedArrayCollection>(&Collection))
572   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
573   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(GeometryCollection);
574   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurveFacade(GeometryCollection);
576   Если (MeshFacade.IsValid() && CurveFacade.IsValid())
578     Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection, false);
579     Вызывает SkinningFacade.DefineSchema()
581     Объявляет — const TObjectPtr<USkeletalMesh> InputSkelMesh = GetValue(Context, &SkeletalMesh);
582     Объявляет — const int32 InputLOD = GetValue(Context, &LODIndex);
584     Если (InputSkelMesh && InputSkelMesh->IsValidLODIndex(InputLOD))
586       Объявляет — const FDataflowVertexSelection InputSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
587       Объявляет — const bool bValidSelection = InputSelection.IsValidForCollection(GeometryCollection);
589       Объявляет — TArray<UE::Groom::Private::FCatmullRomSpline> Splines;
590       Вызывает UE::Groom::Private::BuildSplines(InputSkelMesh, GetValue(Context, &RootBones), GetValue(Context, &SamplesPerSegment), Splines)
593       Вызывает UE::Groom::Private::BuildSplineSkinningWeights(GeometryCollection, MeshFacade, CurveFacade, InputSelection, Splines, UE::Groom::Private::GetSplineParamKey(), UE::Groom::Private::GetSplineBonesKey())
596       Цикл — for(int32 GeometryIndex = 0; GeometryIndex < SkinningFacade.NumGeometry(); ++GeometryIndex)
598         Объявляет — bool bValidGeometry = false;
599         Перебор — for(int32 VertexIndex : MeshFacade.GetVertexIndices(GeometryIndex))
601           Если (!bValidSelection || (bValidSelection && InputSelection.IsSelected(VertexIndex)))
603             Записывает в bValidGeometry значение true
604             Выходит из ближайшего цикла или switch — break;
607         Если (bValidGeometry)
609           Вызывает SkinningFacade.ModifyGeometryBinding(GeometryIndex, InputSkelMesh, InputLOD)
615   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
617 Иначе
617   Если (Out->IsA<FCollectionAttributeKey>(&SplineParamKey))
619     Вызывает SetValue(Context, UE::Groom::Private::GetSplineParamKey(), &SplineParamKey)
621   Иначе
621     Если (Out->IsA<FCollectionAttributeKey>(&SplineBonesKey))
623       Вызывает SetValue(Context, UE::Groom::Private::GetSplineBonesKey(), &SplineBonesKey)
```

<a id="sym-653643"></a>

## FSplineToLinearSkinWeightsDataflowNode::FSplineToLinearSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 627 · function

```
FSplineToLinearSkinWeightsDataflowNode::FSplineToLinearSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 627–638

```
628 Инициализирует — : FDataflowNode(InParam, InGuid)
630 Вызывает RegisterInputConnection(&Collection)
631 Вызывает RegisterInputConnection(&VertexSelection)
632 Вызывает RegisterInputConnection(&SplineParamKey).SetCanHidePin(true).SetPinIsHidden(true)
633 Вызывает RegisterInputConnection(&SplineBonesKey).SetCanHidePin(true).SetPinIsHidden(true)
635 Вызывает RegisterOutputConnection(&Collection, &Collection)
636 Вызывает RegisterOutputConnection(&BoneIndicesKey)
637 Вызывает RegisterOutputConnection(&BoneWeightsKey)
```

<a id="sym-653644"></a>

## FSplineToLinearSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 640 · function

```
void FSplineToLinearSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 640–668

```
642 Если (Out->IsA<FManagedArrayCollection>(&Collection))
644   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
646   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(GeometryCollection);
648   Если (MeshFacade.IsValid())
650     Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection, false);
651     Если (!SkinningFacade.IsValid())
653       Вызывает SkinningFacade.DefineSchema()
655     Вызывает UE::Groom::Private::ConvertFromSplineToLinearWeights(GeometryCollection, MeshFacade, SkinningFacade, GetValue<FDataflowVertexSelection>(Context, &VertexSelection), GetSplineParamKey(Context), GetSplineBonesKey(Context))
658   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
660 Иначе
660   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
662     Вызывает SetValue(Context, UE::Groom::Private::GetBoneIndicesKey(), &BoneIndicesKey)
664   Иначе
664     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
666       Вызывает SetValue(Context, UE::Groom::Private::GetBoneWeightsKey(), &BoneWeightsKey)
```

<a id="sym-653645"></a>

## FSplineToLinearSkinWeightsDataflowNode::GetSplineParamKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 670 · function

```
FCollectionAttributeKey FSplineToLinearSkinWeightsDataflowNode::GetSplineParamKey(UE::Dataflow::FContext & Context) const
```

AST · строки 670–680

```
672 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &SplineParamKey, SplineParamKey);
674 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
676   Возвращает UE::Groom::Private::GetSplineParamKey()
679 Возвращает Key
```

<a id="sym-653646"></a>

## FSplineToLinearSkinWeightsDataflowNode::GetSplineBonesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 682 · function

```
FCollectionAttributeKey FSplineToLinearSkinWeightsDataflowNode::GetSplineBonesKey(UE::Dataflow::FContext & Context) const
```

AST · строки 682–692

```
684 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &SplineBonesKey, SplineBonesKey);
686 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
688   Возвращает UE::Groom::Private::GetSplineBonesKey()
691 Возвращает Key
```

<a id="sym-653647"></a>

## FLinearToSplineSkinWeightsDataflowNode::FLinearToSplineSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 694 · function

```
FLinearToSplineSkinWeightsDataflowNode::FLinearToSplineSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 694–705

```
695 Инициализирует — : FDataflowNode(InParam, InGuid)
697 Вызывает RegisterInputConnection(&Collection)
698 Вызывает RegisterInputConnection(&VertexSelection)
699 Вызывает RegisterInputConnection(&BoneIndicesKey).SetCanHidePin(true).SetPinIsHidden(true)
700 Вызывает RegisterInputConnection(&BoneWeightsKey).SetCanHidePin(true).SetPinIsHidden(true)
702 Вызывает RegisterOutputConnection(&Collection, &Collection)
703 Вызывает RegisterOutputConnection(&SplineParamKey)
704 Вызывает RegisterOutputConnection(&SplineBonesKey)
```

<a id="sym-653648"></a>

## FLinearToSplineSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGroomSplineSkinningNode.cpp, строка 707 · function

```
void FLinearToSplineSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 707–734

```
709 Объявляет — using namespace UE::Dataflow;
711 Если (Out->IsA<FManagedArrayCollection>(&Collection))
713   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
715   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(GeometryCollection);
716   Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection);
718   Если (MeshFacade.IsValid() && SkinningFacade.IsValid())
720     Вызывает UE::Groom::Private::ConvertFromLinearToSplineWeights(GeometryCollection, MeshFacade, SkinningFacade, GetValue<FDataflowVertexSelection>(Context, &VertexSelection), UE::Groom::Private::GetSplineParamKey(), UE::Groom::Private::GetSplineBonesKey())
724   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
726 Иначе
726   Если (Out->IsA<FCollectionAttributeKey>(&SplineParamKey))
728     Вызывает SetValue(Context, UE::Groom::Private::GetSplineParamKey(), &SplineParamKey)
730   Иначе
730     Если (Out->IsA<FCollectionAttributeKey>(&SplineBonesKey))
732       Вызывает SetValue(Context, UE::Groom::Private::GetSplineBonesKey(), &SplineBonesKey)
```

<a id="sym-653649"></a>

## UE::Groom::Private::ComputeGuidesMetric

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 11 · function

```
float UE::Groom::Private::ComputeGuidesMetric(const TArray<FVector3f> & PointRestPositions,const TArray<int32> & CurvePointOffsets,const uint32 GuideIndexA,const uint32 GuideIndexB,const float & GuideLengthA,const float & GuideLengthB,const float ShapeWeight,const float ProximityWeight)
```

AST · строки 11–37

```
14 Объявляет — const uint32 PointOffsetA = (GuideIndexA > 0) ? CurvePointOffsets[GuideIndexA-1] : 0;
15 Объявляет — const uint32 PointOffsetB = (GuideIndexB > 0) ? CurvePointOffsets[GuideIndexB-1] : 0;
17 Объявляет — const uint32 NumPointsA = CurvePointOffsets[GuideIndexA] - PointOffsetA;
18 Объявляет — const uint32 NumPointsB = CurvePointOffsets[GuideIndexB] - PointOffsetB;
20 Если (NumPointsA == NumPointsB)
22   Объявляет — float ProximityMetric = 0.0f;
23   Объявляет — float ShapeMetric = 0.0f;
24   Цикл — for(uint32 PointIndex = 0; PointIndex < NumPointsA; ++PointIndex)
26     Объявляет — const FVector3f& GuidePositionA = PointRestPositions[PointIndex+PointOffsetA];
27     Объявляет — const FVector3f& GuidePositionB = PointRestPositions[PointIndex+PointOffsetB];
29     Обновляет ProximityMetric операцией += с (GuidePositionB - GuidePositionA).Size()
30     Обновляет ShapeMetric операцией += с (GuidePositionB - PointRestPositions[PointOffsetB] - GuidePositionA + PointRestPositions[PointOffsetA]).Size()
33   Объявляет — const float MetricScale = 1.0f / (NumPointsA * 0.5f * (GuideLengthA+GuideLengthB));
34   Возвращает FMath::Exp(-ShapeWeight * ShapeMetric * MetricScale) * FMath::Exp(-ProximityWeight * ProximityMetric * MetricScale)
36 Возвращает 0.0f
```

<a id="sym-653650"></a>

## UE::Groom::Private::BuildInternalLODs

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 39 · function

```
void UE::Groom::Private::BuildInternalLODs(const int32 NumObjects,const int32 NumCurves,const TArray<int32> & GeometryCurveOffsets,const TArray<int32> & CurvePointOffsets,const TArray<FVector3f> & PointRestPositions,TArray<int32> & CurveParentIndices,TArray<int32> & CurveLodIndices,const FDataflowCurveSelection & CurveSelection,const bool bValidSelection)
```

AST · строки 39–90

```
43 Вызывает CurveParentIndices.Init(INDEX_NONE, NumCurves)
44 Вызывает CurveLodIndices.Init(INDEX_NONE, NumCurves)
46 Объявляет — uint32 CurveOffset = 0, PointOffset = 0;
47 Цикл — for(int32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex)
49   Объявляет — TArray<float> GuidesLengths;
49   Вызывает GuidesLengths.Init(0.0f, GeometryCurveOffsets[ObjectIndex] - CurveOffset)
50   Цикл — for(int32 GuideIndex = CurveOffset; GuideIndex < GeometryCurveOffsets[ObjectIndex]; ++GuideIndex)
52     Цикл — for(int32 PointIndex = PointOffset+1; PointIndex < CurvePointOffsets[GuideIndex]; ++PointIndex)
54       Обновляет GuidesLengths[GuideIndex-CurveOffset] операцией += с (PointRestPositions[PointIndex]-PointRestPositions[PointIndex-1]).Size()
56     Записывает в PointOffset значение CurvePointOffsets[GuideIndex]
58   Объявляет — const int32 NumObjectLODs = FMath::CeilLogTwo(GuidesLengths.Num());
59   Вызывает ParallelFor(GuidesLengths.Num(), [CurveOffset, &GuidesLengths, &PointRestPositions, &CurvePointOffsets, &CurveParentIndices, &CurveLodIndices, &NumObjectLODs, bValidSelection, &CurveSelection](int32 CurveIndex) { const uint32 GuideIndex = CurveIndex + CurveOffset; if(!bValidSelection || (bValidSelection && (CurveSelection.IsSelected(GuideIndex)))) { const uint32 GuideLod = NumObjectLODs - 1 - FMath::FloorLog2(CurveIndex); const uint32 LodOffset = (GuideLod == NumObjectLODs - 1) ? 0 : 1 << FMath::FloorLog2(CurveIndex); float MinMetric = FLT_MAX; int32 MinParent = INDEX_NONE; for(uint32 ParentIndex = CurveOffset; ParentIndex < CurveOffset+LodOffset; ++ParentIndex) { const float ParentMetric = 1.0f - ComputeGuidesMetric(PointRestPositions, CurvePointOffsets, GuideIndex, ParentIndex, GuidesLengths[CurveIndex], GuidesLengths[ParentIndex-CurveOffset], 1.0f, 1.0f); if (ParentMetric < MinMetric) { MinMetric = ParentMetric; MinParent = ParentIndex; } } CurveParentIndices[GuideIndex] = (MinParent != INDEX_NONE) ? GuideIndex-MinParent : INDEX_NONE; CurveLodIndices[GuideIndex] = GuideLod; } //UE_LOGF(LogTemp, Log, "Guide Index = %d, Num Guides = %d, Num LODs = %d, Guide LOD = %d, LOD Offset = %d, Parent Index = %d", // CurveIndex, GuidesLengths.Num(), NumObjectLODs, GuideLod, LodOffset, MinParent); }, EParallelForFlags::None)
88   Записывает в CurveOffset значение GeometryCurveOffsets[ObjectIndex]
```

<a id="sym-653651"></a>

## UE::Groom::Private::BuildInternalLODs::__anon653be4a30102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 60 · function

```
UE::Groom::Private::BuildInternalLODs::__anon653be4a30102(int32 CurveIndex)
```

Лямбда AST · строки 60–86

```
59 Захват лямбды — [CurveOffset, &GuidesLengths, &PointRestPositions, &CurvePointOffsets, &CurveParentIndices, &CurveLodIndices, &NumObjectLODs, bValidSelection, &CurveSelection]
61 Объявляет — const uint32 GuideIndex = CurveIndex + CurveOffset;
63 Если (!bValidSelection || (bValidSelection && (CurveSelection.IsSelected(GuideIndex))))
65   Объявляет — const uint32 GuideLod = NumObjectLODs - 1 - FMath::FloorLog2(CurveIndex);
66   Объявляет — const uint32 LodOffset = (GuideLod == NumObjectLODs - 1) ? 0 : 1 << FMath::FloorLog2(CurveIndex);
68   Объявляет — float MinMetric = FLT_MAX;
69   Объявляет — int32 MinParent = INDEX_NONE;
70   Цикл — for(uint32 ParentIndex = CurveOffset; ParentIndex < CurveOffset+LodOffset; ++ParentIndex)
72     Объявляет — const float ParentMetric = 1.0f - ComputeGuidesMetric(PointRestPositions, CurvePointOffsets, GuideIndex, ParentIndex, GuidesLengths[CurveIndex], GuidesLengths[ParentIndex-CurveOffset], 1.0f, 1.0f);
74     Если (ParentMetric < MinMetric)
76       Записывает в MinMetric значение ParentMetric
77       Записывает в MinParent значение ParentIndex
80   Записывает в CurveParentIndices[GuideIndex] значение (MinParent != INDEX_NONE) ? GuideIndex-MinParent : INDEX_NONE
81   Записывает в CurveLodIndices[GuideIndex] значение GuideLod
```

<a id="sym-653652"></a>

## UE::Groom::Private::BuildCurvesLODs

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 92 · function

```
void UE::Groom::Private::BuildCurvesLODs(GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurvesFacade,GeometryCollection::Facades::FCollectionCurveHierarchyFacade & HierarchyFacade,const FDataflowCurveSelection & CurveSelection)
```

AST · строки 92–106

```
94 Объявляет — const uint32 NumObjects = CurvesFacade.GetNumGeometry();
96 Объявляет — TArray<int32> CurveParentIndices;
96 Вызывает CurveParentIndices.Init(INDEX_NONE, CurvesFacade.GetNumCurves())
97 Объявляет — TArray<int32> CurveLodIndices;
97 Вызывает CurveLodIndices.Init(INDEX_NONE, CurvesFacade.GetNumCurves())
99 Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
101 Вызывает BuildInternalLODs(CurvesFacade.GetNumGeometry(), CurvesFacade.GetNumCurves(), CurvesFacade.GetGeometryCurveOffsets(), CurvesFacade.GetCurvePointOffsets(), CurvesFacade.GetPointRestPositions(), CurveParentIndices, CurveLodIndices, CurveSelection, bValidSelection)
104 Вызывает HierarchyFacade.SetCurveParentIndices(CurveParentIndices)
105 Вызывает HierarchyFacade.SetCurveLodIndices(CurveLodIndices)
```

<a id="sym-653653"></a>

## UE::Groom::Private::GetCurveParentsKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 108 · function

```
FCollectionAttributeKey UE::Groom::Private::GetCurveParentsKey()
```

AST · строки 108–114

```
110 Объявляет — FCollectionAttributeKey Key;
111 Записывает в Key.Group значение GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString()
112 Записывает в Key.Attribute значение GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveParentIndicesAttribute.ToString()
113 Возвращает Key
```

<a id="sym-653654"></a>

## UE::Groom::Private::GetCurveLodsKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 116 · function

```
FCollectionAttributeKey UE::Groom::Private::GetCurveLodsKey()
```

AST · строки 116–122

```
118 Объявляет — FCollectionAttributeKey Key;
119 Записывает в Key.Group значение GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString()
120 Записывает в Key.Attribute значение GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveLodIndicesAttribute.ToString()
121 Возвращает Key
```

<a id="sym-653655"></a>

## FBuildGuidesLODsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 125 · function

```
void FBuildGuidesLODsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 125–139

```
127 Если (Out->IsA(&Collection))
129   Вызывает SafeForwardInput(Context, &Collection, &Collection)
131 Иначе
131   Если (Out->IsA<FCollectionAttributeKey>(&CurveParentsKey))
133     Вызывает SetValue(Context, UE::Groom::Private::GetCurveParentsKey(), &CurveParentsKey)
135   Иначе
135     Если (Out->IsA<FCollectionAttributeKey>(&CurveLodsKey))
137       Вызывает SetValue(Context, UE::Groom::Private::GetCurveLodsKey(), &CurveLodsKey)
```

<a id="sym-653656"></a>

## FBuildCurveLODsDataflowNode::FBuildCurveLODsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 141 · function

```
FBuildCurveLODsDataflowNode::FBuildCurveLODsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 141–149

```
142 Инициализирует — : FDataflowNode(InParam, InGuid)
144 Вызывает RegisterInputConnection(&Collection)
145 Вызывает RegisterInputConnection(&CurveSelection)
146 Вызывает RegisterOutputConnection(&Collection, &Collection)
147 Вызывает RegisterOutputConnection(&CurveParentsKey)
148 Вызывает RegisterOutputConnection(&CurveLodsKey)
```

<a id="sym-653657"></a>

## FBuildCurveLODsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/BuildGuidesLODsNode.cpp, строка 151 · function

```
void FBuildCurveLODsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 151–177

```
153 Если (Out->IsA<FManagedArrayCollection>(&Collection))
155   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
157   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GeometryCollection);
159   Если (CurvesFacade.IsValid())
161     Объявляет — GeometryCollection::Facades::FCollectionCurveHierarchyFacade HierarchyFacade(GeometryCollection);
162     Вызывает HierarchyFacade.DefineSchema()
164     Вызывает UE::Groom::Private::BuildCurvesLODs(CurvesFacade, HierarchyFacade, GetValue(Context, &CurveSelection))
167   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
169 Иначе
169   Если (Out->IsA<FCollectionAttributeKey>(&CurveParentsKey))
171     Вызывает SetValue(Context, UE::Groom::Private::GetCurveParentsKey(), &CurveParentsKey)
173   Иначе
173     Если (Out->IsA<FCollectionAttributeKey>(&CurveLodsKey))
175       Вызывает SetValue(Context, UE::Groom::Private::GetCurveLodsKey(), &CurveLodsKey)
```

<a id="sym-653658"></a>

## UE::Groom::Private::GenerateGeometryCurves

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GenerateGuidesCurvesNode.cpp, строка 13 · function

```
void UE::Groom::Private::GenerateGeometryCurves(const GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurvesFacade,const FDataflowCurveSelection & CurveSelection,const uint32 GuidesCount,TArray<uint32> & SampleIndices)
```

AST · строки 13–34

```
15 Объявляет — TArray<FVector3f> RootPositions;
16 Вызывает RootPositions.Reserve(CurvesFacade.GetNumCurves())
18 Объявляет — TArray<bool> ValidPoints;
19 Вызывает ValidPoints.Reserve(CurvesFacade.GetNumCurves())
21 Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
21 Операция — ;
23 Объявляет — int32 PointOffset = 0;
24 Цикл — for (int32 CurveIndex = 0; CurveIndex < CurvesFacade.GetNumCurves(); ++CurveIndex)
26   Вызывает RootPositions.Add(CurvesFacade.GetPointRestPositions()[PointOffset])
27   Вызывает ValidPoints.Add( (!bValidSelection || (bValidSelection && CurveSelection.IsSelected(CurveIndex))))
29   Записывает в PointOffset значение CurvesFacade.GetCurvePointOffsets()[CurveIndex]
32 Объявляет — GroomBinding_RBFWeighting::FPointsSampler PointsSampler(ValidPoints, RootPositions.GetData(), GuidesCount);
33 Записывает в SampleIndices значение PointsSampler.SampleIndices
```

<a id="sym-653659"></a>

## UE::Groom::Private::GenerateGeometryPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GenerateGuidesCurvesNode.cpp, строка 36 · function

```
void UE::Groom::Private::GenerateGeometryPoints(const GeometryCollection::Facades::FCollectionCurveGeometryFacade & SourceFacade,const TArray<uint32> & SampleIndices,const bool bMergeCurves,GeometryCollection::Facades::FCollectionCurveGeometryFacade & TargetFacade)
```

AST · строки 36–104

```
39 Объявляет — TArray<TArray<FVector3f>> GeometryPointPositions;
40 Объявляет — TArray<TArray<int32>> GeometryCurvePoints;
41 Объявляет — TArray<TArray<int32>> GeometrySourceIndices;
43 Вызывает GeometryPointPositions.SetNum(SourceFacade.GetNumGeometry())
44 Вызывает GeometryCurvePoints.SetNum(SourceFacade.GetNumGeometry())
45 Вызывает GeometrySourceIndices.SetNum(SourceFacade.GetNumGeometry())
47 Если (bMergeCurves && TargetFacade.GetNumGeometry() == SourceFacade.GetNumGeometry())
49   Объявляет — int32 PointOffset = 0;
50   Объявляет — int32 CurveOffset = 0;
51   Цикл — for (int32 GeometryIndex = 0; GeometryIndex < TargetFacade.GetNumGeometry(); ++GeometryIndex)
53     Цикл — for (int32 CurveIndex = CurveOffset; CurveIndex < TargetFacade.GetGeometryCurveOffsets()[GeometryIndex]; ++CurveIndex)
55       Цикл — for (int32 PointIndex = PointOffset; PointIndex < TargetFacade.GetCurvePointOffsets()[CurveIndex]; ++PointIndex)
57         Вызывает GeometryPointPositions[GeometryIndex].Add(TargetFacade.GetPointRestPositions()[PointIndex])
59       Вызывает GeometryCurvePoints[GeometryIndex].Add(TargetFacade.GetCurvePointOffsets()[CurveIndex]-PointOffset)
60       Вызывает GeometrySourceIndices[GeometryIndex].Add(TargetFacade.GetCurveSourceIndices()[CurveIndex])
61       Записывает в PointOffset значение TargetFacade.GetCurvePointOffsets()[CurveIndex]
63     Записывает в CurveOffset значение TargetFacade.GetGeometryCurveOffsets()[GeometryIndex]
67 Перебор — for(const uint32& SampleIndex : SampleIndices)
69   Объявляет — const int32 PrevPoint = (SampleIndex == 0) ? 0 : SourceFacade.GetCurvePointOffsets()[SampleIndex-1];
70   Объявляет — const int32 NextPoint = SourceFacade.GetCurvePointOffsets()[SampleIndex];
72   Объявляет — const int32 GeometryIndex = SourceFacade.GetCurveGeometryIndices()[SampleIndex];
73   Цикл — for(int32 PointIndex = PrevPoint; PointIndex < NextPoint; ++PointIndex)
75     Вызывает GeometryPointPositions[GeometryIndex].Add(SourceFacade.GetPointRestPositions()[PointIndex])
77   Вызывает GeometryCurvePoints[GeometryIndex].Add(NextPoint-PrevPoint)
78   Вызывает GeometrySourceIndices[GeometryIndex].Add(SourceFacade.GetCurveSourceIndices()[SampleIndex])
81 Объявляет — TArray<FVector3f> PointRestPositions;
82 Объявляет — TArray<int32> GeometryCurveOffsets, CurvePointOffsets, CurveSourceIndices;
83 Объявляет — TArray<FString> GeometryGroupNames;
85 Объявляет — int32 CurveOffset = 0;
86 Объявляет — int32 PointOffset = 0;
87 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < SourceFacade.GetNumGeometry(); ++GeometryIndex)
89   Вызывает PointRestPositions.Append(GeometryPointPositions[GeometryIndex])
90   Цикл — for (int32 CurveIndex = 0; CurveIndex < GeometryCurvePoints[GeometryIndex].Num(); ++CurveIndex)
92     Обновляет PointOffset операцией += с GeometryCurvePoints[GeometryIndex][CurveIndex]
93     Вызывает CurvePointOffsets.Add(PointOffset)
94     Вызывает CurveSourceIndices.Add(GeometrySourceIndices[GeometryIndex][CurveIndex])
96   Обновляет CurveOffset операцией += с GeometryCurvePoints[GeometryIndex].Num()
97   Вызывает GeometryCurveOffsets.Add(CurveOffset)
99   Объявляет — const FString GroupName = SourceFacade.GetGeometryGroupNames()[GeometryIndex];
100   Вызывает GeometryGroupNames.Add(GroupName)
102 Вызывает TargetFacade.InitCurvesCollection(PointRestPositions, CurvePointOffsets, GeometryCurveOffsets, GeometryGroupNames, SourceFacade.GetGeometryCurveThickness(), CurveSourceIndices)
```

<a id="sym-653660"></a>

## FGenerateGuidesCurvesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GenerateGuidesCurvesNode.cpp, строка 109 · function

```
void FGenerateGuidesCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 109–115

```
111 Если (Out->IsA(&Collection))
113   Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-653661"></a>

## FGenerateCurveGeometryDataflowNode::FGenerateCurveGeometryDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GenerateGuidesCurvesNode.cpp, строка 117 · function

```
FGenerateCurveGeometryDataflowNode::FGenerateCurveGeometryDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 117–125

```
118 Инициализирует — : FDataflowNode(InParam, InGuid)
120 Вызывает RegisterInputConnection(&Collection)
121 Вызывает RegisterInputConnection(&SourceCurves)
122 Вызывает RegisterInputConnection(&CurveSelection)
123 Вызывает RegisterInputConnection(&CurveCount).SetCanHidePin(true).SetPinIsHidden(true)
124 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-653662"></a>

## FGenerateCurveGeometryDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GenerateGuidesCurvesNode.cpp, строка 127 · function

```
void FGenerateCurveGeometryDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 127–149

```
129 Если (Out->IsA<FManagedArrayCollection>(&Collection))
131   Объявляет — FManagedArrayCollection TargetCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
132   Объявляет — const FManagedArrayCollection& SourceCollection = GetValue<FManagedArrayCollection>(Context, &SourceCurves);
133   Объявляет — const int32 CountValue = FMath::Max(1, GetValue<int32>(Context, &CurveCount));
134   Объявляет — const FDataflowCurveSelection& DataflowSelection = GetValue<FDataflowCurveSelection>(Context, &CurveSelection);
136   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade SourceFacade(SourceCollection);
138   Если (SourceFacade.IsValid() && CountValue > 0)
140     Объявляет — TArray<uint32> SampleIndices;
141     Вызывает UE::Groom::Private::GenerateGeometryCurves(SourceFacade, DataflowSelection, CountValue, SampleIndices)
143     Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade TargetFacade(TargetCollection);
144     Вызывает UE::Groom::Private::GenerateGeometryPoints(SourceFacade, SampleIndices, bMergeCurves, TargetFacade)
147   Вызывает SetValue(Context, MoveTemp(TargetCollection), &Collection)
```

<a id="sym-653663"></a>

## UE::Groom::Private::BuildCurveCollection

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAssetNode.cpp, строка 15 · function

```
void UE::Groom::Private::BuildCurveCollection(FManagedArrayCollection & GroomCollection,FEditableGroom & EditGroom,const FString & GroomName,const EGroomCollectionType CurvesType,const float CurveThickness)
```

AST · строки 15–67

```
17 Объявляет — TArray<FVector3f> PointRestPositions;
18 Объявляет — TArray<int32> GeometryCurveOffsets;
19 Объявляет — TArray<int32> CurvePointOffsets;
20 Объявляет — TArray<FString> GeometryGroupNames;
21 Объявляет — TArray<float> GeometryCurveThickness;
22 Объявляет — TArray<int32> CurveSourceIndices;
24 Объявляет — uint32 GroupIndex = 0;
25 Перебор — for(FEditableGroomGroup& GroomGroup : EditGroom.Groups)
27   Если (CurvesType == EGroomCollectionType::Guides)
29     Объявляет — int32 CurveIndex = 0;
30     Объявляет — int32 SourceType = static_cast<uint8>(EGroomCollectionType::Guides);
31     Перебор — for (const FEditableHairGuide& EditType : GroomGroup.Guides)
33       Перебор — for(auto& GuidePoint : EditType.ControlPoints)
35         Вызывает PointRestPositions.Add(GuidePoint.Position)
37       Вызывает CurvePointOffsets.Add(PointRestPositions.Num())
38       Вызывает CurveSourceIndices.Add((CurveIndex << 1) | SourceType)
39       Операция — ++CurveIndex
42   Иначе
44     Объявляет — int32 CurveIndex = 0;
45     Объявляет — int32 SourceType = static_cast<uint8>(EGroomCollectionType::Strands);
46     Перебор — for (const FEditableHairStrand& EditType : GroomGroup.Strands)
48       Перебор — for(auto& GuidePoint : EditType.ControlPoints)
50         Вызывает PointRestPositions.Add(GuidePoint.Position)
52       Вызывает CurvePointOffsets.Add(PointRestPositions.Num())
53       Вызывает CurveSourceIndices.Add((CurveIndex << 1) | SourceType)
54       Операция — ++CurveIndex
57   Вызывает GeometryCurveOffsets.Add(CurvePointOffsets.Num())
59   Объявляет — FString GroupName = (CurvesType == EGroomCollectionType::Guides) ? GroomName + TEXT("_Guides") : GroomName + TEXT("_Strands");
60   Обновляет GroupName операцией += с TEXT("_") + GroomGroup.GroupName.ToString()
61   Вызывает GeometryGroupNames.Add(GroupName)
62   Вызывает GeometryCurveThickness.Add(CurveThickness)
63   Операция — ++GroupIndex
65 Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GroomCollection);
66 Вызывает CurvesFacade.InitCurvesCollection(PointRestPositions, CurvePointOffsets, GeometryCurveOffsets, GeometryGroupNames, GeometryCurveThickness, CurveSourceIndices)
```

<a id="sym-653664"></a>

## FGetGroomAssetDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAssetNode.cpp, строка 70 · function

```
void FGetGroomAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 70–77

```
72 Если (Out->IsA<FManagedArrayCollection>(&Collection))
74   Объявляет — FManagedArrayCollection GroomCollection;
75   Вызывает SetValue(Context, MoveTemp(GroomCollection), &Collection)
```

<a id="sym-653665"></a>

## FGetGroomAssetDataflowNode_v2::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAssetNode.cpp, строка 79 · function

```
void FGetGroomAssetDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 79–93

```
81 Если (Out->IsA<TObjectPtr<const UGroomAsset>>(&GroomAsset))
83   Объявляет — TObjectPtr<const UGroomAsset> LocalAsset = GroomAsset;
84   Если (!LocalAsset)
86     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
88       Записывает в LocalAsset значение Cast<UGroomAsset>(EngineContext->Owner)
91   Вызывает SetValue(Context, LocalAsset, &GroomAsset)
```

<a id="sym-653666"></a>

## FGroomAssetToCollectionDataflowNode::FGroomAssetToCollectionDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAssetNode.cpp, строка 95 · function

```
FGroomAssetToCollectionDataflowNode::FGroomAssetToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 95–102

```
96 Инициализирует — : FDataflowNode(InParam, InGuid)
98 Вызывает RegisterInputConnection(&GroomAsset)
99 Вызывает RegisterInputConnection(&CurvesThickness).SetCanHidePin(true).SetPinIsHidden(true)
100 Вызывает RegisterInputConnection(&CurvesType).SetCanHidePin(true).SetPinIsHidden(true)
101 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-653667"></a>

## FGroomAssetToCollectionDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAssetNode.cpp, строка 104 · function

```
void FGroomAssetToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 104–120

```
106 Если (Out->IsA<FManagedArrayCollection>(&Collection))
108   Объявляет — FManagedArrayCollection GroomCollection;
109   Объявляет — FEditableGroom EditGroom;
110   Если (TObjectPtr<const UGroomAsset> InputAsset = GetValue<TObjectPtr<const UGroomAsset>>(Context, &GroomAsset))
112     Объявляет — const float GeometryThickness = GetValue<float>(Context, &CurvesThickness);
113     Вызывает ConvertFromGroomAsset(const_cast<UGroomAsset*>(InputAsset.Get()), &EditGroom, false, false, false)
115     Вызывает UE::Groom::Private::BuildCurveCollection(GroomCollection, EditGroom, InputAsset->GetName(), CurvesType, GeometryThickness)
118   Вызывает SetValue(Context, MoveTemp(GroomCollection), &Collection)
```

<a id="sym-653668"></a>

## FGetGroomAttributesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAttributesNodes.cpp, строка 11 · function

```
void FGetGroomAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 11–18

```
13 Если (Out->IsA<FCollectionAttributeKey>(&AttributeKey))
15   Объявляет — FCollectionAttributeKey Key;
16   Вызывает SetValue(Context, MoveTemp(Key), &AttributeKey)
```

<a id="sym-653669"></a>

## FGetCurveAttributesDataflowNode::FGetCurveAttributesDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAttributesNodes.cpp, строка 20 · function

```
FGetCurveAttributesDataflowNode::FGetCurveAttributesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 20–24

```
21 Инициализирует — : FDataflowNode(InParam, InGuid)
23 Вызывает RegisterOutputConnection(&AttributeKey)
```

<a id="sym-653670"></a>

## FGetCurveAttributesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GetGroomAttributesNodes.cpp, строка 26 · function

```
void FGetCurveAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 26–62

```
28 Если (Out->IsA<FCollectionAttributeKey>(&AttributeKey))
30   Объявляет — FCollectionAttributeKey Key;
32   Объявляет — const FString VertexGroup = FGeometryCollection::VerticesGroup.ToString();
33   Объявляет — const FString CurveGroup = GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString();
34   Если (AttributeType == EGroomAttributeType::KinematicWeights)
36     Записывает в Key.Group значение VertexGroup
37     Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::KinematicWeightAttributeName.ToString()
39   Иначе
39     Если (AttributeType == EGroomAttributeType::BoneIndices)
41       Записывает в Key.Group значение VertexGroup
42       Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneIndicesAttributeName.ToString()
44     Иначе
44       Если (AttributeType == EGroomAttributeType::BoneWeights)
46         Записывает в Key.Group значение VertexGroup
47         Записывает в Key.Attribute значение GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneWeightsAttributeName.ToString()
49       Иначе
49         Если (AttributeType == EGroomAttributeType::CurveLods)
51           Записывает в Key.Group значение CurveGroup
52           Записывает в Key.Attribute значение GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveLodIndicesAttribute.ToString()
54         Иначе
54           Если (AttributeType == EGroomAttributeType::CurveParents)
56             Записывает в Key.Group значение CurveGroup
57             Записывает в Key.Attribute значение GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveParentIndicesAttribute.ToString()
60   Вызывает SetValue(Context, MoveTemp(Key), &AttributeKey)
```

<a id="sym-653671"></a>

## UE::Groom::Private::BuildEditableGuides

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 20 · function

```
void UE::Groom::Private::BuildEditableGuides(const TArray<int32> & ObjectCurveOffsets,const TArray<int32> & CurvePointOffsets,const TArray<FVector3f> & PointRestPositions,const TArray<int32> & CurveStrandIndices,const FEditableGroom & SourceGroom,FEditableGroom & EditGroom)
```

AST · строки 20–74

```
24 Если (SourceGroom.Groups.Num() == EditGroom.Groups.Num())
26   Объявляет — int32 ObjectIndex = 0, CurveIndex = 0;
27   Объявляет — int32 PrevCurve = 0, PrevPoint = 0;
27   Операция — ;
28   Перебор — for (FEditableGroomGroup& Group : EditGroom.Groups)
30     Объявляет — const int32 NextCurve = ObjectCurveOffsets[ObjectIndex];
31     Вызывает Group.Guides.SetNum(NextCurve-PrevCurve)
33     Перебор — for (FEditableHairGuide& Guide : Group.Guides)
35       Объявляет — const int32 NextPoint = CurvePointOffsets[CurveIndex];
36       Объявляет — const int32 SourceType = CurveStrandIndices[CurveIndex] & 1;
37       Объявляет — const int32 SourceCurve = CurveStrandIndices[CurveIndex] >> 1;
39       Вызывает Guide.ControlPoints.Reset()
41       Если ((NextPoint - PrevPoint - 1) > 0)
43         Цикл — for (int32 PointIndex = PrevPoint; PointIndex < NextPoint; ++PointIndex)
45           Вызывает Guide.ControlPoints.Add({ PointRestPositions[PointIndex], FMath::Clamp(static_cast<float>(PointIndex - PrevPoint) / (NextPoint - PrevPoint - 1), 0.f, 1.f) })
50       Объявляет — const FEditableGroomGroup& SourceGroup = SourceGroom.Groups[ObjectIndex];
52       Записывает в Guide.bHasGuideID значение false
53       Записывает в Guide.bHasRootUV значение false
55       Если (SourceType == static_cast<uint8>(EGroomCollectionType::Guides))
57         Если (SourceGroup.Guides.IsValidIndex(SourceCurve))
59           Записывает в Guide.bHasGuideID значение SourceGroup.Guides[SourceCurve].bHasGuideID
60           Записывает в Guide.GuideID значение SourceGroup.Guides[SourceCurve].GuideID
62           Записывает в Guide.bHasRootUV значение SourceGroup.Guides[SourceCurve].bHasRootUV
63           Записывает в Guide.RootUV значение SourceGroup.Guides[SourceCurve].RootUV
67       Записывает в PrevPoint значение NextPoint
68       Операция — ++CurveIndex
70     Записывает в PrevCurve значение NextCurve
71     Операция — ++ObjectIndex
```

<a id="sym-653672"></a>

## UE::Groom::Private::BuildEditableStrands

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 76 · function

```
void UE::Groom::Private::BuildEditableStrands(const TArray<int32> & ObjectCurveOffsets,const TArray<int32> & CurvePointOffsets,const TArray<FVector3f> & PointRestPositions,const TArray<int32> & CurveStrandIndices,const FEditableGroom & SourceGroom,FEditableGroom & EditGroom)
```

AST · строки 76–177

```
80 Если (SourceGroom.Groups.Num() == EditGroom.Groups.Num())
82   Объявляет — int32 ObjectIndex = 0, CurveIndex = 0;
83   Объявляет — int32 PrevCurve = 0, PrevPoint = 0;
84   Перебор — for (FEditableGroomGroup& Group : EditGroom.Groups)
86     Объявляет — const int32 NextCurve = ObjectCurveOffsets[ObjectIndex];
87     Вызывает Group.Strands.SetNum(NextCurve-PrevCurve)
89     Объявляет — const FEditableGroomGroup& SourceGroup = SourceGroom.Groups[ObjectIndex];
91     Перебор — for (FEditableHairStrand& Strand : Group.Strands)
93       Объявляет — const int32 NextPoint = CurvePointOffsets[CurveIndex];
94       Объявляет — const int32 SourceType = CurveStrandIndices[CurveIndex] & 1;
95       Объявляет — const int32 SourceCurve = CurveStrandIndices[CurveIndex] >> 1;
97       Вызывает Strand.ControlPoints.Reset()
99       Если ((NextPoint - PrevPoint - 1) > 0)
101         Цикл — for (int32 PointIndex = PrevPoint; PointIndex < NextPoint; ++PointIndex)
103           Объявляет — FEditableHairStrandControlPoint ControlPoint;
104           Записывает в ControlPoint.Position значение PointRestPositions[PointIndex]
105           Записывает в ControlPoint.U значение static_cast<float>(PointIndex - PrevPoint) / (NextPoint - PrevPoint - 1)
107           Записывает в ControlPoint.bHasAO значение false
108           Записывает в ControlPoint.bHasRoughness значение false
109           Записывает в ControlPoint.bHasColor значение false
111           Если (SourceType == static_cast<uint8>(EGroomCollectionType::Strands))
113             Если (SourceGroup.Strands.IsValidIndex(SourceCurve) && SourceGroup.Strands[SourceCurve].ControlPoints.Num() >= 2)
115               Объявляет — const float SourcePointCoord = (SourceGroup.Strands[SourceCurve].ControlPoints.Num()-1) * ControlPoint.U;
116               Объявляет — const int32 SourcePointIndex = FMath::Floor(SourcePointCoord);
117               Объявляет — const float SourceLerpValue = SourcePointCoord - SourcePointIndex;
119               Объявляет — const uint32 SourcePrevIndex = FMath::Clamp(SourcePointIndex, 0, SourceGroup.Strands[SourceCurve].ControlPoints.Num()-2);
121               Объявляет — const uint32 SourceNextIndex = SourcePrevIndex + 1;
123               Объявляет — const FEditableHairStrandControlPoint& SourcePrevPoint = SourceGroup.Strands[SourceCurve].ControlPoints[SourcePrevIndex];
125               Объявляет — const FEditableHairStrandControlPoint& SourceNextPoint = SourceGroup.Strands[SourceCurve].ControlPoints[SourceNextIndex];
128               Записывает в ControlPoint.Radius значение SourcePrevPoint.Radius * (1.0-SourceLerpValue) + SourceNextPoint.Radius * SourceLerpValue
130               Записывает в ControlPoint.bHasAO значение SourcePrevPoint.bHasAO && SourceNextPoint.bHasAO
131               Записывает в ControlPoint.bHasRoughness значение SourcePrevPoint.bHasRoughness && SourceNextPoint.bHasRoughness
132               Записывает в ControlPoint.bHasColor значение SourcePrevPoint.bHasColor && SourceNextPoint.bHasColor
134               Записывает в ControlPoint.AO значение SourcePrevPoint.AO * (1.0-SourceLerpValue) + SourceNextPoint.AO * SourceLerpValue
135               Записывает в ControlPoint.Roughness значение SourcePrevPoint.Roughness * (1.0-SourceLerpValue) + SourceNextPoint.Roughness * SourceLerpValue
136               Записывает в ControlPoint.BaseColor значение FLinearColor::LerpUsingHSV(SourcePrevPoint.BaseColor, SourceNextPoint.BaseColor, SourceLerpValue)
139           Вызывает Strand.ControlPoints.Add(ControlPoint)
143       Записывает в Strand.bHasStrandID значение false
144       Записывает в Strand.bHasRootUV значение false
145       Записывает в Strand.bHasClosestGuide значение false
146       Записывает в Strand.bHasClumpID значение false
148       Если (SourceType == static_cast<uint8>(EGroomCollectionType::Strands))
150         Если (SourceGroup.Strands.IsValidIndex(SourceCurve))
152           Записывает в Strand.bHasStrandID значение SourceGroup.Strands[SourceCurve].bHasStrandID
153           Записывает в Strand.StrandID значение SourceGroup.Strands[SourceCurve].StrandID
155           Записывает в Strand.bHasRootUV значение SourceGroup.Strands[SourceCurve].bHasRootUV
156           Записывает в Strand.RootUV значение SourceGroup.Strands[SourceCurve].RootUV
158           Записывает в Strand.bHasClumpID значение SourceGroup.Strands[SourceCurve].bHasClumpID
159           Записывает в Strand.ClumpID значение SourceGroup.Strands[SourceCurve].ClumpID
161           Записывает в Strand.bHasClosestGuide значение SourceGroup.Strands[SourceCurve].bHasClosestGuide
162           Цикл — for (uint32 GuideIndex = 0; GuideIndex < 3; ++GuideIndex)
164             Записывает в Strand.GuideIDs[GuideIndex] значение SourceGroup.Strands[SourceCurve].GuideIDs[GuideIndex]
165             Записывает в Strand.GuideWeights[GuideIndex] значение SourceGroup.Strands[SourceCurve].GuideWeights[GuideIndex]
170       Записывает в PrevPoint значение NextPoint
171       Операция — ++CurveIndex
173     Записывает в PrevCurve значение NextCurve
174     Операция — ++ObjectIndex
```

<a id="sym-653673"></a>

## UE::Groom::Private::CopyCollectionAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 179 · function

```
void UE::Groom::Private::CopyCollectionAttribute(const FManagedArrayCollection * InputCollection,FManagedArrayCollection * OutputCollection,const FCollectionAttributeKey & AttributeToCopy,const FString & GroupPrefix)
```

AST · строки 179–199

```
182 Объявляет — const FName AttributeName(AttributeToCopy.Attribute);
183 Объявляет — const FName SourceGroup(AttributeToCopy.Group);
184 Объявляет — const FName TargetGroup( GroupPrefix + AttributeToCopy.Group);
186 Если (InputCollection->HasGroup(SourceGroup))
188   Если (!OutputCollection->HasGroup(TargetGroup))
190     Вызывает OutputCollection->AddGroup(TargetGroup)
192   Если (InputCollection->NumElements(SourceGroup) != OutputCollection->NumElements(TargetGroup))
194     Вызывает OutputCollection->EmptyGroup(TargetGroup)
195     Вызывает OutputCollection->AddElements(InputCollection->NumElements(SourceGroup), TargetGroup)
197   Вызывает OutputCollection->CopyAttribute(*InputCollection, AttributeName, AttributeName, SourceGroup, TargetGroup)
```

<a id="sym-653674"></a>

## UE::Groom::Private::CopyCollectionAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 201 · function

```
void UE::Groom::Private::CopyCollectionAttributes(const FManagedArrayCollection * InputCollection,FManagedArrayCollection * OutputCollection,const TArray<FCollectionAttributeKey> & AttributesToCopy=TArray<FCollectionAttributeKey> ())
```

AST · строки 201–208

```
204 Перебор — for(const FCollectionAttributeKey& AttributeToCopy : AttributesToCopy)
206   Вызывает CopyCollectionAttribute(InputCollection, OutputCollection, AttributeToCopy, "")
```

<a id="sym-653675"></a>

## UE::Groom::Private::BuildVerticesAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 211 · function

```
void UE::Groom::Private::BuildVerticesAttribute(const FManagedArrayCollection & InCollection,FManagedArrayCollection * OutCollection,const int32 NumPoints,const FName & AttributeName,const FName & VerticesGroup,const FName & PointsGroup)
```

AST · строки 211–228

```
213 Объявляет — const TManagedArray<AttributeType>& VerticesAttribute = InCollection.GetAttribute<AttributeType>(AttributeName, VerticesGroup);
214 Если (OutCollection->NumElements(PointsGroup) != NumPoints)
216   Если (OutCollection->NumElements(PointsGroup) > 0)
218     Вызывает OutCollection->EmptyGroup(PointsGroup)
220   Вызывает OutCollection->AddElements(NumPoints, PointsGroup)
222 Объявляет — TManagedArray<AttributeType>& PointsAttribute = OutCollection->AddAttribute<AttributeType>(AttributeName, PointsGroup);
224 Цикл — for(int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
226   Записывает в PointsAttribute[PointIndex] значение VerticesAttribute[2*PointIndex]
```

<a id="sym-653676"></a>

## UE::Groom::Private::BuildVerticesArray

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 231 · function

```
void UE::Groom::Private::BuildVerticesArray(const FManagedArrayCollection & InCollection,FManagedArrayCollection * OutCollection,const int32 NumPoints,const FName & AttributeName,const FName & VerticesGroup,const FName & PointsGroup,const AttributeType DefaultValue)
```

AST · строки 231–252

```
234 Объявляет — const TManagedArray<TArray<AttributeType>>& VerticesArray = InCollection.GetAttribute<TArray<AttributeType>>(AttributeName, VerticesGroup);
235 Если (OutCollection->NumElements(PointsGroup) != NumPoints)
237   Если (OutCollection->NumElements(PointsGroup) > 0)
239     Вызывает OutCollection->EmptyGroup(PointsGroup)
241   Вызывает OutCollection->AddElements(NumPoints, PointsGroup)
243 Объявляет — TManagedArray<CompressedType>& PointsAttribute = OutCollection->AddAttribute<CompressedType>(AttributeName, PointsGroup);
245 Цикл — for(int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
247   Цикл — for(int32 ElemIndex = 0; ElemIndex < NumElements; ++ElemIndex)
249     Записывает в PointsAttribute[PointIndex][ElemIndex] значение VerticesArray[2*PointIndex].IsValidIndex(ElemIndex) ? VerticesArray[2*PointIndex][ElemIndex] : DefaultValue
```

<a id="sym-653677"></a>

## UE::Groom::Private::TransferVerticesAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 254 · function

```
void UE::Groom::Private::TransferVerticesAttribute(const FManagedArrayCollection & InCollection,FManagedArrayCollection * OutCollection,const FCollectionAttributeKey & AttributeToCopy,const int32 NumPoints,const FName & PointsGroup)
```

AST · строки 254–316

```
257 Объявляет — const FName AttributeName(AttributeToCopy.Attribute);
258 Объявляет — const FName VerticesGroup(AttributeToCopy.Group);
260 Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FFloatType)
262   Вызывает BuildVerticesAttribute<float>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
264 Иначе
264   Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FVector4fType)
266     Вызывает BuildVerticesAttribute<FVector4f>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
268   Иначе
268     Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FVectorType)
270       Вызывает BuildVerticesAttribute<FVector3f>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
272     Иначе
272       Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FVector2DType)
274         Вызывает BuildVerticesAttribute<FVector2f>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
276 Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FInt32Type)
278   Вызывает BuildVerticesAttribute<int32>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
280 Иначе
280   Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FIntVector4Type)
282     Вызывает BuildVerticesAttribute<FIntVector4>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
284   Иначе
284     Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FIntVectorType)
286       Вызывает BuildVerticesAttribute<FIntVector3>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
288     Иначе
288       Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FIntVector2Type)
290         Вызывает BuildVerticesAttribute<FIntVector2>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
292       Иначе
292         Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FBoolType)
294           Вызывает BuildVerticesAttribute<bool>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
296         Иначе
296           Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FLinearColorType)
298             Вызывает BuildVerticesAttribute<FLinearColor>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
300           Иначе
300             Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FQuatType)
302               Вызывает BuildVerticesAttribute<FQuat4f>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
304             Иначе
304               Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FTransform3fType)
306                 Вызывает BuildVerticesAttribute<FTransform3f>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup)
308               Иначе
308                 Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FInt32ArrayType)
310                   Вызывает BuildVerticesArray<int32,FIntVector4,4>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup, INDEX_NONE)
312                 Иначе
312                   Если (InCollection.GetAttributeType(AttributeName, VerticesGroup) == EManagedArrayType::FFloatArrayType)
314                     Вызывает BuildVerticesArray<float,FVector4f,4>(InCollection, OutCollection, NumPoints, AttributeName, VerticesGroup, PointsGroup, 0.0f)
```

<a id="sym-653678"></a>

## UE::Groom::Private::TransferVerticesAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 318 · function

```
void UE::Groom::Private::TransferVerticesAttributes(const FManagedArrayCollection & InCollection,FManagedArrayCollection * OutCollection,const int32 NumPoints,const TArray<FName> & AttributesToSkip,const FName & VerticesGroup,const FName & PointsGroup)
```

AST · строки 318–331

```
322 Объявляет — const TArray<FName> AttributeNames = InCollection.AttributeNames(VerticesGroup);
323 Перебор — for(const FName& AttributeName : AttributeNames)
325   Если (!AttributesToSkip.Contains(AttributeName))
327     Объявляет — FCollectionAttributeKey AttributeKey(AttributeName.ToString(),VerticesGroup.ToString());
328     Вызывает TransferVerticesAttribute(InCollection, OutCollection, AttributeKey, NumPoints, PointsGroup)
```

<a id="sym-653679"></a>

## UE::Groom::Private::RegisterSkeletalMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 333 · function

```
void UE::Groom::Private::RegisterSkeletalMeshes(const FManagedArrayCollection & InCollection,const FName & SkelMeshAttribute,const FName & MeshLODAttribute,const FName & GeometryGroup,const int32 NumGeometry,UGroomAsset * GroomAsset)
```

AST · строки 333–346

```
335 Объявляет — const TManagedArray<TObjectPtr<UObject>>& ObjectSkeletalMeshes = InCollection.GetAttribute<TObjectPtr<UObject>>(SkelMeshAttribute, GeometryGroup);
338 Объявляет — const TManagedArray<int32>& ObjectMeshLODs = InCollection.GetAttribute<int32>(MeshLODAttribute, GeometryGroup);
341 Цикл — for(int32 GroupIndex = 0; GroupIndex < NumGeometry; ++GroupIndex)
343   Вызывает GroomAsset->GetDataflowSettings().SetSkeletalMesh(GroupIndex, Cast<USkeletalMesh>(ObjectSkeletalMeshes[GroupIndex]), ObjectMeshLODs[GroupIndex])
```

<a id="sym-653680"></a>

## UE::Groom::Private::TransferCurvesAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 348 · function

```
void UE::Groom::Private::TransferCurvesAttributes(const FManagedArrayCollection & InCollection,FManagedArrayCollection * OutCollection,const TArray<FCollectionAttributeKey> & ExternalAttributes,const TArray<FCollectionAttributeKey> & InternalAttributes,const FString & GroupPrefix)
```

AST · строки 348–379

```
351 Объявляет — const FName PointsGroup(GroupPrefix + GeometryCollection::Facades::FCollectionCurveGeometryFacade::PointsGroup.ToString());
352 Объявляет — const int32 NumPoints = InCollection.NumElements(FGeometryCollection::VerticesGroup) / 2;
354 Объявляет — auto AddAttributeKeys = [&InCollection, &OutCollection, &GroupPrefix, &PointsGroup, &NumPoints](const TArray<FCollectionAttributeKey>& AttributeKeys) { for (const FCollectionAttributeKey& AttributeKey : AttributeKeys) { if(InCollection.HasAttribute(FName(AttributeKey.Attribute), FName(AttributeKey.Group))) { if (AttributeKey.Group == GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup || AttributeKey.Group == GeometryCollection::Facades::FCollectionCurveGeometryFacade::PointsGroup) { CopyCollectionAttribute(&InCollection, OutCollection, AttributeKey, GroupPrefix); } else if (AttributeKey.Group == FGeometryCollection::GeometryGroup) { CopyCollectionAttribute(&InCollection, OutCollection, AttributeKey, GroupPrefix); } else if(AttributeKey.Group == FGeometryCollection::VerticesGroup) { TransferVerticesAttribute(InCollection, OutCollection, AttributeKey, NumPoints, PointsGroup); } } } };
377 Вызывает AddAttributeKeys(ExternalAttributes)
378 Вызывает AddAttributeKeys(InternalAttributes)
```

<a id="sym-653681"></a>

## UE::Groom::Private::TransferCurvesAttributes::__anonf907c2400102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 355 · function

```
UE::Groom::Private::TransferCurvesAttributes::__anonf907c2400102(const TArray<FCollectionAttributeKey>& AttributeKeys)
```

Лямбда AST · строки 355–375

```
354 Захват лямбды — [&InCollection, &OutCollection, &GroupPrefix, &PointsGroup, &NumPoints]
356 Перебор — for (const FCollectionAttributeKey& AttributeKey : AttributeKeys)
358   Если (InCollection.HasAttribute(FName(AttributeKey.Attribute), FName(AttributeKey.Group)))
360     Если (AttributeKey.Group == GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup || AttributeKey.Group == GeometryCollection::Facades::FCollectionCurveGeometryFacade::PointsGroup)
363       Вызывает CopyCollectionAttribute(&InCollection, OutCollection, AttributeKey, GroupPrefix)
365     Иначе
365       Если (AttributeKey.Group == FGeometryCollection::GeometryGroup)
367         Вызывает CopyCollectionAttribute(&InCollection, OutCollection, AttributeKey, GroupPrefix)
369       Иначе
369         Если (AttributeKey.Group == FGeometryCollection::VerticesGroup)
371           Вызывает TransferVerticesAttribute(InCollection, OutCollection, AttributeKey, NumPoints, PointsGroup)
```

<a id="sym-653682"></a>

## FGroomAssetTerminalDataflowNode::FGroomAssetTerminalDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 382 · function

```
FGroomAssetTerminalDataflowNode::FGroomAssetTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 382–389

```
383 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
385 Записывает в DataflowAssetWeakPtr значение Cast<UDataflow>(InParam.OwningObject)
387 Вызывает RegisterInputConnection(&Collection)
388 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-653683"></a>

## FGroomAssetTerminalDataflowNode::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 391 · function

```
void FGroomAssetTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-653684"></a>

## FGroomAssetTerminalDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 395 · function

```
void FGroomAssetTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 395–401

```
397 Если (Out->IsA<FManagedArrayCollection>(&Collection))
399   Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-653685"></a>

## FGroomAssetTerminalDataflowNode_v2::FGroomAssetTerminalDataflowNode_v2

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 403 · function

```
FGroomAssetTerminalDataflowNode_v2::FGroomAssetTerminalDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 403–410

```
404 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
406 Записывает в DataflowAssetWeakPtr значение Cast<UDataflow>(InParam.OwningObject)
408 Вызывает RegisterInputConnection(&GuidesCollection)
409 Вызывает RegisterInputConnection(&StrandsCollection)
```

<a id="sym-653686"></a>

## FGroomAssetTerminalDataflowNode_v2::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 412 · function

```
void FGroomAssetTerminalDataflowNode_v2::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 412–501

```
414 Если (UGroomAsset* GroomAsset = Cast<UGroomAsset>(Asset.Get()))
416   Объявляет — const FManagedArrayCollection& GroomStrands = GetValue<FManagedArrayCollection>(Context, &StrandsCollection);
417   Объявляет — const FManagedArrayCollection& GroomGuides = GetValue<FManagedArrayCollection>(Context, &GuidesCollection);
419   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade GuidesFacade(GroomGuides);
420   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade StrandsFacade(GroomStrands);
422   Если (GuidesFacade.IsValid() || StrandsFacade.IsValid())
424     Объявляет — FManagedArrayCollection* OutCollection = new FManagedArrayCollection();
426     Объявляет — TArray<FCollectionAttributeKey> SkinningAttributes = { {GeometryCollection::Facades::FVertexBoneWeightsFacade::KinematicWeightAttributeName.ToString(), FGeometryCollection::VerticesGroup.ToString()}, {GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneIndicesAttributeName.ToString(), FGeometryCollection::VerticesGroup.ToString()}, {GeometryCollection::Facades::FVertexBoneWeightsFacade::BoneWeightsAttributeName.ToString(), FGeometryCollection::VerticesGroup.ToString()}};
431     Объявляет — TArray<FCollectionAttributeKey> HierarchyAttributes = { {GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveParentIndicesAttribute.ToString(), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString()}, {GeometryCollection::Facades::FCollectionCurveHierarchyFacade::CurveLodIndicesAttribute.ToString(), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString()}};
435     Объявляет — TArray<FCollectionAttributeKey> ExternalAttributes;
436     Цикл — for(int32 AttributeIndex = 0; AttributeIndex < AttributeKeys.Num(); ++AttributeIndex)
438       Вызывает ExternalAttributes.Add(GetValue<FCollectionAttributeKey>(Context, GetConnectionReference(AttributeIndex)))
441     Объявляет — TArray<FCollectionAttributeKey> InternalAttributes;
445     Объявляет — FEditableGroom EditGroom;
446     Вызывает ConvertFromGroomAsset(const_cast<UGroomAsset*>(GroomAsset), &EditGroom, false, false, false)
447     Объявляет — FEditableGroom SourceGroom = EditGroom;
449     Если (StrandsFacade.IsValid())
451       Вызывает UE::Groom::Private::TransferCurvesAttributes(GroomStrands, OutCollection, ExternalAttributes, InternalAttributes, FString("Strands"))
453       Если (StrandsFacade.GetNumGeometry() == EditGroom.Groups.Num())
456         Вызывает UE::Groom::Private::BuildEditableStrands(StrandsFacade.GetGeometryCurveOffsets(), StrandsFacade.GetCurvePointOffsets(), StrandsFacade.GetPointRestPositions(), StrandsFacade.GetCurveSourceIndices(), SourceGroom, EditGroom)
460     Если (GuidesFacade.IsValid())
462       Вызывает UE::Groom::Private::TransferCurvesAttributes(GroomGuides, OutCollection, ExternalAttributes, InternalAttributes, FString("Guides"))
464       Если (GuidesFacade.GetNumGeometry() == EditGroom.Groups.Num())
467         Вызывает UE::Groom::Private::BuildEditableGuides(GuidesFacade.GetGeometryCurveOffsets(), GuidesFacade.GetCurvePointOffsets(), GuidesFacade.GetPointRestPositions(), GuidesFacade.GetCurveSourceIndices(), SourceGroom, EditGroom)
473     Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({ GroomAsset })
476     Вызывает ConvertToGroomAsset(const_cast<UGroomAsset*>(GroomAsset), &EditGroom, EEditableGroomOperations::ControlPoints_Modified)
479     Перебор — for(FHairGroupsInterpolation& GroupInterpolation : GroomAsset->GetHairGroupsInterpolation())
481       Записывает в GroupInterpolation.InterpolationSettings.GuideType значение EGroomGuideType::Imported
484     Вызывает GroomAsset->GetDataflowSettings().SetRestCollection(OutCollection)
485     Вызывает GroomAsset->GetDataflowSettings().InitSkeletalMeshes(GuidesFacade.GetNumGeometry())
487     Если (GroomGuides.HasAttribute(GeometryCollection::Facades::FVertexBoneWeightsFacade::SkeletalMeshAttributeName, FGeometryCollection::GeometryGroup))
489       Вызывает UE::Groom::Private::RegisterSkeletalMeshes(GroomGuides, GeometryCollection::Facades::FVertexBoneWeightsFacade::SkeletalMeshAttributeName, GeometryCollection::Facades::FVertexBoneWeightsFacade::GeometryLODAttributeName, FName(FGeometryCollection::GeometryGroup), GuidesFacade.GetNumGeometry(), GroomAsset)
493     Иначе
493       Если (GroomStrands.HasAttribute(GeometryCollection::Facades::FVertexBoneWeightsFacade::SkeletalMeshAttributeName, FGeometryCollection::GeometryGroup))
495         Вызывает UE::Groom::Private::RegisterSkeletalMeshes(GroomStrands, GeometryCollection::Facades::FVertexBoneWeightsFacade::SkeletalMeshAttributeName, GeometryCollection::Facades::FVertexBoneWeightsFacade::GeometryLODAttributeName, FName(FGeometryCollection::GeometryGroup), StrandsFacade.GetNumGeometry(), GroomAsset)
```

<a id="sym-653687"></a>

## FGroomAssetTerminalDataflowNode_v2::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 503 · function

```
void FGroomAssetTerminalDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 503–504

```
504 Пустое тело функции.
```

<a id="sym-653688"></a>

## FGroomAssetTerminalDataflowNode_v2::GetConnectionReference

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 506 · function

```
UE::Dataflow::TConnectionReference<FCollectionAttributeKey> FGroomAssetTerminalDataflowNode_v2::GetConnectionReference(int32 Index) const
```

AST · строки 506–509

```
508 Возвращает { &AttributeKeys[Index], Index, &AttributeKeys }
```

<a id="sym-653689"></a>

## FGroomAssetTerminalDataflowNode_v2::AddPins

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 511 · function

```
TArray<UE::Dataflow::FPin> FGroomAssetTerminalDataflowNode_v2::AddPins()
```

AST · строки 511–520

```
513 Объявляет — const int32 Index = AttributeKeys.AddDefaulted();
514 Объявляет — FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
517 Вызывает AttributeNames.SetNum(AttributeKeys.Num())
519 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-653690"></a>

## FGroomAssetTerminalDataflowNode_v2::GetPinsToRemove

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 522 · function

```
TArray<UE::Dataflow::FPin> FGroomAssetTerminalDataflowNode_v2::GetPinsToRemove() const
```

AST · строки 522–531

```
524 Объявляет — const int32 Index = AttributeKeys.Num() - 1;
525 Вызывает check(AttributeKeys.IsValidIndex(Index))
526 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
528   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
530 Возвращает Super::GetPinsToRemove()
```

<a id="sym-653691"></a>

## FGroomAssetTerminalDataflowNode_v2::OnPinRemoved

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 533 · function

```
void FGroomAssetTerminalDataflowNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 533–549

```
535 Объявляет — const int32 Index = AttributeKeys.Num() - 1;
536 Вызывает check(AttributeKeys.IsValidIndex(Index))
537 Ветка препроцессора — #if DO_CHECK
538   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
539   Вызывает check(Input)
540   Вызывает check(Input->GetName() == Pin.Name)
541   Вызывает check(Input->GetType() == Pin.Type)
543 Вызывает AttributeKeys.SetNum(Index)
546 Вызывает AttributeNames.SetNum(AttributeKeys.Num())
548 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-653692"></a>

## FGroomAssetTerminalDataflowNode_v2::PostSerialize

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 551 · function

```
void FGroomAssetTerminalDataflowNode_v2::PostSerialize(const FArchive & Ar)
```

AST · строки 551–589

```
556 Если (Ar.IsLoading())
558   Вызывает check(AttributeKeys.Num() >= 0)
560   Цикл — for (int32 Index = 0; Index < AttributeKeys.Num(); ++Index)
562     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
564   Если (Ar.IsTransacting())
567     Объявляет — const int32 NumAttributeInputs = (GetNumInputs() - NumOtherInputs);
568     Объявляет — const int32 NumInputs = AttributeKeys.Num();
569     Если (NumAttributeInputs > NumInputs)
573       Вызывает AttributeKeys.SetNum(NumAttributeInputs)
574       Цикл — for (int32 Index = NumInputs; Index < AttributeKeys.Num(); ++Index)
576         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
578       Вызывает AttributeKeys.SetNum(NumInputs)
581   Иначе
583     Вызывает ensureAlways(AttributeKeys.Num() + NumOtherInputs == GetNumInputs())
586   Вызывает AttributeNames.SetNum(AttributeKeys.Num())
587   Вызывает SyncInputNames()
```

<a id="sym-653693"></a>

## FGroomAssetTerminalDataflowNode_v2::ShouldInvalidateOnPropertyChanged

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 591 · function

```
bool FGroomAssetTerminalDataflowNode_v2::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 591–599

```
593 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FGroomAssetTerminalDataflowNode_v2, AttributeNames))
596   Возвращает false
598 Возвращает Super::ShouldInvalidateOnPropertyChanged(InPropertyChangedEvent)
```

<a id="sym-653694"></a>

## FGroomAssetTerminalDataflowNode_v2::OnPropertyChanged

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 601 · function

```
void FGroomAssetTerminalDataflowNode_v2::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 601–607

```
603 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FGroomAssetTerminalDataflowNode_v2, AttributeNames))
605   Вызывает SyncInputNames()
```

<a id="sym-653695"></a>

## FGroomAssetTerminalDataflowNode_v2::SupportsDropConnectionOnNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 609 · function

```
bool FGroomAssetTerminalDataflowNode_v2::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 609–616

```
611 Если (TypeName == UE::Groom::Private::AttributeKeyTypeName && Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
613   Возвращает true
615 Возвращает false
```

<a id="sym-653696"></a>

## FGroomAssetTerminalDataflowNode_v2::OnDropConnectionOnNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 618 · function

```
const FDataflowConnection * FGroomAssetTerminalDataflowNode_v2::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

AST · строки 618–643

```
620 Если (DroppedConnection.GetType() == UE::Groom::Private::AttributeKeyTypeName && DroppedConnection.GetDirection() == UE::Dataflow::FPin::EDirection::OUTPUT)
623   Вызывает AttributeNames.SetNum(AttributeKeys.Num())
625   Объявляет — const int32 Index = AttributeKeys.AddDefaulted();
626   Объявляет — FDataflowInput& NewInput = RegisterInputArrayConnection(GetConnectionReference(Index));
629   Объявляет — const FProperty* DroppedProperty = DroppedConnection.GetProperty();
630   Объявляет — const FName DroppedDisplayName = DroppedProperty ? FName(DroppedProperty->GetDisplayNameText().ToString()) : DroppedConnection.GetName();
634   Объявляет — const FName NewName = GenerateUniqueInputName(DroppedDisplayName);
635   Если (!NewName.IsNone())
637     Вызывает AttributeNames.Add(NewName)
638     Вызывает NewInput.SetName(NewName)
640   Возвращает &NewInput
642 Возвращает nullptr
```

<a id="sym-653697"></a>

## FGroomAssetTerminalDataflowNode_v2::SyncInputNames

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 645 · function

```
void FGroomAssetTerminalDataflowNode_v2::SyncInputNames()
```

AST · строки 645–672

```
647 Объявляет — bool bChanged = false;
648 Цикл — for (int32 KeyIndex = 0; KeyIndex < AttributeKeys.Num(); ++KeyIndex)
650   Если (FDataflowInput* Input = FindInput(GetConnectionReference(KeyIndex)))
652     Если (AttributeNames.IsValidIndex(KeyIndex) && Input->GetName() != AttributeNames[KeyIndex])
654       Объявляет — const FName UniqueName = GenerateUniqueInputName(AttributeNames[KeyIndex]);
655       Если (!UniqueName.IsNone())
657         Вызывает Input->SetName(UniqueName)
658         Записывает в bChanged значение true
665 Если (bChanged)
667   Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
669     Вызывает DataflowAsset->RefreshEdNodeByGuid(GetGuid())
```

<a id="sym-653698"></a>

## FGroomAssetTerminalDataflowNode_v2::GenerateUniqueInputName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomAssetTerminalNode.cpp, строка 674 · function

```
FName FGroomAssetTerminalDataflowNode_v2::GenerateUniqueInputName(FName BaseName) const
```

AST · строки 674–687

```
676 Если (BaseName.IsNone())
678   Возвращает BaseName
680 Объявляет — FName NewName = BaseName;
681 Объявляет — int32 SuffixNumber = 1;
682 Цикл с условием — while (FindInput(NewName) != nullptr)
684   Вызывает NewName.SetNumber(SuffixNumber++)
686 Возвращает NewName
```

<a id="sym-653699"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 16 · function

```
FName UE::Groom::FGroomDataflowSimulationVisualization::GetName() const
```

AST · строки 16–19

```
18 Возвращает Name
```

<a id="sym-653700"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::FGroomDataflowSimulationVisualization

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 21 · function

```
UE::Groom::FGroomDataflowSimulationVisualization::FGroomDataflowSimulationVisualization()
```

AST · строки 21–24

```
23 Вызывает VisualizationFlags.Init(false, static_cast<uint8>(EGroomViewMode::Count))
```

<a id="sym-653701"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 26 · function

```
void UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu(const TSharedPtr<FDataflowSimulationViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

AST · строки 26–106

```
28 Если (ViewportClient)
30   Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = ViewportClient->GetDataflowEditorToolkit().Pin())
32     Если (const TSharedPtr<FDataflowSimulationScene>& SimulationScene = Toolkit->GetSimulationScene())
34       Если (const UGroomComponent* GroomComponent = GetGroomComponent(SimulationScene.Get()))
36         Объявляет — constexpr uint8 NumFlags = static_cast<uint8>(EGroomViewMode::Count);
37         Объявляет — auto AddSimulationVisualisation = [this, &ViewportClient , &MenuBuilder, NumFlags](const TAttribute<FText>& FlagLabel, const EGroomViewMode ViewMode) { const uint8 FlagIndex = static_cast<uint8>(ViewMode); // Handler for visualization entry being clicked const FExecuteAction ExecuteAction = FExecuteAction::CreateLambda([this, FlagIndex, ViewMode, ViewportClient]() { VisualizationFlags[FlagIndex] = !VisualizationFlags[FlagIndex]; if (VisualizationFlags[FlagIndex]) { ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(ViewMode)); for (int32 OtherIndex = 0; OtherIndex < NumFlags; ++OtherIndex) { if (OtherIndex != FlagIndex) { VisualizationFlags[OtherIndex] = false; } } } else { ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(EGroomViewMode::None)); } }); // Check state function for visualization entries const FIsActionChecked IsActionChecked = FIsActionChecked::CreateLambda([this, FlagIndex]() { return VisualizationFlags[FlagIndex]; }); const FUIAction Action(ExecuteAction, FCanExecuteAction(), IsActionChecked); // Add menu entry MenuBuilder.AddMenuEntry(FlagLabel, FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton); };
74         Объявляет — bool bEnableGuidesVisualisation = false;
75         Если (TObjectPtr<UGroomAsset> GroomAsset = GroomComponent->GroomAsset)
77           Цикл — for (int32 GroupIndex = 0; GroupIndex < GroomAsset->GetNumHairGroups(); ++GroupIndex)
79             Если (GroomAsset->IsSimulationEnable(GroupIndex, INDEX_NONE) || GroomAsset->IsDeformationEnable(GroupIndex))
81               Записывает в bEnableGuidesVisualisation значение true
82               Выходит из ближайшего цикла или switch — break;
87         Вызывает MenuBuilder.BeginSection(TEXT("GroomSimulation_Visualizations"), LOCTEXT("GroomSimulationVisualization", "Groom Simulation Visualization"))
89         Если (bEnableGuidesVisualisation)
91           Вызывает AddSimulationVisualisation(LOCTEXT("DeformedGuides", "Deformed guides"), EGroomViewMode::SimHairStrands)
92           Вызывает AddSimulationVisualisation(LOCTEXT("GuidesInfluence", "Guides influence"), EGroomViewMode::RenderHairStrands)
94         Вызывает AddSimulationVisualisation(LOCTEXT("StrandsGroups", "Strands groups"), EGroomViewMode::Group)
95         Вызывает AddSimulationVisualisation(LOCTEXT("StrandsClumps", "Strands clumps"), EGroomViewMode::ClumpID)
96         Вызывает AddSimulationVisualisation(LOCTEXT("StrandsClusters", "Strands clusters"), EGroomViewMode::Cluster)
97         Вызывает AddSimulationVisualisation(LOCTEXT("MeshProjection", "Mesh projection"), EGroomViewMode::MeshProjection)
98         Вызывает AddSimulationVisualisation(LOCTEXT("CardsGuides", "Cards guides"), EGroomViewMode::CardGuides)
99         Вызывает AddSimulationVisualisation(LOCTEXT("LODColoration", "LOD Coloration"), EGroomViewMode::LODColoration)
101         Вызывает MenuBuilder.EndSection()
```

<a id="sym-653702"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 38 · function

```
UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102(const TAttribute<FText>& FlagLabel, const EGroomViewMode ViewMode)
```

Лямбда AST · строки 38–72

```
37 Захват лямбды — [this, &ViewportClient , &MenuBuilder, NumFlags]
39 Объявляет — const uint8 FlagIndex = static_cast<uint8>(ViewMode);
42 Объявляет — const FExecuteAction ExecuteAction = FExecuteAction::CreateLambda([this, FlagIndex, ViewMode, ViewportClient]() { VisualizationFlags[FlagIndex] = !VisualizationFlags[FlagIndex]; if (VisualizationFlags[FlagIndex]) { ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(ViewMode)); for (int32 OtherIndex = 0; OtherIndex < NumFlags; ++OtherIndex) { if (OtherIndex != FlagIndex) { VisualizationFlags[OtherIndex] = false; } } } else { ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(EGroomViewMode::None)); } });
63 Объявляет — const FIsActionChecked IsActionChecked = FIsActionChecked::CreateLambda([this, FlagIndex]() { return VisualizationFlags[FlagIndex]; });
68 Объявляет — const FUIAction Action(ExecuteAction, FCanExecuteAction(), IsActionChecked);
71 Вызывает MenuBuilder.AddMenuEntry(FlagLabel, FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-653703"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102::__anon587ece220202

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 43 · function

```
UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102::__anon587ece220202()
```

Лямбда AST · строки 43–60

```
42 Захват лямбды — [this, FlagIndex, ViewMode, ViewportClient]
44 Записывает в VisualizationFlags[FlagIndex] значение !VisualizationFlags[FlagIndex]
45 Если (VisualizationFlags[FlagIndex])
47   Вызывает ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(ViewMode))
48   Цикл — for (int32 OtherIndex = 0; OtherIndex < NumFlags; ++OtherIndex)
50     Если (OtherIndex != FlagIndex)
52       Записывает в VisualizationFlags[OtherIndex] значение false
56 Иначе
58   Вызывает ViewportClient->ChangeGroomVisualizationMode(GetGroomViewModeName(EGroomViewMode::None))
```

<a id="sym-653704"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102::__anon587ece220302

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 64 · function

```
UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu::__anon587ece220102::__anon587ece220302()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this, FlagIndex]
65 Возвращает VisualizationFlags[FlagIndex]
```

<a id="sym-653705"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 108 · function

```
const UGroomComponent * UE::Groom::FGroomDataflowSimulationVisualization::GetGroomComponent(const FDataflowSimulationScene * SimulationScene) const
```

AST · строки 108–118

```
110 Если (SimulationScene)
112   Если (const TObjectPtr<AActor> PreviewActor = SimulationScene->GetPreviewActor())
114     Возвращает PreviewActor->GetComponentByClass<UGroomComponent>()
117 Возвращает nullptr
```

<a id="sym-653706"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 120 · function

```
void UE::Groom::FGroomDataflowSimulationVisualization::Draw(const FDataflowSimulationScene * SimulationScene,FPrimitiveDrawInterface * PDI)
```

AST · строки 120–123

```
121 Пустое тело функции.
```

<a id="sym-653707"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::DrawCanvas

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 125 · function

```
void UE::Groom::FGroomDataflowSimulationVisualization::DrawCanvas(const FDataflowSimulationScene * SimulationScene,FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 125–128

```
126 Пустое тело функции.
```

<a id="sym-653708"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetDisplayString

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.cpp, строка 130 · function

```
FText UE::Groom::FGroomDataflowSimulationVisualization::GetDisplayString(const FDataflowSimulationScene * SimulationScene) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FText()
```

<a id="sym-653709"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::~FGroomDataflowSimulationVisualization

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 16 · prototype

```
UE::Groom::FGroomDataflowSimulationVisualization::~FGroomDataflowSimulationVisualization()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-653710"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::FGroomDataflowSimulationVisualization

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 17 · prototype

```
UE::Groom::FGroomDataflowSimulationVisualization::FGroomDataflowSimulationVisualization()
```

[Разбор связанной реализации](symbols-0654.md#sym-653700)

<a id="sym-653711"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 22 · prototype

```
FName UE::Groom::FGroomDataflowSimulationVisualization::GetName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653699)

Комментарий исходника

```
~ Begin IDataflowSimulationVisualization interface
```

<a id="sym-653712"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 23 · prototype

```
void UE::Groom::FGroomDataflowSimulationVisualization::ExtendSimulationVisualizationMenu(const TSharedPtr<FDataflowSimulationViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0654.md#sym-653701)

<a id="sym-653713"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 24 · prototype

```
void UE::Groom::FGroomDataflowSimulationVisualization::Draw(const FDataflowSimulationScene * SimulationScene,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0654.md#sym-653706)

<a id="sym-653714"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::DrawCanvas

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 25 · prototype

```
void UE::Groom::FGroomDataflowSimulationVisualization::DrawCanvas(const FDataflowSimulationScene * SimulationScene,FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-0654.md#sym-653707)

<a id="sym-653715"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetDisplayString

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 26 · prototype

```
FText UE::Groom::FGroomDataflowSimulationVisualization::GetDisplayString(const FDataflowSimulationScene * SimulationScene) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653708)

<a id="sym-653716"></a>

## UE::Groom::FGroomDataflowSimulationVisualization::GetGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GroomDataflowVisualization.h, строка 30 · prototype

```
const UGroomComponent * UE::Groom::FGroomDataflowSimulationVisualization::GetGroomComponent(const FDataflowSimulationScene * SimulationScene) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653705)

Комментарий исходника

```
Get the groom component given a simulation scene
```

<a id="sym-653717"></a>

## FDataflowGuidesToJointsNode::FDataflowGuidesToJointsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 35 · function

```
FDataflowGuidesToJointsNode::FDataflowGuidesToJointsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 35–50

```
36 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
38 Вызывает RegisterInputConnection(&Collection)
39 Вызывает RegisterInputConnection(&CurveSelection)
40 Вызывает RegisterInputConnection(&ParentBone)
41 Вызывает RegisterInputConnection(&BoneBaseName)
42 Вызывает RegisterInputConnection(&SkeletalMeshAssetPath)
43 Вызывает RegisterInputConnection(&SkeletonAssetPath)
44 Вызывает RegisterInputConnection(&BaseSkeletalMesh)
46 Вызывает RegisterOutputConnection(&SkeletalMeshAsset)
47 Вызывает RegisterOutputConnection(&SkeletonAsset)
49 Записывает в BoneBaseName.Value значение TEXT("Curve")
```

<a id="sym-653718"></a>

## FDataflowGuidesToJointsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 52 · function

```
void FDataflowGuidesToJointsNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 52–61

```
55 Объявляет — const FString& InAssetPath = GetValue(Context, &SkeletalMeshAssetPath);
56 Объявляет — TObjectPtr<USkeletalMesh> OutSkeletalMesh = ::LoadObject<USkeletalMesh>(nullptr, InAssetPath);
57 Вызывает SetValue(Context, OutSkeletalMesh, &SkeletalMeshAsset)
59 Объявляет — TObjectPtr<USkeleton> OutSkeleton = (OutSkeletalMesh)? OutSkeletalMesh->GetSkeleton(): nullptr;
60 Вызывает SetValue(Context, OutSkeleton, &SkeletonAsset)
```

<a id="sym-653719"></a>

## FDataflowGuidesToJointsNode::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 63 · function

```
void FDataflowGuidesToJointsNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 63–186

```
65 Объявляет — TObjectPtr<USkeletalMesh> NullSkeletalMeshPtr = nullptr;
66 Объявляет — TObjectPtr<USkeleton> NullSkeletonPtr = nullptr;
68 Объявляет — auto SetOutputsOnFailure = [this, &Context, &NullSkeletalMeshPtr, &NullSkeletonPtr]() { SetValue(Context, NullSkeletalMeshPtr, &SkeletalMeshAsset); SetValue(Context, NullSkeletonPtr, &SkeletonAsset); };
79 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
80 Объявляет — const FDataflowCurveSelection& InCurveSelection = GetValue(Context, &CurveSelection);
83 Объявляет — const bool bValidSelection = InCurveSelection.IsValidForCollection(InCollection);
83 Операция — ;
84 Объявляет — const bool bUseAllCurves = (!bValidSelection);
86 Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(InCollection);
87 Если (!CurvesFacade.IsValid())
89   Вызывает Context.Error(LOCTEXT("InvalidCurveFacade", "Invalid collection - do not contains curve information"), this)
90   Вызывает SetOutputsOnFailure()
91   Завершает вызов без значения
94 Объявляет — constexpr int32 MaxNumSelectedCurves = 100;
95 Объявляет — const int32 NumSelectedCurves = bUseAllCurves? CurvesFacade.GetNumCurves(): InCurveSelection.NumSelected();
96 Если (NumSelectedCurves > MaxNumSelectedCurves)
98   Вызывает Context.Error(FText::Format(LOCTEXT("TooManyCurves", "Too many curve selected - Limit is {0}"), FText::AsNumber(MaxNumSelectedCurves)), this)
99   Вызывает SetOutputsOnFailure()
100   Завершает вызов без значения
103 Объявляет — TObjectPtr<const USkeletalMesh> InBaseSkeletalMesh = GetValue(Context, &BaseSkeletalMesh);
104 Если (IsValid(InBaseSkeletalMesh))
106   Объявляет — const FString SkeletalMeshPathFromInput = GetValue(Context, &SkeletalMeshAssetPath);
107   Если (InBaseSkeletalMesh == Asset || InBaseSkeletalMesh->GetPathName() == SkeletalMeshPathFromInput)
109     Вызывает Context.Error(FText::Format(LOCTEXT("BaseSkeletalMeshSameAsOuput", "Base skeletal mesh is the same as the output asset : {0}"), FText::FromString(InBaseSkeletalMesh->GetPathName())), this)
110     Вызывает SetOutputsOnFailure()
111     Завершает вызов без значения
115 Ветка препроцессора — #if WITH_EDITOR
120   Объявляет — FString SkeletonPathFromInput = GetValue(Context, &SkeletonAssetPath);
121   Если (SkeletonPathFromInput.IsEmpty())
124     Записывает в SkeletonPathFromInput значение GetValue(Context, &SkeletalMeshAssetPath)
125     Если (!SkeletonPathFromInput.IsEmpty())
127       Объявляет — FString PathPart;
128       Объявляет — FString FilenamePart;
129       Объявляет — FString ExtensionPart;
130       Вызывает FPaths::Split(SkeletonPathFromInput, PathPart, FilenamePart, ExtensionPart)
131       Объявляет — const TCHAR* PostFix = TEXT("_Skeleton");
132       Обновляет FilenamePart операцией += с PostFix
133       Обновляет ExtensionPart операцией += с PostFix
134       Записывает в SkeletonPathFromInput значение FPaths::SetExtension(PathPart / FilenamePart, ExtensionPart)
137   Объявляет — const FString& InSkeletonAssetPath = GetAssetPath(SkeletonPathFromInput, Asset);
138   Если (InSkeletonAssetPath.IsEmpty())
140     Вызывает Context.Error(FText::Format(LOCTEXT("InvalidSkeletonPathOrBoundAsset", "invalid skeleton path or no skeleton bound asset : {0}"), FText::FromString(SkeletonPathFromInput)), this)
141     Вызывает SetOutputsOnFailure()
142     Завершает вызов без значения
145   Объявляет — TObjectPtr<USkeleton> OutSkeleton = Cast<USkeleton>(GetOrCreateAsset(Context, InSkeletonAssetPath, USkeleton::StaticClass()));
146   Если (!OutSkeleton)
149     Вызывает SetOutputsOnFailure()
150     Завершает вызов без значения
153   Вызывает UpdateSkeleton(Context, OutSkeleton)
155   Вызывает SetValue(Context, OutSkeleton, &SkeletonAsset)
160   Объявляет — const FString SkeletalMeshPathFromInput = GetValue(Context, &SkeletalMeshAssetPath);
161   Объявляет — const FString& InSkeletalMeshAssetPath = GetAssetPath(SkeletalMeshPathFromInput, Asset);
162   Если (InSkeletalMeshAssetPath.IsEmpty())
164     Вызывает Context.Warning(FText::Format(LOCTEXT("InvalidSkeletalMeshPathOrBoundAsset", "invalid skeletalMesh path or no skeletalMesh bound asset - only saving a skeleton : {0}"), FText::FromString(SkeletalMeshPathFromInput)))
165     Вызывает SetValue(Context, NullSkeletalMeshPtr, &SkeletalMeshAsset)
166     Завершает вызов без значения
169   Объявляет — TObjectPtr<USkeletalMesh> OutSkeletalMesh = Cast<USkeletalMesh>(GetOrCreateAsset(Context, InSkeletalMeshAssetPath, USkeletalMesh::StaticClass()));
170   Если (!OutSkeletalMesh)
173     Вызывает SetValue(Context, NullSkeletalMeshPtr, &SkeletalMeshAsset)
174     Завершает вызов без значения
177   Вызывает UpdateSkeletalMesh(Context, OutSkeletalMesh, OutSkeleton)
180   Вызывает SetValue(Context, OutSkeletalMesh, &SkeletalMeshAsset)
182   Ветка препроцессора — #else
183     Вызывает Context.Error(TEXT("Creation of skeletal mesh asset only supported in Editor"), this)
184     Вызывает SetOutputsOnFailure()
```

<a id="sym-653720"></a>

## FDataflowGuidesToJointsNode::SetAssetValue::__anon02b5667b0102

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 69 · function

```
FDataflowGuidesToJointsNode::SetAssetValue::__anon02b5667b0102()
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this, &Context, &NullSkeletalMeshPtr, &NullSkeletonPtr]
70 Вызывает SetValue(Context, NullSkeletalMeshPtr, &SkeletalMeshAsset)
71 Вызывает SetValue(Context, NullSkeletonPtr, &SkeletonAsset)
```

<a id="sym-653721"></a>

## FDataflowGuidesToJointsNode::GetRefSkeletonRootIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 188 · function

```
int32 FDataflowGuidesToJointsNode::GetRefSkeletonRootIndex(const FReferenceSkeleton & RefSkeleton) const
```

AST · строки 188–201

```
190 Объявляет — int32 RootIndex = INDEX_NONE;
191 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = RefSkeleton.GetRefBoneInfo();
192 Если (BoneInfos.Num() > 0)
194   Записывает в RootIndex значение 0
195   Цикл с условием — while (BoneInfos[RootIndex].ParentIndex != INDEX_NONE)
197     Записывает в RootIndex значение BoneInfos[RootIndex].ParentIndex
200 Возвращает RootIndex
```

<a id="sym-653722"></a>

## FDataflowGuidesToJointsNode::ClearSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 203 · function

```
void FDataflowGuidesToJointsNode::ClearSkeleton(USkeleton * InOutSkeleton) const
```

AST · строки 203–209

```
206 Объявляет — FReferenceSkeleton& RefSkeleton = const_cast<FReferenceSkeleton&>(InOutSkeleton->GetReferenceSkeleton());
207 Вызывает RefSkeleton.Empty()
208 Вызывает RefSkeleton.RebuildRefSkeleton(InOutSkeleton, true)
```

<a id="sym-653723"></a>

## DataflowGuidesToJointsNode::Private::AddRefBoneRecursivelyToSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 213 · function

```
void DataflowGuidesToJointsNode::Private::AddRefBoneRecursivelyToSkeleton(const FReferenceSkeleton & RefSkeleton,const int32 RefBoneIndex,FReferenceSkeletonModifier & Edit)
```

AST · строки 213–241

```
215 Если (RefBoneIndex != INDEX_NONE)
217   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(RefBoneIndex);
219   Объявляет — int32 ParentIndex = INDEX_NONE;
220   Объявляет — const int32 RefParentIndex = RefSkeleton.GetParentIndex(RefBoneIndex);
221   Если (RefParentIndex != INDEX_NONE)
223     Объявляет — const FName RefParentName = RefSkeleton.GetBoneName(RefParentIndex);
224     Записывает в ParentIndex значение Edit.FindBoneIndex(RefParentName)
227   Объявляет — const FTransform BoneTransform = RefSkeleton.GetRefBonePose().IsValidIndex(RefBoneIndex) ? RefSkeleton.GetRefBonePose()[RefBoneIndex] : FTransform::Identity;
231   Объявляет — FMeshBoneInfo BoneInfo(BoneName, BoneName.ToString(), ParentIndex);
232   Вызывает Edit.Add(BoneInfo, BoneTransform, false/*bAllowMultipleRoots*/)
234   Объявляет — TArray<int32> Children;
235   Вызывает RefSkeleton.GetDirectChildBones(RefBoneIndex, Children)
236   Перебор — for (const int32& Child : Children)
238     Вызывает AddRefBoneRecursivelyToSkeleton(RefSkeleton, Child, Edit)
```

<a id="sym-653724"></a>

## FDataflowGuidesToJointsNode::InitializeSkeletonFromRefSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 244 · function

```
void FDataflowGuidesToJointsNode::InitializeSkeletonFromRefSkeleton(const FReferenceSkeleton & RefSkeleton,USkeleton * InOutSkeleton) const
```

AST · строки 244–253

```
246 Вызывает ClearSkeleton(InOutSkeleton)
247 Объявляет — const int32 RefRootIndex = GetRefSkeletonRootIndex(RefSkeleton);
248 Если (RefRootIndex != INDEX_NONE)
250   Объявляет — FReferenceSkeletonModifier Edit(InOutSkeleton);
251   Вызывает DataflowGuidesToJointsNode::Private::AddRefBoneRecursivelyToSkeleton(RefSkeleton, RefRootIndex, Edit)
```

<a id="sym-653725"></a>

## FDataflowGuidesToJointsNode::UpdateSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 255 · function

```
void FDataflowGuidesToJointsNode::UpdateSkeleton(UE::Dataflow::FContext & Context,USkeleton * InOutSkeleton) const
```

AST · строки 255–341

```
257 Вызывает ClearSkeleton(InOutSkeleton)
260 Объявляет — const FString InParentBone = GetValue(Context, &ParentBone);
261 Объявляет — const FString InBoneBaseName = GetValue(Context, &BoneBaseName);
262 Объявляет — const TObjectPtr<const USkeletalMesh> InBaseSkeletalMesh = GetValue(Context, &BaseSkeletalMesh);
264 Объявляет — int32 InParentBoneIndex = INDEX_NONE;
265 Объявляет — FTransform InParentBoneTransform = FTransform::Identity;
266 Если (IsValid(InBaseSkeletalMesh))
269   Объявляет — const FReferenceSkeleton& RefSkeleton = InBaseSkeletalMesh->GetRefSkeleton();
270   Вызывает InitializeSkeletonFromRefSkeleton(RefSkeleton, InOutSkeleton)
272   Записывает в InParentBoneIndex значение RefSkeleton.FindRawBoneIndex(FName(InParentBone))
273   Если (InParentBoneIndex == INDEX_NONE)
275     Объявляет — const FText InfoMessage = FText::Format(LOCTEXT("InvalidParentBoneName", "Bone {0} does not exists in Skeletal mesh {1}, use the actual root bone if present"), FText::FromString(InParentBone), FText::FromString(InBaseSkeletalMesh->GetPathName()));
276     Вызывает Context.Info(InfoMessage, this)
278   Иначе
280     Записывает в InParentBoneTransform значение RefSkeleton.GetBoneAbsoluteTransform(InParentBoneIndex)
284 Объявляет — FReferenceSkeletonModifier Edit(InOutSkeleton);
287 Если (InParentBoneIndex == INDEX_NONE)
289   Записывает в InParentBoneIndex значение GetRefSkeletonRootIndex(InOutSkeleton->GetReferenceSkeleton())
290   Если (InParentBoneIndex == INDEX_NONE)
292     Объявляет — static const FName DefaultRootBoneName(TEXT("root"));
293     Объявляет — FMeshBoneInfo BoneInfo(DefaultRootBoneName, DefaultRootBoneName.ToString(), INDEX_NONE);
294     Вызывает Edit.Add(BoneInfo, FTransform::Identity, false/*bAllowMultipleRoots*/)
295     Записывает в InParentBoneIndex значение Edit.FindBoneIndex(DefaultRootBoneName)
297   Иначе
299     Записывает в InParentBoneTransform значение InOutSkeleton->GetReferenceSkeleton().GetBoneAbsoluteTransform(InParentBoneIndex)
304 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
305 Объявляет — const FDataflowCurveSelection& InCurveSelection = GetValue(Context, &CurveSelection);
308 Объявляет — const bool bValidSelection = InCurveSelection.IsValidForCollection(InCollection);
308 Операция — ;
309 Объявляет — const bool bUseAllCurves = (!bValidSelection);
311 Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(InCollection);
312 Если (CurvesFacade.IsValid())
314   Объявляет — TArray<FVector3f> CurvePoints;
315   Объявляет — const int32 NumCurves = CurvesFacade.GetNumCurves();
316   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
318     Если (bUseAllCurves || InCurveSelection.IsSelected(CurveIndex))
320       Вызывает CurvesFacade.GetCurvePointPositions(CurveIndex, CurvePoints)
323       Объявляет — FTransform BoneParentTransform = InParentBoneTransform;
324       Объявляет — int32 BoneParentIndex = InParentBoneIndex;
325       Объявляет — const int32 NumPoints = CurvePoints.Num();
326       Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
328         Объявляет — const FString BoneNameStr = FString::Format(TEXT("{0}_{1}_{2}"), { InBoneBaseName, FString::FromInt(CurveIndex), FString::FromInt(PointIndex) });
329         Объявляет — const FName UniqueBoneName = GenerateUniqueBoneName(FName(BoneNameStr), Edit.GetReferenceSkeleton());
330         Объявляет — const FVector BonePosition = FVector(CurvePoints[PointIndex]);
331         Объявляет — const FTransform AbsoluteBoneTransform(BonePosition);
332         Объявляет — const FTransform LocalBoneTransform = AbsoluteBoneTransform.GetRelativeTransform(BoneParentTransform);
333         Объявляет — FMeshBoneInfo BoneInfo(UniqueBoneName, UniqueBoneName.ToString(), BoneParentIndex);
334         Вызывает Edit.Add(BoneInfo, LocalBoneTransform, false)
335         Записывает в BoneParentIndex значение Edit.FindBoneIndex(UniqueBoneName)
336         Записывает в BoneParentTransform значение AbsoluteBoneTransform
```

<a id="sym-653726"></a>

## FDataflowGuidesToJointsNode::GenerateUniqueBoneName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 343 · function

```
FName FDataflowGuidesToJointsNode::GenerateUniqueBoneName(FName BaseName,const FReferenceSkeleton & RefSkeleton) const
```

AST · строки 343–353

```
345 Объявляет — FName UniqueName = BaseName;
346 Объявляет — int32 BoneIndex = RefSkeleton.FindRawBoneIndex(UniqueName);
347 Цикл с условием — while (BoneIndex != INDEX_NONE)
349   Вызывает UniqueName.SetNumber(UniqueName.GetNumber() + 1)
350   Записывает в BoneIndex значение RefSkeleton.FindRawBoneIndex(UniqueName)
352 Возвращает UniqueName
```

<a id="sym-653727"></a>

## FDataflowGuidesToJointsNode::UpdateSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 355 · function

```
void FDataflowGuidesToJointsNode::UpdateSkeletalMesh(UE::Dataflow::FContext & Context,USkeletalMesh * InOutSkeletalMesh,USkeleton * InOutSkeleton) const
```

AST · строки 355–472

```
357 Вызывает InOutSkeletalMesh->PreEditChange(nullptr)
359 Вызывает InOutSkeletalMesh->Clear()
361 Вызывает InOutSkeletalMesh->ClearFlags(RF_Transient)
363 Объявляет — bool bIsCopied = false;
364 Если (bCopyGeometryFromBaseSkeletalMesh)
366   Если (const TObjectPtr<USkeletalMesh> InBaseSkeletalMesh = GetValue(Context, &BaseSkeletalMesh))
368     Объявляет — TArray<uint8> Buffer;
370     Объявляет — FObjectWriter Writer(Buffer);
371     Вызывает InBaseSkeletalMesh->Serialize(Writer)
373     Объявляет — FObjectReader Reader(Buffer);
374     Вызывает InOutSkeletalMesh->Serialize(Reader)
376     Вызывает InOutSkeletalMesh->SetSkeleton(InBaseSkeletalMesh->GetSkeleton())
377     Вызывает InOutSkeletalMesh->SetRefSkeleton(InBaseSkeletalMesh->GetRefSkeleton())
378     Вызывает InOutSkeletalMesh->CalculateInvRefMatrices()
379     Вызывает InOutSkeletalMesh->SetMaterials(InBaseSkeletalMesh->GetMaterials())
382     Объявляет — const FSkeletalMeshModel* SrcModel = InBaseSkeletalMesh->GetImportedModel();
383     Объявляет — FSkeletalMeshModel* DstModel = InOutSkeletalMesh->GetImportedModel();
384     Если (SrcModel && DstModel)
386       Вызывает DstModel->LODModels.Empty()
387       Цикл — for (int32 LODIdx = 0; LODIdx < SrcModel->LODModels.Num(); LODIdx++)
389         Объявляет — FSkeletalMeshLODModel* NewLODModel = new FSkeletalMeshLODModel();
390         Вызывает FSkeletalMeshLODModel::CopyStructure(NewLODModel, &SrcModel->LODModels[LODIdx])
391         Вызывает DstModel->LODModels.Add(NewLODModel)
395     Вызывает InOutSkeletalMesh->Build()
396     Ветка препроцессора — #if WITH_EDITOR
397       Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ InOutSkeletalMesh })
399     Записывает в bIsCopied значение true
403 Вызывает InOutSkeletalMesh->SetSkeleton(InOutSkeleton)
404 Вызывает InOutSkeletalMesh->SetRefSkeleton(InOutSkeleton->GetReferenceSkeleton())
405 Вызывает InOutSkeleton->RebuildLinkup(InOutSkeletalMesh)
406 Вызывает InOutSkeletalMesh->CalculateInvRefMatrices()
408 Если (!bIsCopied)
410   Объявляет — FMeshDescription MeshDescription;
411   Объявляет — const FVertexID VId0 = MeshDescription.CreateVertex();
412   Объявляет — const FVertexID VId1 = MeshDescription.CreateVertex();
413   Объявляет — const FVertexID VId2 = MeshDescription.CreateVertex();
414   Объявляет — const int32 VInst0 = MeshDescription.CreateVertexInstance(VId0);
415   Объявляет — const int32 VInst1 = MeshDescription.CreateVertexInstance(VId1);
416   Объявляет — const int32 VInst2 = MeshDescription.CreateVertexInstance(VId2);
417   Объявляет — TVertexAttributesRef<FVector3f> Positions = MeshDescription.GetVertexPositions();
418   Записывает в Positions[VId0] значение FVector3f(0.0f, 0.0f, 0.0f)
419   Записывает в Positions[VId1] значение FVector3f(0.1f, 0.0f, 0.0f)
420   Записывает в Positions[VId2] значение FVector3f(0.1f, 0.1f, 0.0f)
421   Объявляет — const FPolygonGroupID PolyGroupID = MeshDescription.CreatePolygonGroup();
422   Вызывает MeshDescription.CreateTriangle(PolyGroupID, { VInst0, VInst1, VInst2 })
425   Объявляет — FSkeletalMeshAttributes SkeletalMeshAttributes{ MeshDescription };
426   Вызывает SkeletalMeshAttributes.Register(/*bKeepExistingAttribute*/true)
427   Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
428   Объявляет — UE::AnimationCore::FBoneWeights Weights;
429   Вызывает Weights.SetBoneWeight(0, 1.0f)
430   Вызывает VertexSkinWeights.Set(VId0, Weights)
431   Вызывает VertexSkinWeights.Set(VId1, Weights)
432   Вызывает VertexSkinWeights.Set(VId2, Weights)
434   Объявляет — TArray<const FMeshDescription*> MeshDescriptions = { &MeshDescription };
436   Объявляет — FStaticToSkeletalMeshConverter::FInitializationParams Parameters;
438   Записывает в Parameters.bRecomputeNormals значение true
439   Записывает в Parameters.bRecomputeTangents значение false
441   Вызывает FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromMeshDescriptions( InOutSkeletalMesh, MeshDescriptions, InOutSkeleton->GetReferenceSkeleton(), Parameters)
450 Вызывает InOutSkeleton->SetPreviewMesh(InOutSkeletalMesh)
451 Вызывает InOutSkeleton->RecreateBoneTree(InOutSkeletalMesh)
455 Если (InOutSkeletalMesh->GetImportedModel())
457   Перебор — for (FSkeletalMeshLODModel& LODModel : InOutSkeletalMesh->GetImportedModel()->LODModels)
459     Вызывает USkeletalMesh::CalculateRequiredBones(LODModel, InOutSkeletalMesh->GetRefSkeleton(), nullptr)
463 Вызывает InOutSkeletalMesh->InvalidateDeriveDataCacheGUID()
464 Вызывает InOutSkeletalMesh->InitResources()
465 Вызывает InOutSkeletalMesh->PostEditChange()
468 Вызывает InOutSkeletalMesh->Build()
469 Ветка препроцессора — #if WITH_EDITOR
470   Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ InOutSkeletalMesh })
```

<a id="sym-653728"></a>

## FDataflowGuidesToJointsNode::OnDoubleClicked

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.cpp, строка 475 · function

```
void FDataflowGuidesToJointsNode::OnDoubleClicked(UE::Dataflow::FContext * Context) const
```

AST · строки 475–494

```
477 Если (Context)
479   Объявляет — const FString& InAssetPath = GetValue(*Context, &SkeletalMeshAssetPath);
480   Если (TObjectPtr<USkeletalMesh> LoadedSkeletalMesh = ::LoadObject<USkeletalMesh>(nullptr, InAssetPath))
482     Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
484       Вызывает AssetEditorSubsystem->OpenEditorForAssets({ LoadedSkeletalMesh })
487   Иначе
489     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("SkeletalMeshEditorFailedNoAsset", "Failed to open SkeletalMesh Editor : No Skeletal Mesh Asset"));
490     Записывает в NotificationInfo.ExpireDuration значение 5.0f
491     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-653729"></a>

## FDataflowGuidesToJointsNode::OnDoubleClicked

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 33 · prototype

```
void FDataflowGuidesToJointsNode::OnDoubleClicked(UE::Dataflow::FContext * Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653728)

<a id="sym-653730"></a>

## FDataflowGuidesToJointsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 38 · prototype

```
void FDataflowGuidesToJointsNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653718)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-653731"></a>

## FDataflowGuidesToJointsNode::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 39 · prototype

```
void FDataflowGuidesToJointsNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653719)

<a id="sym-653732"></a>

## FDataflowGuidesToJointsNode::ClearSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 42 · prototype

```
void FDataflowGuidesToJointsNode::ClearSkeleton(USkeleton * InOutSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653722)

<a id="sym-653733"></a>

## FDataflowGuidesToJointsNode::UpdateSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 43 · prototype

```
void FDataflowGuidesToJointsNode::UpdateSkeleton(UE::Dataflow::FContext & Context,USkeleton * InOutSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653725)

<a id="sym-653734"></a>

## FDataflowGuidesToJointsNode::InitializeSkeletonFromRefSkeleton

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 44 · prototype

```
void FDataflowGuidesToJointsNode::InitializeSkeletonFromRefSkeleton(const FReferenceSkeleton & RefSkeleton,USkeleton * InOutSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653724)

<a id="sym-653735"></a>

## FDataflowGuidesToJointsNode::GetRefSkeletonRootIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 45 · prototype

```
int32 FDataflowGuidesToJointsNode::GetRefSkeletonRootIndex(const FReferenceSkeleton & RefSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653721)

<a id="sym-653736"></a>

## FDataflowGuidesToJointsNode::UpdateSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 47 · prototype

```
void FDataflowGuidesToJointsNode::UpdateSkeletalMesh(UE::Dataflow::FContext & Context,USkeletalMesh * InOutSkeletalMesh,USkeleton * InOutSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653727)

<a id="sym-653737"></a>

## FDataflowGuidesToJointsNode::GenerateUniqueBoneName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/GuidesToJointsNode.h, строка 48 · prototype

```
FName FDataflowGuidesToJointsNode::GenerateUniqueBoneName(FName BaseName,const FReferenceSkeleton & RefSkeleton) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653726)

<a id="sym-653738"></a>

## FHairStrandsDataflowModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/HairStrandsDataflowModule.cpp, строка 24 · function

```
void FHairStrandsDataflowModule::StartupModule()
```

AST · строки 24–65

```
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetGroomAssetDataflowNode);
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateGuidesCurvesDataflowNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FResampleGuidesPointsDataflowNode)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSmoothGuidesCurvesDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTransferSkinWeightsGroomNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAttachGuidesRootsDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildGuidesLODsDataflowNode)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGroomAssetTerminalDataflowNode)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetGroomAttributesDataflowNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildGroomSplineSkinWeightsNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertLinearToSplineSkinWeightsNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertSplineToLinearSkinWeightsNode)
40 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildSplineSkinWeightsDataflowNode);
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FLinearToSplineSkinWeightsDataflowNode)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSplineToLinearSkinWeightsDataflowNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetGroomAssetDataflowNode_v2)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGroomAssetToCollectionDataflowNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGroomAssetTerminalDataflowNode_v2)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FResampleCurvePointsDataflowNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTransferGeometrySkinWeightsDataflowNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateCurveGeometryDataflowNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetCurveAttributesDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSmoothCurvePointsDataflowNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAttachCurveRootsDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildCurveWeightsDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildCurveLODsDataflowNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAverageCurves)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGuidesToJointsNode)
59 Вызывает UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance().RegisterVisualization( MakeUnique<UE::Groom::FGroomDataflowSimulationVisualization>())
63 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("Groom", UGroomAsset)
64 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("GeometryCollection", UGroomAsset)
```

<a id="sym-653739"></a>

## FHairStrandsDataflowModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/HairStrandsDataflowModule.cpp, строка 67 · function

```
void FHairStrandsDataflowModule::ShutdownModule()
```

AST · строки 67–71

```
69 Вызывает UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance().DeregisterVisualization( UE::Groom::FGroomDataflowSimulationVisualization::Name)
```

<a id="sym-653740"></a>

## UE::Groom::Private::ComputeCurvesPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 13 · function

```
int32 UE::Groom::Private::ComputeCurvesPoints(const GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurvesFacade,const FDataflowCurveSelection & CurveSelection,const int32 GuidePoints)
```

AST · строки 13–31

```
15 Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
17 Объявляет — int32 PointOffset = 0, NumPoints = 0;
18 Цикл — for(int32 CurveIndex = 0, NumCurves = CurvesFacade.GetNumCurves(); CurveIndex < NumCurves; ++CurveIndex)
20   Если (!bValidSelection || (bValidSelection && (CurveSelection.IsSelected(CurveIndex))))
22     Обновляет NumPoints операцией += с GuidePoints
24   Иначе
26     Обновляет NumPoints операцией += с CurvesFacade.GetCurvePointOffsets()[CurveIndex] - PointOffset
28   Записывает в PointOffset значение CurvesFacade.GetCurvePointOffsets()[CurveIndex]
30 Возвращает NumPoints
```

<a id="sym-653741"></a>

## UE::Groom::Private::BuildResampledPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 33 · function

```
void UE::Groom::Private::BuildResampledPoints(const TArray<FVector3f> & PointRestPositions,const TArray<int32> & CurveObjectIndices,const TArray<int32> & CurvePointOffsets,const TArray<int32> & ObjectPointSamples,const int32 CurveIndex,const int32 PointOffset,const int32 SampleOffset,TArray<FVector3f> & SamplePositions,const int32 GuidePoints)
```

AST · строки 33–74

```
37 Объявляет — const int32 ObjectIndex = CurveObjectIndices[CurveIndex];
38 Объявляет — const int32 PointsCount = (CurvePointOffsets[CurveIndex]-PointOffset)-1;
39 Объявляет — const int32 SamplesCount = (GuidePoints != 0) ? GuidePoints-1 : !ObjectPointSamples.IsEmpty() ? ObjectPointSamples[ObjectIndex]-1 : 0;
41 Объявляет — float CurveLength = 0.0;
42 Объявляет — TArray<float> EdgeLengths;
42 Вызывает EdgeLengths.Init(0.0f, PointsCount)
43 Цикл — for(int32 EdgeIndex = 0; EdgeIndex < PointsCount; ++EdgeIndex)
45   Записывает в EdgeLengths[EdgeIndex] значение (PointRestPositions[EdgeIndex+PointOffset+1] - PointRestPositions[EdgeIndex+PointOffset]).Length()
47   Обновляет CurveLength операцией += с EdgeLengths[EdgeIndex]
50 Записывает в SamplePositions[SampleOffset + 1] значение PointRestPositions[PointOffset]
51 Цикл — for(int32 SampleIndex = 1; SampleIndex < SamplesCount-1; ++SampleIndex)
53   Объявляет — const float SampleCoord = static_cast<float>(SampleIndex) / (SamplesCount - 1.0f);
54   Объявляет — const float SampleLength = CurveLength * SampleCoord;
56   Объявляет — float LocalLength = 0.0;
57   Цикл — for(int32 EdgeIndex = 0; EdgeIndex < PointsCount; ++EdgeIndex)
59     Обновляет LocalLength операцией += с EdgeLengths[EdgeIndex]
60     Если (LocalLength >= SampleLength)
62       Объявляет — const int32 PrevPoint = EdgeIndex+PointOffset;
63       Объявляет — const int32 NextPoint = PrevPoint+1;
65       Объявляет — const float SampleAlpha = (LocalLength - SampleLength) / EdgeLengths[EdgeIndex];
66       Записывает в SamplePositions[SampleOffset + SampleIndex + 1] значение PointRestPositions[PrevPoint] * SampleAlpha + PointRestPositions[NextPoint] * (1.0-SampleAlpha)
68       Выходит из ближайшего цикла или switch — break;
72 Записывает в SamplePositions[SampleOffset+SamplesCount] значение PointRestPositions[PointOffset+PointsCount]
73 Записывает в SamplePositions[SampleOffset] значение 2 * SamplePositions[SampleOffset+1] - SamplePositions[SampleOffset+2]
```

<a id="sym-653742"></a>

## UE::Groom::Private::ResampleCurvesPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 76 · function

```
void UE::Groom::Private::ResampleCurvesPoints(GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurvesFacade,const FDataflowCurveSelection & CurveSelection,const int32 GuidePoints,bool bForSimulation)
```

AST · строки 76–134

```
78 Если (CurvesFacade.IsValid())
80   Объявляет — const int32 NumSamples = ComputeCurvesPoints(CurvesFacade, CurveSelection, GuidePoints);
81   Объявляет — const int32 NumCurves = CurvesFacade.GetNumCurves();
83   Объявляет — TArray<FVector3f> PointSampledPositions;
84   Вызывает PointSampledPositions.Init(FVector3f::Zero(), NumSamples)
86   Объявляет — TArray<int32> CurveSampleOffsets;
87   Вызывает CurveSampleOffsets.Init(0, NumCurves)
89   Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
91   Объявляет — TArray<FVector3f> ResampledPoints;
92   Объявляет — int32 PointOffset = 0;
93   Объявляет — int32 SampleOffset = 0;
94   Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
96     Объявляет — const int32 NumPoints = CurvesFacade.GetCurvePointOffsets()[CurveIndex]-PointOffset;
97     Если (!bValidSelection || (bValidSelection && CurveSelection.IsSelected(CurveIndex)))
99       Если (bForSimulation)
101         Вызывает UE::Groom::Private::BuildResampledPoints(CurvesFacade.GetPointRestPositions(), CurvesFacade.GetCurveGeometryIndices(), CurvesFacade.GetCurvePointOffsets(), {}, CurveIndex, PointOffset, SampleOffset, PointSampledPositions, GuidePoints)
104       Иначе
106         Вызывает ResampledPoints.Reset()
107         Вызывает CurvesFacade.GetCurveResampledPositions(CurveIndex, GuidePoints, ResampledPoints)
108         Объявляет — const int32 NumResampledPoints = FMath::Min(GuidePoints, ResampledPoints.Num());
109         Цикл — for (int32 Index = 0; Index < NumResampledPoints; ++Index)
111           Записывает в PointSampledPositions[SampleOffset + Index] значение ResampledPoints[Index]
114       Обновляет SampleOffset операцией += с GuidePoints
116     Иначе
118       Цикл — for(int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
120         Записывает в PointSampledPositions[PointIndex + SampleOffset] значение CurvesFacade.GetPointRestPositions()[PointIndex + PointOffset]
122       Обновляет SampleOffset операцией += с NumPoints
124     Записывает в CurveSampleOffsets[CurveIndex] значение SampleOffset
125     Записывает в PointOffset значение CurvesFacade.GetCurvePointOffsets()[CurveIndex]
127   Объявляет — const TArray<int32> GeometryCurveOffsets = CurvesFacade.GetGeometryCurveOffsets();
128   Объявляет — const TArray<FString> GeometryGroupNames = CurvesFacade.GetGeometryGroupNames();
129   Объявляет — const TArray<float> GeometryCurveThickness = CurvesFacade.GetGeometryCurveThickness();
130   Объявляет — const TArray<int32> CurveSourceIndices = CurvesFacade.GetCurveSourceIndices();
132   Вызывает CurvesFacade.InitCurvesCollection(PointSampledPositions, CurveSampleOffsets, GeometryCurveOffsets, GeometryGroupNames, GeometryCurveThickness, CurveSourceIndices)
```

<a id="sym-653743"></a>

## UE::Groom::Private::ClosestPowerOfTwo

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 136 · function

```
int32 UE::Groom::Private::ClosestPowerOfTwo(const int32 InputValue)
```

AST · строки 136–150

```
138 Если (InputValue > 0)
140   Объявляет — const float LogValue = FMath::Log2(static_cast<float>(InputValue));
141   Объявляет — const int32 LowerExp = FMath::FloorToInt(LogValue);
142   Объявляет — const int32 UpperExp = FMath::CeilToInt(LogValue);
144   Объявляет — const int32 LowerValue = 1 << LowerExp;
145   Объявляет — const int32 UpperValue = 1 << UpperExp;
147   Возвращает FMath::Clamp((InputValue-LowerValue < UpperValue-InputValue) ? LowerValue : UpperValue, 4, 64)
149 Возвращает 2
```

<a id="sym-653744"></a>

## FResampleGuidesPointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 153 · function

```
void FResampleGuidesPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 153–159

```
155 Если (Out->IsA<FManagedArrayCollection>(&Collection))
157   Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-653745"></a>

## FResampleCurvePointsDataflowNode::FResampleCurvePointsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 161 · function

```
FResampleCurvePointsDataflowNode::FResampleCurvePointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 161–168

```
162 Инициализирует — : FDataflowNode(InParam, InGuid)
164 Вызывает RegisterInputConnection(&Collection)
165 Вызывает RegisterInputConnection(&CurveSelection)
166 Вызывает RegisterInputConnection(&NumPoints).SetCanHidePin(true).SetPinIsHidden(true)
167 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-653746"></a>

## FResampleCurvePointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/ResampleGuidesPointsNode.cpp, строка 170 · function

```
void FResampleCurvePointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 170–200

```
172 Если (Out->IsA<FManagedArrayCollection>(&Collection))
174   Объявляет — FManagedArrayCollection GuidesCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
175   Объявляет — const FDataflowCurveSelection& DataflowSelection = GetValue<FDataflowCurveSelection>(Context, &CurveSelection);
177   Объявляет — const int32 InNumPoints = GetValue<int32>(Context, &NumPoints);
178   Объявляет — int32 GuidePoints = InNumPoints;
179   Если (bResampleForSimulation)
181     Записывает в GuidePoints значение IsConnected(&NumPoints) ? UE::Groom::Private::ClosestPowerOfTwo(InNumPoints) : static_cast<int32>(PointsCount)
185   Если (GuidePoints < 2)
187     Записывает в GuidePoints значение 2
188     Вызывает Context.Warning(LOCTEXT("NumPointToolSmall", "Number of points cannot be smaller than 2, setting it to 2 for evaluation"))
191   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GuidesCollection);
193   Если (CurvesFacade.IsValid() && GuidePoints > 0)
195     Вызывает UE::Groom::Private::ResampleCurvesPoints(CurvesFacade, DataflowSelection, GuidePoints, bResampleForSimulation)
198   Вызывает SetValue(Context, MoveTemp(GuidesCollection), &Collection)
```

<a id="sym-653747"></a>

## UE::Groom::Private::BuildSmoothedPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/SmoothGuidesCurvesNode.cpp, строка 14 · function

```
void UE::Groom::Private::BuildSmoothedPoints(const TArray<FVector3f> & PointRestPositions,const int32 PointOffset,const int32 PointEnd,const float SmoothingFactor,TArray<FVector3f> & PointSmoothedPositions)
```

AST · строки 14–38

```
16 Если ((PointRestPositions.Num() >= PointEnd) && (PointEnd > PointOffset+1))
18   Объявляет — FVector3f DirM1 = PointRestPositions[PointOffset + 1] - PointRestPositions[PointOffset];
19   Объявляет — FVector3f DirM2 = DirM1;
21   Объявляет — const float Gamma1 = 2.0 * (1.0 - SmoothingFactor);
22   Объявляет — const float Gamma2 = -(1.0 - SmoothingFactor) * (1.0 - SmoothingFactor);
23   Объявляет — const float Gamma3 = SmoothingFactor * SmoothingFactor;
25   Записывает в PointSmoothedPositions[PointOffset] значение PointRestPositions[PointOffset]
27   Цикл — for (int32 PointIndex = PointOffset; PointIndex < PointEnd - 1; ++PointIndex)
29     Объявляет — const FVector3f DirM3 = PointRestPositions[PointIndex + 1] - PointRestPositions[PointIndex];
30     Объявляет — const FVector3f DirMi = Gamma1 * DirM1 + Gamma2 * DirM2 + Gamma3 * DirM3;
32     Записывает в PointSmoothedPositions[PointIndex + 1] значение PointSmoothedPositions[PointIndex] + DirMi
34     Записывает в DirM2 значение DirM1
35     Записывает в DirM1 значение DirMi
```

<a id="sym-653748"></a>

## UE::Groom::Private::SmoothCurvesPoints

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/SmoothGuidesCurvesNode.cpp, строка 40 · function

```
void UE::Groom::Private::SmoothCurvesPoints(GeometryCollection::Facades::FCollectionCurveGeometryFacade & CurvesFacade,const FDataflowCurveSelection & CurveSelection,float SmoothingFactor)
```

AST · строки 40–78

```
42 Если (CurvesFacade.IsValid())
44   Объявляет — const int32 NumPoints = CurvesFacade.GetNumPoints();
45   Объявляет — const int32 NumCurves = CurvesFacade.GetNumCurves();
47   Объявляет — TArray<FVector3f> PointSmoothedPositions;
48   Вызывает PointSmoothedPositions.Init(FVector3f::Zero(), NumPoints)
50   Объявляет — const bool bValidSelection = CurveSelection.IsValidForCollection(CurvesFacade.GetManagedArrayCollection());
50   Операция — ;
52   Объявляет — int32 PointOffset = 0;
53   Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
55     Если (!bValidSelection || (bValidSelection && (CurveSelection.IsSelected(CurveIndex))))
57       Вызывает BuildSmoothedPoints(CurvesFacade.GetPointRestPositions(), PointOffset, CurvesFacade.GetCurvePointOffsets()[CurveIndex], SmoothingFactor, PointSmoothedPositions)
60     Иначе
62       Цикл — for(int32 PointIndex = PointOffset; PointIndex < CurvesFacade.GetCurvePointOffsets()[CurveIndex]; ++PointIndex)
64         Записывает в PointSmoothedPositions[PointIndex] значение CurvesFacade.GetPointRestPositions()[PointIndex]
67     Записывает в PointOffset значение CurvesFacade.GetCurvePointOffsets()[CurveIndex]
70   Объявляет — const TArray<int32> CurvePointOffsets = CurvesFacade.GetCurvePointOffsets();
71   Объявляет — const TArray<int32> GeometryCurveOffsets = CurvesFacade.GetGeometryCurveOffsets();
72   Объявляет — const TArray<FString> GeometryGroupNames = CurvesFacade.GetGeometryGroupNames();
73   Объявляет — const TArray<float> GeometryCurveThickness = CurvesFacade.GetGeometryCurveThickness();
74   Объявляет — const TArray<int32> CurveSourceIndices = CurvesFacade.GetCurveSourceIndices();
76   Вызывает CurvesFacade.InitCurvesCollection(PointSmoothedPositions, CurvePointOffsets, GeometryCurveOffsets, GeometryGroupNames, GeometryCurveThickness, CurveSourceIndices)
```

<a id="sym-653749"></a>

## FSmoothGuidesCurvesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/SmoothGuidesCurvesNode.cpp, строка 81 · function

```
void FSmoothGuidesCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 81–87

```
83 Если (Out->IsA<FManagedArrayCollection>(&Collection))
85   Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-653750"></a>

## FSmoothCurvePointsDataflowNode::FSmoothCurvePointsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/SmoothGuidesCurvesNode.cpp, строка 89 · function

```
FSmoothCurvePointsDataflowNode::FSmoothCurvePointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 89–96

```
90 Инициализирует — : FDataflowNode(InParam, InGuid)
92 Вызывает RegisterInputConnection(&Collection)
93 Вызывает RegisterInputConnection(&CurveSelection)
94 Вызывает RegisterInputConnection(&SmoothingFactor).SetCanHidePin(true).SetPinIsHidden(true)
95 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-653751"></a>

## FSmoothCurvePointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Private/SmoothGuidesCurvesNode.cpp, строка 98 · function

```
void FSmoothCurvePointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 98–115

```
100 Если (Out->IsA<FManagedArrayCollection>(&Collection))
102   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
103   Объявляет — const float SmoothedFactor = GetValue<float>(Context, &SmoothingFactor);
105   Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GeometryCollection);
107   Если (CurvesFacade.IsValid() && SmoothedFactor > 0.0f)
109     Объявляет — const FDataflowCurveSelection& DataflowSelection = GetValue<FDataflowCurveSelection>(Context, &CurveSelection);
110     Вызывает UE::Groom::Private::SmoothCurvesPoints(CurvesFacade, DataflowSelection, 1.0-SmoothedFactor)
113   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
```

<a id="sym-653752"></a>

## FAttachGuidesRootsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/AttachGuidesRootsNode.h, строка 33 · prototype

```
void FAttachGuidesRootsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653605)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653753"></a>

## FAttachCurveRootsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/AttachGuidesRootsNode.h, строка 63 · prototype

```
void FAttachCurveRootsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653607)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653754"></a>

## FBuildCurveWeightsDataflowNode::FBuildCurveWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/AttachGuidesRootsNode.h, строка 89 · function

```
FBuildCurveWeightsDataflowNode::FBuildCurveWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 89–96

```
90 Инициализирует — : FDataflowNode(InParam, InGuid)
92 Вызывает RegisterInputConnection(&Collection)
93 Вызывает RegisterInputConnection(&CurveSelection)
94 Вызывает RegisterInputConnection(&WeightsAttribute)
95 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-653755"></a>

## FBuildCurveWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/AttachGuidesRootsNode.h, строка 99 · prototype

```
void FBuildCurveWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653609)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653756"></a>

## UE::Groom::Private::GetBoneIndicesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 18 · prototype

```
FCollectionAttributeKey UE::Groom::Private::GetBoneIndicesKey()
```

[Разбор связанной реализации](symbols-0654.md#sym-653617)

Комментарий исходника

```
Retrieve the bone indices key
```

<a id="sym-653757"></a>

## UE::Groom::Private::GetBoneWeightsKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 21 · prototype

```
FCollectionAttributeKey UE::Groom::Private::GetBoneWeightsKey()
```

[Разбор связанной реализации](symbols-0654.md#sym-653618)

Комментарий исходника

```
Retrieve the bone weights key
```

<a id="sym-653758"></a>

## FTransferSkinWeightsGroomNode::FTransferSkinWeightsGroomNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 34 · prototype

```
FTransferSkinWeightsGroomNode::FTransferSkinWeightsGroomNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653619)

<a id="sym-653759"></a>

## FTransferSkinWeightsGroomNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 39 · prototype

```
void FTransferSkinWeightsGroomNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653620)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653760"></a>

## FTransferGeometrySkinWeightsDataflowNode::FTransferGeometrySkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 84 · prototype

```
FTransferGeometrySkinWeightsDataflowNode::FTransferGeometrySkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653621)

<a id="sym-653761"></a>

## FTransferGeometrySkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSkinningNodes.h, строка 89 · prototype

```
void FTransferGeometrySkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653622)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653762"></a>

## UE::Groom::Private::GetSplineParamKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 16 · prototype

```
FCollectionAttributeKey UE::Groom::Private::GetSplineParamKey()
```

[Разбор связанной реализации](symbols-0654.md#sym-653623)

Комментарий исходника

```
Retrieve the spline param key
```

<a id="sym-653763"></a>

## UE::Groom::Private::GetSplineBonesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 19 · prototype

```
FCollectionAttributeKey UE::Groom::Private::GetSplineBonesKey()
```

[Разбор связанной реализации](symbols-0654.md#sym-653624)

Комментарий исходника

```
Retrieve the spline bones key
```

<a id="sym-653764"></a>

## FBuildGroomSplineSkinWeightsNode::FBuildGroomSplineSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 31 · prototype

```
FBuildGroomSplineSkinWeightsNode::FBuildGroomSplineSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653635)

<a id="sym-653765"></a>

## FBuildGroomSplineSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 34 · prototype

```
void FBuildGroomSplineSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653636)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653766"></a>

## FConvertSplineToLinearSkinWeightsNode::FConvertSplineToLinearSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 92 · prototype

```
FConvertSplineToLinearSkinWeightsNode::FConvertSplineToLinearSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653637)

<a id="sym-653767"></a>

## FConvertSplineToLinearSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 95 · prototype

```
void FConvertSplineToLinearSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653638)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653768"></a>

## FConvertLinearToSplineSkinWeightsNode::FConvertLinearToSplineSkinWeightsNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 144 · prototype

```
FConvertLinearToSplineSkinWeightsNode::FConvertLinearToSplineSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653639)

<a id="sym-653769"></a>

## FConvertLinearToSplineSkinWeightsNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 147 · prototype

```
void FConvertLinearToSplineSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653640)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653770"></a>

## FBuildSplineSkinWeightsDataflowNode::FBuildSplineSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 197 · prototype

```
FBuildSplineSkinWeightsDataflowNode::FBuildSplineSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653641)

<a id="sym-653771"></a>

## FBuildSplineSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 202 · prototype

```
void FBuildSplineSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653642)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653772"></a>

## FSplineToLinearSkinWeightsDataflowNode::FSplineToLinearSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 247 · prototype

```
FSplineToLinearSkinWeightsDataflowNode::FSplineToLinearSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653643)

<a id="sym-653773"></a>

## FSplineToLinearSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 251 · prototype

```
void FSplineToLinearSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653644)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653774"></a>

## FSplineToLinearSkinWeightsDataflowNode::GetSplineParamKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 279 · prototype

```
FCollectionAttributeKey FSplineToLinearSkinWeightsDataflowNode::GetSplineParamKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653645)

Комментарий исходника

```
Get spline parameter key
```

<a id="sym-653775"></a>

## FSplineToLinearSkinWeightsDataflowNode::GetSplineBonesKey

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 282 · prototype

```
FCollectionAttributeKey FSplineToLinearSkinWeightsDataflowNode::GetSplineBonesKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653646)

Комментарий исходника

```
Get spline bones key
```

<a id="sym-653776"></a>

## FLinearToSplineSkinWeightsDataflowNode::FLinearToSplineSkinWeightsDataflowNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 294 · prototype

```
FLinearToSplineSkinWeightsDataflowNode::FLinearToSplineSkinWeightsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653647)

<a id="sym-653777"></a>

## FLinearToSplineSkinWeightsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGroomSplineSkinningNode.h, строка 298 · prototype

```
void FLinearToSplineSkinWeightsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653648)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653778"></a>

## FBuildGuidesLODsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGuidesLODsNode.h, строка 36 · prototype

```
void FBuildGuidesLODsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653655)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653779"></a>

## FBuildCurveLODsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/BuildGuidesLODsNode.h, строка 67 · prototype

```
void FBuildCurveLODsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653657)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653780"></a>

## FGenerateGuidesCurvesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GenerateGuidesCurvesNode.h, строка 31 · prototype

```
void FGenerateGuidesCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653660)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653781"></a>

## FGenerateCurveGeometryDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GenerateGuidesCurvesNode.h, строка 58 · prototype

```
void FGenerateCurveGeometryDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653662)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653782"></a>

## FGetGroomAssetDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GetGroomAssetNode.h, строка 40 · prototype

```
void FGetGroomAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653664)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653783"></a>

## FGetGroomAssetDataflowNode_v2::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GetGroomAssetNode.h, строка 72 · prototype

```
void FGetGroomAssetDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653665)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653784"></a>

## FGroomAssetToCollectionDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GetGroomAssetNode.h, строка 95 · prototype

```
void FGroomAssetToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653667)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653785"></a>

## FGetGroomAttributesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GetGroomAttributesNodes.h, строка 41 · prototype

```
void FGetGroomAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653668)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653786"></a>

## FGetCurveAttributesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GetGroomAttributesNodes.h, строка 73 · prototype

```
void FGetCurveAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653670)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653787"></a>

## FGroomAssetTerminalDataflowNode::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 28 · prototype

```
void FGroomAssetTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653683)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-653788"></a>

## FGroomAssetTerminalDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 29 · prototype

```
void FGroomAssetTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653684)

<a id="sym-653789"></a>

## FGroomAssetTerminalDataflowNode_v2::FGroomAssetTerminalDataflowNode_v2

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 57 · prototype

```
FGroomAssetTerminalDataflowNode_v2::FGroomAssetTerminalDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0654.md#sym-653685)

<a id="sym-653790"></a>

## FGroomAssetTerminalDataflowNode_v2::SetAssetValue

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 62 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653686)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-653791"></a>

## FGroomAssetTerminalDataflowNode_v2::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 63 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653687)

<a id="sym-653792"></a>

## FGroomAssetTerminalDataflowNode_v2::AddPins

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 64 · prototype

```
TArray<UE::Dataflow::FPin> FGroomAssetTerminalDataflowNode_v2::AddPins()
```

[Разбор связанной реализации](symbols-0654.md#sym-653689)

<a id="sym-653793"></a>

## FGroomAssetTerminalDataflowNode_v2::CanAddPin

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 65 · function

```
bool FGroomAssetTerminalDataflowNode_v2::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-653794"></a>

## FGroomAssetTerminalDataflowNode_v2::CanRemovePin

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 66 · function

```
bool FGroomAssetTerminalDataflowNode_v2::CanRemovePin() const
```

AST · строки 66–66

```
66 Возвращает !AttributeKeys.IsEmpty()
```

<a id="sym-653795"></a>

## FGroomAssetTerminalDataflowNode_v2::GetPinsToRemove

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 67 · prototype

```
TArray<UE::Dataflow::FPin> FGroomAssetTerminalDataflowNode_v2::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653690)

<a id="sym-653796"></a>

## FGroomAssetTerminalDataflowNode_v2::OnPinRemoved

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 68 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0654.md#sym-653691)

<a id="sym-653797"></a>

## FGroomAssetTerminalDataflowNode_v2::PostSerialize

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 69 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0654.md#sym-653692)

<a id="sym-653798"></a>

## FGroomAssetTerminalDataflowNode_v2::GetConnectionReference

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 87 · prototype

```
UE::Dataflow::TConnectionReference<FCollectionAttributeKey> FGroomAssetTerminalDataflowNode_v2::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653688)

Комментарий исходника

```
Get the connection reference matching an attribute key index
```

<a id="sym-653799"></a>

## FGroomAssetTerminalDataflowNode_v2::ShouldInvalidateOnPropertyChanged

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 90 · prototype

```
bool FGroomAssetTerminalDataflowNode_v2::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653693)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-653800"></a>

## FGroomAssetTerminalDataflowNode_v2::OnPropertyChanged

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 91 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0654.md#sym-653694)

<a id="sym-653801"></a>

## FGroomAssetTerminalDataflowNode_v2::SupportsDropConnectionOnNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 92 · prototype

```
bool FGroomAssetTerminalDataflowNode_v2::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653695)

<a id="sym-653802"></a>

## FGroomAssetTerminalDataflowNode_v2::OnDropConnectionOnNode

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 93 · prototype

```
const FDataflowConnection * FGroomAssetTerminalDataflowNode_v2::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

[Разбор связанной реализации](symbols-0654.md#sym-653696)

<a id="sym-653803"></a>

## FGroomAssetTerminalDataflowNode_v2::SyncInputNames

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 97 · prototype

```
void FGroomAssetTerminalDataflowNode_v2::SyncInputNames()
```

[Разбор связанной реализации](symbols-0654.md#sym-653697)

Комментарий исходника

```
Sync input names with the keys
```

<a id="sym-653804"></a>

## FGroomAssetTerminalDataflowNode_v2::GenerateUniqueInputName

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/GroomAssetTerminalNode.h, строка 100 · prototype

```
FName FGroomAssetTerminalDataflowNode_v2::GenerateUniqueInputName(FName BaseName) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653698)

Комментарий исходника

```
Generate a unique input name
```

<a id="sym-653805"></a>

## FHairStrandsDataflowModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/HairStrandsDataflowModule.h, строка 14 · prototype

```
void FHairStrandsDataflowModule::StartupModule()
```

[Разбор связанной реализации](symbols-0654.md#sym-653738)

Комментарий исходника

```
~ IModuleInterface begin interface
```

<a id="sym-653806"></a>

## FHairStrandsDataflowModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/HairStrandsDataflowModule.h, строка 15 · prototype

```
void FHairStrandsDataflowModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0654.md#sym-653739)

<a id="sym-653807"></a>

## FResampleGuidesPointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/ResampleGuidesPointsNode.h, строка 55 · prototype

```
void FResampleGuidesPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653744)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653808"></a>

## FResampleCurvePointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/ResampleGuidesPointsNode.h, строка 82 · prototype

```
void FResampleCurvePointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653746)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653809"></a>

## FSmoothGuidesCurvesDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/SmoothGuidesCurvesNode.h, строка 33 · prototype

```
void FSmoothGuidesCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653749)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653810"></a>

## FSmoothCurvePointsDataflowNode::Evaluate

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/Public/SmoothGuidesCurvesNode.h, строка 60 · prototype

```
void FSmoothCurvePointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653751)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-653811"></a>

## UOptimusGroomAttributeReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 22 · function

```
FString UOptimusGroomAttributeReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Groom Attribute")
```

<a id="sym-653812"></a>

## UOptimusGroomAttributeReadDataInterface::GetGroomAttributeName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 27 · function

```
FName UOptimusGroomAttributeReadDataInterface::GetGroomAttributeName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusGroomAttributeReadDataInterface, GroomAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusGroomAttributeReadDataInterface, GroomAttributeName)
```

<a id="sym-653813"></a>

## UOptimusGroomAttributeReadDataInterface::GetPropertyPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 32 · function

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusGroomAttributeReadDataInterface::GetPropertyPinDefinitions() const
```

AST · строки 32–43

```
34 Объявляет — TArray<FOptimusCDIPropertyPinDefinition> PropertyPinDefinitions;
36 Объявляет — const FOptimusDataTypeHandle NameType = FOptimusDataTypeRegistry::Get().FindType(*FNameProperty::StaticClass());
38 Вызывает PropertyPinDefinitions.Add( {GetGroomAttributeName(), NameType} )
42 Возвращает PropertyPinDefinitions
```

<a id="sym-653814"></a>

## UOptimusGroomAttributeReadDataInterface::PostEditChangeChainProperty

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 46 · function

```
void UOptimusGroomAttributeReadDataInterface::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 46–60

```
48 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
50 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
52 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
54   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UOptimusGroomAttributeReadDataInterface, GroomAttributeGroup) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UOptimusGroomAttributeReadDataInterface, GroomAttributeType))
57     Вызывает OnPinDefinitionChangedDelegate.Execute()
```

<a id="sym-653815"></a>

## AddGroupDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 63 · function

```
void AddGroupDefinitions(const EOptimusGroomAttributeTypes GroomAttributeType,const FName & ContextName,const FString & CountFunctionName,TArray<FOptimusCDIPinDefinition> & Defs)
```

AST · строки 63–129

```
65 Вызывает Defs.Add({ "NumAttributeValues", CountFunctionName, false, {"NumAttributeValues"} })
69 Если (GroomAttributeType == EOptimusGroomAttributeTypes::Bool)
71   Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedBool", ContextName, CountFunctionName, false, "ValueTypedData" })
73 Иначе
73   Если (GroomAttributeType == EOptimusGroomAttributeTypes::Int)
75     Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedInt", ContextName, CountFunctionName, false, "ValueTypedData" })
77   Иначе
77     Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector2)
79       Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedInt2", ContextName, CountFunctionName, false, "ValueTypedData" })
81     Иначе
81       Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector3)
83         Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedInt3", ContextName, CountFunctionName, false, "ValueTypedData" })
85       Иначе
85         Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector4)
87           Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedInt4", ContextName, CountFunctionName, false, "ValueTypedData" })
89         Иначе
89           Если (GroomAttributeType == EOptimusGroomAttributeTypes::Uint)
91             Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedUint", ContextName, CountFunctionName, false, "ValueTypedData" })
93           Иначе
93             Если (GroomAttributeType == EOptimusGroomAttributeTypes::Float)
95               Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat", ContextName, CountFunctionName, false, "ValueTypedData" })
97             Иначе
97               Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector2)
99                 Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat2", ContextName, CountFunctionName, false, "ValueTypedData" })
101               Иначе
101                 Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector3)
103                   Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat3", ContextName, CountFunctionName, false, "ValueTypedData" })
105                 Иначе
105                   Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector4)
107                     Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat4", ContextName, CountFunctionName, false, "ValueTypedData" })
109                   Иначе
109                     Если (GroomAttributeType == EOptimusGroomAttributeTypes::LinearColor)
111                       Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat4", ContextName, CountFunctionName, false, "ValueTypedData" })
113                     Иначе
113                       Если (GroomAttributeType == EOptimusGroomAttributeTypes::Quat)
115                         Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat4", ContextName, CountFunctionName, false, "ValueTypedData" })
117                       Иначе
117                         Если (GroomAttributeType == EOptimusGroomAttributeTypes::Rotator)
119                           Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat3", ContextName, CountFunctionName, false, "ValueTypedData" })
121                         Иначе
121                           Если (GroomAttributeType == EOptimusGroomAttributeTypes::Transform)
123                             Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat4x4", ContextName, CountFunctionName, false, "ValueTypedData" })
125                           Иначе
125                             Если (GroomAttributeType == EOptimusGroomAttributeTypes::Matrix3x4)
127                               Вызывает Defs.Add({ "ValueTypedData", "ReadValueTypedFloat3x4", ContextName, CountFunctionName, false, "ValueTypedData" })
```

<a id="sym-653816"></a>

## UOptimusGroomAttributeReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 131 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomAttributeReadDataInterface::GetPinDefinitions() const
```

AST · строки 131–136

```
133 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
134 Вызывает AddGroupDefinitions(GroomAttributeType, UOptimusGroomExecDataInterface::GetExecutionDomainName(GroomAttributeGroup), "ReadNumValues", Defs)
135 Возвращает Defs
```

<a id="sym-653817"></a>

## UOptimusGroomAttributeReadDataInterface::RegisterPropertyChangeDelegatesForOwningNode

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 138 · function

```
void UOptimusGroomAttributeReadDataInterface::RegisterPropertyChangeDelegatesForOwningNode(UOptimusNode * InNode)
```

AST · строки 138–144

```
140 Если (InNode)
142   Вызывает OnPinDefinitionChangedDelegate.BindUObject(InNode, &UOptimusNode::RecreatePinsFromPinDefinitions)
```

<a id="sym-653818"></a>

## UOptimusGroomAttributeReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 146 · function

```
TSubclassOf<UActorComponent> UOptimusGroomAttributeReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-653819"></a>

## UOptimusGroomAttributeReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 151 · function

```
void UOptimusGroomAttributeReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 151–218

```
153 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumValues")) .AddReturnType(EShaderFundamentalType::Uint)
159 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedInt")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
164 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedInt2")) .AddReturnType(EShaderFundamentalType::Int, 2) .AddParam(EShaderFundamentalType::Uint)
169 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedInt3")) .AddReturnType(EShaderFundamentalType::Int, 3) .AddParam(EShaderFundamentalType::Uint)
174 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedInt4")) .AddReturnType(EShaderFundamentalType::Int, 4) .AddParam(EShaderFundamentalType::Uint)
179 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedUint")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
184 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedBool")) .AddReturnType(EShaderFundamentalType::Bool) .AddParam(EShaderFundamentalType::Uint)
189 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
194 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat2")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
199 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat3")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
204 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat4")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
209 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat4x4")) .AddReturnType(EShaderFundamentalType::Float, 4, 4) .AddParam(EShaderFundamentalType::Uint)
214 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueTypedFloat3x4")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-653820"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 221 · function

```
FOptimusGroomAttributeReadParameters, SHADER_PARAMETER(uint32,NumValues)
```

Границы Ctags · строки 221–232

```
231 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomAttributeReadParameters>(UID)
```

<a id="sym-653821"></a>

## UOptimusGroomAttributeReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 236 · function

```
TCHAR const * UOptimusGroomAttributeReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 236–239

```
238 Возвращает TemplateFilePath
```

<a id="sym-653822"></a>

## UOptimusGroomAttributeReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 241 · function

```
void UOptimusGroomAttributeReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 241–244

```
243 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-653823"></a>

## UOptimusGroomAttributeReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 246 · function

```
void UOptimusGroomAttributeReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 246–247

```
247 Пустое тело функции.
```

<a id="sym-653824"></a>

## UOptimusGroomAttributeReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 249 · function

```
void UOptimusGroomAttributeReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 249–259

```
251 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
256 Объявляет — FString TemplateFile;
257 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
258 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-653825"></a>

## UOptimusGroomAttributeReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 261 · function

```
UComputeDataProvider * UOptimusGroomAttributeReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 261–269

```
263 Объявляет — UOptimusGroomAttributeReadDataProvider* Provider = NewObject<UOptimusGroomAttributeReadDataProvider>();
264 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
265 Записывает в Provider->GroomAttributeGroup значение GroomAttributeGroup
266 Записывает в Provider->GroomAttributeName значение GroomAttributeName
267 Записывает в Provider->GroomAttributeType значение GroomAttributeType
268 Возвращает Provider
```

<a id="sym-653826"></a>

## UOptimusGroomAttributeReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 271 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomAttributeReadDataProvider::GetRenderProxy()
```

AST · строки 271–274

```
273 Возвращает new FOptimusGroomAttributeReadProviderProxy(MeshComponent, GroomAttributeName, GroomAttributeGroup, GroomAttributeType)
```

<a id="sym-653827"></a>

## FOptimusGroomAttributeReadProviderProxy::FOptimusGroomAttributeReadProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 276 · function

```
FOptimusGroomAttributeReadProviderProxy::FOptimusGroomAttributeReadProviderProxy(UMeshComponent * MeshComponent,const FName & InAtributeName,const EOptimusGroomExecDomain InAttributeGroup,const EOptimusGroomAttributeTypes InAttributeType)
```

AST · строки 276–306

```
279 Записывает в GroomAttributeName значение InAtributeName
279 Операция — ;
280 Записывает в GroomAttributeGroup значение InAttributeGroup
281 Записывает в GroomAttributeType значение InAttributeType
283 Объявляет — TArray<const UGroomComponent*> GroomComponents;
284 Вызывает UE::Groom::Private::GatherGroomComponents(MeshComponent, GroomComponents)
285 Вызывает UE::Groom::Private::GroomComponentsToInstances(GroomComponents, GroupInstances)
286 Вызывает UE::Groom::Private::GetGroomInvocationElementGroups(GroomComponents, UOptimusGroomExecDataInterface::GetExecutionDomainName(GroomAttributeGroup), GroupElements, true)
290 Объявляет — TArray<TPair<UGroomAsset*, UE::Groom::Private::FGroupElements>> InvocationElements;
291 Вызывает UE::Groom::Private::GetGroomInvocationElementGroups(GroomComponents, UOptimusGroomExecDataInterface::GetExecutionDomainName(GroomAttributeGroup), InvocationElements, false)
295 Вызывает NumElements.SetNumZeroed(InvocationElements.Num())
296 Объявляет — int32 AssetIndex = 0;
297 Перебор — for (TPair<UGroomAsset*, UE::Groom::Private::FGroupElements>& Elements : InvocationElements)
299   Вызывает NumElements[AssetIndex].Reset()
300   Цикл — for (int32 GroupIndex = 0, NumGroups = Elements.Value.GroupOffsets.Num()-1; GroupIndex < NumGroups; ++GroupIndex)
302     Вызывает NumElements[AssetIndex].Add(Elements.Value.GroupOffsets[GroupIndex+1]-Elements.Value.GroupOffsets[GroupIndex])
304   Операция — ++AssetIndex
```

<a id="sym-653828"></a>

## FOptimusGroomAttributeReadProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 308 · function

```
bool FOptimusGroomAttributeReadProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 308–350

```
310 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
312   Возвращает false
314 Если (InValidationData.NumInvocations != GroupInstances.Num())
316   Возвращает false
318 Объявляет — const FName GroupName = UOptimusGroomExecDataInterface::GetExecutionDomainName(GroomAttributeGroup);
320 Если ((GroomAttributeGroup == EOptimusGroomExecDomain::GuidesPoints) || (GroomAttributeGroup == EOptimusGroomExecDomain::GuidesEdges) || (GroomAttributeGroup == EOptimusGroomExecDomain::GuidesCurves) || (GroomAttributeGroup == EOptimusGroomExecDomain::GuidesObjects))
323   Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances))
325     Возвращает false
328 Иначе
328   Если ((GroomAttributeGroup == EOptimusGroomExecDomain::ControlPoint) || (GroomAttributeGroup == EOptimusGroomExecDomain::StrandsEdges) || (GroomAttributeGroup == EOptimusGroomExecDomain::Curve) || (GroomAttributeGroup == EOptimusGroomExecDomain::StrandsObjects))
331     Если (!UE::Groom::Private::HaveStrandsInstanceResources(GroupInstances))
333       Возвращает false
336 Перебор — for (const TPair<UGroomAsset*, UE::Groom::Private::FGroupElements>& AssetPair : GroupElements)
338   Если (!AssetPair.Key)
340     Возвращает false
343   Если (!AssetPair.Key->GetDataflowSettings().GetRestCollection()->HasAttribute(GroomAttributeName, GroupName))
345     Возвращает false
349 Возвращает true
```

<a id="sym-653829"></a>

## FOptimusGroomAttributeReadProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 352 · function

```
void FOptimusGroomAttributeReadProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-653830"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 357 · function

```
void ConvertAttributeData(const DataType & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 357–360

```
359 Записывает в DataValues[DataIndex++] значение InputData
```

<a id="sym-653831"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 363 · function

```
int32 NumAttributeValues()
```

AST · строки 363–366

```
365 Возвращает 1
365 Операция — ;
```

<a id="sym-653832"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 369 · function

```
void ConvertAttributeData(const FTransform3f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 369–391

```
371 Объявляет — const FMatrix44f InputMatrix = InputData.ToMatrixWithScale();
372 Записывает в DataValues[DataIndex++] значение InputMatrix.M[0][0]
373 Записывает в DataValues[DataIndex++] значение InputMatrix.M[0][1]
374 Записывает в DataValues[DataIndex++] значение InputMatrix.M[0][2]
375 Записывает в DataValues[DataIndex++] значение InputMatrix.M[0][3]
377 Записывает в DataValues[DataIndex++] значение InputMatrix.M[1][0]
378 Записывает в DataValues[DataIndex++] значение InputMatrix.M[1][1]
379 Записывает в DataValues[DataIndex++] значение InputMatrix.M[1][2]
380 Записывает в DataValues[DataIndex++] значение InputMatrix.M[1][3]
382 Записывает в DataValues[DataIndex++] значение InputMatrix.M[2][0]
383 Записывает в DataValues[DataIndex++] значение InputMatrix.M[2][1]
384 Записывает в DataValues[DataIndex++] значение InputMatrix.M[2][2]
385 Записывает в DataValues[DataIndex++] значение InputMatrix.M[2][3]
387 Записывает в DataValues[DataIndex++] значение InputMatrix.M[3][0]
388 Записывает в DataValues[DataIndex++] значение InputMatrix.M[3][1]
389 Записывает в DataValues[DataIndex++] значение InputMatrix.M[3][2]
390 Записывает в DataValues[DataIndex++] значение InputMatrix.M[3][3]
```

<a id="sym-653833"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 394 · function

```
int32 NumAttributeValues()
```

AST · строки 394–397

```
396 Возвращает 16
```

<a id="sym-653834"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 400 · function

```
void ConvertAttributeData(const FLinearColor & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 400–406

```
402 Записывает в DataValues[DataIndex++] значение InputData.R
403 Записывает в DataValues[DataIndex++] значение InputData.G
404 Записывает в DataValues[DataIndex++] значение InputData.B
405 Записывает в DataValues[DataIndex++] значение InputData.A
```

<a id="sym-653835"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 409 · function

```
int32 NumAttributeValues()
```

AST · строки 409–412

```
411 Возвращает 4
```

<a id="sym-653836"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 415 · function

```
void ConvertAttributeData(const FQuat4f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 415–421

```
417 Записывает в DataValues[DataIndex++] значение InputData.X
418 Записывает в DataValues[DataIndex++] значение InputData.Y
419 Записывает в DataValues[DataIndex++] значение InputData.Z
420 Записывает в DataValues[DataIndex++] значение InputData.W
```

<a id="sym-653837"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 424 · function

```
int32 NumAttributeValues()
```

AST · строки 424–427

```
426 Возвращает 4
```

<a id="sym-653838"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 430 · function

```
void ConvertAttributeData(const FRotator3f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 430–435

```
432 Записывает в DataValues[DataIndex++] значение InputData.Pitch
433 Записывает в DataValues[DataIndex++] значение InputData.Yaw
434 Записывает в DataValues[DataIndex++] значение InputData.Roll
```

<a id="sym-653839"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 438 · function

```
int32 NumAttributeValues()
```

AST · строки 438–441

```
440 Возвращает 3
```

<a id="sym-653840"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 444 · function

```
void ConvertAttributeData(const FIntVector4 & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 444–450

```
446 Записывает в DataValues[DataIndex++] значение InputData.X
447 Записывает в DataValues[DataIndex++] значение InputData.Y
448 Записывает в DataValues[DataIndex++] значение InputData.Z
449 Записывает в DataValues[DataIndex++] значение InputData.W
```

<a id="sym-653841"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 453 · function

```
int32 NumAttributeValues()
```

AST · строки 453–456

```
455 Возвращает 4
```

<a id="sym-653842"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 459 · function

```
void ConvertAttributeData(const FIntVector3 & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 459–464

```
461 Записывает в DataValues[DataIndex++] значение InputData.X
462 Записывает в DataValues[DataIndex++] значение InputData.Y
463 Записывает в DataValues[DataIndex++] значение InputData.Z
```

<a id="sym-653843"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 467 · function

```
int32 NumAttributeValues()
```

AST · строки 467–470

```
469 Возвращает 3
```

<a id="sym-653844"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 473 · function

```
void ConvertAttributeData(const FIntVector2 & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 473–477

```
475 Записывает в DataValues[DataIndex++] значение InputData.X
476 Записывает в DataValues[DataIndex++] значение InputData.Y
```

<a id="sym-653845"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 480 · function

```
int32 NumAttributeValues()
```

AST · строки 480–483

```
482 Возвращает 2
```

<a id="sym-653846"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 486 · function

```
void ConvertAttributeData(const FVector4f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 486–492

```
488 Записывает в DataValues[DataIndex++] значение InputData.X
489 Записывает в DataValues[DataIndex++] значение InputData.Y
490 Записывает в DataValues[DataIndex++] значение InputData.Z
491 Записывает в DataValues[DataIndex++] значение InputData.W
```

<a id="sym-653847"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 495 · function

```
int32 NumAttributeValues()
```

AST · строки 495–498

```
497 Возвращает 4
```

<a id="sym-653848"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 501 · function

```
void ConvertAttributeData(const FVector3f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 501–506

```
503 Записывает в DataValues[DataIndex++] значение InputData.X
504 Записывает в DataValues[DataIndex++] значение InputData.Y
505 Записывает в DataValues[DataIndex++] значение InputData.Z
```

<a id="sym-653849"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 509 · function

```
int32 NumAttributeValues()
```

AST · строки 509–512

```
511 Возвращает 3
```

<a id="sym-653850"></a>

## ConvertAttributeData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 515 · function

```
void ConvertAttributeData(const FVector2f & InputData,TArray<float> & DataValues,int32 & DataIndex)
```

AST · строки 515–519

```
517 Записывает в DataValues[DataIndex++] значение InputData.X
518 Записывает в DataValues[DataIndex++] значение InputData.Y
```

<a id="sym-653851"></a>

## NumAttributeValues

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 522 · function

```
int32 NumAttributeValues()
```

AST · строки 522–525

```
524 Возвращает 2
```

<a id="sym-653852"></a>

## CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 528 · function

```
void CreateInternalBuffers(const UGroomAsset * GroomAsset,const UE::Groom::Private::FGroupElements & GroupElements,const FName & AttributeName,const EOptimusGroomExecDomain & AttributeGroup,FRDGBuilder & GraphBuilder,TArray<FRDGBufferSRVRef> & AttributeResources,TArray<FRDGBufferSRVRef> & IndexMappings,TArray<uint32> & bHasIndexMapping)
```

AST · строки 528–590

```
532 Объявляет — const FName GroupName = UOptimusGroomExecDataInterface::GetExecutionDomainName(AttributeGroup);
534 Если (GroomAsset && GroomAsset->GetDataflowSettings().GetRestCollection() && GroomAsset->GetDataflowSettings().GetRestCollection()->HasAttribute(AttributeName, GroupName))
537   Объявляет — const TManagedArray<DataType>& AssetAttributeValues = GroomAsset->GetDataflowSettings().GetRestCollection()->GetAttribute<DataType>(AttributeName,GroupName);
540   Объявляет — const bool bIsGuide = ((AttributeGroup == EOptimusGroomExecDomain::GuidesPoints) || (AttributeGroup == EOptimusGroomExecDomain::GuidesEdges) || (AttributeGroup == EOptimusGroomExecDomain::GuidesCurves) || (AttributeGroup == EOptimusGroomExecDomain::GuidesObjects));
542   Объявляет — const bool bIsStrand = ((AttributeGroup == EOptimusGroomExecDomain::ControlPoint) || (AttributeGroup == EOptimusGroomExecDomain::StrandsEdges) || (AttributeGroup == EOptimusGroomExecDomain::Curve) || (AttributeGroup == EOptimusGroomExecDomain::StrandsObjects));
545   Объявляет — int32 InstanceIndex = 0;
546   Перебор — for(int32 GroupIndex : GroupElements.GroupIndices)
548     Если (const FHairGroupInstance* GroupInstance = GroupElements.GroupInstances[InstanceIndex])
550       Объявляет — const FString ResourceType = bIsGuide ? FString("Guides.") : FString("Strands.");
551       Объявляет — const FString BufferName = FString("Hair.Deformer.") + ResourceType + AttributeName.ToString();
553       Если (FHairStrandsRestResource* RestResource = bIsGuide ? GroupInstance->Guides.RestResource : bIsStrand ? GroupInstance->Strands.RestResource : nullptr)
556         Объявляет — const bool bCurveMapping = ((AttributeGroup == EOptimusGroomExecDomain::Curve) && ((RestResource->BulkData.Header.Flags & FHairStrandsBulkData::DataFlags_HasCurveMapping) != 0));
557         Объявляет — const bool bPointMapping = ((AttributeGroup == EOptimusGroomExecDomain::ControlPoint) && ((RestResource->BulkData.Header.Flags & FHairStrandsBulkData::DataFlags_HasPointMapping) != 0));
559         Вызывает IndexMappings.Add( RegisterAsSRV(GraphBuilder, bCurveMapping ? RestResource->CurveMappingBuffer : RestResource->PointMappingBuffer))
560         Вызывает bHasIndexMapping.Add(bCurveMapping || bPointMapping)
562         Объявляет — FRDGExternalBuffer* ExternalBuffer = RestResource->ExternalBuffers.Find(BufferName);
563         Если (!ExternalBuffer)
565           Объявляет — const uint32 NumAttributes = GroupElements.GroupOffsets[GroupIndex+1]-GroupElements.GroupOffsets[GroupIndex];
567           Объявляет — TArray<float> GroupAttributeValues;
568           Вызывает GroupAttributeValues.SetNum(NumAttributes*NumAttributeValues<DataType>())
570           Объявляет — int32 DataIndex = 0;
571           Цикл — for(uint32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
573             Вызывает ConvertAttributeData<DataType>(AssetAttributeValues[AttributeIndex+GroupElements.GroupOffsets[GroupIndex]], GroupAttributeValues, DataIndex)
575           Объявляет — FRDGBufferRef TransientBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc( sizeof(float), GroupAttributeValues.Num()), *BufferName);
577           Записывает в ExternalBuffer значение &RestResource->ExternalBuffers.Add(BufferName)
579           Записывает в ExternalBuffer->Buffer значение GraphBuilder.ConvertToExternalBuffer(TransientBuffer)
581           Вызывает GraphBuilder.QueueBufferUpload(TransientBuffer, GroupAttributeValues.GetData(), sizeof(float) * GroupAttributeValues.Num(), ERDGInitialDataFlags::None)
584         Вызывает AttributeResources.Add(RegisterAsSRV(GraphBuilder, *ExternalBuffer))
587     Операция — ++InstanceIndex
```

<a id="sym-653853"></a>

## AddGroupResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 592 · function

```
void AddGroupResources(UGroomAsset * GroomAsset,const UE::Groom::Private::FGroupElements & GroupElements,const EOptimusGroomAttributeTypes GroomAttributeType,const FName & GroomAttributeName,const EOptimusGroomExecDomain & GroomAttributeGroup,FRDGBuilder & GraphBuilder,TArray<FRDGBufferSRVRef> & GroomAttributeResources,TArray<FRDGBufferSRVRef> & IndexMappingResources,TArray<uint32> & bHasIndexMapping)
```

AST · строки 592–656

```
596 Если (GroomAttributeType == EOptimusGroomAttributeTypes::Bool)
598   Вызывает CreateInternalBuffers<bool>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
601 Иначе
601   Если (GroomAttributeType == EOptimusGroomAttributeTypes::Int || GroomAttributeType == EOptimusGroomAttributeTypes::Uint)
603     Вызывает CreateInternalBuffers<int32>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
606   Иначе
606     Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector2)
608       Вызывает CreateInternalBuffers<FIntVector2>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
611     Иначе
611       Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector3)
613         Вызывает CreateInternalBuffers<FIntVector3>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
616       Иначе
616         Если (GroomAttributeType == EOptimusGroomAttributeTypes::IntVector4)
618           Вызывает CreateInternalBuffers<FIntVector4>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
621         Иначе
621           Если (GroomAttributeType == EOptimusGroomAttributeTypes::Float)
623             Вызывает CreateInternalBuffers<float>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
626           Иначе
626             Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector2)
628               Вызывает CreateInternalBuffers<FVector2f>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
631             Иначе
631               Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector3 || GroomAttributeType == EOptimusGroomAttributeTypes::Rotator)
633                 Вызывает CreateInternalBuffers<FVector3f>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
636               Иначе
636                 Если (GroomAttributeType == EOptimusGroomAttributeTypes::Vector4)
638                   Вызывает CreateInternalBuffers<FVector4f>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
641                 Иначе
641                   Если (GroomAttributeType == EOptimusGroomAttributeTypes::LinearColor)
643                     Вызывает CreateInternalBuffers<FLinearColor>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
646                   Иначе
646                     Если (GroomAttributeType == EOptimusGroomAttributeTypes::Quat)
648                       Вызывает CreateInternalBuffers<FQuat4f>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
651                     Иначе
651                       Если (GroomAttributeType == EOptimusGroomAttributeTypes::Transform || GroomAttributeType == EOptimusGroomAttributeTypes::Matrix3x4)
653                         Вызывает CreateInternalBuffers<FTransform3f>(GroomAsset, GroupElements, GroomAttributeName, GroomAttributeGroup, GraphBuilder, GroomAttributeResources, IndexMappingResources, bHasIndexMapping)
```

<a id="sym-653854"></a>

## FOptimusGroomAttributeReadProviderProxy::CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 658 · function

```
void FOptimusGroomAttributeReadProviderProxy::CreateInternalBuffers(FRDGBuilder & GraphBuilder)
```

AST · строки 658–666

```
660 Перебор — for (const TPair<UGroomAsset*,UE::Groom::Private::FGroupElements>& AssetPair : GroupElements)
662   Вызывает AddGroupResources(AssetPair.Key, AssetPair.Value, GroomAttributeType, GroomAttributeName, GroomAttributeGroup, GraphBuilder, AttributeValuesResources, IndexMappingResources, bHasIndexMapping)
```

<a id="sym-653855"></a>

## FOptimusGroomAttributeReadProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 668 · function

```
void FOptimusGroomAttributeReadProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 668–677

```
670 Если (!FallbackStructuredSRV)
670   Записывает в FallbackStructuredSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, 16u))
672 Вызывает AttributeValuesResources.Reset()
673 Вызывает IndexMappingResources.Reset()
674 Вызывает bHasIndexMapping.Reset()
676 Вызывает CreateInternalBuffers(GraphBuilder)
```

<a id="sym-653856"></a>

## FOptimusGroomAttributeReadProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.cpp, строка 679 · function

```
void FOptimusGroomAttributeReadProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 679–732

```
681 Вызывает check(InDispatchData.NumInvocations == AttributeValuesResources.Num())
683 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
685 Объявляет — int32 InvocationIndex = 0;
686 Объявляет — int32 BaseValueIndex = 0;
687 Цикл — for (int32 AssetIndex = 0, NumAssets = GroupElements.Num(); AssetIndex < NumAssets; ++AssetIndex)
689   Объявляет — const UE::Groom::Private::FGroupElements& AssetElements = GroupElements[AssetIndex].Value;
690   Цикл — for (int32 InstanceIndex = 0, NumInstances = GroupElements[AssetIndex].Value.GroupIndices.Num(); InstanceIndex < NumInstances; ++InstanceIndex)
692     Объявляет — const int32 GroupIndex = GroupElements[AssetIndex].Value.GroupIndices[InstanceIndex];
694     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
695     Если (const FHairGroupInstance* GroupInstance = AssetElements.GroupInstances[InstanceIndex])
697       Объявляет — const int32 ElementCount = NumElements[AssetIndex][GroupIndex];
699       Записывает в Parameters.NumValues значение AssetElements.GroupOffsets[GroupIndex+1] - AssetElements.GroupOffsets[GroupIndex]
700       Записывает в Parameters.BaseValueIndex значение BaseValueIndex
701       Записывает в Parameters.ValueTypedData значение AttributeValuesResources[InvocationIndex]
703       Записывает в Parameters.bHasIndexMapping значение bHasIndexMapping[InvocationIndex]
704       Записывает в Parameters.IndexMappingBuffer значение IndexMappingResources[InvocationIndex]
706       Обновляет BaseValueIndex операцией += с ElementCount
708     Иначе
710       Записывает в Parameters.NumValues значение 0
711       Записывает в Parameters.BaseValueIndex значение BaseValueIndex
712       Записывает в Parameters.ValueTypedData значение FallbackStructuredSRV
714       Записывает в Parameters.bHasIndexMapping значение 0
715       Записывает в Parameters.IndexMappingBuffer значение FallbackStructuredSRV
717     Операция — ++InvocationIndex
721 Записывает в InvocationIndex значение 0
722 Перебор — for (const TPair<UGroomAsset*, UE::Groom::Private::FGroupElements>& AssetPair : GroupElements)
724   Перебор — for (int32 GroupIndex : AssetPair.Value.GroupIndices)
726     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
727     Записывает в Parameters.TotalValueCount значение BaseValueIndex
728     Операция — ++InvocationIndex
```

<a id="sym-653857"></a>

## UOptimusGroomAttributeReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 53 · prototype

```
FString UOptimusGroomAttributeReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653811)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-653858"></a>

## UOptimusGroomAttributeReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 54 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomAttributeReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653816)

<a id="sym-653859"></a>

## UOptimusGroomAttributeReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 55 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomAttributeReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653818)

<a id="sym-653860"></a>

## UOptimusGroomAttributeReadDataInterface::GetPropertyPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 56 · prototype

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusGroomAttributeReadDataInterface::GetPropertyPinDefinitions() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653813)

<a id="sym-653861"></a>

## UOptimusGroomAttributeReadDataInterface::CanPinDefinitionChange

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 57 · function

```
bool UOptimusGroomAttributeReadDataInterface::CanPinDefinitionChange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-653862"></a>

## UOptimusGroomAttributeReadDataInterface::RegisterPropertyChangeDelegatesForOwningNode

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 58 · prototype

```
void UOptimusGroomAttributeReadDataInterface::RegisterPropertyChangeDelegatesForOwningNode(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0654.md#sym-653817)

<a id="sym-653863"></a>

## UOptimusGroomAttributeReadDataInterface::PostEditChangeChainProperty

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 60 · prototype

```
void UOptimusGroomAttributeReadDataInterface::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0654.md#sym-653814)

<a id="sym-653864"></a>

## UOptimusGroomAttributeReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 65 · function

```
TCHAR const * UOptimusGroomAttributeReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomAttributeRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("GroomAttributeRead")
```

<a id="sym-653865"></a>

## UOptimusGroomAttributeReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 66 · prototype

```
void UOptimusGroomAttributeReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653819)

<a id="sym-653866"></a>

## UOptimusGroomAttributeReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 67 · prototype

```
void UOptimusGroomAttributeReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-653867"></a>

## UOptimusGroomAttributeReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 68 · prototype

```
TCHAR const * UOptimusGroomAttributeReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653821)

<a id="sym-653868"></a>

## UOptimusGroomAttributeReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 69 · prototype

```
void UOptimusGroomAttributeReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653823)

<a id="sym-653869"></a>

## UOptimusGroomAttributeReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 70 · prototype

```
void UOptimusGroomAttributeReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653822)

<a id="sym-653870"></a>

## UOptimusGroomAttributeReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 71 · prototype

```
void UOptimusGroomAttributeReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653824)

<a id="sym-653871"></a>

## UOptimusGroomAttributeReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 72 · prototype

```
UComputeDataProvider * UOptimusGroomAttributeReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653825)

<a id="sym-653872"></a>

## UOptimusGroomAttributeReadDataInterface::GetGroomAttributeName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 79 · prototype

```
FName UOptimusGroomAttributeReadDataInterface::GetGroomAttributeName()
```

[Разбор связанной реализации](symbols-0654.md#sym-653812)

<a id="sym-653873"></a>

## UOptimusGroomAttributeReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 120 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomAttributeReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0654.md#sym-653826)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-653874"></a>

## FOptimusGroomAttributeReadProviderProxy::FOptimusGroomAttributeReadProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 127 · prototype

```
FOptimusGroomAttributeReadProviderProxy::FOptimusGroomAttributeReadProviderProxy(UMeshComponent * InGroomComponent,const FName & InAtributeName,const EOptimusGroomExecDomain InAttributeGroup,const EOptimusGroomAttributeTypes InAttributeType)
```

[Разбор связанной реализации](symbols-0654.md#sym-653827)

<a id="sym-653875"></a>

## FOptimusGroomAttributeReadProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 131 · prototype

```
bool FOptimusGroomAttributeReadProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653828)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-653876"></a>

## FOptimusGroomAttributeReadProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 132 · prototype

```
void FOptimusGroomAttributeReadProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0654.md#sym-653855)

<a id="sym-653877"></a>

## FOptimusGroomAttributeReadProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 133 · prototype

```
void FOptimusGroomAttributeReadProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653829)

<a id="sym-653878"></a>

## FOptimusGroomAttributeReadProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 134 · prototype

```
void FOptimusGroomAttributeReadProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0654.md#sym-653856)

<a id="sym-653879"></a>

## FOptimusGroomAttributeReadProviderProxy::CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomAttributeRead.h, строка 141 · prototype

```
void FOptimusGroomAttributeReadProviderProxy::CreateInternalBuffers(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0654.md#sym-653854)

Комментарий исходника

```
Create internal buffers
```

<a id="sym-653880"></a>

## UOptimusGroomCollisionReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 21 · function

```
FString UOptimusGroomCollisionReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Collision". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Groom Collision")
```

<a id="sym-653881"></a>

## UOptimusGroomCollisionReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 26 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomCollisionReadDataInterface::GetPinDefinitions() const
```

AST · строки 26–39

```
28 Объявляет — static const FName CollisionVertices(UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Vertices);
29 Объявляет — static const FName CollisionTriangles(UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Triangles);
31 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
33 Вызывает Defs.Add({ "NumCollisionVertices", "ReadNumVertices", true, "NumCollisionVertices" })
34 Вызывает Defs.Add({ "VertexGlobalPosition", "ReadVertexGlobalPosition", CollisionVertices, "ReadNumVertices", true, "VertexGlobalPosition" })
35 Вызывает Defs.Add({ "NumCollisionTriangles", "ReadNumTriangles", true, "NumCollisionTriangles" })
36 Вызывает Defs.Add({ "TriangleVertexIndices", "ReadTriangleVertexIndices", CollisionTriangles, "ReadNumTriangles", true, "TriangleVertexIndices" })
38 Возвращает Defs
```

<a id="sym-653882"></a>

## UOptimusGroomCollisionReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 41 · function

```
TSubclassOf<UActorComponent> UOptimusGroomCollisionReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UGroomSolverComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает UGroomSolverComponent::StaticClass()
```

<a id="sym-653883"></a>

## UOptimusGroomCollisionReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 46 · function

```
void UOptimusGroomCollisionReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-653884"></a>

## UOptimusGroomCollisionReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 49 · function

```
void UOptimusGroomCollisionReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 49–68

```
51 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumTriangles")) .AddReturnType(EShaderFundamentalType::Uint)
59 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadVertexGlobalPosition")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
64 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadTriangleVertexIndices")) .AddReturnType(EShaderFundamentalType::Int, 3) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-653885"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 71 · function

```
FOptimusGroomCollisionReadParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 71–86

```
85 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomCollisionReadParameters>(UID)
```

<a id="sym-653886"></a>

## UOptimusGroomCollisionReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 90 · function

```
TCHAR const * UOptimusGroomCollisionReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 90–93

```
92 Возвращает TemplateFilePath
```

<a id="sym-653887"></a>

## UOptimusGroomCollisionReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 95 · function

```
void UOptimusGroomCollisionReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 95–98

```
97 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-653888"></a>

## UOptimusGroomCollisionReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 100 · function

```
void UOptimusGroomCollisionReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 100–110

```
102 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
107 Объявляет — FString TemplateFile;
108 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
109 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-653889"></a>

## UOptimusGroomCollisionReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 112 · function

```
UComputeDataProvider * UOptimusGroomCollisionReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 112–117

```
114 Объявляет — UOptimusGroomCollisionReadDataProvider* Provider = NewObject<UOptimusGroomCollisionReadDataProvider>();
115 Записывает в Provider->SolverComponent значение Cast<UGroomSolverComponent>(InBinding)
116 Возвращает Provider
```

<a id="sym-653890"></a>

## UOptimusGroomCollisionReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 119 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomCollisionReadDataProvider::GetRenderProxy()
```

AST · строки 119–122

```
121 Возвращает new FOptimusGroomCollisionReadDataProviderProxy(SolverComponent)
```

<a id="sym-653891"></a>

## FOptimusGroomCollisionReadDataProviderProxy::FOptimusGroomCollisionReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 124 · function

```
FOptimusGroomCollisionReadDataProviderProxy::FOptimusGroomCollisionReadDataProviderProxy(UGroomSolverComponent * SolverComponent)
```

AST · строки 124–130

```
126 Если (SolverComponent)
128   Записывает в CollisionObjects значение SolverComponent->GetCollisionComponents()
```

<a id="sym-653892"></a>

## FOptimusGroomCollisionReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 132 · function

```
bool FOptimusGroomCollisionReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 132–160

```
134 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
136   Возвращает false
139 Объявляет — int32 NumSections = 0;
140 Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : CollisionObjects)
142   Если (CollisionComponent.Key)
144     Если (const USkinnedMeshComponent* SkinnedMeshComponent = Cast<const USkinnedMeshComponent>(CollisionComponent.Key))
146       Если (SkinnedMeshComponent->MeshObject)
148         Объявляет — const FSkeletalMeshRenderData& MeshRenderData = SkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData();
149         Обновляет NumSections операцией += с MeshRenderData.LODRenderData[SkinnedMeshComponent->MeshObject->GetLOD()].RenderSections.Num()
154 Если (InValidationData.NumInvocations != NumSections)
156   Возвращает false
159 Возвращает true
```

<a id="sym-653893"></a>

## FOptimusGroomCollisionReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 162 · function

```
void FOptimusGroomCollisionReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 162–224

```
164 Если (!FallbackStructuredSRV)
164   Записывает в FallbackStructuredSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, 16u))
166 Вызывает CollisionResources.Reset()
167 Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : CollisionObjects)
169   Если (CollisionComponent.Key)
171     Если (const USkinnedMeshComponent* SkinnedMeshComponent = Cast<const USkinnedMeshComponent>(CollisionComponent.Key))
173       Если (SkinnedMeshComponent->MeshObject)
175         Объявляет — FCachedGeometry CachedGeometry;
176         Вызывает SkinnedMeshComponent->MeshObject->GetCachedGeometry(GraphBuilder, CachedGeometry)
178         Объявляет — const FSkeletalMeshRenderData& MeshRenderData = SkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData();
179         Вызывает check(CachedGeometry.Sections.Num() == MeshRenderData.LODRenderData[SkinnedMeshComponent->MeshObject->GetLOD()].RenderSections.Num())
181         Цикл — for(int32 SectionIndex = 0; SectionIndex < CachedGeometry.Sections.Num(); ++SectionIndex)
183           Объявляет — FCollisionResources& CollisionResource = CollisionResources.AddDefaulted_GetRef();
185           Записывает в CollisionResource.VertexPositions значение CachedGeometry.Sections[SectionIndex].PositionBuffer
186           Записывает в CollisionResource.TriangleIndices значение CachedGeometry.Sections[SectionIndex].IndexBuffer
187           Записывает в CollisionResource.NumTriangles значение CachedGeometry.Sections[SectionIndex].NumPrimitives
188           Записывает в CollisionResource.NumVertices значение CachedGeometry.Sections[SectionIndex].NumVertices
189           Записывает в CollisionResource.TriangleOffset значение CachedGeometry.Sections[SectionIndex].IndexBaseIndex
190           Записывает в CollisionResource.VertexOffset значение CachedGeometry.Sections[SectionIndex].VertexBaseIndex
194     Иначе
194       Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(CollisionComponent.Key))
196         Если (StaticMeshComponent->GetStaticMesh())
198           Если (const FStaticMeshRenderData* MeshRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData())
200             Объявляет — const int32 ValidLod = MeshRenderData->GetCurrentFirstLODIdx(0);
201             Если (MeshRenderData->LODResources.IsValidIndex(ValidLod))
203               Цикл — for(int32 SectionIndex = 0; SectionIndex < MeshRenderData->LODResources[ValidLod].Sections.Num(); ++SectionIndex)
205                 Объявляет — FCollisionResources& CollisionResource = CollisionResources.AddDefaulted_GetRef();
207                 Объявляет — const FStaticMeshSection& SectionData = MeshRenderData->LODResources[ValidLod].Sections[SectionIndex];
209                 Записывает в CollisionResource.VertexPositions значение MeshRenderData->LODResources[ValidLod].VertexBuffers.PositionVertexBuffer.GetSRV()
210                 Записывает в CollisionResource.TriangleIndices значение GraphBuilder.RHICmdList.CreateShaderResourceView(MeshRenderData->LODResources[ValidLod].IndexBuffer.IndexBufferRHI, FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Typed).SetFormat( MeshRenderData->LODResources[ValidLod].IndexBuffer.Is32Bit() ? PF_R32_UINT : PF_R16_UINT))
213                 Записывает в CollisionResource.NumTriangles значение SectionData.NumTriangles
214                 Записывает в CollisionResource.NumVertices значение SectionData.MaxVertexIndex - SectionData.MinVertexIndex
215                 Записывает в CollisionResource.TriangleOffset значение SectionData.FirstIndex
216                 Записывает в CollisionResource.VertexOffset значение SectionData.MinVertexIndex
```

<a id="sym-653894"></a>

## FOptimusGroomCollisionReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.cpp, строка 226 · function

```
void FOptimusGroomCollisionReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 226–258

```
228 Вызывает check(InDispatchData.NumInvocations == CollisionResources.Num())
229 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
231 Объявляет — int32 TotalNumVertices = 0;
232 Объявляет — int32 TotalNumTriangles = 0;
233 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
235   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
237   Объявляет — const FCollisionResources& CollisionResource = CollisionResources[InvocationIndex];
238   Записывает в Parameters.VertexOffset значение CollisionResource.VertexOffset
239   Записывает в Parameters.TriangleOffset значение CollisionResource.TriangleOffset
240   Записывает в Parameters.TriangleVertexIndices значение CollisionResource.TriangleIndices
241   Записывает в Parameters.VertexGlobalPositions значение CollisionResource.VertexPositions
242   Записывает в Parameters.NumTriangles значение CollisionResource.NumTriangles
243   Записывает в Parameters.NumVertices значение CollisionResource.NumVertices
244   Записывает в Parameters.BaseTriangleIndex значение TotalNumTriangles
245   Записывает в Parameters.BaseVertexIndex значение TotalNumVertices
247   Обновляет TotalNumVertices операцией += с CollisionResource.NumVertices
248   Обновляет TotalNumTriangles операцией += с CollisionResource.NumTriangles
251 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
253   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
255   Записывает в Parameters.TotalNumTriangles значение TotalNumTriangles
256   Записывает в Parameters.TotalNumVertices значение TotalNumVertices
```

<a id="sym-653895"></a>

## UOptimusGroomCollisionReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 29 · prototype

```
FString UOptimusGroomCollisionReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653880)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-653896"></a>

## UOptimusGroomCollisionReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 30 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomCollisionReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653881)

<a id="sym-653897"></a>

## UOptimusGroomCollisionReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 31 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomCollisionReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653882)

<a id="sym-653898"></a>

## UOptimusGroomCollisionReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 35 · function

```
TCHAR const * UOptimusGroomCollisionReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomCollisionRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("GroomCollisionRead")
```

<a id="sym-653899"></a>

## UOptimusGroomCollisionReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 36 · prototype

```
void UOptimusGroomCollisionReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653884)

<a id="sym-653900"></a>

## UOptimusGroomCollisionReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 37 · prototype

```
void UOptimusGroomCollisionReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-653901"></a>

## UOptimusGroomCollisionReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 38 · prototype

```
TCHAR const * UOptimusGroomCollisionReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653886)

<a id="sym-653902"></a>

## UOptimusGroomCollisionReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 39 · prototype

```
void UOptimusGroomCollisionReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653883)

<a id="sym-653903"></a>

## UOptimusGroomCollisionReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 40 · prototype

```
void UOptimusGroomCollisionReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653887)

<a id="sym-653904"></a>

## UOptimusGroomCollisionReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 41 · prototype

```
void UOptimusGroomCollisionReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653888)

<a id="sym-653905"></a>

## UOptimusGroomCollisionReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 42 · prototype

```
UComputeDataProvider * UOptimusGroomCollisionReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653889)

<a id="sym-653906"></a>

## UOptimusGroomCollisionReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 62 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomCollisionReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0654.md#sym-653890)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-653907"></a>

## FOptimusGroomCollisionReadDataProviderProxy::FOptimusGroomCollisionReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 69 · prototype

```
FOptimusGroomCollisionReadDataProviderProxy::FOptimusGroomCollisionReadDataProviderProxy(UGroomSolverComponent * SolverComponent)
```

[Разбор связанной реализации](symbols-0654.md#sym-653891)

<a id="sym-653908"></a>

## FOptimusGroomCollisionReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 72 · prototype

```
bool FOptimusGroomCollisionReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653892)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-653909"></a>

## FOptimusGroomCollisionReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 73 · prototype

```
void FOptimusGroomCollisionReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0654.md#sym-653893)

<a id="sym-653910"></a>

## FOptimusGroomCollisionReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomCollisionRead.h, строка 74 · prototype

```
void FOptimusGroomCollisionReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0654.md#sym-653894)

<a id="sym-653911"></a>

## UOptimusGroomExecDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 16 · function

```
FString UOptimusGroomExecDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Execute Groom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Execute Groom")
```

<a id="sym-653912"></a>

## UOptimusGroomExecDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 21 · function

```
FName UOptimusGroomExecDataInterface::GetCategory() const
```

AST · строки 21–24

```
23 Возвращает CategoryName::ExecutionDataInterfaces
```

<a id="sym-653913"></a>

## UOptimusGroomExecDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 26 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomExecDataInterface::GetPinDefinitions() const
```

AST · строки 26–31

```
28 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
29 Вызывает Defs.Add({ "NumThreads", "ReadNumThreads" })
30 Возвращает Defs
```

<a id="sym-653914"></a>

## UOptimusGroomExecDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 33 · function

```
TSubclassOf<UActorComponent> UOptimusGroomExecDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-653915"></a>

## UOptimusGroomExecDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 38 · function

```
void UOptimusGroomExecDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 38–43

```
40 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumThreads")) .AddReturnType(EShaderFundamentalType::Int, 3)
```

<a id="sym-653916"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 46 · function

```
FGroomExecDataInterfaceParameters, SHADER_PARAMETER(FIntVector,NumThreads)
```

Границы Ctags · строки 46–52

```
51 Вызывает InOutBuilder.AddNestedStruct<FGroomExecDataInterfaceParameters>(UID)
```

<a id="sym-653917"></a>

## UOptimusGroomExecDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 56 · function

```
TCHAR const * UOptimusGroomExecDataInterface::GetShaderVirtualPath() const
```

AST · строки 56–59

```
58 Возвращает TemplateFilePath
```

<a id="sym-653918"></a>

## UOptimusGroomExecDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 61 · function

```
void UOptimusGroomExecDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 61–64

```
63 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-653919"></a>

## UOptimusGroomExecDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 66 · function

```
void UOptimusGroomExecDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 66–76

```
68 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
73 Объявляет — FString TemplateFile;
74 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
75 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-653920"></a>

## UOptimusGroomExecDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 78 · function

```
UComputeDataProvider * UOptimusGroomExecDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 78–84

```
80 Объявляет — UOptimusGroomExecDataProvider* Provider = NewObject<UOptimusGroomExecDataProvider>();
81 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
82 Записывает в Provider->Domain значение Domain
83 Возвращает Provider
```

<a id="sym-653921"></a>

## UOptimusGroomExecDataInterface::GetExecutionDomainName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 86 · function

```
FName UOptimusGroomExecDataInterface::GetExecutionDomainName(const EOptimusGroomExecDomain ExecutionDomain)
```

AST · строки 86–122

```
88 Если (ExecutionDomain == EOptimusGroomExecDomain::ControlPoint)
90   Возвращает UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Points
92 Иначе
92   Если (ExecutionDomain == EOptimusGroomExecDomain::Curve)
94     Возвращает UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Curves
96   Иначе
96     Если (ExecutionDomain == EOptimusGroomExecDomain::StrandsEdges)
98       Возвращает UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Edges
100     Иначе
100       Если (ExecutionDomain == EOptimusGroomExecDomain::StrandsObjects)
102         Возвращает UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Objects
104       Иначе
104         Если (ExecutionDomain == EOptimusGroomExecDomain::GuidesPoints)
106           Возвращает UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points
108         Иначе
108           Если (ExecutionDomain == EOptimusGroomExecDomain::GuidesCurves)
110             Возвращает UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Curves
112           Иначе
112             Если (ExecutionDomain == EOptimusGroomExecDomain::GuidesEdges)
114               Возвращает UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Edges
116             Иначе
116               Если (ExecutionDomain == EOptimusGroomExecDomain::GuidesObjects)
118                 Возвращает UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Objects
121 Возвращает NAME_None
```

<a id="sym-653922"></a>

## UOptimusGroomExecDataInterface::GetSelectedExecutionDomainName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 124 · function

```
FName UOptimusGroomExecDataInterface::GetSelectedExecutionDomainName() const
```

Возвращает результат GetExecutionDomainName с аргументами Domain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает GetExecutionDomainName(Domain)
```

<a id="sym-653923"></a>

## UOptimusGroomExecDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 129 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomExecDataProvider::GetRenderProxy()
```

AST · строки 129–132

```
131 Возвращает new FOptimusGroomExecDataProviderProxy(MeshComponent, Domain)
```

<a id="sym-653924"></a>

## FOptimusGroomExecDataProviderProxy::FOptimusGroomExecDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 134 · function

```
FOptimusGroomExecDataProviderProxy::FOptimusGroomExecDataProviderProxy(UMeshComponent * MeshComponent,EOptimusGroomExecDomain InDomain)
```

AST · строки 134–144

```
136 Вызывает UE::Groom::Private::GatherGroupInstances(MeshComponent, GroupInstances)
138 Объявляет — TArray<const UGroomComponent*> GroomComponents;
139 Вызывает UE::Groom::Private::GatherGroomComponents(MeshComponent, GroomComponents)
140 Вызывает UE::Groom::Private::GroomComponentsToInstances(GroomComponents, GroupInstances)
141 Вызывает UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents,UOptimusGroomExecDataInterface::GetExecutionDomainName(InDomain), GroupCounts)
143 Записывает в Domain значение InDomain
```

<a id="sym-653925"></a>

## FOptimusGroomExecDataProviderProxy::GetDispatchThreadCount

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 146 · function

```
int32 FOptimusGroomExecDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & ThreadCounts) const
```

AST · строки 146–156

```
148 Вызывает ThreadCounts.Reset()
149 Вызывает ThreadCounts.Reserve(GroupCounts.Num())
151 Перебор — for (const int32& NumThreads : GroupCounts)
153   Вызывает ThreadCounts.Add(FIntVector(NumThreads, 1, 1))
155 Возвращает GroupCounts.Num()
```

<a id="sym-653926"></a>

## FOptimusGroomExecDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 158 · function

```
bool FOptimusGroomExecDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 158–190

```
160 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
162   Возвращает false
164 Если (InValidationData.NumInvocations != GroupInstances.Num())
166   Возвращает false
168 Если (GroupCounts.Num() == 0)
170   Возвращает false
172 Если (Domain == EOptimusGroomExecDomain::ControlPoint || Domain == EOptimusGroomExecDomain::Curve || Domain == EOptimusGroomExecDomain::StrandsEdges || Domain == EOptimusGroomExecDomain::StrandsObjects)
175   Если (!UE::Groom::Private::HaveStrandsInstanceResources(GroupInstances))
177     Возвращает false
181 Если (Domain == EOptimusGroomExecDomain::GuidesPoints || Domain == EOptimusGroomExecDomain::GuidesCurves || Domain == EOptimusGroomExecDomain::GuidesEdges || Domain == EOptimusGroomExecDomain::GuidesObjects)
184   Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances))
186     Возвращает false
189 Возвращает true
```

<a id="sym-653927"></a>

## FOptimusGroomExecDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.cpp, строка 192 · function

```
void FOptimusGroomExecDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 192–205

```
194 Объявляет — TArray<FIntVector> ThreadCounts;
195 Вызывает GetDispatchThreadCount(ThreadCounts)
196 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
198 Если (ThreadCounts.Num() == ParameterArray.Num())
200   Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
202     Записывает в ParameterArray[InvocationIndex].NumThreads значение ThreadCounts[InvocationIndex]
```

<a id="sym-653928"></a>

## UOptimusGroomExecDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 46 · prototype

```
FString UOptimusGroomExecDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653911)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-653929"></a>

## UOptimusGroomExecDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 47 · prototype

```
FName UOptimusGroomExecDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653912)

<a id="sym-653930"></a>

## UOptimusGroomExecDataInterface::IsVisible

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 48 · function

```
bool UOptimusGroomExecDataInterface::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-653931"></a>

## UOptimusGroomExecDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 49 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomExecDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653913)

<a id="sym-653932"></a>

## UOptimusGroomExecDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 50 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomExecDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653914)

<a id="sym-653933"></a>

## UOptimusGroomExecDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 54 · function

```
TCHAR const * UOptimusGroomExecDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomExec". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает TEXT("GroomExec")
```

<a id="sym-653934"></a>

## UOptimusGroomExecDataInterface::IsExecutionInterface

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 55 · function

```
bool UOptimusGroomExecDataInterface::IsExecutionInterface() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-653935"></a>

## UOptimusGroomExecDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 56 · prototype

```
void UOptimusGroomExecDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653915)

<a id="sym-653936"></a>

## UOptimusGroomExecDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 57 · prototype

```
void UOptimusGroomExecDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-653937"></a>

## UOptimusGroomExecDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 58 · prototype

```
TCHAR const * UOptimusGroomExecDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653917)

<a id="sym-653938"></a>

## UOptimusGroomExecDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 59 · prototype

```
void UOptimusGroomExecDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653918)

<a id="sym-653939"></a>

## UOptimusGroomExecDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 60 · prototype

```
void UOptimusGroomExecDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653919)

<a id="sym-653940"></a>

## UOptimusGroomExecDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 61 · prototype

```
UComputeDataProvider * UOptimusGroomExecDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653920)

<a id="sym-653941"></a>

## UOptimusGroomExecDataInterface::GetSelectedExecutionDomainName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 65 · prototype

```
FName UOptimusGroomExecDataInterface::GetSelectedExecutionDomainName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653922)

Комментарий исходника

```
~ Begin IOptimusDeprecatedExecutionDataInterface Interface
```

<a id="sym-653942"></a>

## UOptimusGroomExecDataInterface::GetExecutionDomainName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 69 · prototype

```
FName UOptimusGroomExecDataInterface::GetExecutionDomainName(const EOptimusGroomExecDomain ExecutionDomain)
```

[Разбор связанной реализации](symbols-0654.md#sym-653921)

Комментарий исходника

```
static function to retrieve the execution domain name
```

<a id="sym-653943"></a>

## UOptimusGroomExecDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 94 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomExecDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0654.md#sym-653923)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-653944"></a>

## FOptimusGroomExecDataProviderProxy::FOptimusGroomExecDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 101 · prototype

```
FOptimusGroomExecDataProviderProxy::FOptimusGroomExecDataProviderProxy(UMeshComponent * MeshComponent,EOptimusGroomExecDomain InDomain)
```

[Разбор связанной реализации](symbols-0654.md#sym-653924)

<a id="sym-653945"></a>

## FOptimusGroomExecDataProviderProxy::GetDispatchThreadCount

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 104 · prototype

```
int32 FOptimusGroomExecDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & ThreadCounts) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653925)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-653946"></a>

## FOptimusGroomExecDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 105 · prototype

```
bool FOptimusGroomExecDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653926)

<a id="sym-653947"></a>

## FOptimusGroomExecDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsExec.h, строка 106 · prototype

```
void FOptimusGroomExecDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0654.md#sym-653927)

<a id="sym-653948"></a>

## UOptimusGroomAssetComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 25 · function

```
FText UOptimusGroomAssetComponentSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GroomAssetComponent", "Groom Asset Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("GroomAssetComponent", "Groom Asset Component")
```

<a id="sym-653949"></a>

## UOptimusGroomAssetComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 30 · function

```
TSubclassOf<UActorComponent> UOptimusGroomAssetComponentSource::GetComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-653950"></a>

## UOptimusGroomAssetComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 35 · function

```
bool UOptimusGroomAssetComponentSource::IsUsableAsPrimarySource() const
```

AST · строки 35–38

```
37 Возвращает GetComponentClass()->IsChildOf<UMeshComponent>()
```

<a id="sym-653951"></a>

## UOptimusGroomAssetComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 40 · function

```
TArray<FName> UOptimusGroomAssetComponentSource::GetExecutionDomains() const
```

AST · строки 40–45

```
42 Возвращает {FStrandsExecutionDomains::Edges, FStrandsExecutionDomains::Objects, FStrandsExecutionDomains::Curves, FStrandsExecutionDomains::Points, FGuidesExecutionDomains::Edges, FGuidesExecutionDomains::Objects, FGuidesExecutionDomains::Curves, FGuidesExecutionDomains::Points, FMeshesExecutionDomains::Bones, FMeshesExecutionDomains::Vertices}
```

<a id="sym-653952"></a>

## UOptimusGroomAssetComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 47 · function

```
int32 UOptimusGroomAssetComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 47–50

```
49 Возвращает 0
```

<a id="sym-653953"></a>

## UOptimusGroomAssetComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 52 · function

```
uint32 UOptimusGroomAssetComponentSource::GetDefaultNumInvocations(const UActorComponent * ActorComponent,int32 LodIndex) const
```

AST · строки 52–70

```
54 Объявляет — TArray<const UGroomComponent*> GroomComponents;
55 Вызывает UE::Groom::Private::GatherGroomComponents(ActorComponent, GroomComponents)
57 Объявляет — uint32 NumInvocations = 0;
58 Перебор — for(const UGroomComponent* GroomComponent : GroomComponents)
60   Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
61   Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
63     Если (GroomComponent->IsDeformationEnable(GroupIndex) && GroomComponent->GetGroupInstance(GroupIndex))
65       Операция — ++NumInvocations
69 Возвращает NumInvocations
```

<a id="sym-653954"></a>

## UOptimusGroomAssetComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 72 · function

```
bool UOptimusGroomAssetComponentSource::GetComponentElementCountsForExecutionDomain(FName DomainName,const UActorComponent * ActorComponent,int32 LodIndex,TArray<int32> & InvocationElementCounts) const
```

AST · строки 72–81

```
75 Объявляет — TArray<const UGroomComponent*> GroomComponents;
76 Вызывает UE::Groom::Private::GatherGroomComponents(ActorComponent, GroomComponents)
78 Вызывает InvocationElementCounts.Reset()
79 Объявляет — const uint32 TotalCount = UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, DomainName, InvocationElementCounts);
80 Возвращает true
```

<a id="sym-653955"></a>

## UOptimusGroomSolverComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 96 · function

```
FText UOptimusGroomSolverComponentSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GroomSolverComponent", "Groom Solver Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("GroomSolverComponent", "Groom Solver Component")
```

<a id="sym-653956"></a>

## UOptimusGroomSolverComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 101 · function

```
TSubclassOf<UActorComponent> UOptimusGroomSolverComponentSource::GetComponentClass() const
```

Возвращает результат UGroomSolverComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает UGroomSolverComponent::StaticClass()
```

<a id="sym-653957"></a>

## UOptimusGroomSolverComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 106 · function

```
bool UOptimusGroomSolverComponentSource::IsUsableAsPrimarySource() const
```

AST · строки 106–109

```
108 Возвращает GetComponentClass()->IsChildOf<UGroomSolverComponent>()
```

<a id="sym-653958"></a>

## UOptimusGroomSolverComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 111 · function

```
TArray<FName> UOptimusGroomSolverComponentSource::GetExecutionDomains() const
```

AST · строки 111–116

```
113 Возвращает {FSolverExecutionDomains::Points, FSolverExecutionDomains::Edges, FSolverExecutionDomains::Curves, FSolverExecutionDomains::Objects, FDynamicExecutionDomains::Points, FDynamicExecutionDomains::Curves, FKinematicExecutionDomains::Points, FKinematicExecutionDomains::Curves, FDynamicExecutionDomains::Edges, FKinematicExecutionDomains::Edges}
```

<a id="sym-653959"></a>

## UOptimusGroomSolverComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 118 · function

```
int32 UOptimusGroomSolverComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 118–121

```
120 Возвращает 0
```

<a id="sym-653960"></a>

## UOptimusGroomSolverComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 123 · function

```
uint32 UOptimusGroomSolverComponentSource::GetDefaultNumInvocations(const UActorComponent * ActorComponent,int32 LodIndex) const
```

AST · строки 123–126

```
125 Возвращает 1
```

<a id="sym-653961"></a>

## UOptimusGroomSolverComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 128 · function

```
bool UOptimusGroomSolverComponentSource::GetComponentElementCountsForExecutionDomain(FName DomainName,const UActorComponent * ActorComponent,int32 LodIndex,TArray<int32> & InvocationElementCounts) const
```

AST · строки 128–186

```
131 Если (const UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(ActorComponent))
133   Объявляет — TArray<const UGroomComponent*> GroomComponents;
134   Перебор — for(const TObjectPtr<UGroomComponent>& GroomComponent : GroomSolver->GetGroomComponents())
136     Вызывает GroomComponents.Add(GroomComponent)
138   Объявляет — TArray<int32> LocalElementCounts;
139   Объявляет — uint32 TotalCount = 0;
141   Если (DomainName == FSolverExecutionDomains::Objects)
143     Записывает в TotalCount значение UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Objects, LocalElementCounts)
145   Иначе
145     Если (DomainName == FSolverExecutionDomains::Curves)
147       Записывает в TotalCount значение UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Curves, LocalElementCounts)
149     Иначе
149       Если (DomainName == FSolverExecutionDomains::Edges)
151         Записывает в TotalCount значение UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Edges, LocalElementCounts)
153       Иначе
153         Если (DomainName == FSolverExecutionDomains::Points)
155           Записывает в TotalCount значение UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points, LocalElementCounts)
157         Иначе
157           Если (DomainName == FDynamicExecutionDomains::Curves)
159             Записывает в TotalCount значение GroomSolver->GetSolverSettings().CurveDynamicIndices.Num()
161           Иначе
161             Если (DomainName == FDynamicExecutionDomains::Points)
163               Записывает в TotalCount значение GroomSolver->GetSolverSettings().PointDynamicIndices.Num()
165             Иначе
165               Если (DomainName == FDynamicExecutionDomains::Edges)
167                 Записывает в TotalCount значение GroomSolver->GetSolverSettings().PointDynamicIndices.Num() - GroomSolver->GetSolverSettings().CurveDynamicIndices.Num()
169               Иначе
169                 Если (DomainName == FKinematicExecutionDomains::Curves)
171                   Записывает в TotalCount значение GroomSolver->GetSolverSettings().CurveKinematicIndices.Num()
173                 Иначе
173                   Если (DomainName == FKinematicExecutionDomains::Points)
175                     Записывает в TotalCount значение GroomSolver->GetSolverSettings().PointKinematicIndices.Num()
177                   Иначе
177                     Если (DomainName == FKinematicExecutionDomains::Edges)
179                       Записывает в TotalCount значение GroomSolver->GetSolverSettings().PointKinematicIndices.Num() - GroomSolver->GetSolverSettings().CurveKinematicIndices.Num()
181   Записывает в TotalCount значение FMath::Max(TotalCount, 1u)
182   Вызывает InvocationElementCounts.Init(TotalCount,1)
183   Возвращает TotalCount != 0
185 Возвращает false
```

<a id="sym-653962"></a>

## UOptimusGroomCollisionComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 191 · function

```
FText UOptimusGroomCollisionComponentSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GroomCollisionComponent", "Groom Collision Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает LOCTEXT("GroomCollisionComponent", "Groom Collision Component")
```

<a id="sym-653963"></a>

## UOptimusGroomCollisionComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 196 · function

```
TSubclassOf<UActorComponent> UOptimusGroomCollisionComponentSource::GetComponentClass() const
```

Возвращает результат UGroomSolverComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает UGroomSolverComponent::StaticClass()
```

<a id="sym-653964"></a>

## UOptimusGroomCollisionComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 201 · function

```
bool UOptimusGroomCollisionComponentSource::IsUsableAsPrimarySource() const
```

AST · строки 201–204

```
203 Возвращает GetComponentClass()->IsChildOf<UGroomSolverComponent>()
```

<a id="sym-653965"></a>

## UOptimusGroomCollisionComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 206 · function

```
TArray<FName> UOptimusGroomCollisionComponentSource::GetExecutionDomains() const
```

AST · строки 206–209

```
208 Возвращает {FCollisionExecutionDomains::Vertices, FCollisionExecutionDomains::Triangles}
```

<a id="sym-653966"></a>

## UOptimusGroomCollisionComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 211 · function

```
int32 UOptimusGroomCollisionComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 211–228

```
213 Объявляет — int32 LODIndex = 0;
214 Если (const UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(InComponent))
216   Объявляет — int32 LODCount = 1;
217   Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : GroomSolver->GetCollisionComponents())
219     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(CollisionComponent.Key))
221       Обновляет LODIndex операцией += с SkinnedMeshComponent->GetPredictedLODLevel() * LODCount
222       Обновляет LODCount операцией *= с SkinnedMeshComponent->GetNumLODs()
227 Возвращает LODIndex
```

<a id="sym-653967"></a>

## UOptimusGroomCollisionComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 230 · function

```
uint32 UOptimusGroomCollisionComponentSource::GetDefaultNumInvocations(const UActorComponent * ActorComponent,int32 LodIndex) const
```

AST · строки 230–243

```
232 Если (const UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(ActorComponent))
234   Объявляет — TArray<TPair<TObjectPtr<UMeshComponent>, int32>> CollisionComponents;
235   Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : GroomSolver->GetCollisionComponents())
237     Вызывает CollisionComponents.Add(CollisionComponent)
239   Возвращает UE::Groom::Private::GetCollisionNumInvocations(CollisionComponents)
242 Возвращает 0
```

<a id="sym-653968"></a>

## UOptimusGroomCollisionComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.cpp, строка 245 · function

```
bool UOptimusGroomCollisionComponentSource::GetComponentElementCountsForExecutionDomain(FName DomainName,const UActorComponent * ActorComponent,int32 LodIndex,TArray<int32> & InvocationElementCounts) const
```

AST · строки 245–260

```
248 Если (const UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(ActorComponent))
250   Объявляет — TArray<TPair<TObjectPtr<UMeshComponent>, int32>> CollisionComponents;
251   Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : GroomSolver->GetCollisionComponents())
253     Вызывает CollisionComponents.Add(CollisionComponent)
255   Вызывает InvocationElementCounts.Reset()
256   Объявляет — const uint32 TotalCount = UE::Groom::Private::GetCollisionInvocationElementCounts(CollisionComponents, DomainName, InvocationElementCounts);
257   Возвращает true
259 Возвращает false
```

<a id="sym-653969"></a>

## UOptimusGroomAssetComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 42 · prototype

```
FText UOptimusGroomAssetComponentSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653948)

Комментарий исходника

```
~ Begin  UOptimusComponentSource implementations
```

<a id="sym-653970"></a>

## UOptimusGroomAssetComponentSource::GetBindingName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 43 · function

```
FName UOptimusGroomAssetComponentSource::GetBindingName() const
```

Возвращает результат FName с аргументами "Groom Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FName("Groom Asset")
```

<a id="sym-653971"></a>

## UOptimusGroomAssetComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 44 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomAssetComponentSource::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653949)

<a id="sym-653972"></a>

## UOptimusGroomAssetComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 45 · prototype

```
TArray<FName> UOptimusGroomAssetComponentSource::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653951)

<a id="sym-653973"></a>

## UOptimusGroomAssetComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 46 · prototype

```
int32 UOptimusGroomAssetComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653952)

<a id="sym-653974"></a>

## UOptimusGroomAssetComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 47 · prototype

```
uint32 UOptimusGroomAssetComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653953)

<a id="sym-653975"></a>

## UOptimusGroomAssetComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 48 · prototype

```
bool UOptimusGroomAssetComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653954)

<a id="sym-653976"></a>

## UOptimusGroomAssetComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 49 · prototype

```
bool UOptimusGroomAssetComponentSource::IsUsableAsPrimarySource() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653950)

<a id="sym-653977"></a>

## UOptimusGroomSolverComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 85 · prototype

```
FText UOptimusGroomSolverComponentSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653955)

Комментарий исходника

```
~ Begin  UOptimusComponentSource implementations
```

<a id="sym-653978"></a>

## UOptimusGroomSolverComponentSource::GetBindingName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 86 · function

```
FName UOptimusGroomSolverComponentSource::GetBindingName() const
```

Возвращает результат FName с аргументами "Groom Solver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FName("Groom Solver")
```

<a id="sym-653979"></a>

## UOptimusGroomSolverComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 87 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomSolverComponentSource::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653956)

<a id="sym-653980"></a>

## UOptimusGroomSolverComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 88 · prototype

```
TArray<FName> UOptimusGroomSolverComponentSource::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653958)

<a id="sym-653981"></a>

## UOptimusGroomSolverComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 89 · prototype

```
int32 UOptimusGroomSolverComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653959)

<a id="sym-653982"></a>

## UOptimusGroomSolverComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 90 · prototype

```
uint32 UOptimusGroomSolverComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653960)

<a id="sym-653983"></a>

## UOptimusGroomSolverComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 91 · prototype

```
bool UOptimusGroomSolverComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653961)

<a id="sym-653984"></a>

## UOptimusGroomSolverComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 92 · prototype

```
bool UOptimusGroomSolverComponentSource::IsUsableAsPrimarySource() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653957)

<a id="sym-653985"></a>

## UOptimusGroomCollisionComponentSource::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 113 · prototype

```
FText UOptimusGroomCollisionComponentSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653962)

Комментарий исходника

```
~ Begin  UOptimusComponentSource implementations
```

<a id="sym-653986"></a>

## UOptimusGroomCollisionComponentSource::GetBindingName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 114 · function

```
FName UOptimusGroomCollisionComponentSource::GetBindingName() const
```

Возвращает результат FName с аргументами "Groom Collision". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает FName("Groom Collision")
```

<a id="sym-653987"></a>

## UOptimusGroomCollisionComponentSource::GetComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 115 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomCollisionComponentSource::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653963)

<a id="sym-653988"></a>

## UOptimusGroomCollisionComponentSource::GetExecutionDomains

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 116 · prototype

```
TArray<FName> UOptimusGroomCollisionComponentSource::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653965)

<a id="sym-653989"></a>

## UOptimusGroomCollisionComponentSource::GetLodIndex

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 117 · prototype

```
int32 UOptimusGroomCollisionComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653966)

<a id="sym-653990"></a>

## UOptimusGroomCollisionComponentSource::GetDefaultNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 118 · prototype

```
uint32 UOptimusGroomCollisionComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653967)

<a id="sym-653991"></a>

## UOptimusGroomCollisionComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 119 · prototype

```
bool UOptimusGroomCollisionComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653968)

<a id="sym-653992"></a>

## UOptimusGroomCollisionComponentSource::IsUsableAsPrimarySource

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomDomainsSource.h, строка 120 · prototype

```
bool UOptimusGroomCollisionComponentSource::IsUsableAsPrimarySource() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653964)

<a id="sym-653993"></a>

## UOptimusGroomGuidesReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 24 · function

```
FString UOptimusGroomGuidesReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Guides". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("Groom Guides")
```

<a id="sym-653994"></a>

## UOptimusGroomGuidesReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 29 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomGuidesReadDataInterface::GetPinDefinitions() const
```

AST · строки 29–50

```
31 Объявляет — static const FName GuidesPoints(UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points);
32 Объявляет — static const FName GuidesCurves(UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Curves);
34 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
37 Вызывает Defs.Add({ "NumGuidePoints", "ReadNumPoints", false, "NumGuidesPoints" })
38 Вызывает Defs.Add({ "NumGuideCurves", "ReadNumCurves", false, "NumGuidesCurves" })
39 Вызывает Defs.Add({ "Position", "ReadPointRestPosition", GuidesPoints, "ReadNumPoints", false, "PointRestPosition"})
40 Вызывает Defs.Add({ "CurveOffsetPoint", "ReadCurvePointOffset", GuidesCurves, "ReadNumCurves", false, "CurvePointOffset" })
41 Вызывает Defs.Add({ "CurveNumPoint", "ReadCurveNumPoints", GuidesCurves, "ReadNumCurves", false, "CurveNumPoints"})
42 Вызывает Defs.Add({ "PointCurveIndex", "ReadPointCurveIndex", GuidesPoints, "ReadNumPoints", false, "PointCurveIndex" })
43 Вызывает Defs.Add({ "CurveRestTransform", "ReadCurveRestTransform", GuidesCurves, "ReadNumCurves", false, "CurveRestTransform" })
44 Вызывает Defs.Add({ "CurveDeformedTransform", "ReadCurveDeformedTransform", GuidesCurves, "ReadNumCurves", true, "CurveDeformedTransform" })
45 Вызывает Defs.Add({ "ObjectRestTransform", "ReadObjectRestTransform", false, "ObjectRestTransform" })
46 Вызывает Defs.Add({ "ObjectDeformedTransform", "ReadObjectDeformedTransform", true, "ObjectDeformedTransform" })
47 Вызывает Defs.Add({ "GuidesObjectIndex", "ReadObjectIndex", true, "GuidesObjectIndex" })
49 Возвращает Defs
```

<a id="sym-653995"></a>

## UOptimusGroomGuidesReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 52 · function

```
TSubclassOf<UActorComponent> UOptimusGroomGuidesReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-653996"></a>

## UOptimusGroomGuidesReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 57 · function

```
void UOptimusGroomGuidesReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 57–60

```
59 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_SKINNED_TRANSFORM"), 2)
```

<a id="sym-653997"></a>

## UOptimusGroomGuidesReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 62 · function

```
void UOptimusGroomGuidesReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 62–113

```
64 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumPoints")) .AddReturnType(EShaderFundamentalType::Uint)
68 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumCurves")) .AddReturnType(EShaderFundamentalType::Uint)
72 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectIndex")) .AddReturnType(EShaderFundamentalType::Uint)
76 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointRestPosition")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
81 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurvePointOffset")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
86 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveNumPoints")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointCurveIndex")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
96 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveRestTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
101 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveDeformedTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
106 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectRestTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4)
110 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectDeformedTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4)
```

<a id="sym-653998"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 116 · function

```
FOptimusGroomGuidesReadParameters, SHADER_PARAMETER(uint32,PointCount)
```

Границы Ctags · строки 116–140

```
139 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomGuidesReadParameters>(UID)
```

<a id="sym-653999"></a>

## UOptimusGroomGuidesReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 144 · function

```
TCHAR const * UOptimusGroomGuidesReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 144–147

```
146 Возвращает TemplateFilePath
```

<a id="sym-654000"></a>

## UOptimusGroomGuidesReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 149 · function

```
void UOptimusGroomGuidesReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 149–152

```
151 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

