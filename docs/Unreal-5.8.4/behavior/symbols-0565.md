# Записи 564001–565000

[По модулям](README.md) · [Предыдущий том](symbols-0564.md) · [Следующий том](symbols-0566.md)

<a id="sym-564001"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 419 · function

```
void FPCGDataDesc::AddElementCount(FIntVector4 InElementCountToAdd)
```

AST · строки 419–423

```
421 Вызывает ensure(ElementDimension == EPCGElementDimension::Four)
422 Обновляет ElementCount операцией += с InElementCountToAdd
```

<a id="sym-564002"></a>

## FPCGDataDesc::ScaleElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 425 · function

```
void FPCGDataDesc::ScaleElementCount(int32 InMultiplier)
```

AST · строки 425–428

```
427 Обновляет ElementCount операцией *= с InMultiplier
```

<a id="sym-564003"></a>

## FPCGDataDesc::CombineElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 430 · function

```
FPCGDataDesc & FPCGDataDesc::CombineElementCount(const FPCGDataDesc & Other,EPCGElementMultiplicity Multiplicity)
```

Границы Ctags · строки 430–525

```
432 Если (Multiplicity == EPCGElementMultiplicity::Sum)
434   Если (ElementDimension == EPCGElementDimension::One)
437     Обновляет ElementCount.X операцией += с Other.ComputeTotalElementCount()
439   Иначе
439     Если (ElementDimension == EPCGElementDimension::Two)
441       Если (Other.ElementDimension == EPCGElementDimension::One)
443         Обновляет ElementCount.X операцией += с Other.ElementCount.X
444         Обновляет ElementCount.Y операцией += с Other.ElementCount.X
446       Иначе
448         Обновляет ElementCount операцией += с Other.ElementCount
449         Записывает в ElementCount.Z значение 0
450         Записывает в ElementCount.W значение 0
453     Иначе
453       Если (ElementDimension == EPCGElementDimension::Three)
455         Если (Other.ElementDimension == EPCGElementDimension::One)
457           Обновляет ElementCount.X операцией += с Other.ElementCount.X
458           Обновляет ElementCount.Y операцией += с Other.ElementCount.X
459           Обновляет ElementCount.Z операцией += с Other.ElementCount.X
461         Иначе
463           Обновляет ElementCount операцией += с Other.ElementCount
464           Записывает в ElementCount.W значение 0
467       Иначе
467         Если (ElementDimension == EPCGElementDimension::Four)
469           Если (Other.ElementDimension == EPCGElementDimension::One)
471             Обновляет ElementCount.X операцией += с Other.ElementCount.X
472             Обновляет ElementCount.Y операцией += с Other.ElementCount.X
473             Обновляет ElementCount.Z операцией += с Other.ElementCount.X
474             Обновляет ElementCount.W операцией += с Other.ElementCount.X
476           Иначе
478             Обновляет ElementCount операцией += с Other.ElementCount
482 Иначе
484   Если (ElementDimension == EPCGElementDimension::One)
487     Обновляет ElementCount.X операцией *= с Other.ComputeTotalElementCount()
489   Иначе
489     Если (ElementDimension == EPCGElementDimension::Two)
491       Если (Other.ElementDimension == EPCGElementDimension::One)
493         Обновляет ElementCount операцией *= с Other.ElementCount.X
495       Иначе
497         Обновляет ElementCount операцией *= с Other.ElementCount
500     Иначе
500       Если (ElementDimension == EPCGElementDimension::Three)
502         Если (Other.ElementDimension == EPCGElementDimension::One)
504           Обновляет ElementCount операцией *= с Other.ElementCount.X
506         Иначе
508           Обновляет ElementCount операцией *= с Other.ElementCount
511       Иначе
511         Если (ElementDimension == EPCGElementDimension::Four)
513           Если (Other.ElementDimension == EPCGElementDimension::One)
515             Обновляет ElementCount операцией *= с Other.ElementCount.X
517           Иначе
519             Обновляет ElementCount операцией *= с Other.ElementCount
524 Возвращает *this
```

<a id="sym-564004"></a>

## FPCGDataDesc::CombineElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 527 · function

```
FPCGDataDesc FPCGDataDesc::CombineElementCount(const FPCGDataDesc & A,const FPCGDataDesc & B,EPCGElementMultiplicity Multiplicity)
```

AST · строки 527–532

```
529 Объявляет — FPCGDataDesc Desc = A;
530 Вызывает Desc.CombineElementCount(B, Multiplicity)
531 Возвращает Desc
```

<a id="sym-564005"></a>

## FPCGDataDesc::IsAttributeAllocated

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 534 · function

```
bool FPCGDataDesc::IsAttributeAllocated(int32 InAttributeId) const
```

AST · строки 534–566

```
537 Если (Type == FPCGDataTypeInfoPoint::AsId() && InAttributeId < PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS)
539   Выбор ветви — switch (InAttributeId)
541     Ветка PCGDataCollectionPackingConstants::POINT_POSITION_ATTRIBUTE_ID
542       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Transform)
543     Ветка PCGDataCollectionPackingConstants::POINT_ROTATION_ATTRIBUTE_ID
544       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Transform)
545     Ветка PCGDataCollectionPackingConstants::POINT_SCALE_ATTRIBUTE_ID
546       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Transform)
547     Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MIN_ATTRIBUTE_ID
548       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::BoundsMin)
549     Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MAX_ATTRIBUTE_ID
550       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::BoundsMax)
551     Ветка PCGDataCollectionPackingConstants::POINT_COLOR_ATTRIBUTE_ID
552       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Color)
553     Ветка PCGDataCollectionPackingConstants::POINT_SEED_ATTRIBUTE_ID
554       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Seed)
555     Ветка PCGDataCollectionPackingConstants::POINT_STEEPNESS_ATTRIBUTE_ID
556       Возвращает !!(AllocatedPointProperties & EPCGPointNativeProperties::Steepness)
558     Ветка PCGDataCollectionPackingConstants::POINT_DENSITY_ATTRIBUTE_ID
559       Возвращает true
560     Ветка default
561       Возвращает true
565 Возвращает true
```

<a id="sym-564006"></a>

## FPCGDataDesc::GetTagStringKeysMutable

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 568 · function

```
TArrayView<int32> FPCGDataDesc::GetTagStringKeysMutable()
```

Возвращает результат MakeArrayView с аргументами TagStringKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает MakeArrayView(TagStringKeys)
```

<a id="sym-564007"></a>

## FPCGDataDesc::InitializeAttributeDescs

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 573 · function

```
void FPCGDataDesc::InitializeAttributeDescs(const UPCGData * InData,const UPCGDataBinding * InBinding)
```

AST · строки 573–681

```
575 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataDesc::InitializeAttributeDescs)
577 Если (Type == FPCGDataTypeInfoPoint::AsId())
579   Вызывает AttributeDescs.Append(PCGDataDescriptionConstants::PointPropertyDescs, PCGDataCollectionPackingConstants::NUM_POINT_PROPERTIES)
581   Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
583     Записывает в AllocatedPointProperties значение PointData->GetAllocatedProperties()
586 Иначе
588 Объявляет — const UPCGMetadata* Metadata = (InData && PCGComputeHelpers::ShouldImportAttributesFromData(InData)) ? InData->ConstMetadata() : nullptr;
590 Если (InBinding && Metadata)
592   Объявляет — const FPCGMetadataDomainID MetadataDefaultDomainID = Metadata->GetConstDefaultMetadataDomain()->GetDomainID();
594   Объявляет — TArray<FPCGAttributeIdentifier> AttributeIdentifiers;
595   Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
596   Вызывает Metadata->GetAllAttributes(AttributeIdentifiers, AttributeTypes)
599   Объявляет — TMap<FPCGMetadataDomainID, TUniquePtr<const IPCGAttributeAccessorKeys>> AllKeys;
601   Цикл — for (int CustomAttributeIndex = 0; CustomAttributeIndex < AttributeIdentifiers.Num(); ++CustomAttributeIndex)
606     Объявляет — FPCGAttributeIdentifier AttributeIdentifier = AttributeIdentifiers[CustomAttributeIndex];
607     Если (AttributeIdentifier.MetadataDomain != PCGMetadataDomainID::Default && AttributeIdentifier.MetadataDomain != MetadataDefaultDomainID)
609       Переходит к следующей итерации — continue;
613     Если (AttributeIdentifier.MetadataDomain == MetadataDefaultDomainID)
615       Записывает в AttributeIdentifier.MetadataDomain значение PCGMetadataDomainID::Default
618     Объявляет — const EPCGKernelAttributeType AttributeType = PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType(AttributeTypes[CustomAttributeIndex]);
620     Если (AttributeType == EPCGKernelAttributeType::Invalid)
622       Объявляет — const UEnum* EnumClass = StaticEnum<EPCGMetadataTypes>();
623       Вызывает check(EnumClass)
625       Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(AttributeIdentifier.Name);
626       Вызывает InData->SetDomainFromDomainID(AttributeIdentifier.MetadataDomain, Selector)
628       Вызывает UE_LOGF(LogPCG, Warning, "Skipping attribute '%ls'. '%ls' type attributes are not supported on GPU.", *Selector.ToString(), *EnumClass->GetNameStringByValue(static_cast<int64>(AttributeTypes[CustomAttributeIndex])))
632       Переходит к следующей итерации — continue;
636     Если (CustomAttributeIndex >= PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
639       Вызывает UE_LOGF(LogPCG, Warning, "Attempted to exceed max number of custom attributes (%d). Additional attributes will be ignored.", PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
640       Выходит из ближайшего цикла или switch — break;
643     Объявляет — TArray<int32> UniqueStringKeys;
645     Если (AttributeType == EPCGKernelAttributeType::StringKey || AttributeType == EPCGKernelAttributeType::Name)
647       Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(AttributeIdentifier.MetadataDomain);
648       Объявляет — const FPCGMetadataAttributeBase* AttributeBase = MetadataDomain->GetConstAttribute(AttributeIdentifier.Name);
649       Вызывает check(MetadataDomain && AttributeBase)
651       Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(AttributeBase, MetadataDomain);
652       Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys>& Keys = AllKeys.FindOrAdd(AttributeIdentifier.MetadataDomain);
653       Если (!Keys.IsValid())
655         Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(AttributeIdentifier.Name);
656         Вызывает InData->SetDomainFromDomainID(AttributeIdentifier.MetadataDomain, Selector)
657         Записывает в Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(InData, Selector)
660       Вызывает check(Accessor && Keys)
662       Вызывает PCGMetadataElementCommon::ApplyOnAccessor<FString>(*Keys, *Accessor, [&UniqueStringKeys, &StringTable = InBinding->GetStringTable()](const FString& InValue, int32) { const int StringTableIndex = StringTable.IndexOfByKey(InValue); if (StringTableIndex != INDEX_NONE) { UniqueStringKeys.AddUnique(StringTableIndex); } })
672     Объявляет — const int32 AttributeId = InBinding->GetAttributeId(AttributeIdentifier, AttributeType);
673     Вызывает ensureMsgf(AttributeId != INDEX_NONE, TEXT("Attribute '%s' type %d was missing from attribute table."), *AttributeIdentifier.Name.ToString(), (int32)AttributeType)
675     Если (AttributeId != INDEX_NONE)
677       Вызывает AttributeDescs.Emplace(AttributeId, AttributeType, AttributeIdentifier, &UniqueStringKeys)
```

<a id="sym-564008"></a>

## FPCGDataDesc::InitializeAttributeDescs::__anon643cda670402

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 663 · function

```
FPCGDataDesc::InitializeAttributeDescs::__anon643cda670402(const FString& InValue, int32)
```

Лямбда AST · строки 663–669

```
662 Захват лямбды — [&UniqueStringKeys, &StringTable = InBinding->GetStringTable()]
664 Объявляет — const int StringTableIndex = StringTable.IndexOfByKey(InValue);
665 Если (StringTableIndex != INDEX_NONE)
667   Вызывает UniqueStringKeys.AddUnique(StringTableIndex)
```

<a id="sym-564009"></a>

## FPCGDataCollectionDesc::MakeShared

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 683 · function

```
TSharedPtr<FPCGDataCollectionDesc> FPCGDataCollectionDesc::MakeShared()
```

AST · строки 683–686

```
685 Возвращает MakeShareable(new FPCGDataCollectionDesc())
```

<a id="sym-564010"></a>

## FPCGDataCollectionDesc::MakeSharedFrom

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 688 · function

```
TSharedPtr<FPCGDataCollectionDesc> FPCGDataCollectionDesc::MakeSharedFrom(const TSharedPtr<const FPCGDataCollectionDesc> InOtherDataDesc)
```

AST · строки 688–700

```
690 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataCollectionDesc::MakeSharedFrom)
692 Объявляет — TSharedPtr<FPCGDataCollectionDesc> NewDesc = MakeShareable(new FPCGDataCollectionDesc());
694 Если (InOtherDataDesc)
696   Записывает в NewDesc->DataDescs значение InOtherDataDesc->DataDescs
699 Возвращает NewDesc
```

<a id="sym-564011"></a>

## FPCGDataCollectionDesc::ComputeTotalElementCount

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 702 · function

```
uint32 FPCGDataCollectionDesc::ComputeTotalElementCount() const
```

AST · строки 702–712

```
704 Объявляет — uint32 ProcessingElementCount = 0;
706 Перебор — for (const FPCGDataDesc& DataDesc : DataDescs)
708   Обновляет ProcessingElementCount операцией += с DataDesc.ComputeTotalElementCount()
711 Возвращает ProcessingElementCount
```

<a id="sym-564012"></a>

## FPCGDataCollectionDesc::GetAttributeDesc

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 714 · function

```
bool FPCGDataCollectionDesc::GetAttributeDesc(FPCGAttributeIdentifier InAttributeIdentifier,FPCGKernelAttributeDesc & OutAttributeDesc,bool & bOutConflictingTypesFound,bool & bOutPresentOnAllData) const
```

AST · строки 714–760

```
718 Объявляет — EPCGKernelAttributeType FoundType = EPCGKernelAttributeType::Invalid;
719 Записывает в bOutPresentOnAllData значение false
721 Объявляет — bool bFoundOnAllData = true;
723 Перебор — for (const FPCGDataDesc& DataDesc : DataDescs)
725   Объявляет — bool bFoundOnData = false;
727   Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
729     Если (AttributeDesc.GetAttributeKey().GetIdentifier() == InAttributeIdentifier && ensure(AttributeDesc.GetAttributeKey().GetType() != EPCGKernelAttributeType::Invalid))
731       Записывает в bFoundOnData значение true
733       Если (FoundType == EPCGKernelAttributeType::Invalid)
736         Записывает в OutAttributeDesc значение AttributeDesc
737         Записывает в FoundType значение AttributeDesc.GetAttributeKey().GetType()
739       Иначе
739         Если (FoundType != AttributeDesc.GetAttributeKey().GetType())
742           Записывает в bOutConflictingTypesFound значение true
745           Возвращает true
750   Обновляет bFoundOnAllData операцией &= с bFoundOnData
754 Записывает в bOutConflictingTypesFound значение false
756 Записывает в bOutPresentOnAllData значение bFoundOnAllData
759 Возвращает FoundType != EPCGKernelAttributeType::Invalid
```

<a id="sym-564013"></a>

## FPCGDataCollectionDesc::ContainsAttributeOnAnyData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 762 · function

```
bool FPCGDataCollectionDesc::ContainsAttributeOnAnyData(FPCGAttributeIdentifier InAttributeIdentifier) const
```

AST · строки 762–768

```
764 Возвращает DataDescs.ContainsByPredicate([InAttributeIdentifier](const FPCGDataDesc& DataDesc) { return DataDesc.ContainsAttribute(InAttributeIdentifier); })
```

<a id="sym-564014"></a>

## FPCGDataCollectionDesc::ContainsAttributeOnAnyData::__anon643cda670502

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 765 · function

```
FPCGDataCollectionDesc::ContainsAttributeOnAnyData::__anon643cda670502(const FPCGDataDesc& DataDesc)
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — [InAttributeIdentifier]
766 Возвращает DataDesc.ContainsAttribute(InAttributeIdentifier)
```

<a id="sym-564015"></a>

## FPCGDataCollectionDesc::AddAttributeToAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 770 · function

```
void FPCGDataCollectionDesc::AddAttributeToAllData(FPCGKernelAttributeKey InAttribute,const UPCGDataBinding * InBinding,const TArray<int32> * InOptionalUniqueStringKeys)
```

AST · строки 770–776

```
772 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
774   Вызывает DataDesc.AddAttribute(InAttribute, InBinding, InOptionalUniqueStringKeys)
```

<a id="sym-564016"></a>

## FPCGDataCollectionDesc::AllocatePropertiesForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 778 · function

```
void FPCGDataCollectionDesc::AllocatePropertiesForAllData(EPCGPointNativeProperties InProperties)
```

AST · строки 778–784

```
780 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
782   Вызывает DataDesc.AllocateProperties(InProperties)
```

<a id="sym-564017"></a>

## FPCGDataCollectionDesc::DeallocatePropertiesForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 786 · function

```
void FPCGDataCollectionDesc::DeallocatePropertiesForAllData(EPCGPointNativeProperties InProperties)
```

AST · строки 786–792

```
788 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
790   Вызывает DataDesc.DeallocateProperties(InProperties)
```

<a id="sym-564018"></a>

## FPCGDataCollectionDesc::GetAllocatedPropertiesUnion

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 794 · function

```
EPCGPointNativeProperties FPCGDataCollectionDesc::GetAllocatedPropertiesUnion() const
```

AST · строки 794–803

```
796 Объявляет — EPCGPointNativeProperties Result = EPCGPointNativeProperties::None;
797 Перебор — for (const FPCGDataDesc& DataDesc : DataDescs)
799   Обновляет Result операцией |= с DataDesc.GetAllocatedProperties()
802 Возвращает Result
```

<a id="sym-564019"></a>

## FPCGDataCollectionDesc::GetUniqueStringKeyValues

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 805 · function

```
void FPCGDataCollectionDesc::GetUniqueStringKeyValues(int32 InAttributeId,TArray<int32> & OutUniqueStringKeys) const
```

AST · строки 805–822

```
807 Перебор — for (const FPCGDataDesc& DataDesc : DataDescs)
809   Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
811     Если (AttributeDesc.GetAttributeId() == InAttributeId)
813       Перебор — for (int32 StringKey : AttributeDesc.GetUniqueStringKeys())
815         Вызывает OutUniqueStringKeys.AddUnique(StringKey)
818       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-564020"></a>

## FPCGDataCollectionDesc::GetNumStringKeyValues

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 824 · function

```
int FPCGDataCollectionDesc::GetNumStringKeyValues(int32 InAttributeId) const
```

AST · строки 824–830

```
826 Объявляет — TArray<int32> UniqueStringKeys;
827 Вызывает GetUniqueStringKeyValues(InAttributeId, UniqueStringKeys)
829 Возвращает UniqueStringKeys.Num()
```

<a id="sym-564021"></a>

## FPCGDataCollectionDesc::SetRenderTargetFormatForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 832 · function

```
void FPCGDataCollectionDesc::SetRenderTargetFormatForAllData(EPCGRenderTargetFormat InRenderTargetFormat)
```

AST · строки 832–838

```
834 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
836   Вызывает DataDesc.SetRenderTargetFormat(InRenderTargetFormat)
```

<a id="sym-564022"></a>

## FPCGDataCollectionDesc::SetTextureFilterForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 840 · function

```
void FPCGDataCollectionDesc::SetTextureFilterForAllData(EPCGTextureFilter InTextureFilter)
```

AST · строки 840–846

```
842 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
844   Вызывает DataDesc.SetTextureFilter(InTextureFilter)
```

<a id="sym-564023"></a>

## FPCGDataCollectionDesc::SetTextureArraySizeForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 848 · function

```
void FPCGDataCollectionDesc::SetTextureArraySizeForAllData(uint16 InTextureArraySize)
```

AST · строки 848–854

```
850 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
852   Вызывает DataDesc.SetTextureArraySize(InTextureArraySize)
```

<a id="sym-564024"></a>

## FPCGDataCollectionDesc::SetTextureTransformForAllData

Plugins/PCG/Source/PCG/Private/Compute/PCGDataDescription.cpp, строка 856 · function

```
void FPCGDataCollectionDesc::SetTextureTransformForAllData(const FTransform & InTransform)
```

AST · строки 856–862

```
858 Перебор — for (FPCGDataDesc& DataDesc : DataDescs)
860   Вызывает DataDesc.SetTextureTransform(InTransform)
```

<a id="sym-564025"></a>

## FPCGDataUploadAdaptor::FPCGDataUploadAdaptor

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 21 · function

```
FPCGDataUploadAdaptor::FPCGDataUploadAdaptor(UPCGDataBinding * InDataBinding,const TSharedPtr<const FPCGDataCollectionDesc> InTargetDataCollectionDesc,FName InInputPinLabel)
```

AST · строки 21–108

```
23 Вызывает check(IsInGameThread())
24 Вызывает check(InTargetDataCollectionDesc)
26 Записывает в TargetDataCollectionDesc значение InTargetDataCollectionDesc
27 Записывает в InputPinLabel значение InInputPinLabel
28 Записывает в DataBinding значение InDataBinding
30 Объявляет — int NumDataForThisPin = 0;
31 Объявляет — int FirstDataForThisPin = INDEX_NONE;
34 Объявляет — bool bMultipleBuffersEncountered = false;
35 Объявляет — TSharedPtr<const FPCGProxyForGPUDataCollection> UniqueDataCollection;
36 Цикл — for (int InputDataIndex = 0; InputDataIndex < DataBinding->GetInputDataCollection().TaggedData.Num(); ++InputDataIndex)
38   Объявляет — const FName DataPin = DataBinding->GetInputDataCollection().TaggedData[InputDataIndex].Pin;
40   Если (InInputPinLabel != DataPin)
42     Переходит к следующей итерации — continue;
45   Операция — ++NumDataForThisPin
47   Если (FirstDataForThisPin == INDEX_NONE)
49     Записывает в FirstDataForThisPin значение InputDataIndex
52   Объявляет — const UPCGProxyForGPUData* DataGPU = Cast<UPCGProxyForGPUData>(DataBinding->GetInputDataCollection().TaggedData[InputDataIndex].Data);
53   Если (!DataGPU)
57     Вызывает UniqueDataCollection.Reset()
58     Выходит из ближайшего цикла или switch — break;
61   Объявляет — TSharedPtr<const FPCGProxyForGPUDataCollection> InputDataCollection = DataGPU->GetInputDataCollectionInfo();
62   Если (!InputDataCollection)
64     Вызывает UE_LOGF(LogPCG, Error, "No reuse: Missing data collection buffer!")
66     Вызывает UniqueDataCollection.Reset()
67     Выходит из ближайшего цикла или switch — break;
70   Если (!UniqueDataCollection)
72     Записывает в UniqueDataCollection значение InputDataCollection
74   Иначе
74     Если (UniqueDataCollection != InputDataCollection || DataGPU->GetDataIndexInCollection() != (InputDataIndex - FirstDataForThisPin))
78       Вызывает UniqueDataCollection.Reset()
79       Выходит из ближайшего цикла или switch — break;
83 Если (UniqueDataCollection && UniqueDataCollection->GetDescription() && UniqueDataCollection->GetDescription()->GetDataDescriptions().Num() != NumDataForThisPin)
87   Вызывает UniqueDataCollection.Reset()
90 Если (UniqueDataCollection && UniqueDataCollection->GetDescription())
92   Записывает в ExternalBufferForReuse значение UniqueDataCollection->GetBuffer()
93   Записывает в ExternalBufferSizeBytes значение UniqueDataCollection->GetBufferSizeBytes()
95   Вызывает ensureAlways(ExternalBufferMaxStringKeyValue == INDEX_NONE)
97   Перебор — for (const FPCGDataDesc& DataDesc : UniqueDataCollection->GetDescription()->GetDataDescriptions())
99     Перебор — for (const FPCGKernelAttributeDesc& AttrDesc : DataDesc.GetAttributeDescriptions())
101       Перебор — for (int32 StringKeyValue : AttrDesc.GetUniqueStringKeys())
103         Записывает в ExternalBufferMaxStringKeyValue значение FMath::Max(ExternalBufferMaxStringKeyValue, StringKeyValue)
```

<a id="sym-564026"></a>

## FPCGDataUploadAdaptor::PrepareData_GameThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 111 · function

```
bool FPCGDataUploadAdaptor::PrepareData_GameThread(const UPCGComputeKernel * InProducerKernel,const UPCGSettings * InProducerSettings)
```

AST · строки 111–234

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataUploadAdaptor::PrepareData_GameThread)
115 Объявляет — UPCGDataBinding* Binding = DataBinding.Get();
116 Если (!ensure(Binding))
118   Возвращает true
121 Вызывает check(IsInGameThread())
123 Если (ExternalBufferForReuse)
125   Вызывает ensureAlways(GraphToSourceBufferAttributeIndex.IsEmpty())
126   Объявляет — const int32 NumGraphAttributes = Binding->GetAttributeTableSize();
127   Вызывает GraphToSourceBufferAttributeIndex.SetNumUninitialized(NumGraphAttributes)
130   Цикл — for (int32 GraphAttributeIndex = 0; GraphAttributeIndex < NumGraphAttributes; ++GraphAttributeIndex)
132     Объявляет — const int32* SourceBufferAttributeIndex = Binding->GetGraphAttributeToSourceBufferAttributeIndex().Find({ GraphAttributeIndex, ExternalBufferForReuse });
134     Записывает в GraphToSourceBufferAttributeIndex[GraphAttributeIndex] значение SourceBufferAttributeIndex ? *SourceBufferAttributeIndex : GraphAttributeIndex
137   Вызывает ensureAlways(BufferToGraphStringKey.IsEmpty())
139   Если (ExternalBufferMaxStringKeyValue != INDEX_NONE)
141     Объявляет — const int32 NumSourceStringKeys = ExternalBufferMaxStringKeyValue + 1;
142     Вызывает BufferToGraphStringKey.SetNumUninitialized(NumSourceStringKeys)
145     Записывает в BufferToGraphStringKey[0] значение 0
146     Цикл — for (int32 SourceBufferStringKey = 1; SourceBufferStringKey < NumSourceStringKeys; ++SourceBufferStringKey)
148       Объявляет — const int32* GraphStringKeyIndex = Binding->GetSourceBufferToGraphStringKey().Find({ ExternalBufferForReuse, SourceBufferStringKey });
150       Записывает в BufferToGraphStringKey[SourceBufferStringKey] значение GraphStringKeyIndex ? *GraphStringKeyIndex : SourceBufferStringKey
154 Иначе
156   Если (!PackDataCollectionTask.IsValid())
158     Объявляет — const uint64 BufferSize = PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(TargetDataCollectionDesc);
159     Если (PCGComputeHelpers::IsBufferSizeTooLarge(BufferSize))
161       Возвращает true
164     Объявляет — bool bAllDataReady = true;
166     Перебор — for (FPCGTaggedData& TaggedData : Binding->GetInputDataCollectionMutable().TaggedData)
168       Если (TaggedData.Pin != InputPinLabel)
170         Переходит к следующей итерации — continue;
173       Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(TaggedData.Data))
175         Ветка препроцессора — #if WITH_EDITOR
176           Вызывает PCGComputeHelpers::NotifyGPUToCPUReadback(Binding, InProducerKernel, InProducerSettings)
179         Объявляет — UPCGProxyForGPUData::FReadbackResult Result = Proxy->GetCPUData(/*InContext=*/nullptr);
181         Если (!Result.bComplete)
183           Записывает в bAllDataReady значение false
185         Иначе
187           Записывает в TaggedData.Data значение Result.TaggedData.Data
188           Записывает в TaggedData.Tags значение MoveTemp(Result.TaggedData.Tags)
193     Если (!bAllDataReady)
195       Возвращает false
199     Записывает в PackDataCollectionTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [ContextHandle=Binding->GetContextHandle(), ThisWeak=AsWeak()]() { TRACE_CPUPROFILER_EVENT_SCOPE(PackDataCollectionTask); LLM_SCOPE_BYTAG(PCG); FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle); FPCGComputeGraphContext* Context = SharedContext.Get(); if (!Context) { return; } TSharedPtr<FPCGDataUploadAdaptor> This = ThisWeak.Pin(); if (!This) { return; } PCGDataCollectionPackingHelpers::PackDataCollection(Context->DataBinding->GetInputDataCollection(), This->TargetDataCollectionDesc, This->InputPinLabel, Context->DataBinding, This->PackedDataCollection); })
220     Если (!ensure(PackDataCollectionTask.IsValid()))
222       Возвращает true
225     Ветка препроцессора — #if WITH_EDITOR
226       Вызывает PCGComputeHelpers::NotifyCPUToGPUUpload(Binding, InProducerKernel, InProducerSettings)
230   Возвращает PackDataCollectionTask.IsCompleted()
233 Возвращает true
```

<a id="sym-564027"></a>

## FPCGDataUploadAdaptor::PrepareData_GameThread::__anonb5b3b9130102

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 200 · function

```
FPCGDataUploadAdaptor::PrepareData_GameThread::__anonb5b3b9130102()
```

Лямбда AST · строки 200–218

```
199 Захват лямбды — [ContextHandle=Binding->GetContextHandle(), ThisWeak=AsWeak()]
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PackDataCollectionTask)
202 Вызывает LLM_SCOPE_BYTAG(PCG)
204 Объявляет — FPCGContext::FSharedContext<FPCGComputeGraphContext> SharedContext(ContextHandle);
205 Объявляет — FPCGComputeGraphContext* Context = SharedContext.Get();
206 Если (!Context)
208   Завершает вызов без значения
211 Объявляет — TSharedPtr<FPCGDataUploadAdaptor> This = ThisWeak.Pin();
212 Если (!This)
214   Завершает вызов без значения
217 Вызывает PCGDataCollectionPackingHelpers::PackDataCollection(Context->DataBinding->GetInputDataCollection(), This->TargetDataCollectionDesc, This->InputPinLabel, Context->DataBinding, This->PackedDataCollection)
```

<a id="sym-564028"></a>

## FPCGDataUploadAdaptor::GetAttributeRemapBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 236 · function

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetAttributeRemapBufferSRV(FRDGBuilder & InGraphBuilder,int32 & OutFirstRemappedAttributeId)
```

AST · строки 236–259

```
239 Вызывает check(ExternalBufferForReuse)
242 Записывает в OutFirstRemappedAttributeId значение PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS
244 Объявляет — FRDGBufferRef Buffer = nullptr;
246 Если (!GraphToSourceBufferAttributeIndex.IsEmpty())
248   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(GraphToSourceBufferAttributeIndex.GetTypeSize(), GraphToSourceBufferAttributeIndex.Num());
249   Записывает в Buffer значение InGraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGDataUploadAdaptor_GraphToBufferAttributeId"))
251   Вызывает InGraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(GraphToSourceBufferAttributeIndex))
253 Иначе
255   Записывает в Buffer значение GSystemTextures.GetDefaultStructuredBuffer(InGraphBuilder, sizeof(uint32))
258 Возвращает InGraphBuilder.CreateSRV(Buffer)
```

<a id="sym-564029"></a>

## FPCGDataUploadAdaptor::GetBufferToGraphStringKeySRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 261 · function

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetBufferToGraphStringKeySRV(FRDGBuilder & InGraphBuilder,int32 & OutNumRemappedStringKeys)
```

AST · строки 261–283

```
264 Вызывает check(ExternalBufferForReuse)
266 Записывает в OutNumRemappedStringKeys значение BufferToGraphStringKey.Num()
268 Объявляет — FRDGBufferRef Buffer = nullptr;
270 Если (!BufferToGraphStringKey.IsEmpty())
272   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(BufferToGraphStringKey.GetTypeSize(), BufferToGraphStringKey.Num());
273   Записывает в Buffer значение InGraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGDataUploadAdaptor_BufferToGraphStringKey"))
275   Вызывает InGraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(BufferToGraphStringKey))
277 Иначе
279   Записывает в Buffer значение GSystemTextures.GetDefaultStructuredBuffer(InGraphBuilder, sizeof(uint32))
282 Возвращает InGraphBuilder.CreateSRV(Buffer)
```

<a id="sym-564030"></a>

## FPCGDataUploadAdaptor::GetDataElementCountsBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 286 · function

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetDataElementCountsBufferSRV(FRDGBuilder & InGraphBuilder)
```

AST · строки 286–317

```
288 Объявляет — TArray<uint32> DataElementCounts;
289 Вызывает DataElementCounts.Reserve(TargetDataCollectionDesc->GetDataDescriptions().Num())
291 Перебор — for (const FPCGDataDesc& DataDesc : TargetDataCollectionDesc->GetDataDescriptions())
293   Вызывает ensure(DataDesc.GetElementDimension() == EPCGElementDimension::One)
294   Вызывает DataElementCounts.Add(DataDesc.GetElementCount().X)
297 Если (DataElementCounts.IsEmpty())
299   Объявляет — const FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), DataElementCounts.Num());
300   Объявляет — FRDGBufferRef NullBuffer = InGraphBuilder.CreateBuffer(Desc, TEXT("EmptyDataElementCounts"));
302   Объявляет — uint32 Zero = 0;
303   Вызывает InGraphBuilder.QueueBufferUpload(NullBuffer, &Zero, sizeof(Zero))
305   Возвращает InGraphBuilder.CreateSRV(NullBuffer)
307 Иначе
309   Объявляет — const FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), DataElementCounts.Num());
311   Объявляет — FRDGBufferRef Buffer = InGraphBuilder.CreateBuffer(Desc, TEXT("PCGDataCollectionUpload_DataElementCounts"));
313   Вызывает InGraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(DataElementCounts))
315   Возвращает InGraphBuilder.CreateSRV(Buffer)
```

<a id="sym-564031"></a>

## FPCGDataUploadAdaptor::GetBuffer_RenderThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.cpp, строка 320 · function

```
FRDGBufferRef FPCGDataUploadAdaptor::GetBuffer_RenderThread(FRDGBuilder & InGraphBuilder,EPCGExportMode InExportMode)
```

AST · строки 320–346

```
322 Вызывает RDG_EVENT_SCOPE(InGraphBuilder, "FPCGDataUploadAdaptor::GetBuffer_RenderThread")
324 Если (!ExternalBufferForReuse)
327   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateByteAddressDesc(sizeof(uint32) * PackedDataCollection.Num());
328   Если (InExportMode != EPCGExportMode::NoExport)
331     Обновляет Desc.Usage операцией |= с BUF_SourceCopy
334   Объявляет — FRDGBufferRef Buffer = InGraphBuilder.CreateBuffer(Desc, TEXT("PCGDataCollectionUpload"));
336   Вызывает InGraphBuilder.QueueBufferUpload(Buffer, PackedDataCollection.GetData(), PackedDataCollection.Num() * PackedDataCollection.GetTypeSize())
338   Возвращает Buffer
340 Иначе
342   Вызывает ensure(PackedDataCollection.IsEmpty())
344   Возвращает InGraphBuilder.RegisterExternalBuffer(ExternalBufferForReuse)
```

<a id="sym-564032"></a>

## FPCGDataUploadAdaptor::FPCGDataUploadAdaptor

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 20 · prototype

```
FPCGDataUploadAdaptor::FPCGDataUploadAdaptor(UPCGDataBinding * InDataBinding,const TSharedPtr<const FPCGDataCollectionDesc> InTargetDataCollectionDesc,FName InInputPinLabel)
```

[Разбор связанной реализации](symbols-0565.md#sym-564025)

<a id="sym-564033"></a>

## FPCGDataUploadAdaptor::PrepareData_GameThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 23 · prototype

```
bool FPCGDataUploadAdaptor::PrepareData_GameThread(const UPCGComputeKernel * InProducerKernel,const UPCGSettings * InProducerSettings)
```

[Разбор связанной реализации](symbols-0565.md#sym-564026)

Комментарий исходника

```
Do any preparation work such as data readbacks. Returns true when preparation is complete.
```

<a id="sym-564034"></a>

## FPCGDataUploadAdaptor::GetAttributeRemapBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 25 · prototype

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetAttributeRemapBufferSRV(FRDGBuilder & InGraphBuilder,int32 & OutFirstRemappedAttributeId)
```

[Разбор связанной реализации](symbols-0565.md#sym-564028)

<a id="sym-564035"></a>

## FPCGDataUploadAdaptor::GetBufferToGraphStringKeySRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 27 · prototype

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetBufferToGraphStringKeySRV(FRDGBuilder & InGraphBuilder,int32 & OutNumRemappedStringKeys)
```

[Разбор связанной реализации](symbols-0565.md#sym-564029)

<a id="sym-564036"></a>

## FPCGDataUploadAdaptor::GetDataElementCountsBufferSRV

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 30 · prototype

```
FRDGBufferSRVRef FPCGDataUploadAdaptor::GetDataElementCountsBufferSRV(FRDGBuilder & InGraphBuilder)
```

[Разбор связанной реализации](symbols-0565.md#sym-564030)

Комментарий исходника

```
Create buffer with the element counts of each data. Stored in a buffer because we do not constrain the max data count.
```

<a id="sym-564037"></a>

## FPCGDataUploadAdaptor::GetBuffer_RenderThread

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 33 · prototype

```
FRDGBufferRef FPCGDataUploadAdaptor::GetBuffer_RenderThread(FRDGBuilder & InGraphBuilder,EPCGExportMode InExportMode)
```

[Разбор связанной реализации](symbols-0565.md#sym-564031)

Комментарий исходника

```
Gets the buffer that can then be used to read the data in kernels.
```

<a id="sym-564038"></a>

## FPCGDataUploadAdaptor::UsesAttributeIdRemap

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 35 · function

```
bool FPCGDataUploadAdaptor::UsesAttributeIdRemap() const
```

AST · строки 35–35

```
35 Возвращает !!ExternalBufferForReuse
```

<a id="sym-564039"></a>

## FPCGDataUploadAdaptor::UsesStringKeyRemap

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 37 · function

```
bool FPCGDataUploadAdaptor::UsesStringKeyRemap() const
```

Результат определяет оператор != для левого операнда ExternalBufferMaxStringKeyValue и правого операнда INDEX_NONE.

AST · строки 37–37

```
37 Возвращает ExternalBufferMaxStringKeyValue != INDEX_NONE
```

<a id="sym-564040"></a>

## FPCGDataUploadAdaptor::IsUploadingFromCPU

Plugins/PCG/Source/PCG/Private/Compute/PCGDataUploadAdaptor.h, строка 39 · function

```
bool FPCGDataUploadAdaptor::IsUploadingFromCPU() const
```

Возвращает результат применения оператора ! к ExternalBufferForReuse.

AST · строки 39–39

```
39 Возвращает !ExternalBufferForReuse
```

<a id="sym-564041"></a>

## FPCGHLSLSyntaxTokenizer::FPCGHLSLSyntaxTokenizer

Plugins/PCG/Source/PCG/Private/Compute/PCGHLSLSyntaxTokenizer.cpp, строка 7 · function

```
FPCGHLSLSyntaxTokenizer::FPCGHLSLSyntaxTokenizer(const FPCGSyntaxTokenizerParams & InParams)
```

AST · строки 7–11

```
8 Инициализирует — : FHlslSyntaxTokenizer()
10 Вызывает Keywords.Append(InParams.AdditionalKeywords)
```

<a id="sym-564042"></a>

## FPCGKernelOverridableParamTypeInfo::GetShaderValueType

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelOverridableParamTypeInfo.cpp, строка 5 · function

```
FShaderValueTypeHandle FPCGKernelOverridableParamTypeInfo::GetShaderValueType(bool bForShaderParamStruct) const
```

AST · строки 5–25

```
9 Объявляет — const EShaderFundamentalType Type = (bForShaderParamStruct && FundamentalType == EShaderFundamentalType::Bool) ? EShaderFundamentalType::Uint : FundamentalType;
11 Вызывает check(NumRows >= 1 && NumRows <= 4 && NumCols >= 1 && NumCols <= 4)
13 Если (NumCols > 1)
15   Возвращает FShaderValueType::Get(Type, NumRows, NumCols)
17 Иначе
17   Если (NumRows > 1)
19     Возвращает FShaderValueType::Get(Type, NumRows)
21   Иначе
23     Возвращает FShaderValueType::Get(Type)
```

<a id="sym-564043"></a>

## FPCGKernelOverridableParamTypeInfo::Get

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelOverridableParamTypeInfo.cpp, строка 27 · function

```
const FPCGKernelOverridableParamTypeInfo & FPCGKernelOverridableParamTypeInfo::Get(EPCGMetadataTypes InType)
```

Границы Ctags · строки 27–77

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Операция — #define PCG_SHADER_PARAM_TYPE_INFO(HlslType, Accessor, FundametalType, Rows, Cols) { HlslType, Accessor, FundametalType, Rows, Cols }
31   Ветка препроцессора — #else
32     Операция — #define PCG_SHADER_PARAM_TYPE_INFO(HlslType, Accessor, FundametalType, Rows, Cols) { FundametalType, Rows, Cols }
35 Объявляет — static const FPCGKernelOverridableParamTypeInfo BoolInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("bool"), TEXT("Bool"), EShaderFundamentalType::Bool, 1, 1);
36 Объявляет — static const FPCGKernelOverridableParamTypeInfo UintInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("uint"), TEXT("Uint"), EShaderFundamentalType::Uint, 1, 1);
37 Объявляет — static const FPCGKernelOverridableParamTypeInfo IntInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("int"), TEXT("Int"), EShaderFundamentalType::Int, 1, 1);
38 Объявляет — static const FPCGKernelOverridableParamTypeInfo FloatInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float"), TEXT("Float"), EShaderFundamentalType::Float, 1, 1);
39 Объявляет — static const FPCGKernelOverridableParamTypeInfo Float2Info = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float2"), TEXT("Float2"), EShaderFundamentalType::Float, 2, 1);
40 Объявляет — static const FPCGKernelOverridableParamTypeInfo Float3Info = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float3"), TEXT("Float3"), EShaderFundamentalType::Float, 3, 1);
41 Объявляет — static const FPCGKernelOverridableParamTypeInfo Float4Info = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float4"), TEXT("Float4"), EShaderFundamentalType::Float, 4, 1);
42 Объявляет — static const FPCGKernelOverridableParamTypeInfo RotatorInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float3"), TEXT("Rotator"), EShaderFundamentalType::Float, 3, 1);
43 Объявляет — static const FPCGKernelOverridableParamTypeInfo QuatInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float4"), TEXT("Quat"), EShaderFundamentalType::Float, 4, 1);
44 Объявляет — static const FPCGKernelOverridableParamTypeInfo TransformInfo = PCG_SHADER_PARAM_TYPE_INFO(TEXT("float4x4"), TEXT("Transform"), EShaderFundamentalType::Float, 4, 4);
46 Операция — #undef PCG_SHADER_PARAM_TYPE_INFO
48 Выбор ветви — switch (InType)
50   Ветка EPCGMetadataTypes::Boolean
51     Возвращает BoolInfo
52   Ветка EPCGMetadataTypes::Name
53   Ветка EPCGMetadataTypes::Enum
54     Возвращает UintInfo
55   Ветка EPCGMetadataTypes::Integer32
56   Ветка EPCGMetadataTypes::Integer64
57     Возвращает IntInfo
58   Ветка EPCGMetadataTypes::Float
59   Ветка EPCGMetadataTypes::Double
60     Возвращает FloatInfo
61   Ветка EPCGMetadataTypes::Vector2
62     Возвращает Float2Info
63   Ветка EPCGMetadataTypes::Vector
64     Возвращает Float3Info
65   Ветка EPCGMetadataTypes::Vector4
66     Возвращает Float4Info
67   Ветка EPCGMetadataTypes::Rotator
68     Возвращает RotatorInfo
69   Ветка EPCGMetadataTypes::Quaternion
70     Возвращает QuatInfo
71   Ветка EPCGMetadataTypes::Transform
72     Возвращает TransformInfo
73   Ветка default
74     Вызывает ensureMsgf(false, TEXT("Unsupported EPCGMetadataTypes '%s' in GPU override type mapping."), *StaticEnum<EPCGMetadataTypes>()->GetNameStringByValue(static_cast<int64>(InType)))
75     Возвращает UintInfo
```

<a id="sym-564044"></a>

## FPCGKernelOverridableParamTypeInfo::GetShaderValueType

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelOverridableParamTypeInfo.h, строка 30 · prototype

```
FShaderValueTypeHandle FPCGKernelOverridableParamTypeInfo::GetShaderValueType(bool bForShaderParamStruct=false) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564042)

Комментарий исходника

```
Returns the appropriate FShaderValueType. If bForShaderParamStruct is true, remaps Bool to Uint (SHADER_PARAMETER(bool) is illegal in shader parameter structs).
```

<a id="sym-564045"></a>

## FPCGKernelOverridableParamTypeInfo::Get

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelOverridableParamTypeInfo.h, строка 32 · prototype

```
const FPCGKernelOverridableParamTypeInfo & FPCGKernelOverridableParamTypeInfo::Get(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564043)

<a id="sym-564046"></a>

## PCGKernelParamsHelpers::OverrideKernelParamValue

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 18 · function

```
void PCGKernelParamsHelpers::OverrideKernelParamValue(FPCGContext * InContext,const UPCGSettings * InSettings,FInstancedPropertyBag & InOutKernelParams,const UStruct * KernelParamsStructType,FName InParamName,const FProperty * OverrideProperty,void * OverrideValuePtr,const UPCGData * InData)
```

AST с фрагментами · строки 18–202

```
20 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OverrideKernelParamValue)
21 Вызывает check(KernelParamsStructType)
22 Вызывает check(OverrideProperty)
23 Вызывает check(OverrideValuePtr)
25 Объявляет — const UPCGParamData* OverrideData = Cast<UPCGParamData>(InData);
27 Если (!OverrideData)
29   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, InSettings, FText::Format(LOCTEXT("NoOverrideData", "Override pin '{0}' has no data, we can't override it."), FText::FromName(InParamName)))
30   Завершает вызов без значения
33 Объявляет — const UPCGMetadata* Metadata = InData ? InData->ConstMetadata() : nullptr;
34 Объявляет — const FPCGMetadataAttributeBase* AttributeBase = Metadata ? Metadata->GetConstAttribute(Metadata->GetLatestAttributeNameOrNone()) : nullptr;
36 Если (!AttributeBase)
38   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, InSettings, FText::Format(LOCTEXT("NoOverrideAttribute", "Data on override pin '{0}' has no attributes, we can't override it."), FText::FromName(InParamName)))
39   Завершает вызов без значения
42 Объявляет — auto LogUnsupportedAttributeTypeError = [InContext, InSettings, InParamName, OverrideProperty, AttributeBase]() { PCG_KERNEL_VALIDATION_ERR( InContext, InSettings, FText::Format(LOCTEXT("UnsupportedAttributeType", "Tried to override pin '{0}', but attribute of type '{1}' does not support conversion to expected type '{2}'."), FText::FromName(InParamName), StaticEnum<EPCGMetadataTypes>()->GetDisplayNameTextByValue((int64)AttributeBase->GetTypeId()), FText::FromString(OverrideProperty->GetClass()->GetName()))); };
53 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(OverrideProperty))
55   Если (NumericProperty->IsFloatingPoint())
57     Объявляет — double Value = 0.0f;
59     Выбор ветви — switch (AttributeBase->GetTypeId())
61       Ветка PCG::Private::MetadataTypes<float>::Id
62         Записывает в Value значение static_cast<const FPCGMetadataAttribute<float>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
63         Выходит из ближайшего цикла или switch — break;
64       Ветка PCG::Private::MetadataTypes<double>::Id
65         Записывает в Value значение static_cast<const FPCGMetadataAttribute<double>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
66         Выходит из ближайшего цикла или switch — break;
67       Ветка default
68         Вызывает LogUnsupportedAttributeTypeError()
69         Завершает вызов без значения
72     Вызывает NumericProperty->SetFloatingPointPropertyValue(OverrideValuePtr, Value)
74   Иначе
76     Объявляет — int64 Value = 0;
78     Выбор ветви — switch (AttributeBase->GetTypeId())
80       Ветка PCG::Private::MetadataTypes<int32>::Id
81         Записывает в Value значение static_cast<const FPCGMetadataAttribute<int32>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
82         Выходит из ближайшего цикла или switch — break;
83       Ветка PCG::Private::MetadataTypes<int64>::Id
84         Записывает в Value значение static_cast<const FPCGMetadataAttribute<int64>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
85         Выходит из ближайшего цикла или switch — break;
86       Ветка default
87         Вызывает LogUnsupportedAttributeTypeError()
88         Завершает вызов без значения
91     Вызывает NumericProperty->SetIntPropertyValue(OverrideValuePtr, Value)
94 Иначе
94   Если (const FEnumProperty* EnumPropety = CastField<FEnumProperty>(OverrideProperty))
96     Объявляет — const FNumericProperty* UnderlyingNumericProperty = EnumPropety->GetUnderlyingProperty();
98     Если (!ensure(UnderlyingNumericProperty))
100       Вызывает PCG_KERNEL_VALIDATION_ERR( InContext, InSettings, FText::Format(LOCTEXT("MissingUnderlyingNumericProperty", "Tried to override pin '{0}', but enum property '{1}' does not have a valid underlying numeric property."), FText::FromName(InParamName), FText::FromString(OverrideProperty->GetClass()->GetName())))
106       Завершает вызов без значения
109     Объявляет — int64 Value = 0;
111     Выбор ветви — switch (AttributeBase->GetTypeId())
113       Ветка PCG::Private::MetadataTypes<int32>::Id
114         Записывает в Value значение static_cast<const FPCGMetadataAttribute<int32>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
115         Выходит из ближайшего цикла или switch — break;
116       Ветка PCG::Private::MetadataTypes<int64>::Id
117         Записывает в Value значение static_cast<const FPCGMetadataAttribute<int64>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
118         Выходит из ближайшего цикла или switch — break;
119       Ветка default
120         Вызывает LogUnsupportedAttributeTypeError()
121         Завершает вызов без значения
124     Вызывает UnderlyingNumericProperty->SetIntPropertyValue(OverrideValuePtr, Value)
126   Иначе
126     Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(OverrideProperty))
128       Объявляет — bool Value = false;
130       Выбор ветви — switch (AttributeBase->GetTypeId())
132         Ветка PCG::Private::MetadataTypes<int32>::Id
133           Записывает в Value значение static_cast<const FPCGMetadataAttribute<int32>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey) != 0
134           Выходит из ближайшего цикла или switch — break;
135         Ветка PCG::Private::MetadataTypes<int64>::Id
136           Записывает в Value значение static_cast<const FPCGMetadataAttribute<int64>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey) != 0
137           Выходит из ближайшего цикла или switch — break;
138         Ветка PCG::Private::MetadataTypes<bool>::Id
139           Записывает в Value значение static_cast<const FPCGMetadataAttribute<bool>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey)
140           Выходит из ближайшего цикла или switch — break;
141         Ветка default
142           Вызывает LogUnsupportedAttributeTypeError()
143           Завершает вызов без значения
146       Вызывает BoolProperty->SetPropertyValue(OverrideValuePtr, Value)
148     Иначе
148       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(OverrideProperty))
150         Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
152         Если (!ensure(Struct))
154           Завершает вызов без значения
157         Объявляет — bool bHandled = false;
159         Операция — #define PCG_OVERRIDE_STRUCT_TYPE(Type) \ if (Struct == TBaseStructure<Type>::Get()) \ { \ if (AttributeBase->GetTypeId() == PCG::Private::MetadataTypes<Type>::Id) \ { \ *static_cast<Type*>(OverrideValuePtr) = static_cast<const FPCGMetadataAttribute<Type>*>(AttributeBase)->GetValueFromItemKey(PCGFirstEntryKey); \ bHandled = true; \ } \ else \ { \ LogUnsupportedAttributeTypeError(); \ return; \ } \ }
174         Вызывает PCG_OVERRIDE_STRUCT_TYPE(FVector2D)
175         Объявляет — else PCG_OVERRIDE_STRUCT_TYPE(FVector)
176         Объявляет — else PCG_OVERRIDE_STRUCT_TYPE(FVector4)
177         Объявляет — else PCG_OVERRIDE_STRUCT_TYPE(FQuat)
178         Объявляет — else PCG_OVERRIDE_STRUCT_TYPE(FRotator)
179         Объявляет — else PCG_OVERRIDE_STRUCT_TYPE(FTransform)
181         Операция — #undef PCG_OVERRIDE_STRUCT_TYPE
183         Если (!bHandled)
185           Вызывает PCG_KERNEL_VALIDATION_ERR( InContext, InSettings, FText::Format(LOCTEXT("UnsupportedStructType", "Tried to override pin '{0}', but struct type '{1}' is not supported."), FText::FromName(InParamName), FText::FromString(Struct->GetName())))
193       Иначе
195         Вызывает PCG_KERNEL_VALIDATION_ERR( InContext, InSettings, FText::Format(LOCTEXT("UnsupportedPropertyType", "Tried to override pin '{0}', but property of type '{1}' is not supported."), FText::FromName(InParamName), FText::FromString(OverrideProperty->GetClass()->GetName())))
```

<a id="sym-564047"></a>

## PCGKernelParamsHelpers::OverrideKernelParamValue::__anone541b2620102

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 43 · function

```
PCGKernelParamsHelpers::OverrideKernelParamValue::__anone541b2620102()
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — [InContext, InSettings, InParamName, OverrideProperty, AttributeBase]
44 Вызывает PCG_KERNEL_VALIDATION_ERR( InContext, InSettings, FText::Format(LOCTEXT("UnsupportedAttributeType", "Tried to override pin '{0}', but attribute of type '{1}' does not support conversion to expected type '{2}'."), FText::FromName(InParamName), StaticEnum<EPCGMetadataTypes>()->GetDisplayNameTextByValue((int64)AttributeBase->GetTypeId()), FText::FromString(OverrideProperty->GetClass()->GetName())))
```

<a id="sym-564048"></a>

## FPCGKernelParams::GetValueBool

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 205 · function

```
bool FPCGKernelParams::GetValueBool(FName InParamName) const
```

AST · строки 205–222

```
207 Объявляет — const FBoolProperty* Property = nullptr;
208 Объявляет — const void* ValuePtr = nullptr;
210 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
212   Записывает в Property значение CastField<FBoolProperty>(PropertyAndAddress->Key)
213   Записывает в ValuePtr значение PropertyAndAddress->Value
215 Иначе
215   Если (const UPCGSettings* Settings = WeakSettings.Get())
217     Записывает в Property значение CastField<FBoolProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
218     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
221 Возвращает ensure(Property && ValuePtr) ? Property->GetPropertyValue(ValuePtr) : false
```

<a id="sym-564049"></a>

## FPCGKernelParams::GetValueInt

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 224 · function

```
int FPCGKernelParams::GetValueInt(FName InParamName) const
```

AST · строки 224–242

```
227 Объявляет — const FNumericProperty* Property = nullptr;
228 Объявляет — const void* ValuePtr = nullptr;
230 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
232   Записывает в Property значение CastField<FNumericProperty>(PropertyAndAddress->Key)
233   Записывает в ValuePtr значение PropertyAndAddress->Value
235 Иначе
235   Если (const UPCGSettings* Settings = WeakSettings.Get())
237     Записывает в Property значение CastField<FNumericProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
238     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
241 Возвращает ensure(Property && ValuePtr && Property->IsInteger()) ? static_cast<int>(Property->GetSignedIntPropertyValue(ValuePtr)) : 0
```

<a id="sym-564050"></a>

## FPCGKernelParams::GetValueName

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 244 · function

```
FName FPCGKernelParams::GetValueName(FName InParamName) const
```

AST · строки 244–261

```
246 Объявляет — const FNameProperty* Property = nullptr;
247 Объявляет — const void* ValuePtr = nullptr;
249 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
251   Записывает в Property значение CastField<FNameProperty>(PropertyAndAddress->Key)
252   Записывает в ValuePtr значение PropertyAndAddress->Value
254 Иначе
254   Если (const UPCGSettings* Settings = WeakSettings.Get())
256     Записывает в Property значение CastField<FNameProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
257     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
260 Возвращает ensure(Property && ValuePtr) ? Property->GetPropertyValue(ValuePtr) : NAME_None
```

<a id="sym-564051"></a>

## FPCGKernelParams::GetValueFloat

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 263 · function

```
float FPCGKernelParams::GetValueFloat(FName InParamName) const
```

AST · строки 263–266

```
265 Возвращает static_cast<float>(GetValueDouble(InParamName))
```

<a id="sym-564052"></a>

## FPCGKernelParams::GetValueDouble

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 268 · function

```
double FPCGKernelParams::GetValueDouble(FName InParamName) const
```

AST · строки 268–286

```
271 Объявляет — const FNumericProperty* Property = nullptr;
272 Объявляет — const void* ValuePtr = nullptr;
274 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
276   Записывает в Property значение CastField<FNumericProperty>(PropertyAndAddress->Key)
277   Записывает в ValuePtr значение PropertyAndAddress->Value
279 Иначе
279   Если (const UPCGSettings* Settings = WeakSettings.Get())
281     Записывает в Property значение CastField<FNumericProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
282     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
285 Возвращает ensure(Property && ValuePtr && Property->IsFloatingPoint()) ? Property->GetFloatingPointPropertyValue(ValuePtr) : 0.0
```

<a id="sym-564053"></a>

## FPCGKernelParams::GetValueVector2D

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 288 · function

```
FVector2D FPCGKernelParams::GetValueVector2D(FName InParamName) const
```

AST · строки 288–291

```
290 Возвращает GetStructValue<FVector2D>(InParamName)
```

<a id="sym-564054"></a>

## FPCGKernelParams::GetValueVector

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 293 · function

```
FVector FPCGKernelParams::GetValueVector(FName InParamName) const
```

AST · строки 293–296

```
295 Возвращает GetStructValue<FVector>(InParamName)
```

<a id="sym-564055"></a>

## FPCGKernelParams::GetValueVector4

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 298 · function

```
FVector4 FPCGKernelParams::GetValueVector4(FName InParamName) const
```

AST · строки 298–301

```
300 Возвращает GetStructValue<FVector4>(InParamName)
```

<a id="sym-564056"></a>

## FPCGKernelParams::GetValueQuat

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 303 · function

```
FQuat FPCGKernelParams::GetValueQuat(FName InParamName) const
```

AST · строки 303–306

```
305 Возвращает GetStructValue<FQuat>(InParamName)
```

<a id="sym-564057"></a>

## FPCGKernelParams::GetValueRotator

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 308 · function

```
FRotator FPCGKernelParams::GetValueRotator(FName InParamName) const
```

AST · строки 308–311

```
310 Возвращает GetStructValue<FRotator>(InParamName)
```

<a id="sym-564058"></a>

## FPCGKernelParams::GetValueTransform

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 313 · function

```
FTransform FPCGKernelParams::GetValueTransform(FName InParamName) const
```

AST · строки 313–316

```
315 Возвращает GetStructValue<FTransform>(InParamName)
```

<a id="sym-564059"></a>

## FPCGKernelParams::GetValueEnumAsUint

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 318 · function

```
uint32 FPCGKernelParams::GetValueEnumAsUint(FName InParamName) const
```

AST · строки 318–336

```
320 Объявляет — const FEnumProperty* Property = nullptr;
321 Объявляет — const void* ValuePtr = nullptr;
323 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
325   Записывает в Property значение CastField<FEnumProperty>(PropertyAndAddress->Key)
326   Записывает в ValuePtr значение PropertyAndAddress->Value
328 Иначе
328   Если (const UPCGSettings* Settings = WeakSettings.Get())
330     Записывает в Property значение CastField<FEnumProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
331     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
334 Объявляет — const FNumericProperty* NumericProperty = Property ? Property->GetUnderlyingProperty() : nullptr;
335 Возвращает static_cast<uint32>(ensure(NumericProperty && ValuePtr) ? NumericProperty->GetUnsignedIntPropertyValue(ValuePtr) : 0)
```

<a id="sym-564060"></a>

## FPCGKernelParamsCache::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 338 · function

```
bool FPCGKernelParamsCache::Initialize(FPCGContext * InContext,UPCGDataBinding * InDataBinding)
```

AST · строки 338–357

```
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGKernelParamsCache::Initialize)
342 Если (!ensure(InDataBinding))
344   Возвращает true
347 Вызывает CacheOverridableParamDataIndices(InContext, InDataBinding)
349 Если (!ReadbackOverridableParamData(InDataBinding))
351   Возвращает false
354 Вызывает CreateAndCacheKernelParams(InContext, InDataBinding)
356 Возвращает true
```

<a id="sym-564061"></a>

## FPCGKernelParamsCache::GetCachedKernelParams

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 359 · function

```
const FPCGKernelParams * FPCGKernelParamsCache::GetCachedKernelParams(int32 InKernelIndex) const
```

AST · строки 359–363

```
361 Объявляет — const FPCGKernelParams* FoundKernelParams = KernelParams.Find(InKernelIndex);
362 Возвращает FoundKernelParams ? FoundKernelParams : nullptr
```

<a id="sym-564062"></a>

## FPCGKernelParamsCache::Reset

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 365 · function

```
void FPCGKernelParamsCache::Reset()
```

AST · строки 365–369

```
367 Вызывает KernelParams.Empty()
368 Вызывает OverridableParamDataIndices.Empty()
```

<a id="sym-564063"></a>

## FPCGKernelParamsCache::CacheOverridableParamDataIndices

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 371 · function

```
void FPCGKernelParamsCache::CacheOverridableParamDataIndices(FPCGContext * InContext,const UPCGDataBinding * InDataBinding)
```

AST · строки 371–411

```
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGKernelParamsCache::CacheOverridableParamDataIndices)
374 Вызывает check(InDataBinding)
376 Если (OverridableParamDataIndices.IsEmpty())
378   Объявляет — const UPCGComputeGraph* ComputeGraph = InDataBinding->GetComputeGraph();
380   Если (!ensure(ComputeGraph))
382     Завершает вызов без значения
385   Цикл — for (int32 KernelIndex = 0; KernelIndex < ComputeGraph->GetNumKernels(); ++KernelIndex)
387     Объявляет — const UPCGComputeKernel* Kernel = Cast<UPCGComputeKernel>(ComputeGraph->GetKernel(KernelIndex));
389     Если (ensure(Kernel))
391       Перебор — for (const FPCGKernelOverridableParam& OverridableParam : Kernel->GetCachedOverridableParams())
393         Если (OverridableParam.bIsPropertyOverriddenByPin && OverridableParam.bRequiresGPUReadback)
395           Объявляет — const int32 OverridableParamDataIndex = InDataBinding->GetFirstInputDataIndex(Kernel, OverridableParam.Label);
397           Если (OverridableParamDataIndex != INDEX_NONE)
399             Объявляет — TArray<TPair<FPCGKernelOverridableParam, int32>>& OverridableParamDataIndicesArray = OverridableParamDataIndices.FindOrAdd(KernelIndex);
400             Вызывает OverridableParamDataIndicesArray.Emplace(OverridableParam, OverridableParamDataIndex)
402           Иначе
404             Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Kernel->GetSettings(), FText::Format(LOCTEXT("NoOverrideDataFound", "No data found on connected override pin '{0}'."), FText::FromName(OverridableParam.Label)))
```

<a id="sym-564064"></a>

## FPCGKernelParamsCache::ReadbackOverridableParamData

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 413 · function

```
bool FPCGKernelParamsCache::ReadbackOverridableParamData(UPCGDataBinding * InDataBinding)
```

AST · строки 413–440

```
415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGKernelParamsCache::ReadbackOverridableParamData)
416 Вызывает check(InDataBinding)
419 Объявляет — bool bAllReadBack = true;
421 Перебор — for (const TPair<int32, TArray<TPair<FPCGKernelOverridableParam, int32>>>& OverridableParamDataIndicesArray : OverridableParamDataIndices)
423   Перебор — for (const TPair<FPCGKernelOverridableParam, int32>& OverridableParam : OverridableParamDataIndicesArray.Value)
427     Если (!InDataBinding->ReadbackInputDataToCPU(OverridableParam.Value))
429       Записывает в bAllReadBack значение false
433   Если (!bAllReadBack)
435     Возвращает false
439 Возвращает true
```

<a id="sym-564065"></a>

## FPCGKernelParamsCache::CreateAndCacheKernelParams

Plugins/PCG/Source/PCG/Private/Compute/PCGKernelParamsCache.cpp, строка 442 · function

```
void FPCGKernelParamsCache::CreateAndCacheKernelParams(FPCGContext * InContext,const UPCGDataBinding * InDataBinding)
```

AST · строки 442–507

```
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGKernelParamsCache::CreateAndCacheKernelParams)
445 Вызывает check(InDataBinding)
447 Объявляет — const UPCGComputeGraph* ComputeGraph = InDataBinding->GetComputeGraph();
449 Если (!ensure(ComputeGraph))
451   Завершает вызов без значения
454 Цикл — for (int32 KernelIndex = 0; KernelIndex < ComputeGraph->GetNumKernels(); ++KernelIndex)
456   Объявляет — const UPCGComputeKernel* Kernel = Cast<UPCGComputeKernel>(ComputeGraph->GetKernel(KernelIndex));
457   Объявляет — const UPCGSettings* Settings = ensure(Kernel) ? Kernel->GetSettings() : nullptr;
459   Если (!Settings)
461     Переходит к следующей итерации — continue;
464   Объявляет — FPCGKernelParams NewKernelParams;
465   Записывает в NewKernelParams.WeakSettings значение Settings
468   Если (const TArray<TPair<FPCGKernelOverridableParam, int32>>* OverridableParams = OverridableParamDataIndices.Find(KernelIndex))
470     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OverrideKernelParamValues)
472     Записывает в NewKernelParams.OverriddenValues значение Settings->CreateEmptyPropertyBagInstance()
474     Объявляет — const UStruct* KernelParamsStructType = NewKernelParams.OverriddenValues.GetPropertyBagStruct();
476     Если (!ensure(KernelParamsStructType))
478       Переходит к следующей итерации — continue;
481     Перебор — for (const TPair<FPCGKernelOverridableParam, int32>& OverridableParamAndDataIndex : *OverridableParams)
483       Объявляет — const FPCGKernelOverridableParam& OverridableParam = OverridableParamAndDataIndex.Key;
484       Объявляет — const UPCGData* Data = InDataBinding->GetInputDataCollection().TaggedData[OverridableParamAndDataIndex.Value].Data;
485       Объявляет — const FProperty* OverrideProperty = KernelParamsStructType ? KernelParamsStructType->FindPropertyByName(OverridableParam.Label) : nullptr;
487       Если (!OverrideProperty)
489         Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("OverridePropertyNotFound", "Overridden property '{0}' was not found in container '{1}'."), FText::FromName(OverridableParam.Label), FText::FromString(KernelParamsStructType->GetName())))
490         Переходит к следующей итерации — continue;
493       Объявляет — void* OverrideValuePtr = OverrideProperty->ContainerPtrToValuePtr<void>(NewKernelParams.OverriddenValues.GetMutableValue().GetMemory());
495       Если (!ensure(OverrideValuePtr))
497         Переходит к следующей итерации — continue;
500       Вызывает PCGKernelParamsHelpers::OverrideKernelParamValue(InContext, Settings, NewKernelParams.OverriddenValues, KernelParamsStructType, OverridableParam.Label, OverrideProperty, OverrideValuePtr, Data)
501       Записывает в NewKernelParams.OverriddenProperties.FindOrAdd(OverridableParam.Label) значение { OverrideProperty, OverrideValuePtr }
505   Записывает в KernelParams.FindOrAdd(KernelIndex) значение MoveTemp(NewKernelParams)
```

<a id="sym-564066"></a>

## FPCGPinPropertiesGPU::GetElementCountMultiplier

Plugins/PCG/Source/PCG/Private/Compute/PCGPinPropertiesGPU.cpp, строка 7 · function

```
uint32 FPCGPinPropertiesGPU::GetElementCountMultiplier() const
```

AST · строки 7–17

```
9 Если (PropertiesGPU.ElementCountMode != EPCGElementCountMode::Fixed)
11   Возвращает static_cast<uint32>(FMath::Max(PropertiesGPU.ElementCountMultiplier, 1))
13 Иначе
15   Возвращает 1u
```

<a id="sym-564067"></a>

## FPCGPinPropertiesGPU::CanEditChange

Plugins/PCG/Source/PCG/Private/Compute/PCGPinPropertiesGPU.cpp, строка 20 · function

```
bool FPCGPinPropertiesGPU::CanEditChange(const FEditPropertyChain & PropertyChain) const
```

AST · строки 20–31

```
22 Если (FProperty* Property = PropertyChain.GetActiveNode()->GetValue())
24   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, bAllowMultipleData))
26     Возвращает bAllowEditMultipleData
30 Возвращает true
```

<a id="sym-564068"></a>

## PCGDataCollectionPackingHelpers::GetElementDataStartAddressUints

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 22 · function

```
uint32 PCGDataCollectionPackingHelpers::GetElementDataStartAddressUints(const uint32 * InPackedDataCollection,uint32 InDataIndex,uint32 InAttributeId)
```

AST · строки 22–31

```
24 Объявляет — uint32 ReadAddressBytes = PCGDataCollectionPackingConstants::DATA_COLLECTION_HEADER_SIZE_BYTES + InDataIndex * PCGDataCollectionPackingConstants::DATA_HEADER_SIZE_BYTES;
25 Обновляет ReadAddressBytes операцией += /*TypeId*/ с 4 + /*Attribute Count*/4 + /*Element Count*/4
27 Обновляет ReadAddressBytes операцией += с InAttributeId * PCGDataCollectionPackingConstants::ATTRIBUTE_HEADER_SIZE_BYTES
28 Обновляет ReadAddressBytes операцией += /*PackedIdAndStride*/ с 4
30 Возвращает InPackedDataCollection[ReadAddressBytes >> 2] >> 2
```

<a id="sym-564069"></a>

## PCGDataCollectionPackingHelpers::PackAttributeHelper

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 33 · function

```
bool PCGDataCollectionPackingHelpers::PackAttributeHelper(const FPCGMetadataAttributeBase * InAttributeBase,const FPCGKernelAttributeDesc & InAttributeDesc,PCGMetadataEntryKey InEntryKey,const TArray<FString> & InStringTable,TArray<uint32> & OutPackedDataCollection,uint32 & InOutAddressUints)
```

AST · строки 33–210

```
35 Вызывает check(InAttributeBase)
37 Объявляет — const PCGMetadataValueKey ValueKey = InAttributeBase->GetValueKey(InEntryKey);
38 Объявляет — const int16 TypeId = InAttributeBase->GetTypeId();
39 Объявляет — const int StrideBytes = PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(InAttributeDesc.GetAttributeKey().GetType());
41 Выбор ветви — switch (TypeId)
43   Ветка PCG::Private::MetadataTypes<bool>::Id
45     Объявляет — const FPCGMetadataAttribute<bool>* Attribute = static_cast<const FPCGMetadataAttribute<bool>*>(InAttributeBase);
46     Объявляет — const bool Value = Attribute->GetValue(ValueKey);
47     Вызывает check(StrideBytes == 4)
48     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
49     Выходит из ближайшего цикла или switch — break;
51   Ветка PCG::Private::MetadataTypes<float>::Id
53     Объявляет — const FPCGMetadataAttribute<float>* Attribute = static_cast<const FPCGMetadataAttribute<float>*>(InAttributeBase);
54     Объявляет — const float Value = Attribute->GetValue(ValueKey);
55     Вызывает check(StrideBytes == 4)
56     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(Value)
57     Выходит из ближайшего цикла или switch — break;
59   Ветка PCG::Private::MetadataTypes<double>::Id
61     Объявляет — const FPCGMetadataAttribute<double>* Attribute = static_cast<const FPCGMetadataAttribute<double>*>(InAttributeBase);
62     Объявляет — const double Value = Attribute->GetValue(ValueKey);
63     Вызывает check(StrideBytes == 4)
64     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value))
65     Выходит из ближайшего цикла или switch — break;
67   Ветка PCG::Private::MetadataTypes<int32>::Id
69     Объявляет — const FPCGMetadataAttribute<int32>* Attribute = static_cast<const FPCGMetadataAttribute<int32>*>(InAttributeBase);
70     Объявляет — const int32 Value = Attribute->GetValue(ValueKey);
71     Вызывает check(StrideBytes == 4)
72     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
73     Выходит из ближайшего цикла или switch — break;
75   Ветка PCG::Private::MetadataTypes<int64>::Id
77     Объявляет — const FPCGMetadataAttribute<int64>* Attribute = static_cast<const FPCGMetadataAttribute<int64>*>(InAttributeBase);
78     Объявляет — const int64 Value = Attribute->GetValue(ValueKey);
79     Вызывает check(StrideBytes == 4)
80     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
81     Выходит из ближайшего цикла или switch — break;
83   Ветка PCG::Private::MetadataTypes<FVector2D>::Id
85     Объявляет — const FPCGMetadataAttribute<FVector2D>* Attribute = static_cast<const FPCGMetadataAttribute<FVector2D>*>(InAttributeBase);
86     Объявляет — const FVector2D Value = Attribute->GetValue(ValueKey);
87     Вызывает check(StrideBytes == 8)
88     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.X))
89     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Y))
90     Выходит из ближайшего цикла или switch — break;
92   Ветка PCG::Private::MetadataTypes<FRotator>::Id
94     Объявляет — const FPCGMetadataAttribute<FRotator>* Attribute = static_cast<const FPCGMetadataAttribute<FRotator>*>(InAttributeBase);
95     Объявляет — const FRotator Value = Attribute->GetValue(ValueKey);
96     Вызывает check(StrideBytes == 12)
97     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Pitch))
98     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Yaw))
99     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Roll))
100     Выходит из ближайшего цикла или switch — break;
102   Ветка PCG::Private::MetadataTypes<FVector>::Id
104     Объявляет — const FPCGMetadataAttribute<FVector>* Attribute = static_cast<const FPCGMetadataAttribute<FVector>*>(InAttributeBase);
105     Объявляет — const FVector Value = Attribute->GetValue(ValueKey);
106     Вызывает check(StrideBytes == 12)
107     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.X))
108     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Y))
109     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Z))
110     Выходит из ближайшего цикла или switch — break;
112   Ветка PCG::Private::MetadataTypes<FVector4>::Id
114     Объявляет — const FPCGMetadataAttribute<FVector4>* Attribute = static_cast<const FPCGMetadataAttribute<FVector4>*>(InAttributeBase);
115     Объявляет — const FVector4 Value = Attribute->GetValue(ValueKey);
116     Вызывает check(StrideBytes == 16)
117     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.X))
118     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Y))
119     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Z))
120     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.W))
121     Выходит из ближайшего цикла или switch — break;
123   Ветка PCG::Private::MetadataTypes<FQuat>::Id
125     Объявляет — const FPCGMetadataAttribute<FQuat>* Attribute = static_cast<const FPCGMetadataAttribute<FQuat>*>(InAttributeBase);
126     Объявляет — const FQuat Value = Attribute->GetValue(ValueKey);
127     Вызывает check(StrideBytes == 16)
128     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.X))
129     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Y))
130     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.Z))
131     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Value.W))
132     Выходит из ближайшего цикла или switch — break;
134   Ветка PCG::Private::MetadataTypes<FTransform>::Id
136     Объявляет — const FPCGMetadataAttribute<FTransform>* Attribute = static_cast<const FPCGMetadataAttribute<FTransform>*>(InAttributeBase);
137     Объявляет — const FTransform Transform = Attribute->GetValue(ValueKey);
139     Объявляет — const bool bIsRotationNormalized = Transform.IsRotationNormalized();
140     Если (!bIsRotationNormalized)
142       Вызывает UE_LOGF(LogPCG, Error, "Tried to pack attribute '%ls' of type Transform for GPU data collection, but the transform's rotation is not normalized (%f, %f, %f, %f). Using identity instead.", *InAttributeBase->Name.ToString(), Transform.GetRotation().X, Transform.GetRotation().Y, Transform.GetRotation().Z, Transform.GetRotation().W)
147     Объявляет — const FMatrix Matrix = bIsRotationNormalized ? Transform.ToMatrixWithScale() : FMatrix::Identity;
149     Вызывает check(StrideBytes == 64)
150     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[0][0]))
151     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[1][0]))
152     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[2][0]))
153     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[3][0]))
154     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[0][1]))
155     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[1][1]))
156     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[2][1]))
157     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[3][1]))
158     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[0][2]))
159     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[1][2]))
160     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[2][2]))
161     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[3][2]))
162     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[0][3]))
163     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[1][3]))
164     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[2][3]))
165     Записывает в OutPackedDataCollection[InOutAddressUints++] значение FMath::AsUInt(static_cast<float>(Matrix.M[3][3]))
167     Выходит из ближайшего цикла или switch — break;
169   Ветка PCG::Private::MetadataTypes<FString>::Id
172     Объявляет — const FPCGMetadataAttribute<FString>* Attribute = static_cast<const FPCGMetadataAttribute<FString>*>(InAttributeBase);
173     Объявляет — const int32 Value = InStringTable.IndexOfByKey(Attribute->GetValue(ValueKey));
174     Вызывает check(StrideBytes == 4)
175     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
176     Выходит из ближайшего цикла или switch — break;
178   Ветка PCG::Private::MetadataTypes<FSoftObjectPath>::Id
181     Объявляет — const FPCGMetadataAttribute<FSoftObjectPath>* Attribute = static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(InAttributeBase);
182     Объявляет — const int32 Value = InStringTable.IndexOfByKey(Attribute->GetValue(ValueKey).ToString());
183     Вызывает check(StrideBytes == 4)
184     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
185     Выходит из ближайшего цикла или switch — break;
187   Ветка PCG::Private::MetadataTypes<FSoftClassPath>::Id
190     Объявляет — const FPCGMetadataAttribute<FSoftClassPath>* Attribute = static_cast<const FPCGMetadataAttribute<FSoftClassPath>*>(InAttributeBase);
191     Объявляет — const int32 Value = InStringTable.IndexOfByKey(Attribute->GetValue(ValueKey).ToString());
192     Вызывает check(StrideBytes == 4)
193     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
194     Выходит из ближайшего цикла или switch — break;
196   Ветка PCG::Private::MetadataTypes<FName>::Id
199     Объявляет — const FPCGMetadataAttribute<FName>* Attribute = static_cast<const FPCGMetadataAttribute<FName>*>(InAttributeBase);
200     Объявляет — const int32 Value = InStringTable.IndexOfByKey(Attribute->GetValue(ValueKey).ToString());
201     Вызывает check(StrideBytes == 4)
202     Записывает в OutPackedDataCollection[InOutAddressUints++] значение Value
203     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Возвращает false
209 Возвращает true
```

<a id="sym-564070"></a>

## PCGDataCollectionPackingHelpers::CreateAttributeFromAttributeDesc

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 212 · function

```
FPCGMetadataAttributeBase * PCGDataCollectionPackingHelpers::CreateAttributeFromAttributeDesc(UPCGMetadata * Metadata,const FPCGKernelAttributeDesc & AttributeDesc)
```

AST · строки 212–275

```
214 Вызывает check(Metadata)
216 Объявляет — const FPCGKernelAttributeKey& AttributeKey = AttributeDesc.GetAttributeKey();
217 Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata->GetMetadataDomain(AttributeKey.GetIdentifier().MetadataDomain);
219 Если (!MetadataDomain)
221   Возвращает nullptr
224 Объявляет — const FName AttributeName = AttributeKey.GetIdentifier().Name;
226 Выбор ветви — switch (AttributeKey.GetType())
228   Ветка EPCGKernelAttributeType::Bool
230     Возвращает MetadataDomain->FindOrCreateAttribute<bool>(AttributeName)
232   Ветка EPCGKernelAttributeType::Int
234     Возвращает MetadataDomain->FindOrCreateAttribute<int>(AttributeName)
236   Ветка EPCGKernelAttributeType::Float
238     Возвращает MetadataDomain->FindOrCreateAttribute<float>(AttributeName)
240   Ветка EPCGKernelAttributeType::Float2
242     Возвращает MetadataDomain->FindOrCreateAttribute<FVector2D>(AttributeName)
244   Ветка EPCGKernelAttributeType::Float3
246     Возвращает MetadataDomain->FindOrCreateAttribute<FVector>(AttributeName)
248   Ветка EPCGKernelAttributeType::Float4
250     Возвращает MetadataDomain->FindOrCreateAttribute<FVector4>(AttributeName)
252   Ветка EPCGKernelAttributeType::Rotator
254     Возвращает MetadataDomain->FindOrCreateAttribute<FRotator>(AttributeName)
256   Ветка EPCGKernelAttributeType::Quat
258     Возвращает MetadataDomain->FindOrCreateAttribute<FQuat>(AttributeName)
260   Ветка EPCGKernelAttributeType::Transform
262     Возвращает MetadataDomain->FindOrCreateAttribute<FTransform>(AttributeName)
264   Ветка EPCGKernelAttributeType::StringKey
266     Возвращает MetadataDomain->FindOrCreateAttribute<FString>(AttributeName)
268   Ветка EPCGKernelAttributeType::Name
270     Возвращает MetadataDomain->FindOrCreateAttribute<FName>(AttributeName)
272   Ветка default
273     Возвращает nullptr
```

<a id="sym-564071"></a>

## PCGDataCollectionPackingHelpers::UnpackAttributeHelper

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 277 · function

```
bool PCGDataCollectionPackingHelpers::UnpackAttributeHelper(FPCGContext * InContext,const void * InPackedData,const FPCGKernelAttributeDesc & InAttributeDesc,const TArray<FString> & InStringTable,uint32 InAddressUints,uint32 InNumElements,UPCGData * OutData)
```

AST · строки 277–487

```
279 Вызывает check(InPackedData)
280 Вызывает check(OutData)
282 Объявляет — const float* DataAsFloat = static_cast<const float*>(InPackedData);
283 Объявляет — const int32* DataAsInt = static_cast<const int32*>(InPackedData);
285 Объявляет — FPCGAttributePropertyOutputSelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyOutputSelector>(InAttributeDesc.GetAttributeKey().GetIdentifier().Name);
286 Вызывает OutData->SetDomainFromDomainID(InAttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain, Selector)
288 Выбор ветви — switch (InAttributeDesc.GetAttributeKey().GetType())
290   Ветка EPCGKernelAttributeType::Bool
292     Объявляет — TArray<bool> Values;
293     Вызывает Values.SetNumUninitialized(InNumElements)
295     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
297       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex;
298       Записывает в Values[ElementIndex] значение static_cast<bool>(DataAsFloat[PackedElementIndex])
301     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<bool>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
302     Выходит из ближайшего цикла или switch — break;
304   Ветка EPCGKernelAttributeType::Int
306     Объявляет — TArray<int> Values;
307     Вызывает Values.SetNumUninitialized(InNumElements)
309     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
311       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex;
312       Записывает в Values[ElementIndex] значение DataAsInt[PackedElementIndex]
315     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<int>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
316     Выходит из ближайшего цикла или switch — break;
318   Ветка EPCGKernelAttributeType::Float
320     Объявляет — TArray<float> Values;
321     Вызывает Values.SetNumUninitialized(InNumElements)
323     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
325       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex;
326       Записывает в Values[ElementIndex] значение DataAsFloat[PackedElementIndex]
329     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<float>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
330     Выходит из ближайшего цикла или switch — break;
332   Ветка EPCGKernelAttributeType::Float2
334     Объявляет — TArray<FVector2D> Values;
335     Вызывает Values.SetNumUninitialized(InNumElements)
337     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
339       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 2;
340       Записывает в Values[ElementIndex].X значение DataAsFloat[PackedElementIndex + 0]
341       Записывает в Values[ElementIndex].Y значение DataAsFloat[PackedElementIndex + 1]
344     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FVector2D>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
345     Выходит из ближайшего цикла или switch — break;
347   Ветка EPCGKernelAttributeType::Float3
349     Объявляет — TArray<FVector> Values;
350     Вызывает Values.SetNumUninitialized(InNumElements)
352     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
354       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 3;
355       Записывает в Values[ElementIndex].X значение DataAsFloat[PackedElementIndex + 0]
356       Записывает в Values[ElementIndex].Y значение DataAsFloat[PackedElementIndex + 1]
357       Записывает в Values[ElementIndex].Z значение DataAsFloat[PackedElementIndex + 2]
360     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FVector>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
361     Выходит из ближайшего цикла или switch — break;
363   Ветка EPCGKernelAttributeType::Float4
365     Объявляет — TArray<FVector4> Values;
366     Вызывает Values.SetNumUninitialized(InNumElements)
368     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
370       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 4;
371       Записывает в Values[ElementIndex].X значение DataAsFloat[PackedElementIndex + 0]
372       Записывает в Values[ElementIndex].Y значение DataAsFloat[PackedElementIndex + 1]
373       Записывает в Values[ElementIndex].Z значение DataAsFloat[PackedElementIndex + 2]
374       Записывает в Values[ElementIndex].W значение DataAsFloat[PackedElementIndex + 3]
377     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FVector4>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
378     Выходит из ближайшего цикла или switch — break;
380   Ветка EPCGKernelAttributeType::Rotator
382     Объявляет — TArray<FRotator> Values;
383     Вызывает Values.SetNumUninitialized(InNumElements)
385     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
387       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 3;
388       Записывает в Values[ElementIndex].Pitch значение DataAsFloat[PackedElementIndex + 0]
389       Записывает в Values[ElementIndex].Yaw значение DataAsFloat[PackedElementIndex + 1]
390       Записывает в Values[ElementIndex].Roll значение DataAsFloat[PackedElementIndex + 2]
393     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FRotator>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
394     Выходит из ближайшего цикла или switch — break;
396   Ветка EPCGKernelAttributeType::Quat
398     Объявляет — TArray<FQuat> Values;
399     Вызывает Values.SetNumUninitialized(InNumElements)
401     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
403       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 4;
404       Записывает в Values[ElementIndex].X значение DataAsFloat[PackedElementIndex + 0]
405       Записывает в Values[ElementIndex].Y значение DataAsFloat[PackedElementIndex + 1]
406       Записывает в Values[ElementIndex].Z значение DataAsFloat[PackedElementIndex + 2]
407       Записывает в Values[ElementIndex].W значение DataAsFloat[PackedElementIndex + 3]
410     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FQuat>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
411     Выходит из ближайшего цикла или switch — break;
413   Ветка EPCGKernelAttributeType::Transform
415     Объявляет — TArray<FTransform> Values;
416     Вызывает Values.SetNumUninitialized(InNumElements)
418     Объявляет — FMatrix Matrix;
420     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
422       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex * 16;
424       Записывает в Matrix.M[0][0] значение DataAsFloat[PackedElementIndex + 0]
425       Записывает в Matrix.M[1][0] значение DataAsFloat[PackedElementIndex + 1]
426       Записывает в Matrix.M[2][0] значение DataAsFloat[PackedElementIndex + 2]
427       Записывает в Matrix.M[3][0] значение DataAsFloat[PackedElementIndex + 3]
428       Записывает в Matrix.M[0][1] значение DataAsFloat[PackedElementIndex + 4]
429       Записывает в Matrix.M[1][1] значение DataAsFloat[PackedElementIndex + 5]
430       Записывает в Matrix.M[2][1] значение DataAsFloat[PackedElementIndex + 6]
431       Записывает в Matrix.M[3][1] значение DataAsFloat[PackedElementIndex + 7]
432       Записывает в Matrix.M[0][2] значение DataAsFloat[PackedElementIndex + 8]
433       Записывает в Matrix.M[1][2] значение DataAsFloat[PackedElementIndex + 9]
434       Записывает в Matrix.M[2][2] значение DataAsFloat[PackedElementIndex + 10]
435       Записывает в Matrix.M[3][2] значение DataAsFloat[PackedElementIndex + 11]
436       Записывает в Matrix.M[0][3] значение DataAsFloat[PackedElementIndex + 12]
437       Записывает в Matrix.M[1][3] значение DataAsFloat[PackedElementIndex + 13]
438       Записывает в Matrix.M[2][3] значение DataAsFloat[PackedElementIndex + 14]
439       Записывает в Matrix.M[3][3] значение DataAsFloat[PackedElementIndex + 15]
441       Операция — new (&Values[ElementIndex]) FTransform(Matrix)
444     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FTransform>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
445     Выходит из ближайшего цикла или switch — break;
447   Ветка EPCGKernelAttributeType::StringKey
449     Вызывает check(!InStringTable.IsEmpty())
451     Объявляет — TArray<FString> Values;
452     Вызывает Values.Reserve(InNumElements)
454     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
456       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex;
457       Объявляет — const int32 StringKey = InStringTable.IsValidIndex(DataAsInt[PackedElementIndex]) ? DataAsInt[PackedElementIndex] : 0;
458       Вызывает Values.Add(InStringTable[StringKey])
461     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FString>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
462     Выходит из ближайшего цикла или switch — break;
464   Ветка EPCGKernelAttributeType::Name
466     Вызывает check(!InStringTable.IsEmpty())
468     Объявляет — TArray<FName> Values;
469     Вызывает Values.SetNumUninitialized(InNumElements)
471     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
473       Объявляет — const uint32 PackedElementIndex = InAddressUints + ElementIndex;
476       Объявляет — const int32 StringKey = InStringTable.IsValidIndex(DataAsInt[PackedElementIndex]) ? DataAsInt[PackedElementIndex] : 0;
477       Записывает в Values[ElementIndex] значение *InStringTable[StringKey]
480     Вызывает ensure(PCGAttributeAccessorHelpers::WriteAllValues<FName>(OutData, Selector, Values, /*SourceSelector=*/nullptr, InContext))
481     Выходит из ближайшего цикла или switch — break;
483   Ветка default
484     Возвращает false
486 Возвращает true
```

<a id="sym-564072"></a>

## PCGDataCollectionPackingHelpers::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 489 · function

```
uint64 PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(const FPCGDataDesc & InDataDesc)
```

AST · строки 489–512

```
491 Если (!ensure(InDataDesc.GetElementDimension() == EPCGElementDimension::One))
493   Возвращает 0u
496 Объявляет — const FPCGDataTypeIdentifier& Type = InDataDesc.GetType();
498 Если (!PCGComputeHelpers::IsTypeAllowedInDataCollection(Type))
500   Возвращает 0u
503 Объявляет — uint64 DataSizeBytes = PCGDataCollectionPackingConstants::DATA_HEADER_SIZE_BYTES;
505 Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : InDataDesc.GetAttributeDescriptions())
507   Объявляет — const uint64 NumValues = static_cast<uint64>(InDataDesc.GetElementCountForAttribute(AttributeDesc).X);
508   Обновляет DataSizeBytes операцией += с static_cast<uint64>(PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(AttributeDesc.GetAttributeKey().GetType())) * NumValues
511 Возвращает DataSizeBytes
```

<a id="sym-564073"></a>

## PCGDataCollectionPackingHelpers::ComputePackedHeaderSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 514 · function

```
uint32 PCGDataCollectionPackingHelpers::ComputePackedHeaderSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

AST · строки 514–517

```
516 Возвращает InDataCollectionDesc ? PCGDataCollectionPackingConstants::DATA_COLLECTION_HEADER_SIZE_BYTES + PCGDataCollectionPackingConstants::DATA_HEADER_SIZE_BYTES * InDataCollectionDesc->GetDataDescriptions().Num() : 0
```

<a id="sym-564074"></a>

## PCGDataCollectionPackingHelpers::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 519 · function

```
uint64 PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

AST · строки 519–546

```
521 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGDataCollectionPacking::ComputePackedSizeBytes)
523 Если (!InDataCollectionDesc)
525   Возвращает 0
528 Объявляет — bool bRequiresHeader = false;
529 Объявляет — uint64 TotalDataSizeBytes = 0;
531 Объявляет — const TConstArrayView<FPCGDataDesc> DataDescs = InDataCollectionDesc->GetDataDescriptions();
533 Перебор — for (const FPCGDataDesc& DataDesc : DataDescs)
535   Обновляет bRequiresHeader операцией |= с PCGComputeHelpers::IsTypeAllowedInDataCollection(DataDesc.GetType())
536   Обновляет TotalDataSizeBytes операцией += с ComputePackedSizeBytes(DataDesc)
540 Если (bRequiresHeader || DataDescs.IsEmpty())
542   Обновляет TotalDataSizeBytes операцией += с ComputePackedHeaderSizeBytes(InDataCollectionDesc)
545 Возвращает TotalDataSizeBytes
```

<a id="sym-564075"></a>

## PCGDataCollectionPackingHelpers::WriteHeader

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 548 · function

```
void PCGDataCollectionPackingHelpers::WriteHeader(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,TArray<uint32> & OutPackedDataCollectionHeader)
```

AST · строки 548–627

```
550 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGDataCollectionPacking::WriteHeader)
552 Если (!InDataCollectionDesc)
554   Завершает вызов без значения
557 Объявляет — const TConstArrayView<FPCGDataDesc> DataDescs = InDataCollectionDesc->GetDataDescriptions();
559 Объявляет — const uint32 HeaderSizeBytes = ComputePackedHeaderSizeBytes(InDataCollectionDesc);
560 Объявляет — const uint32 HeaderSizeUints = HeaderSizeBytes >> 2;
562 Если (OutPackedDataCollectionHeader.Num() < static_cast<int32>(HeaderSizeUints))
564   Вызывает OutPackedDataCollectionHeader.SetNumUninitialized(HeaderSizeUints)
568 Цикл — for (uint32 Index = 0; Index < HeaderSizeUints; ++Index)
570   Записывает в OutPackedDataCollectionHeader[Index] значение 0
573 Объявляет — uint32 WriteAddressUints = 0;
576 Объявляет — uint32 DataStartAddressBytes = HeaderSizeBytes;
579 Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение DataDescs.Num()
581 Цикл — for (int32 DataIndex = 0; DataIndex < DataDescs.Num(); ++DataIndex)
583   Объявляет — const FPCGDataDesc& DataDesc = DataDescs[DataIndex];
584   Вызывает ensure(DataDesc.GetElementDimension() == EPCGElementDimension::One)
587   Если (DataDesc.GetType() == EPCGDataType::Param)
589     Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение PCGDataCollectionPackingConstants::PARAM_DATA_TYPE_ID
591   Иначе
593     Вызывает ensure(DataDesc.GetType() == EPCGDataType::Point)
594     Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение PCGDataCollectionPackingConstants::POINT_DATA_TYPE_ID
598   Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение DataDesc.GetAttributeDescriptions().Num()
601   Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение DataDesc.GetElementCount().X
603   Объявляет — const uint32 DataAttributesHeaderStartAddressBytes = WriteAddressUints << 2;
605   Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
607     Объявляет — const int AttributeStride = PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(AttributeDesc.GetAttributeKey().GetType());
608     Объявляет — const int AttributeElementsCount = DataDesc.GetElementCountForAttribute(AttributeDesc).X;
611     Записывает в WriteAddressUints значение (AttributeDesc.GetAttributeId() * PCGDataCollectionPackingConstants::ATTRIBUTE_HEADER_SIZE_BYTES + DataAttributesHeaderStartAddressBytes) >> 2
614     Объявляет — const uint32 PackedAttributeInfo = (DataDesc.IsAttributeAllocated(AttributeDesc) ? PCGDataCollectionPackingConstants::AttributeAllocatedMask : 0) + (AttributeDesc.GetAttributeId() << 8) + AttributeStride;
615     Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение PackedAttributeInfo
616     Записывает в OutPackedDataCollectionHeader[WriteAddressUints++] значение DataStartAddressBytes
619     Обновляет DataStartAddressBytes операцией += с AttributeElementsCount * AttributeStride
623   Записывает в WriteAddressUints значение (PCGDataCollectionPackingConstants::MAX_NUM_ATTRS * PCGDataCollectionPackingConstants::ATTRIBUTE_HEADER_SIZE_BYTES + DataAttributesHeaderStartAddressBytes) >> 2
626 Вызывает check(WriteAddressUints * 4 == HeaderSizeBytes)
```

<a id="sym-564076"></a>

## PCGDataCollectionPackingHelpers::PackDataCollection

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 629 · function

```
void PCGDataCollectionPackingHelpers::PackDataCollection(const FPCGDataCollection & InDataCollection,TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,FName InPin,const UPCGDataBinding * InDataBinding,TArray<uint32> & OutPackedDataCollection)
```

AST · строки 629–881

```
631 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGDataCollectionPacking::PackDataCollection)
633 Если (!ensure(InDataCollectionDesc))
635   Завершает вызов без значения
638 Объявляет — const TConstArrayView<FPCGDataDesc> DataDescs = InDataCollectionDesc->GetDataDescriptions();
639 Объявляет — const TArray<FPCGTaggedData> InputData = InDataCollection.GetInputsByPin(InPin);
641 Перебор — for (const FPCGTaggedData& TaggedData : InputData)
643   Если (TaggedData.Data && !PCGComputeHelpers::IsTypeAllowedInDataCollection(TaggedData.Data->GetDataType()))
645     Вызывает UE_LOGF(LogPCG, Error, "PackDataCollection: Encountered data '%ls' which does not support packing into data collections. " "Ensure the correct data interface has been created for the pin ('%ls'). Packing will fail.", *TaggedData.Data->GetName(), *InPin.ToString())
648     Завершает вызов без значения
652 Объявляет — const uint32 PackedDataCollectionSizeBytes = ComputePackedSizeBytes(InDataCollectionDesc);
653 Вызывает check(PackedDataCollectionSizeBytes >= 0)
656 Вызывает OutPackedDataCollection.SetNumUninitialized(PackedDataCollectionSizeBytes >> 2)
658 Ветка препроцессора — #if !UE_BUILD_SHIPPING
659   Если (PCGSystemSwitches::CVarFuzzGPUMemory.GetValueOnAnyThread())
661     Объявляет — FRandomStream Rand(GFrameCounter);
662     Перебор — for (uint32& Value : OutPackedDataCollection)
664       Записывает в Value значение Rand.GetUnsignedInt()
670 Вызывает WriteHeader(InDataCollectionDesc, OutPackedDataCollection)
672 Цикл — for (int32 DataIndex = 0; DataIndex < InputData.Num(); ++DataIndex)
674   Объявляет — const FPCGDataDesc& DataDesc = DataDescs[DataIndex];
675   Вызывает ensure(DataDesc.GetElementDimension() == EPCGElementDimension::One)
677   Если (Cast<UPCGProxyForGPUData>(InputData[DataIndex].Data))
679     Вызывает UE_LOGF(LogPCG, Error, "Attempted to pack a data that is not resident on the CPU. Uploaded data will be uninitialized.")
680     Переходит к следующей итерации — continue;
684   Если (DataDesc.GetElementCount().X <= 0)
686     Переходит к следующей итерации — continue;
689   Объявляет — const UPCGMetadata* Metadata = InputData[DataIndex].Data ? InputData[DataIndex].Data->ConstMetadata() : nullptr;
690   Если (!ensure(Metadata))
692     Переходит к следующей итерации — continue;
695   Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InputData[DataIndex].Data))
697     Объявляет — const uint32 NumElements = PointData->GetNumPoints();
699     Если (NumElements == 0)
701       Переходит к следующей итерации — continue;
704     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
706       Объявляет — const uint32 AttributeId = AttributeDesc.GetAttributeId();
708       Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(AttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain);
709       Объявляет — const FPCGMetadataAttributeBase* AttributeBase = (AttributeId >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS && MetadataDomain) ? MetadataDomain->GetConstAttribute(AttributeDesc.GetAttributeKey().GetIdentifier().Name) : nullptr;
711       Объявляет — uint32 AddressUints = GetElementDataStartAddressUints(OutPackedDataCollection.GetData(), DataIndex, AttributeId);
713       Если (AttributeId < PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS)
715         Объявляет — const uint32 NumElementsForAttribute = DataDesc.IsAttributeAllocated(AttributeDesc) ? NumElements : 1u;
718         Выбор ветви — switch (AttributeId)
720           Ветка PCGDataCollectionPackingConstants::POINT_POSITION_ATTRIBUTE_ID
722             Объявляет — const TConstPCGValueRange<FTransform> ReadValueRange = PointData->GetConstTransformValueRange();
724             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
726               Объявляет — const FVector Position = ReadValueRange[ElementIndex].GetLocation();
727               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Position.X))
728               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Position.Y))
729               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Position.Z))
731             Выходит из ближайшего цикла или switch — break;
733           Ветка PCGDataCollectionPackingConstants::POINT_ROTATION_ATTRIBUTE_ID
735             Объявляет — const TConstPCGValueRange<FTransform> ReadValueRange = PointData->GetConstTransformValueRange();
737             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
739               Объявляет — const FQuat Rotation = ReadValueRange[ElementIndex].GetRotation();
740               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Rotation.X))
741               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Rotation.Y))
742               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Rotation.Z))
743               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Rotation.W))
745             Выходит из ближайшего цикла или switch — break;
747           Ветка PCGDataCollectionPackingConstants::POINT_SCALE_ATTRIBUTE_ID
749             Объявляет — const TConstPCGValueRange<FTransform> ReadValueRange = PointData->GetConstTransformValueRange();
751             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
753               Объявляет — const FVector Scale = ReadValueRange[ElementIndex].GetScale3D();
754               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Scale.X))
755               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Scale.Y))
756               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Scale.Z))
758             Выходит из ближайшего цикла или switch — break;
760           Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MIN_ATTRIBUTE_ID
762             Объявляет — const TConstPCGValueRange<FVector> ReadValueRange = PointData->GetConstBoundsMinValueRange();
764             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
766               Объявляет — const FVector& BoundsMin = ReadValueRange[ElementIndex];
767               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMin.X))
768               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMin.Y))
769               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMin.Z))
771             Выходит из ближайшего цикла или switch — break;
773           Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MAX_ATTRIBUTE_ID
775             Объявляет — const TConstPCGValueRange<FVector> ReadValueRange = PointData->GetConstBoundsMaxValueRange();
777             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
779               Объявляет — const FVector& BoundsMax = ReadValueRange[ElementIndex];
780               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMax.X))
781               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMax.Y))
782               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(BoundsMax.Z))
784             Выходит из ближайшего цикла или switch — break;
786           Ветка PCGDataCollectionPackingConstants::POINT_COLOR_ATTRIBUTE_ID
788             Объявляет — const TConstPCGValueRange<FVector4> ReadValueRange = PointData->GetConstColorValueRange();
790             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
792               Объявляет — const FVector4& Color = ReadValueRange[ElementIndex];
793               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Color.X))
794               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Color.Y))
795               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Color.Z))
796               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(static_cast<float>(Color.W))
798             Выходит из ближайшего цикла или switch — break;
800           Ветка PCGDataCollectionPackingConstants::POINT_DENSITY_ATTRIBUTE_ID
802             Объявляет — const TConstPCGValueRange<float> ReadValueRange = PointData->GetConstDensityValueRange();
804             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
806               Объявляет — const float Density = ReadValueRange[ElementIndex];
807               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(Density)
809             Выходит из ближайшего цикла или switch — break;
811           Ветка PCGDataCollectionPackingConstants::POINT_SEED_ATTRIBUTE_ID
813             Объявляет — const TConstPCGValueRange<int32> ReadValueRange = PointData->GetConstSeedValueRange();
815             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
817               Объявляет — const int Seed = ReadValueRange[ElementIndex];
818               Записывает в OutPackedDataCollection[AddressUints++] значение Seed
820             Выходит из ближайшего цикла или switch — break;
822           Ветка PCGDataCollectionPackingConstants::POINT_STEEPNESS_ATTRIBUTE_ID
824             Объявляет — const TConstPCGValueRange<float> ReadValueRange = PointData->GetConstSteepnessValueRange();
826             Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElementsForAttribute; ++ElementIndex)
828               Объявляет — const float Steepness = ReadValueRange[ElementIndex];
829               Записывает в OutPackedDataCollection[AddressUints++] значение FMath::AsUInt(Steepness)
831             Выходит из ближайшего цикла или switch — break;
833           Ветка default
834             Вызывает checkNoEntry()
835             Выходит из ближайшего цикла или switch — break;
838       Иначе
841         Если (AttributeBase->GetMetadataDomain()->GetDomainID() == PCGMetadataDomainID::Data)
843           Вызывает ensure(PackAttributeHelper(AttributeBase, AttributeDesc, /*InEntryKey*/0, InDataBinding->GetStringTable(), OutPackedDataCollection, AddressUints))
845         Иначе
847           Объявляет — const TConstPCGValueRange<int64> ReadValueRange = PointData->GetConstMetadataEntryValueRange();
849           Вызывает ensure(PackAttributeHelper(AttributeBase, AttributeDesc, ReadValueRange[0], InDataBinding->GetStringTable(), OutPackedDataCollection, AddressUints))
850           Цикл — for (uint32 ElementIndex = 1; ElementIndex < NumElements; ++ElementIndex)
852             Вызывает PackAttributeHelper(AttributeBase, AttributeDesc, ReadValueRange[ElementIndex], InDataBinding->GetStringTable(), OutPackedDataCollection, AddressUints)
858   Иначе
858     Если (const UPCGParamData* ParamData = Cast<UPCGParamData>(InputData[DataIndex].Data))
860       Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptions())
862         Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(AttributeDesc.GetAttributeKey().GetIdentifier().MetadataDomain);
863         Объявляет — const FPCGMetadataAttributeBase* AttributeBase = MetadataDomain ? MetadataDomain->GetConstAttribute(AttributeDesc.GetAttributeKey().GetIdentifier().Name) : nullptr;
864         Если (!AttributeBase)
866           Переходит к следующей итерации — continue;
869         Объявляет — uint32 AddressUints = GetElementDataStartAddressUints(OutPackedDataCollection.GetData(), DataIndex, AttributeDesc.GetAttributeId());
872         Вызывает ensure(PackAttributeHelper(AttributeBase, AttributeDesc, /*InEntryKey*/0, InDataBinding->GetStringTable(), OutPackedDataCollection, AddressUints))
873         Цикл — for (int32 ElementIndex = 1; ElementIndex < DataDesc.GetElementCountForAttribute(AttributeDesc).X; ++ElementIndex)
875           Вызывает PackAttributeHelper(AttributeBase, AttributeDesc, /*InEntryKey*/ElementIndex, InDataBinding->GetStringTable(), OutPackedDataCollection, AddressUints)
879     Иначе
```

<a id="sym-564077"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 883 · function

```
EPCGUnpackDataCollectionResult PCGDataCollectionPackingHelpers::UnpackDataCollection(FPCGContext * InContext,TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,const TArray<uint8> & InPackedData,FName InPin,const TArray<FString> & InStringTable,FPCGDataCollection & OutDataCollection)
```

AST · строки 883–1345

```
885 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGDataCollectionPacking::UnpackDataCollection)
887 Если (InPackedData.IsEmpty())
889   Вызывает ensureMsgf(false, TEXT("Tried to unpack a GPU data collection, but the readback buffer was empty."))
890   Возвращает EPCGUnpackDataCollectionResult::NoData
893 Если (!ensure(InDataCollectionDesc))
895   Возвращает EPCGUnpackDataCollectionResult::NoData
898 Объявляет — const TConstArrayView<FPCGDataDesc> DataDescs = InDataCollectionDesc->GetDataDescriptions();
900 Объявляет — const float* DataAsFloat = reinterpret_cast<const float*>(InPackedData.GetData());
901 Объявляет — const uint32* DataAsUint = reinterpret_cast<const uint32*>(InPackedData.GetData());
902 Объявляет — const int32* DataAsInt = reinterpret_cast<const int32*>(InPackedData.GetData());
904 Объявляет — const uint32 NumData = DataAsUint[0];
906 Если (NumData != DataDescs.Num())
908   Возвращает EPCGUnpackDataCollectionResult::DataMismatch
911 Объявляет — TArray<FPCGTaggedData>& OutData = OutDataCollection.TaggedData;
912 Объявляет — TStaticArray<FPCGMetadataAttributeBase*, PCGDataCollectionPackingConstants::MAX_NUM_ATTRS> MetadataAttributes;
914 Цикл — for (uint32 DataIndex = 0; DataIndex < NumData; ++DataIndex)
916   Объявляет — const FPCGDataDesc& DataDesc = DataDescs[DataIndex];
917   Вызывает ensure(DataDesc.GetElementDimension() == EPCGElementDimension::One)
919   Объявляет — const uint32 DataHeaderAddress = (PCGDataCollectionPackingConstants::DATA_COLLECTION_HEADER_SIZE_BYTES + PCGDataCollectionPackingConstants::DATA_HEADER_SIZE_BYTES * DataIndex) / sizeof(uint32);
920   Объявляет — const uint32 TypeId = DataAsUint[DataHeaderAddress + 0];
921   Объявляет — const uint32 NumAttributes = DataAsUint[DataHeaderAddress + 1];
923   Объявляет — uint32 NumElements = DataAsUint[DataHeaderAddress + 2];
925   Если (DataDesc.GetElementCount().X >= 0)
927     Записывает в NumElements значение FMath::Min(NumElements, static_cast<uint32>(DataDesc.GetElementCount().X))
930   Объявляет — const TConstArrayView<FPCGKernelAttributeDesc> AttributeDescs = DataDesc.GetAttributeDescriptions();
931   Вызывает check(NumAttributes == AttributeDescs.Num())
932   Вызывает check(AttributeDescs.Num() <= PCGDataCollectionPackingConstants::MAX_NUM_ATTRS)
934   Если (TypeId == PCGDataCollectionPackingConstants::POINT_DATA_TYPE_ID)
936     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnpackPointDataItem)
938     Объявляет — UPCGBasePointData* OutPointData = FPCGContext::NewPointData_AnyThread(InContext);
939     Объявляет — UPCGMetadata* Metadata = OutPointData->MutableMetadata();
940     Вызывает OutPointData->SetNumPoints(NumElements, /*bInitializeValues=*/false)
943     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeOutput)
946     Если (DataDesc.HasElementsMetadataDomainAttributes())
948       Объявляет — TPCGValueRange<int64> MetadataEntryRange = OutPointData->GetMetadataEntryValueRange(/*bAllocate=*/true);
949       Объявляет — TArray<PCGMetadataEntryKey*> ParentEntryKeys;
950       Вызывает ParentEntryKeys.Reserve(NumElements)
952       Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
954         Объявляет — PCGMetadataEntryKey& EntryKey = MetadataEntryRange[ElementIndex];
955         Записывает в EntryKey значение PCGInvalidEntryKey
956         Вызывает ParentEntryKeys.Add(&EntryKey)
959       Вызывает Metadata->AddEntriesInPlace(ParentEntryKeys)
961     Иначе
961       Если (OutPointData->IsA<UPCGPointData>())
964         Объявляет — TPCGValueRange<int64> MetadataEntryRange = OutPointData->GetMetadataEntryValueRange(/*bAllocate=*/true);
965         Вызывает ParallelFor(NumElements, [&MetadataEntryRange](int32 ElementIndex) { MetadataEntryRange[ElementIndex] = -1; })
970       Иначе
972         Вызывает OutPointData->SetMetadataEntry(-1)
976     Объявляет — FPCGTaggedData& OutTaggedData = OutData.Emplace_GetRef();
977     Записывает в OutTaggedData.Data значение OutPointData
978     Записывает в OutTaggedData.Pin значение InPin
980     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : AttributeDescs)
982       Если (AttributeDesc.GetAttributeId() >= PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS)
984         Записывает в MetadataAttributes[AttributeDesc.GetAttributeId()] значение CreateAttributeFromAttributeDesc(Metadata, AttributeDesc)
989     Если (NumElements == 0)
991       Переходит к следующей итерации — continue;
994     Объявляет — FTransform DefaultTransform = FTransform::Identity;
995     Объявляет — bool bTransformIsAllocated = false;
998     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : AttributeDescs)
1000       Объявляет — const uint32 AttributeId = AttributeDesc.GetAttributeId();
1001       Объявляет — const uint32 AttributeStrideUints = PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(AttributeDesc.GetAttributeKey().GetType()) >> 2;
1002       Объявляет — const uint32 AddressUints = GetElementDataStartAddressUints(DataAsUint, DataIndex, AttributeId);
1004       Если (AttributeId < PCGDataCollectionPackingConstants::NUM_RESERVED_ATTRS)
1006         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnpackPointProperty)
1008         Объявляет — const bool bAllocated = DataDesc.IsAttributeAllocated(AttributeDesc);
1011         Выбор ветви — switch (AttributeId)
1013           Ветка PCGDataCollectionPackingConstants::POINT_POSITION_ATTRIBUTE_ID
1015             Записывает в bTransformIsAllocated значение bAllocated
1017             Если (bAllocated)
1019               Объявляет — TPCGValueRange<FTransform> TransformRange = OutPointData->GetTransformValueRange(/*bAllocate=*/true);
1020               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &TransformRange](int32 ElementIndex) { const FVector Location = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]); TransformRange[ElementIndex].SetLocation(Location); })
1030             Иначе
1032               Объявляет — const FVector Location = FVector( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 2]);
1037               Вызывает DefaultTransform.SetLocation(Location)
1040             Выходит из ближайшего цикла или switch — break;
1042           Ветка PCGDataCollectionPackingConstants::POINT_ROTATION_ATTRIBUTE_ID
1044             Если (bAllocated)
1046               Объявляет — TPCGValueRange<FTransform> TransformRange = OutPointData->GetTransformValueRange(/*bAllocate=*/true);
1047               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &TransformRange](int32 ElementIndex) { const FQuat Rotation = FQuat( DataAsFloat[AddressUints + ElementIndex * 4 + 0], DataAsFloat[AddressUints + ElementIndex * 4 + 1], DataAsFloat[AddressUints + ElementIndex * 4 + 2], DataAsFloat[AddressUints + ElementIndex * 4 + 3]); // Normalize here with default tolerance (zero quat will return identity). TransformRange[ElementIndex].SetRotation(Rotation.GetNormalized()); })
1059             Иначе
1061               Объявляет — const FQuat Rotation = FQuat( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 2], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 3]);
1067               Вызывает DefaultTransform.SetRotation(Rotation)
1069             Выходит из ближайшего цикла или switch — break;
1071           Ветка PCGDataCollectionPackingConstants::POINT_SCALE_ATTRIBUTE_ID
1073             Если (bAllocated)
1075               Объявляет — TPCGValueRange<FTransform> TransformRange = OutPointData->GetTransformValueRange(/*bAllocate=*/true);
1076               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &TransformRange](int32 ElementIndex) { const FVector Scale = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]); TransformRange[ElementIndex].SetScale3D(Scale); })
1086             Иначе
1088               Объявляет — const FVector Scale = FVector( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 2]);
1093               Вызывает DefaultTransform.SetScale3D(Scale)
1095             Выходит из ближайшего цикла или switch — break;
1097           Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MIN_ATTRIBUTE_ID
1099             Если (bAllocated)
1101               Объявляет — TPCGValueRange<FVector> BoundsMinRange = OutPointData->GetBoundsMinValueRange(/*bAllocate=*/true);
1102               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &BoundsMinRange](int32 ElementIndex) { const FVector BoundsMin = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]); BoundsMinRange[ElementIndex] = BoundsMin; })
1112             Иначе
1114               Объявляет — const FVector BoundsMin = FVector( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 2]);
1119               Вызывает OutPointData->SetBoundsMin(BoundsMin)
1121             Выходит из ближайшего цикла или switch — break;
1123           Ветка PCGDataCollectionPackingConstants::POINT_BOUNDS_MAX_ATTRIBUTE_ID
1125             Если (bAllocated)
1127               Объявляет — TPCGValueRange<FVector> BoundsMaxRange = OutPointData->GetBoundsMaxValueRange(/*bAllocate=*/true);
1128               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &BoundsMaxRange](int32 ElementIndex) { const FVector BoundsMax = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]); BoundsMaxRange[ElementIndex] = BoundsMax; })
1138             Иначе
1140               Объявляет — const FVector BoundsMax = FVector( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 3 + 2]);
1145               Вызывает OutPointData->SetBoundsMax(BoundsMax)
1147             Выходит из ближайшего цикла или switch — break;
1149           Ветка PCGDataCollectionPackingConstants::POINT_COLOR_ATTRIBUTE_ID
1151             Если (bAllocated)
1153               Объявляет — TPCGValueRange<FVector4> ColorRange = OutPointData->GetColorValueRange(/*bAllocate=*/true);
1154               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &ColorRange](int32 ElementIndex) { const FVector4 Color = FVector4( DataAsFloat[AddressUints + ElementIndex * 4 + 0], DataAsFloat[AddressUints + ElementIndex * 4 + 1], DataAsFloat[AddressUints + ElementIndex * 4 + 2], DataAsFloat[AddressUints + ElementIndex * 4 + 3]); ColorRange[ElementIndex] = Color; })
1165             Иначе
1167               Объявляет — const FVector4 Color = FVector4( DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 0], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 1], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 2], DataAsFloat[AddressUints + /*ElementIndex=*/0 * 4 + 3]);
1173               Вызывает OutPointData->SetColor(Color)
1175             Выходит из ближайшего цикла или switch — break;
1177           Ветка PCGDataCollectionPackingConstants::POINT_DENSITY_ATTRIBUTE_ID
1179             Если (bAllocated)
1181               Объявляет — TPCGValueRange<float> DensityRange = OutPointData->GetDensityValueRange(/*bAllocate=*/true);
1182               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &DensityRange](int32 ElementIndex) { DensityRange[ElementIndex] = DataAsFloat[AddressUints + ElementIndex]; })
1187             Иначе
1189               Вызывает OutPointData->SetDensity(DataAsFloat[AddressUints])
1191             Выходит из ближайшего цикла или switch — break;
1193           Ветка PCGDataCollectionPackingConstants::POINT_SEED_ATTRIBUTE_ID
1195             Если (bAllocated)
1197               Объявляет — TPCGValueRange<int32> SeedRange = OutPointData->GetSeedValueRange(/*bAllocate=*/true);
1198               Вызывает ParallelFor(NumElements, [DataAsInt, AddressUints, &SeedRange](int32 ElementIndex) { SeedRange[ElementIndex] = DataAsInt[AddressUints + ElementIndex]; })
1203             Иначе
1205               Вызывает OutPointData->SetSeed(DataAsInt[AddressUints])
1207             Выходит из ближайшего цикла или switch — break;
1209           Ветка PCGDataCollectionPackingConstants::POINT_STEEPNESS_ATTRIBUTE_ID
1211             Если (bAllocated)
1213               Объявляет — TPCGValueRange<float> SteepnessRange = OutPointData->GetSteepnessValueRange(/*bAllocate=*/true);
1214               Вызывает ParallelFor(NumElements, [DataAsFloat, AddressUints, &SteepnessRange](int32 ElementIndex) { SteepnessRange[ElementIndex] = DataAsFloat[AddressUints + ElementIndex]; })
1219             Иначе
1221               Вызывает OutPointData->SetSteepness(DataAsFloat[AddressUints])
1223             Выходит из ближайшего цикла или switch — break;
1225           Ветка default
1226             Вызывает checkNoEntry()
1227             Выходит из ближайшего цикла или switch — break;
1230       Иначе
1232         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnpackAttribute)
1234         Если (FPCGMetadataAttributeBase* AttributeBase = MetadataAttributes[AttributeDesc.GetAttributeId()])
1236           Вызывает ensure(UnpackAttributeHelper(InContext, InPackedData.GetData(), AttributeDesc, InStringTable, AddressUints, DataDesc.GetElementCountForAttribute(AttributeDesc).X, OutPointData))
1241     Если (!bTransformIsAllocated)
1243       Вызывает OutPointData->SetTransform(DefaultTransform)
1247     Объявляет — auto ProcessRangeFunc = [OutPointData](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; const FConstPCGPointValueRanges InRanges(OutPointData); FPCGPointValueRanges OutRanges(OutPointData, /*bAllocate=*/false); for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { if (InRanges.DensityRange[ReadIndex] == PCGDataCollectionPackingConstants::INVALID_DENSITY) { continue; } const int32 WriteIndex = StartWriteIndex + NumWritten; OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex); ++NumWritten; } return NumWritten; };
1269     Объявляет — auto MoveDataRangeFunc = [OutPointData](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { OutPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
1274     Объявляет — auto FinishedFunc = [OutPointData](int32 NumWritten) { OutPointData->SetNumPoints(NumWritten); };
1280     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DiscardInvalidPoints)
1281     Объявляет — FPCGAsyncState* AsyncState = InContext ? &InContext->AsyncState : nullptr;
1282     Вызывает FPCGAsync::AsyncProcessingRangeEx( AsyncState, OutPointData->GetNumPoints(), []{}, ProcessRangeFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false)
1292   Иначе
1292     Если (TypeId == PCGDataCollectionPackingConstants::PARAM_DATA_TYPE_ID)
1294       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnpackParamDataItem)
1296       Объявляет — UPCGParamData* OutParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
1297       Объявляет — UPCGMetadata* Metadata = OutParamData->MutableMetadata();
1300       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeOutput)
1302       Объявляет — TArray<TTuple</*EntryKey=*/int64, /*ParentEntryKey=*/int64>> AllMetadataEntries;
1303       Вызывает AllMetadataEntries.SetNumUninitialized(NumElements)
1305       Вызывает ParallelFor(NumElements, [&](int32 ElementIndex) { //LLM_SCOPE_BYTAG(PCG); // AddEntryPlaceholder() does not seem to allocate but consider chunking this loop and enabling this LLM tag if this changes. AllMetadataEntries[ElementIndex] = MakeTuple(Metadata->AddEntryPlaceholder(), PCGInvalidEntryKey); })
1311       Вызывает Metadata->AddDelayedEntries(AllMetadataEntries)
1314       Объявляет — FPCGTaggedData& OutTaggedData = OutData.Emplace_GetRef();
1315       Записывает в OutTaggedData.Data значение OutParamData
1316       Записывает в OutTaggedData.Pin значение InPin
1318       Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : AttributeDescs)
1320         Записывает в MetadataAttributes[AttributeDesc.GetAttributeId()] значение CreateAttributeFromAttributeDesc(Metadata, AttributeDesc)
1324       Если (NumElements == 0)
1326         Переходит к следующей итерации — continue;
1330       Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : AttributeDescs)
1332         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnpackAttribute)
1334         Если (FPCGMetadataAttributeBase* AttributeBase = MetadataAttributes[AttributeDesc.GetAttributeId()])
1336           Объявляет — const uint32 AddressUints = GetElementDataStartAddressUints(DataAsUint, DataIndex, AttributeDesc.GetAttributeId());
1337           Вызывает ensure(UnpackAttributeHelper(InContext, InPackedData.GetData(), AttributeDesc, InStringTable, AddressUints, NumElements, OutParamData))
1341     Иначе
1344 Возвращает EPCGUnpackDataCollectionResult::Success
```

<a id="sym-564078"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580102

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 966 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580102(int32 ElementIndex)
```

Лямбда AST · строки 966–968

```
965 Захват лямбды — [&MetadataEntryRange]
967 Записывает в MetadataEntryRange[ElementIndex] значение -1
```

<a id="sym-564079"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580202

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1021 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580202(int32 ElementIndex)
```

Лямбда AST · строки 1021–1028

```
1020 Захват лямбды — [DataAsFloat, AddressUints, &TransformRange]
1022 Объявляет — const FVector Location = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]);
1027 Вызывает TransformRange[ElementIndex].SetLocation(Location)
```

<a id="sym-564080"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580302

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1048 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580302(int32 ElementIndex)
```

Лямбда AST · строки 1048–1057

```
1047 Захват лямбды — [DataAsFloat, AddressUints, &TransformRange]
1049 Объявляет — const FQuat Rotation = FQuat( DataAsFloat[AddressUints + ElementIndex * 4 + 0], DataAsFloat[AddressUints + ElementIndex * 4 + 1], DataAsFloat[AddressUints + ElementIndex * 4 + 2], DataAsFloat[AddressUints + ElementIndex * 4 + 3]);
1056 Вызывает TransformRange[ElementIndex].SetRotation(Rotation.GetNormalized())
```

<a id="sym-564081"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580402

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1077 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580402(int32 ElementIndex)
```

Лямбда AST · строки 1077–1084

```
1076 Захват лямбды — [DataAsFloat, AddressUints, &TransformRange]
1078 Объявляет — const FVector Scale = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]);
1083 Вызывает TransformRange[ElementIndex].SetScale3D(Scale)
```

<a id="sym-564082"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580502

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1103 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580502(int32 ElementIndex)
```

Лямбда AST · строки 1103–1110

```
1102 Захват лямбды — [DataAsFloat, AddressUints, &BoundsMinRange]
1104 Объявляет — const FVector BoundsMin = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]);
1109 Записывает в BoundsMinRange[ElementIndex] значение BoundsMin
```

<a id="sym-564083"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580602

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1129 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580602(int32 ElementIndex)
```

Лямбда AST · строки 1129–1136

```
1128 Захват лямбды — [DataAsFloat, AddressUints, &BoundsMaxRange]
1130 Объявляет — const FVector BoundsMax = FVector( DataAsFloat[AddressUints + ElementIndex * 3 + 0], DataAsFloat[AddressUints + ElementIndex * 3 + 1], DataAsFloat[AddressUints + ElementIndex * 3 + 2]);
1135 Записывает в BoundsMaxRange[ElementIndex] значение BoundsMax
```

<a id="sym-564084"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580702

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1155 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580702(int32 ElementIndex)
```

Лямбда AST · строки 1155–1163

```
1154 Захват лямбды — [DataAsFloat, AddressUints, &ColorRange]
1156 Объявляет — const FVector4 Color = FVector4( DataAsFloat[AddressUints + ElementIndex * 4 + 0], DataAsFloat[AddressUints + ElementIndex * 4 + 1], DataAsFloat[AddressUints + ElementIndex * 4 + 2], DataAsFloat[AddressUints + ElementIndex * 4 + 3]);
1162 Записывает в ColorRange[ElementIndex] значение Color
```

<a id="sym-564085"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580802

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1183 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580802(int32 ElementIndex)
```

Лямбда AST · строки 1183–1185

```
1182 Захват лямбды — [DataAsFloat, AddressUints, &DensityRange]
1184 Записывает в DensityRange[ElementIndex] значение DataAsFloat[AddressUints + ElementIndex]
```

<a id="sym-564086"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580902

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1199 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580902(int32 ElementIndex)
```

Лямбда AST · строки 1199–1201

```
1198 Захват лямбды — [DataAsInt, AddressUints, &SeedRange]
1200 Записывает в SeedRange[ElementIndex] значение DataAsInt[AddressUints + ElementIndex]
```

<a id="sym-564087"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580a02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1215 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580a02(int32 ElementIndex)
```

Лямбда AST · строки 1215–1217

```
1214 Захват лямбды — [DataAsFloat, AddressUints, &SteepnessRange]
1216 Записывает в SteepnessRange[ElementIndex] значение DataAsFloat[AddressUints + ElementIndex]
```

<a id="sym-564088"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580b02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1248 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580b02(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 1248–1267

```
1247 Захват лямбды — [OutPointData]
1249 Объявляет — int32 NumWritten = 0;
1251 Объявляет — const FConstPCGPointValueRanges InRanges(OutPointData);
1252 Объявляет — FPCGPointValueRanges OutRanges(OutPointData, /*bAllocate=*/false);
1254 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
1256   Если (InRanges.DensityRange[ReadIndex] == PCGDataCollectionPackingConstants::INVALID_DENSITY)
1258     Переходит к следующей итерации — continue;
1261   Объявляет — const int32 WriteIndex = StartWriteIndex + NumWritten;
1262   Вызывает OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex)
1263   Операция — ++NumWritten
1266 Возвращает NumWritten
```

<a id="sym-564089"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580c02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1270 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580c02(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 1270–1272

```
1269 Захват лямбды — [OutPointData]
1271 Вызывает OutPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-564090"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580d02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1275 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580d02(int32 NumWritten)
```

Лямбда AST · строки 1275–1277

```
1274 Захват лямбды — [OutPointData]
1276 Вызывает OutPointData->SetNumPoints(NumWritten)
```

<a id="sym-564091"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580e02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1285 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580e02
```

Лямбда AST · строки 1285–1285

```
1285 Захват лямбды — []
1285 Пустое тело функции.
```

<a id="sym-564092"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580f02

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.cpp, строка 1306 · function

```
PCGDataCollectionPackingHelpers::UnpackDataCollection::__anon7dcd19580f02(int32 ElementIndex)
```

Лямбда AST · строки 1306–1309

```
1305 Захват лямбды — [&]
1308 Записывает в AllMetadataEntries[ElementIndex] значение MakeTuple(Metadata->AddEntryPlaceholder(), PCGInvalidEntryKey)
```

<a id="sym-564093"></a>

## PCGDataCollectionPackingHelpers::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 57 · prototype

```
uint64 PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(const FPCGDataDesc & InDataDesc)
```

[Разбор связанной реализации](symbols-0565.md#sym-564072)

Комментарий исходника

```
Computes the size (in bytes) of the data description after packing.
```

<a id="sym-564094"></a>

## PCGDataCollectionPackingHelpers::ComputePackedHeaderSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 60 · prototype

```
uint32 PCGDataCollectionPackingHelpers::ComputePackedHeaderSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

[Разбор связанной реализации](symbols-0565.md#sym-564073)

Комментарий исходника

```
Computes the size (in bytes) of the header portion of the packed data collection buffer.
```

<a id="sym-564095"></a>

## PCGDataCollectionPackingHelpers::ComputePackedSizeBytes

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 63 · prototype

```
uint64 PCGDataCollectionPackingHelpers::ComputePackedSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

[Разбор связанной реализации](symbols-0565.md#sym-564074)

Комментарий исходника

```
Computes the size (in bytes) of the data collection after packing.
```

<a id="sym-564096"></a>

## PCGDataCollectionPackingHelpers::WriteHeader

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 65 · prototype

```
void PCGDataCollectionPackingHelpers::WriteHeader(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,TArray<uint32> & OutPackedDataCollectionHeader)
```

[Разбор связанной реализации](symbols-0565.md#sym-564075)

<a id="sym-564097"></a>

## PCGDataCollectionPackingHelpers::PackDataCollection

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 68 · prototype

```
void PCGDataCollectionPackingHelpers::PackDataCollection(const FPCGDataCollection & InDataCollection,TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,FName InPin,const UPCGDataBinding * InDataBinding,TArray<uint32> & OutPackedDataCollection)
```

[Разбор связанной реализации](symbols-0565.md#sym-564076)

Комментарий исходника

```
Pack a data collection into the GPU data format. DataDescs defines which attributes are packed.
```

<a id="sym-564098"></a>

## PCGDataCollectionPackingHelpers::UnpackDataCollection

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGDataCollectionPacking.h, строка 71 · prototype

```
EPCGUnpackDataCollectionResult PCGDataCollectionPackingHelpers::UnpackDataCollection(FPCGContext * InContext,TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc,const TArray<uint8> & InPackedData,FName InPin,const TArray<FString> & InStringTable,FPCGDataCollection & OutDataCollection)
```

[Разбор связанной реализации](symbols-0565.md#sym-564077)

Комментарий исходника

```
Unpack a buffer of 8-bit uints to a data collection.
```

<a id="sym-564099"></a>

## PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGMeshSpawnerPacking.cpp, строка 13 · function

```
void PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking(FPCGContext * InContext,const UPCGSettings * InSettings,TConstArrayView<FPCGAttributePropertyInputSelector> InAttributeSelectors,const TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDescription,uint32 & OutCustomFloatCount,TArray<FUint32Vector4> & OutAttributeIdOffsetStrides)
```

AST · строки 13–56

```
21 Вызывает check(InDataCollectionDescription)
23 Объявляет — uint32 OffsetFloats = 0;
25 Перебор — for (const FPCGAttributePropertyInputSelector& AttributeSelector : InAttributeSelectors)
27   Объявляет — const FName AttributeName = AttributeSelector.GetAttributeName();
31   Объявляет — FPCGKernelAttributeDesc AttributeDesc;
32   Объявляет — bool bConflictingTypesInData = false;
33   Объявляет — bool bPresentOnAllData = false;
34   Вызывает InDataCollectionDescription->GetAttributeDesc(AttributeName, AttributeDesc, bConflictingTypesInData, bPresentOnAllData)
36   Если (bConflictingTypesInData)
39     Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, InSettings, FText::Format(LOCTEXT("AttributePackingTypeConflict", "Attribute '{0}' encountered with multiple different types in input data, custom float packing failed."), FText::FromName(AttributeName)))
42     Вызывает OutAttributeIdOffsetStrides.Empty()
43     Записывает в OutCustomFloatCount значение 0
45     Завершает вызов без значения
48   Объявляет — const uint32 StrideFloats = PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(AttributeDesc.GetAttributeKey().GetType()) / sizeof(float);
50   Вызывает OutAttributeIdOffsetStrides.Emplace(static_cast<uint32>(AttributeDesc.GetAttributeId()), OffsetFloats, StrideFloats, /*Unused*/0)
52   Обновляет OffsetFloats операцией += с StrideFloats
55 Записывает в OutCustomFloatCount значение OffsetFloats
```

<a id="sym-564100"></a>

## PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking

Plugins/PCG/Source/PCG/Private/Compute/Packing/PCGMeshSpawnerPacking.h, строка 15 · prototype

```
void PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking(FPCGContext * InContext,const UPCGSettings * InSettings,TConstArrayView<FPCGAttributePropertyInputSelector> InAttributeSelectors,const TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDescription,uint32 & OutCustomFloatCount,TArray<FUint32Vector4> & OutAttributeIdOffsetStrides)
```

[Разбор связанной реализации](symbols-0565.md#sym-564099)

Комментарий исходника

```
Compute how attributes can be packed to custom floats.
```

<a id="sym-564101"></a>

## IPCGRuntimePrimitiveFactory::GetNumInstances

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.cpp, строка 5 · function

```
int32 IPCGRuntimePrimitiveFactory::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

AST с фрагментами · строки 5–11

```
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetNumInstances(InPrimitiveIndex);
10 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-564102"></a>

## IPCGRuntimePrimitiveFactory::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.cpp, строка 13 · function

```
bool IPCGRuntimePrimitiveFactory::IsAnyRenderStateDirty() const
```

AST · строки 13–17

```
15 Вызывает ensureMsgf(false, TEXT("IsAnyRenderStateDirty() should be overridden by classes implementing the IPCGRuntimePrimitiveFactory interface."))
16 Возвращает false
```

<a id="sym-564103"></a>

## FPCGPrimitiveFactoryISKMC::GetSceneProxy

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 16 · function

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryISKMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

AST · строки 16–26

```
18 Если (ensure(Components.IsValidIndex(InPrimitiveIndex)))
20   Возвращает Components[InPrimitiveIndex].IsValid() ? Components[InPrimitiveIndex]->GetSceneProxy() : nullptr
22 Иначе
24   Возвращает nullptr
```

<a id="sym-564104"></a>

## FPCGPrimitiveFactoryISKMC::GetNumInstances

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 28 · function

```
int32 FPCGPrimitiveFactoryISKMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

AST · строки 28–31

```
30 Возвращает NumInstances.IsValidIndex(InPrimitiveIndex) ? NumInstances[InPrimitiveIndex] : 0
```

<a id="sym-564105"></a>

## FPCGPrimitiveFactoryISKMC::GetNumInstancesTotal

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 33 · function

```
int32 FPCGPrimitiveFactoryISKMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

AST · строки 33–36

```
35 Возвращает NumInstances.IsValidIndex(InPrimitiveIndex) ? NumInstances[InPrimitiveIndex] : 0
```

<a id="sym-564106"></a>

## FPCGPrimitiveFactoryISKMC::IsRenderStateCreated

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 38 · function

```
bool FPCGPrimitiveFactoryISKMC::IsRenderStateCreated() const
```

AST · строки 38–50

```
40 Цикл — for (int32 Index = 0; Index < GetNumPrimitives(); ++Index)
42   Объявляет — FPrimitiveSceneProxy* SceneProxy = GetSceneProxy(Index);
43   Если (!SceneProxy || !SceneProxy->GetPrimitiveSceneInfo() || SceneProxy->GetPrimitiveSceneInfo()->GetInstanceSceneDataOffset() == -1)
45     Возвращает false
49 Возвращает true
```

<a id="sym-564107"></a>

## FPCGPrimitiveFactoryISKMC::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 52 · function

```
bool FPCGPrimitiveFactoryISKMC::IsAnyRenderStateDirty() const
```

AST · строки 52–64

```
54 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& WeakComp : Components)
56   Объявляет — const UPrimitiveComponent* Comp = WeakComp.Get();
57   Если (Comp && Comp->IsRenderStateDirty())
59     Возвращает true
63 Возвращает false
```

<a id="sym-564108"></a>

## FPCGPrimitiveFactoryISKMC::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 66 · function

```
void FPCGPrimitiveFactoryISKMC::Initialize(FParameters && InParameters)
```

AST · строки 66–70

```
68 Записывает в Descriptors значение InParameters.Descriptors
69 Записывает в TargetActor значение InParameters.TargetActor
```

<a id="sym-564109"></a>

## FPCGPrimitiveFactoryISKMC::Create

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 72 · function

```
bool FPCGPrimitiveFactoryISKMC::Create(FPCGContext * InContext)
```

AST · строки 72–115

```
74 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
75 Вызывает check(SourceComponent)
77 Объявляет — FPCGSkinnedMeshComponentBuilderParams Params;
78 Записывает в Params.NumCustomDataFloats значение 0
81 Если (USceneComponent* SceneComponent = TargetActor->GetRootComponent())
83   Записывает в Params.Descriptor.Mobility значение SceneComponent->Mobility
86 Объявляет — const int32 NumToCreate = FMath::Min(Descriptors.Num(), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER);
88 Объявляет — bool bAnyCreated = false;
90 Цикл с условием — while (NumPrimitivesProcessed < NumToCreate)
92   Объявляет — const FPCGSoftSkinnedMeshComponentDescriptor& Desc = Descriptors[NumPrimitivesProcessed];
94   Записывает в Params.Descriptor значение Desc
97   Объявляет — UPCGManagedISKMComponent* ManagedComponent = UPCGActorHelpers::GetOrCreateManagedABMC(TargetActor, SourceComponent, Params, InContext);
99   Если (ManagedComponent)
101     Вызывает Components.Add(ManagedComponent->GetComponent())
102     Вызывает NumInstances.Add(Desc.NumInstancesGPUOnly)
103     Вызывает MeshBounds.Add(Desc.SkinnedAsset->GetBounds().GetBox())
106   Операция — ++NumPrimitivesProcessed
108   Если (NumPrimitivesProcessed < NumToCreate && InContext->AsyncState.ShouldStop())
110     Возвращает false
114 Возвращает NumPrimitivesProcessed == NumToCreate
```

<a id="sym-564110"></a>

## FPCGPrimitiveFactoryISKMC::GetMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.cpp, строка 117 · function

```
FBox FPCGPrimitiveFactoryISKMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

AST · строки 117–120

```
119 Возвращает ensure(MeshBounds.IsValidIndex(InPrimitiveIndex)) ? MeshBounds[InPrimitiveIndex] : FBox()
```

<a id="sym-564111"></a>

## FPCGPrimitiveFactoryISKMC::GetNumPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 19 · function

```
int32 FPCGPrimitiveFactoryISKMC::GetNumPrimitives() const
```

Возвращает результат Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает Components.Num()
```

<a id="sym-564112"></a>

## FPCGPrimitiveFactoryISKMC::GetSceneProxy

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 20 · prototype

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryISKMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564103)

<a id="sym-564113"></a>

## FPCGPrimitiveFactoryISKMC::IsPrimitiveValid

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 21 · function

```
bool FPCGPrimitiveFactoryISKMC::IsPrimitiveValid(int32 InPrimitiveIndex) const
```

AST · строки 21–21

```
21 Возвращает Components.IsValidIndex(InPrimitiveIndex) && Components[InPrimitiveIndex].IsValid()
```

<a id="sym-564114"></a>

## FPCGPrimitiveFactoryISKMC::GetNumInstances

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 22 · prototype

```
int32 FPCGPrimitiveFactoryISKMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564104)

<a id="sym-564115"></a>

## FPCGPrimitiveFactoryISKMC::GetNumInstancesTotal

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 23 · prototype

```
int32 FPCGPrimitiveFactoryISKMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564105)

<a id="sym-564116"></a>

## FPCGPrimitiveFactoryISKMC::IsRenderStateCreated

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 24 · prototype

```
bool FPCGPrimitiveFactoryISKMC::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564106)

<a id="sym-564117"></a>

## FPCGPrimitiveFactoryISKMC::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 25 · prototype

```
bool FPCGPrimitiveFactoryISKMC::IsAnyRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564107)

<a id="sym-564118"></a>

## FPCGPrimitiveFactoryISKMC::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 34 · prototype

```
void FPCGPrimitiveFactoryISKMC::Initialize(FParameters && InParameters)
```

[Разбор связанной реализации](symbols-0565.md#sym-564108)

<a id="sym-564119"></a>

## FPCGPrimitiveFactoryISKMC::Create

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 35 · prototype

```
bool FPCGPrimitiveFactoryISKMC::Create(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0565.md#sym-564109)

<a id="sym-564120"></a>

## FPCGPrimitiveFactoryISKMC::GetMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISKMC.h, строка 36 · prototype

```
FBox FPCGPrimitiveFactoryISKMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564110)

<a id="sym-564121"></a>

## PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.cpp, строка 9 · function

```
TSharedPtr<IPCGPrimitiveFactoryISMBase> PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory()
```

AST · строки 9–12

```
11 Возвращает FastGeoPrimitiveFactoryGetter ? FastGeoPrimitiveFactoryGetter() : nullptr
```

<a id="sym-564122"></a>

## PCGPrimitiveFactoryHelpers::Private::SetupFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.cpp, строка 16 · function

```
void PCGPrimitiveFactoryHelpers::Private::SetupFastGeoPrimitiveFactory(TFunction<TSharedPtr<IPCGPrimitiveFactoryISMBase> ()> && Getter)
```

AST · строки 16–20

```
18 Вызывает ensure(!FastGeoPrimitiveFactoryGetter)
19 Записывает в FastGeoPrimitiveFactoryGetter значение MoveTemp(Getter)
```

<a id="sym-564123"></a>

## PCGPrimitiveFactoryHelpers::Private::ResetFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.cpp, строка 22 · function

```
void PCGPrimitiveFactoryHelpers::Private::ResetFastGeoPrimitiveFactory()
```

AST · строки 22–26

```
24 Вызывает ensure(FastGeoPrimitiveFactoryGetter)
25 Вызывает FastGeoPrimitiveFactoryGetter.Reset()
```

<a id="sym-564124"></a>

## IPCGPrimitiveFactoryISMBase::PopulateHashes

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.cpp, строка 30 · function

```
void IPCGPrimitiveFactoryISMBase::PopulateHashes(const FPCGPrimitiveInfo & InPrimitiveInfo,const FBox & InExecutionBounds,TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> & OutHashes,FBox & OutBounds) const
```

AST · строки 30–74

```
32 Если (InPrimitiveInfo.InstanceRanges.IsEmpty() || InPrimitiveInfo.CullingCellExtent == 0.0)
34   Завершает вызов без значения
37 Вызывает OutHashes.Reserve(InPrimitiveInfo.InstanceRanges.Num())
41 Объявляет — const int32 Level = RenderingSpatialHash::CalcLevel(InPrimitiveInfo.CullingCellExtent - 1.0f);
42 Объявляет — RenderingSpatialHash::FLocation64 BaseLocation = RenderingSpatialHash::ToCellLoc(Level, InExecutionBounds.Min);
44 Цикл — for (int32 Index = 0; Index < InPrimitiveInfo.InstanceRanges.Num(); ++Index)
46   Объявляет — const int32 NumInstances = InPrimitiveInfo.InstanceRanges[Index].GetNumInstances();
47   Если (NumInstances > 0)
49     Объявляет — FInstanceSceneDataBuffers::FCompressedSpatialHashItem& Hash = OutHashes.Emplace_GetRef();
50     Записывает в Hash.NumInstances значение NumInstances
51     Записывает в Hash.Location значение BaseLocation
53     Объявляет — const uint32 SubdivIndex = InPrimitiveInfo.InstanceRanges[Index].GetCellID();
54     Вызывает check(InPrimitiveInfo.NumCullingCells.X > 0 && InPrimitiveInfo.NumCullingCells.Y > 0 && InPrimitiveInfo.NumCullingCells.Z > 0)
55     Обновляет Hash.Location.Coord.X операцией += с SubdivIndex % InPrimitiveInfo.NumCullingCells.X
56     Обновляет Hash.Location.Coord.Y операцией += с (SubdivIndex / InPrimitiveInfo.NumCullingCells.X) % InPrimitiveInfo.NumCullingCells.Y
57     Обновляет Hash.Location.Coord.Z операцией += с SubdivIndex / (InPrimitiveInfo.NumCullingCells.X * InPrimitiveInfo.NumCullingCells.Y)
59     Объявляет — const FVector3d CellBottomCorner = RenderingSpatialHash::CalcWorldPosition(Hash.Location);
60     Обновляет OutBounds операцией += с FBox(CellBottomCorner, CellBottomCorner + FVector3d(InPrimitiveInfo.CullingCellExtent))
62     Если (InPrimitiveInfo.CullingCellWorldBounds.IsValidIndex(Index))
64       Объявляет — const FBox& WorldBounds = InPrimitiveInfo.CullingCellWorldBounds[Index];
65       Если (WorldBounds.IsValid)
68         Объявляет — const FVector3d CellCenter = RenderingSpatialHash::CalcWorldCellCenter(Hash.Location);
69         Записывает в Hash.ExplicitBounds значение FRenderBounds(FBox(WorldBounds.Min - CellCenter, WorldBounds.Max - CellCenter))
```

<a id="sym-564125"></a>

## FPCGPrimitiveFactoryPISMC::GetSceneProxy

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 15 · function

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryPISMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

AST · строки 15–25

```
17 Если (ensure(Components.IsValidIndex(InPrimitiveIndex)))
19   Возвращает Components[InPrimitiveIndex].IsValid() ? Components[InPrimitiveIndex]->GetSceneProxy() : nullptr
21 Иначе
23   Возвращает nullptr
```

<a id="sym-564126"></a>

## FPCGPrimitiveFactoryPISMC::GetNumInstances

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 27 · function

```
int32 FPCGPrimitiveFactoryPISMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

AST · строки 27–41

```
29 Если (ensure(PrimitiveInfos.IsValidIndex(InPrimitiveIndex)))
31   Перебор — for (const FPCGInstanceRange& InstanceRange : PrimitiveInfos[InPrimitiveIndex].InstanceRanges)
33     Если (InstanceRange.GetCellID() == InCellID)
35       Возвращает InstanceRange.GetNumInstances()
40 Возвращает 0
```

<a id="sym-564127"></a>

## FPCGPrimitiveFactoryPISMC::GetNumInstancesTotal

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 43 · function

```
int32 FPCGPrimitiveFactoryPISMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

AST · строки 43–56

```
45 Объявляет — int32 NumInstances = 0;
47 Если (ensure(PrimitiveInfos.IsValidIndex(InPrimitiveIndex)))
49   Перебор — for (const FPCGInstanceRange& PrimitiveInfo : PrimitiveInfos[InPrimitiveIndex].InstanceRanges)
51     Обновляет NumInstances операцией += с PrimitiveInfo.GetNumInstances()
55 Возвращает NumInstances
```

<a id="sym-564128"></a>

## FPCGPrimitiveFactoryPISMC::IsRenderStateCreated

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 58 · function

```
bool FPCGPrimitiveFactoryPISMC::IsRenderStateCreated() const
```

AST · строки 58–70

```
60 Цикл — for (int32 Index = 0; Index < GetNumPrimitives(); ++Index)
62   Объявляет — FPrimitiveSceneProxy* SceneProxy = GetSceneProxy(Index);
63   Если (!SceneProxy || !SceneProxy->GetPrimitiveSceneInfo() || SceneProxy->GetPrimitiveSceneInfo()->GetInstanceSceneDataOffset() == -1)
65     Возвращает false
69 Возвращает true
```

<a id="sym-564129"></a>

## FPCGPrimitiveFactoryPISMC::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 72 · function

```
bool FPCGPrimitiveFactoryPISMC::IsAnyRenderStateDirty() const
```

AST · строки 72–84

```
74 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& WeakComp : Components)
76   Объявляет — const UPrimitiveComponent* Comp = WeakComp.Get();
77   Если (Comp && Comp->IsRenderStateDirty())
79     Возвращает true
83 Возвращает false
```

<a id="sym-564130"></a>

## FPCGPrimitiveFactoryPISMC::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 86 · function

```
void FPCGPrimitiveFactoryPISMC::Initialize(FParameters && InParameters)
```

AST · строки 86–91

```
88 Записывает в PrimitiveInfos значение MoveTemp(InParameters.PrimitiveInfos)
89 Записывает в CustomPrimitiveData значение MoveTemp(InParameters.CustomPrimitiveData)
90 Записывает в TargetActor значение InParameters.TargetActor
```

<a id="sym-564131"></a>

## FPCGPrimitiveFactoryPISMC::Create

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 93 · function

```
bool FPCGPrimitiveFactoryPISMC::Create(FPCGContext * InContext)
```

AST · строки 93–153

```
95 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
96 Если (!SourceComponent)
98   Если (InContext->ExecutionSource.IsValid())
100     Вызывает UE_LOGF(LogPCG, Error, "FPCGPrimitiveFactoryPISMC: This primitive factory currently requires a PCG component execution source.")
103   Возвращает true
106 Объявляет — const int32 NumToCreate = FMath::Min(PrimitiveInfos.Num(), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER);
108 Цикл с условием — while (NumPrimitivesProcessed < NumToCreate)
110   Объявляет — FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos[NumPrimitivesProcessed];
111   Объявляет — FPCGProceduralISMComponentDescriptor& Desc = PrimitiveInfo.Descriptor;
113   Объявляет — TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> Hashes;
114   Объявляет — FBox BoundsOfAllCells(EForceInit::ForceInit);
116   Вызывает PopulateHashes(PrimitiveInfo, SourceComponent->GetExecutionState().GetBounds(), Hashes, BoundsOfAllCells)
118   Если (BoundsOfAllCells.IsValid)
120     Записывает в Desc.WorldBounds значение Desc.WorldBounds.Overlap(BoundsOfAllCells)
123   Объявляет — const int32 PrimNumInstances = Desc.NumInstances;
124   Объявляет — FBox BoundingBox = Desc.StaticMesh.IsValid() ? Desc.StaticMesh->GetBoundingBox() : FBox{};
126   Объявляет — FPCGProceduralISMCBuilderParameters Params = { .Descriptor = MoveTemp(Desc), .CustomPrimitiveData = CustomPrimitiveData.GetViewForIndex(NumPrimitivesProcessed), .bAllowDescriptorChanges = false, };
133   Объявляет — UPCGManagedProceduralISMComponent* ManagedComponent = PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC(TargetActor, SourceComponent, /*InSettingsUID=*/0, MoveTemp(Params));
135   Если (ManagedComponent)
137     Объявляет — UPCGProceduralISMComponent* PISMC = ManagedComponent->GetComponent();
138     Вызывает PISMC->SetSpatialHashes(MoveTemp(Hashes))
140     Вызывает Components.Add(PISMC)
141     Вызывает MeshBounds.Add(MoveTemp(BoundingBox))
144   Операция — ++NumPrimitivesProcessed
146   Если (NumPrimitivesProcessed < NumToCreate && InContext->AsyncState.ShouldStop())
148     Возвращает false
152 Возвращает NumPrimitivesProcessed == NumToCreate
```

<a id="sym-564132"></a>

## FPCGPrimitiveFactoryPISMC::GetMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.cpp, строка 155 · function

```
FBox FPCGPrimitiveFactoryPISMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

AST · строки 155–158

```
157 Возвращает ensure(MeshBounds.IsValidIndex(InPrimitiveIndex)) ? MeshBounds[InPrimitiveIndex] : FBox()
```

<a id="sym-564133"></a>

## FPCGPrimitiveFactoryPISMC::GetNumPrimitives

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 18 · function

```
int32 FPCGPrimitiveFactoryPISMC::GetNumPrimitives() const
```

Возвращает результат Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает Components.Num()
```

<a id="sym-564134"></a>

## FPCGPrimitiveFactoryPISMC::GetSceneProxy

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 19 · prototype

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryPISMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564125)

<a id="sym-564135"></a>

## FPCGPrimitiveFactoryPISMC::IsPrimitiveValid

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 20 · function

```
bool FPCGPrimitiveFactoryPISMC::IsPrimitiveValid(int32 InPrimitiveIndex) const
```

AST · строки 20–20

```
20 Возвращает Components.IsValidIndex(InPrimitiveIndex) && Components[InPrimitiveIndex].IsValid()
```

<a id="sym-564136"></a>

## FPCGPrimitiveFactoryPISMC::GetNumInstances

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 21 · prototype

```
int32 FPCGPrimitiveFactoryPISMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564126)

<a id="sym-564137"></a>

## FPCGPrimitiveFactoryPISMC::GetNumInstancesTotal

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 22 · prototype

```
int32 FPCGPrimitiveFactoryPISMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564127)

<a id="sym-564138"></a>

## FPCGPrimitiveFactoryPISMC::IsRenderStateCreated

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 23 · prototype

```
bool FPCGPrimitiveFactoryPISMC::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564128)

<a id="sym-564139"></a>

## FPCGPrimitiveFactoryPISMC::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 24 · prototype

```
bool FPCGPrimitiveFactoryPISMC::IsAnyRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564129)

<a id="sym-564140"></a>

## FPCGPrimitiveFactoryPISMC::Initialize

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 28 · prototype

```
void FPCGPrimitiveFactoryPISMC::Initialize(FParameters && InParameters)
```

[Разбор связанной реализации](symbols-0565.md#sym-564130)

Комментарий исходника

```
~ Begin IPCGPrimitiveFactoryISMBase interface
```

<a id="sym-564141"></a>

## FPCGPrimitiveFactoryPISMC::Create

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 29 · prototype

```
bool FPCGPrimitiveFactoryPISMC::Create(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0565.md#sym-564131)

<a id="sym-564142"></a>

## FPCGPrimitiveFactoryPISMC::GetMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryPISMC.h, строка 30 · prototype

```
FBox FPCGPrimitiveFactoryPISMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564132)

<a id="sym-564143"></a>

## PCGDataView::Constants::GRegisterPCGDataViewCustomVersion

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataView.cpp, строка 11 · prototype

```
FCustomVersionRegistration PCGDataView::Constants::GRegisterPCGDataViewCustomVersion(FDataViewVersion::GUID,FDataViewVersion::LatestVersion,FDataViewVersion::FriendlyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-564144"></a>

## FPCGDataView::IsValid

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataView.cpp, строка 14 · function

```
bool FPCGDataView::IsValid() const
```

AST · строки 14–17

```
16 Возвращает ViewedData && (Selection.bAllAttributes || !Selection.Attributes.IsEmpty())
```

<a id="sym-564145"></a>

## FPCGDataView::GetAllMetadataDomainIDs

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataView.cpp, строка 19 · function

```
TArray<FPCGMetadataDomainID> FPCGDataView::GetAllMetadataDomainIDs() const
```

AST · строки 19–53

```
21 Если (const UPCGData* Data = Cast<UPCGData>(ViewedData))
23   Если (Selection.bLimitByDomain)
25     Объявляет — const FPCGAttributePropertySelector DummySelector = FPCGAttributePropertySelector::CreateAttributeSelector(FName{}, Selection.Domain);
26     Объявляет — FPCGMetadataDomainID DomainID = Data->GetMetadataDomainIDFromSelector(DummySelector);
27     Если (Data->IsSupportedMetadataDomainID(DomainID))
29       Возвращает {DomainID}
32   Иначе
32     Если (Selection.bAllAttributes)
34       Возвращает Data->GetAllSupportedMetadataDomainIDs()
36     Иначе
38       Объявляет — TArray<FPCGMetadataDomainID> SupportedDomains;
39       Перебор — for (const FPCGAttributePropertySelector& Selector : Selection.Attributes)
41         Если (FPCGMetadataDomainID DomainID = Data->GetMetadataDomainIDFromSelector(Selector); DomainID.IsValid())
44           Вызывает SupportedDomains.AddUnique(DomainID.IsDefault() ? Data->GetDefaultMetadataDomainID() : DomainID)
48       Возвращает SupportedDomains
52 Возвращает {}
```

<a id="sym-564146"></a>

## FPCGDataView::GetResolvedSelection

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataView.cpp, строка 55 · function

```
TArray<FPCGAttributePropertySelector> FPCGDataView::GetResolvedSelection() const
```

AST · строки 55–91

```
57 Если (Selection.bAllAttributes)
59   Объявляет — TArray<FPCGAttributePropertySelector> SelectedAttributes;
61   Если (!Selection.bIgnoreProperties)
64     Объявляет — const FPCGDataViewRegistry& DataViewRegistry = FPCGModule::GetConstPCGDataViewRegistry();
65     Если (const IPCGDataViewPropertySelector* PropertySelection = DataViewRegistry.GetPropertySelector(*this))
67       Вызывает SelectedAttributes.Append(PropertySelection->GetSelection(*this))
71   Объявляет — TOptional<FPCGMetadataDomainID> OptionalDomain;
73   Если (Selection.bLimitByDomain)
75     Объявляет — const FPCGAttributePropertySelector DummySelector = FPCGAttributePropertySelector::CreateAttributeSelector(FName{}, Selection.Domain);
76     Записывает в OptionalDomain значение ViewedData->GetMetadataDomainIDFromSelector(DummySelector)
78     Вызывает SelectedAttributes.RemoveAll([this, &OptionalDomain](const FPCGAttributePropertySelector& InSelector) { const FPCGMetadataDomainID Domain = ViewedData->GetMetadataDomainIDFromSelector(InSelector); return !OptionalDomain || Domain != OptionalDomain.GetValue(); })
85   Вызывает PCGDataView::Helpers::AppendAllAttributeSelectors(ViewedData, SelectedAttributes, OptionalDomain)
87   Возвращает SelectedAttributes
90 Возвращает Selection.Attributes
```

<a id="sym-564147"></a>

## FPCGDataView::GetResolvedSelection::__anone9df15bf0102

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataView.cpp, строка 79 · function

```
FPCGDataView::GetResolvedSelection::__anone9df15bf0102(const FPCGAttributePropertySelector& InSelector)
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this, &OptionalDomain]
80 Объявляет — const FPCGMetadataDomainID Domain = ViewedData->GetMetadataDomainIDFromSelector(InSelector);
81 Возвращает !OptionalDomain || Domain != OptionalDomain.GetValue()
```

<a id="sym-564148"></a>

## PCGDataViewCSVConverter::Helpers::DataViewToString

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 12 · function

```
TValueOrError<FString,FText> PCGDataViewCSVConverter::Helpers::DataViewToString(const FPCGDataView & InDataView,const FInstancedStruct & Parameters)
```

AST · строки 12–84

```
14 Если (!InDataView.IsValid() || !Parameters.IsValid())
16   Возвращает MakeError(LOCTEXT("SerializeStructInvalidData", "Couldn't serialize to target struct: Data View or Parameters were invalid."))
19 Если (!ensure(Parameters.GetScriptStruct() == FPCGDataViewCSVParameters::StaticStruct()))
21   Возвращает MakeError(LOCTEXT("ParamStructTypesMismatch", "Struct types between parameters and FPCGDataViewCSVParameters."))
24 Объявляет — const TArray<FPCGAttributePropertySelector> Selection = InDataView.GetResolvedSelection();
25 Объявляет — TStringBuilder<128> StringBuilder;
27 Объявляет — const FPCGDataViewCSVParameters& CSVParams = Parameters.Get<FPCGDataViewCSVParameters>();
28 Если (!Selection.IsEmpty())
30   Объявляет — const UPCGData* ViewedData = InDataView.ViewedData;
32   Если (!ensure(ViewedData))
34     Возвращает MakeError(LOCTEXT("InvalidViewedData", "Viewed data was invalid"))
37   Объявляет — auto AddAttributeToCSV = [&StringBuilder, &CSVParams, ViewedData](const FPCGAttributePropertyInputSelector& InSelector) { if (CSVParams.Output == EPCGDataViewCSVOutput::Name || CSVParams.Output == EPCGDataViewCSVOutput::Both) { StringBuilder += InSelector.ToString(CSVParams.bOmitDomain); } if (CSVParams.Output == EPCGDataViewCSVOutput::Both) { StringBuilder += CSVParams.NameValueSeparator; } if (CSVParams.Output == EPCGDataViewCSVOutput::Value || CSVParams.Output == EPCGDataViewCSVOutput::Both) { TArray<FString> Values; PCGAttributeAccessorHelpers::ExtractAllValues(ViewedData, InSelector, Values, nullptr, EPCGAttributeAccessorFlags::AllowBroadcast); StringBuilder.Join(Values, *CSVParams.ValueDelimiter); } StringBuilder += CSVParams.AttributeDelimiter; };
59   Объявляет — FPCGMetadataDomainID DefaultDomainID = InDataView.ViewedData->GetDefaultMetadataDomainID();
60   Перебор — for (FPCGMetadataDomainID SupportedDomainID : ViewedData->GetAllSupportedMetadataDomainIDs())
62     Объявляет — const bool bIsDefaultDomain = DefaultDomainID == SupportedDomainID;
63     Объявляет — const TArray<FPCGAttributePropertySelector> DomainAttributes = Selection.FilterByPredicate([ViewedData, &SupportedDomainID, bIsDefaultDomain](const FPCGAttributePropertySelector& Selector) { const FPCGMetadataDomainID DomainID = ViewedData->GetMetadataDomainIDFromSelector(Selector); return (DomainID == SupportedDomainID) || (bIsDefaultDomain && DomainID == PCGMetadataDomainID::Default); });
69     Перебор — for (const FPCGAttributePropertySelector& DomainSelector : DomainAttributes)
71       Объявляет — const FPCGAttributePropertyInputSelector Selector = FPCGAttributePropertyInputSelector::CreateFromOtherSelector<FPCGAttributePropertyInputSelector>(DomainSelector);
72       Вызывает AddAttributeToCSV(Selector)
78 Если (StringBuilder.Len() > 0 && !CSVParams.AttributeDelimiter.IsEmpty())
80   Вызывает StringBuilder.RemoveSuffix(CSVParams.AttributeDelimiter.Len())
83 Возвращает MakeValue(StringBuilder.ToString())
```

<a id="sym-564149"></a>

## PCGDataViewCSVConverter::Helpers::DataViewToString::__anoneb8371430102

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 38 · function

```
PCGDataViewCSVConverter::Helpers::DataViewToString::__anoneb8371430102(const FPCGAttributePropertyInputSelector& InSelector)
```

Лямбда AST · строки 38–57

```
37 Захват лямбды — [&StringBuilder, &CSVParams, ViewedData]
39 Если (CSVParams.Output == EPCGDataViewCSVOutput::Name || CSVParams.Output == EPCGDataViewCSVOutput::Both)
41   Обновляет StringBuilder операцией += с InSelector.ToString(CSVParams.bOmitDomain)
44 Если (CSVParams.Output == EPCGDataViewCSVOutput::Both)
46   Обновляет StringBuilder операцией += с CSVParams.NameValueSeparator
49 Если (CSVParams.Output == EPCGDataViewCSVOutput::Value || CSVParams.Output == EPCGDataViewCSVOutput::Both)
51   Объявляет — TArray<FString> Values;
52   Вызывает PCGAttributeAccessorHelpers::ExtractAllValues(ViewedData, InSelector, Values, nullptr, EPCGAttributeAccessorFlags::AllowBroadcast)
53   Вызывает StringBuilder.Join(Values, *CSVParams.ValueDelimiter)
56 Обновляет StringBuilder операцией += с CSVParams.AttributeDelimiter
```

<a id="sym-564150"></a>

## PCGDataViewCSVConverter::Helpers::DataViewToString::__anoneb8371430202

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 64 · function

```
PCGDataViewCSVConverter::Helpers::DataViewToString::__anoneb8371430202(const FPCGAttributePropertySelector& Selector)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [ViewedData, &SupportedDomainID, bIsDefaultDomain]
65 Объявляет — const FPCGMetadataDomainID DomainID = ViewedData->GetMetadataDomainIDFromSelector(Selector);
66 Возвращает (DomainID == SupportedDomainID) || (bIsDefaultDomain && DomainID == PCGMetadataDomainID::Default)
```

<a id="sym-564151"></a>

## UPCGDataViewCSVConverter::SerializeToTargetStruct

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 87 · function

```
TValueOrError<FInstancedStruct,FText> UPCGDataViewCSVConverter::SerializeToTargetStruct(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

AST · строки 87–98

```
89 Объявляет — TValueOrError<FString, FText> Result = PCGDataViewCSVConverter::Helpers::DataViewToString(InDataView, Parameters);
90 Если (Result.HasError())
92   Возвращает MakeError(Result.StealError())
95 Объявляет — FInstancedStruct InstancedStruct;
96 Вызывает InstancedStruct.InitializeAs<FPCGDataViewCSVOutput>(Result.StealValue())
97 Возвращает MakeValue(MoveTemp(InstancedStruct))
```

<a id="sym-564152"></a>

## UPCGDataViewCSVConverter::SerializeToString

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 100 · function

```
TValueOrError<FString,FText> UPCGDataViewCSVConverter::SerializeToString(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

Возвращает результат PCGDataViewCSVConverter::Helpers::DataViewToString с аргументами InDataView, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает PCGDataViewCSVConverter::Helpers::DataViewToString(InDataView, Parameters)
```

<a id="sym-564153"></a>

## UPCGDataViewCSVConverter::ConstructDataFromTarget

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewCSVConverter.cpp, строка 105 · function

```
TValueOrError<UPCGData *,FText> UPCGDataViewCSVConverter::ConstructDataFromTarget(const FInstancedStruct & InTargetStruct,UObject * Outer) const
```

AST · строки 105–109

```
108 Возвращает MakeError(LOCTEXT("DataConstructionNotYetImplemented", "Data construction from CSV not yet implemented."))
```

<a id="sym-564154"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 15 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoDataView,UPCGDataViewData)
```

Границы Ctags · строки 15–39

```
20 Если (InputType.IsChildOf(FPCGDataTypeInfoSpatial::AsId()) || InputType.IsSameType(FPCGDataTypeInfoParam::AsId()))
23   Если (OptionalOutConversionSettings)
25     Записывает в *OptionalOutConversionSettings значение UPCGConvertToDataViewSettings::StaticClass()
28   Возвращает true
30 Иначе
32   Если (OptionalOutCompatibilityMessage)
34     Записывает в *OptionalOutCompatibilityMessage значение FText::Format(LOCTEXT("TypeCompatibilityNotSupported", "The '{0}' type is not yet supported by Data Views."), InputType.ToDisplayText())
37   Возвращает false
```

<a id="sym-564155"></a>

## UPCGDataViewData::Initialize

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 41 · function

```
void UPCGDataViewData::Initialize(FPCGDataView && InDataView)
```

Выполняет присваивание DataView из InDataView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в DataView значение InDataView
```

<a id="sym-564156"></a>

## UPCGDataViewData::GetDataView

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 46 · function

```
const FPCGDataView & UPCGDataViewData::GetDataView() const
```

Границы Ctags · строки 46–49

```
48 Возвращает DataView
```

<a id="sym-564157"></a>

## UPCGDataViewData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 51 · function

```
FPCGMetadataDomainID UPCGDataViewData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 51–59

```
53 Если (!ensure(DataView.ViewedData))
55   Возвращает {}
58 Возвращает DataView.ViewedData->GetMetadataDomainIDFromSelector(InSelector)
```

<a id="sym-564158"></a>

## UPCGDataViewData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 61 · function

```
FPCGMetadataDomainID UPCGDataViewData::GetDefaultMetadataDomainID() const
```

AST · строки 61–80

```
63 Если (!ensure(DataView.ViewedData))
65   Возвращает PCGMetadataDomainID::Default
68 Объявляет — TArray<FPCGMetadataDomainID> SupportedDomainIDs = GetAllSupportedMetadataDomainIDs();
69 Если (SupportedDomainIDs.IsEmpty())
71   Возвращает {}
74 Объявляет — const FPCGMetadataDomainID DefaultDomainID = DataView.ViewedData->GetDefaultMetadataDomainID();
76 Объявляет — FPCGMetadataDomainID DomainID{};
77 Записывает в DomainID значение SupportedDomainIDs.Contains(DefaultDomainID) ? DefaultDomainID : SupportedDomainIDs[0]
79 Возвращает DomainID
```

<a id="sym-564159"></a>

## UPCGDataViewData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 82 · function

```
TArray<FPCGMetadataDomainID> UPCGDataViewData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 82–106

```
84 Если (!ensure(DataView.ViewedData))
86   Возвращает {}
89 Если (DataView.Selection.bAllAttributes)
91   Возвращает DataView.ViewedData->GetAllSupportedMetadataDomainIDs()
93 Иначе
95   Объявляет — TArray<FPCGMetadataDomainID> SupportedDomains;
96   Перебор — for (const FPCGAttributePropertySelector& Selector : DataView.Selection.Attributes)
98     Если (FPCGMetadataDomainID DomainID = DataView.ViewedData->GetMetadataDomainIDFromSelector(Selector); DomainID.IsValid())
100       Вызывает SupportedDomains.AddUnique(DomainID.IsDefault() ? DataView.ViewedData->GetDefaultMetadataDomainID() : DomainID)
104   Возвращает SupportedDomains
```

<a id="sym-564160"></a>

## UPCGDataViewData::ConstMetadata

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 108 · function

```
const UPCGMetadata * UPCGDataViewData::ConstMetadata() const
```

AST · строки 108–116

```
110 Если (!ensure(DataView.ViewedData))
112   Возвращает nullptr
115 Возвращает DataView.ViewedData->ConstMetadata()
```

<a id="sym-564161"></a>

## UPCGDataViewData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 118 · function

```
FPCGCrc UPCGDataViewData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 118–130

```
120 Объявляет — FArchiveCrc32 Ar;
122 Вызывает AddToCrc(Ar, bFullDataCrc)
124 Если (DataView.ViewedData)
126   Операция — Ar << DataView.ViewedData->GetOrComputeCrc(bFullDataCrc)
129 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564162"></a>

## UPCGDataViewData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 132 · function

```
void UPCGDataViewData::AddToCrc(FArchiveCrc32 & Ar,const bool bFullDataCrc) const
```

AST · строки 132–152

```
134 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
136 Если (!bFullDataCrc)
139   Вызывает AddUIDToCrc(Ar)
140   Завершает вызов без значения
143 Объявляет — uint8 AllAttributesByte = DataView.Selection.bAllAttributes ? 1 : 0;
144 Операция — Ar << AllAttributesByte
146 Перебор — for (FPCGAttributePropertySelector Selector : DataView.Selection.Attributes)
148   Операция — Ar << Selector
```

<a id="sym-564163"></a>

## UPCGDataViewData::GetSelectedAttributes

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewData.cpp, строка 154 · function

```
TArray<FPCGAttributePropertySelector> UPCGDataViewData::GetSelectedAttributes() const
```

AST · строки 154–162

```
156 Если (!ensure(DataView.ViewedData))
158   Возвращает {}
161 Возвращает DataView.GetResolvedSelection()
```

<a id="sym-564164"></a>

## UPCGDataViewConverterBase::SerializeToFile

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewInterface.cpp, строка 9 · function

```
TValueOrError<void,FText> UPCGDataViewConverterBase::SerializeToFile(const FPCGDataView & InDataView,const FInstancedStruct & Parameters,const FString & FilePath) const
```

AST · строки 9–25

```
11 Объявляет — TValueOrError<FString, FText> Result = SerializeToString(InDataView, Parameters);
13 Если (Result.HasError())
15   Возвращает MakeError(Result.StealError())
18 Если (!FFileHelper::SaveStringToFile(Result.GetValue(), *FilePath))
20   Объявляет — FText ErrorText = FText::Format(LOCTEXT("InvalidFilePath", "Could not create a valid file with path: {0}"), FText::FromStringView(FilePath));
21   Возвращает MakeError(MoveTemp(ErrorText))
24 Возвращает MakeValue()
```

<a id="sym-564165"></a>

## UPCGDataViewJsonConverter::SerializeToTargetStruct

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 10 · function

```
TValueOrError<FInstancedStruct,FText> UPCGDataViewJsonConverter::SerializeToTargetStruct(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

AST · строки 10–74

```
12 Объявляет — using namespace PCG::IO;
13 Если (!InDataView.IsValid() || !Parameters.IsValid())
15   Возвращает MakeError(LOCTEXT("SerializeStructInvalidData", "Couldn't serialize to target struct: Data View or Parameters were invalid."))
18 Если (!ensure(Parameters.GetScriptStruct() == FPCGDataViewJsonParameters::StaticStruct()))
20   Возвращает MakeError(LOCTEXT("ParametersTypeMismatch", "Mismatch between Parameters type and FPCGDataViewJsonParameters."))
23 Объявляет — TSharedPtr<FJsonObject> RootJsonObject = MakeShared<FJsonObject>();
26 Вызывает BuildJsonHeader(InDataView, RootJsonObject)
28 Объявляет — const TArray<FPCGAttributePropertySelector> Selection = InDataView.GetResolvedSelection();
29 Если (!Selection.IsEmpty())
31   Объявляет — const UPCGData* ViewedData = InDataView.ViewedData;
33   Если (!ensure(ViewedData))
35     Возвращает MakeError(LOCTEXT("InvalidViewedData", "Viewed data was invalid"))
38   Объявляет — const FPCGDataViewJsonParameters& JsonParameters = Parameters.Get<FPCGDataViewJsonParameters>();
40   Объявляет — const FPCGMetadataDomainID DefaultDomainID = ViewedData->GetDefaultMetadataDomainID();
41   Объявляет — auto GetDomainAttributes = [&Selection, ViewedData, DefaultDomainID, Layout = JsonParameters.AttributeLayout, &RootJsonObject](FPCGMetadataDomainID DomainID) { const bool bIsDefaultDomain = (DefaultDomainID == DomainID); const TArray<FPCGAttributePropertySelector> DomainAttributes = Selection.FilterByPredicate([ViewedData, &DomainID, bIsDefaultDomain, &RootJsonObject](const FPCGAttributePropertySelector& Selector) { const FPCGMetadataDomainID SelectorDomainID = ViewedData->GetMetadataDomainIDFromSelector(Selector); return (SelectorDomainID == DomainID) || (bIsDefaultDomain && SelectorDomainID.IsDefault()); }); if (DomainAttributes.IsEmpty()) { return; } if (Layout == EPCGDataViewAttributeLayout::ByElement) { Json::Helpers::AppendSelectionByElement(RootJsonObject, ViewedData, DomainAttributes); } else if (Layout == EPCGDataViewAttributeLayout::ByAttribute) { Json::Helpers::AppendSelectionByAttribute(RootJsonObject, ViewedData, DomainAttributes); } };
65   Перебор — for (const FPCGMetadataDomainID DomainID : ViewedData->GetAllSupportedMetadataDomainIDs())
67     Вызывает GetDomainAttributes(DomainID)
71 Объявляет — FInstancedStruct InstancedStruct;
72 Вызывает InstancedStruct.InitializeAs<FPCGDataViewJsonOutput>(MoveTemp(RootJsonObject))
73 Возвращает MakeValue(InstancedStruct)
```

<a id="sym-564166"></a>

## UPCGDataViewJsonConverter::SerializeToTargetStruct::__anon8a8f060b0102

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 42 · function

```
UPCGDataViewJsonConverter::SerializeToTargetStruct::__anon8a8f060b0102(FPCGMetadataDomainID DomainID)
```

Лямбда AST · строки 42–63

```
41 Захват лямбды — [&Selection, ViewedData, DefaultDomainID, Layout = JsonParameters.AttributeLayout, &RootJsonObject]
43 Объявляет — const bool bIsDefaultDomain = (DefaultDomainID == DomainID);
44 Объявляет — const TArray<FPCGAttributePropertySelector> DomainAttributes = Selection.FilterByPredicate([ViewedData, &DomainID, bIsDefaultDomain, &RootJsonObject](const FPCGAttributePropertySelector& Selector) { const FPCGMetadataDomainID SelectorDomainID = ViewedData->GetMetadataDomainIDFromSelector(Selector); return (SelectorDomainID == DomainID) || (bIsDefaultDomain && SelectorDomainID.IsDefault()); });
50 Если (DomainAttributes.IsEmpty())
52   Завершает вызов без значения
55 Если (Layout == EPCGDataViewAttributeLayout::ByElement)
57   Вызывает Json::Helpers::AppendSelectionByElement(RootJsonObject, ViewedData, DomainAttributes)
59 Иначе
59   Если (Layout == EPCGDataViewAttributeLayout::ByAttribute)
61     Вызывает Json::Helpers::AppendSelectionByAttribute(RootJsonObject, ViewedData, DomainAttributes)
```

<a id="sym-564167"></a>

## UPCGDataViewJsonConverter::SerializeToTargetStruct::__anon8a8f060b0102::__anon8a8f060b0202

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 45 · function

```
UPCGDataViewJsonConverter::SerializeToTargetStruct::__anon8a8f060b0102::__anon8a8f060b0202(const FPCGAttributePropertySelector& Selector)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [ViewedData, &DomainID, bIsDefaultDomain, &RootJsonObject]
46 Объявляет — const FPCGMetadataDomainID SelectorDomainID = ViewedData->GetMetadataDomainIDFromSelector(Selector);
47 Возвращает (SelectorDomainID == DomainID) || (bIsDefaultDomain && SelectorDomainID.IsDefault())
```

<a id="sym-564168"></a>

## UPCGDataViewJsonConverter::SerializeToString

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 76 · function

```
TValueOrError<FString,FText> UPCGDataViewJsonConverter::SerializeToString(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

AST · строки 76–94

```
78 Объявляет — TValueOrError<FInstancedStruct, FText> Result = SerializeToTargetStruct(InDataView, Parameters);
79 Если (Result.HasError())
81   Возвращает MakeError(Result.StealError())
84 Объявляет — const FInstancedStruct DataStruct = Result.GetValue();
85 Если (!ensure(DataStruct.IsValid() && DataStruct.GetScriptStruct() == FPCGDataViewJsonOutput::StaticStruct()))
87   Возвращает MakeError(LOCTEXT("DataStructTypesMismatch", "Struct types between result and FPCGDataViewJsonOutput."))
90 Вызывает check(Parameters.IsValid())
91 Объявляет — const FPCGDataViewJsonOutput& JsonData = DataStruct.Get<FPCGDataViewJsonOutput>();
92 Объявляет — const FPCGDataViewJsonParameters& JsonParams = Parameters.Get<FPCGDataViewJsonParameters>();
93 Возвращает MakeValue(PCG::IO::Json::Helpers::ToJsonString(JsonData.JsonObject, JsonParams.bPrettyJson))
```

<a id="sym-564169"></a>

## UPCGDataViewJsonConverter::ConstructDataFromTarget

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 96 · function

```
TValueOrError<UPCGData *,FText> UPCGDataViewJsonConverter::ConstructDataFromTarget(const FInstancedStruct & InTargetStruct,UObject * Outer) const
```

AST · строки 96–103

```
102 Возвращает MakeError(LOCTEXT("DataConstructionNotYetImplemented", "Data construction from Json not yet implemented."))
```

<a id="sym-564170"></a>

## UPCGDataViewJsonConverter::BuildJsonHeader

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativeJsonConverters.cpp, строка 105 · function

```
void UPCGDataViewJsonConverter::BuildJsonHeader(const FPCGDataView & InDataView,TSharedPtr<FJsonObject> & InOutJsonObject) const
```

AST · строки 105–110

```
107 Объявляет — using namespace PCG::IO;
109 Вызывает Json::Helpers::AppendVersionToHeader(InOutJsonObject, PCGDataView::Constants::FDataViewVersion::LatestVersion)
```

<a id="sym-564171"></a>

## PCGDataView::Helpers::AppendAllAttributeSelectors

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativePropertySelectors.cpp, строка 43 · function

```
void PCGDataView::Helpers::AppendAllAttributeSelectors(const UPCGData * InData,TArray<FPCGAttributePropertySelector> & InOutSelectors,TOptional<FPCGMetadataDomainID> OptionalDomain)
```

AST с фрагментами · строки 43–66

```
45 Вызывает check(InData)
46 Вызывает check(InData->ConstMetadata())
48 Объявляет — TArray<FPCGAttributeIdentifier> AttributeIDs;
49 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
50 Вызывает InData->ConstMetadata()->GetAllAttributes(AttributeIDs, AttributeTypes)
52 Перебор — for (const FPCGAttributeIdentifier& AttributeID : AttributeIDs)
54   Объявляет — FPCGMetadataDomainID MetadataDomain = AttributeID.MetadataDomain.IsDefault() ? InData->GetDefaultMetadataDomainID() : AttributeID.MetadataDomain;
57   Если (!OptionalDomain.IsSet() || OptionalDomain.GetValue() == MetadataDomain)
59     Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(AttributeID.Name);
60     Вызывает InData->SetDomainFromDomainID(MetadataDomain, Selector)
61     Вызывает check(!MetadataDomain.IsDefault())
63     Вызывает InOutSelectors.Add(Selector)
```

<a id="sym-564172"></a>

## PCGDataView::Helpers::AppendAllPointPropertySelectors

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativePropertySelectors.cpp, строка 68 · function

```
void PCGDataView::Helpers::AppendAllPointPropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

AST · строки 68–74

```
70 Перебор — for (const EPCGPointProperties Property : Constants::AllPointProperties)
72   Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(Property, PCGPointDataConstants::ElementsDomainName))
```

<a id="sym-564173"></a>

## PCGDataView::Helpers::AppendAllSplinePropertySelectors

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativePropertySelectors.cpp, строка 76 · function

```
void PCGDataView::Helpers::AppendAllSplinePropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

AST · строки 76–86

```
78 Если (const UEnum* SplinePropertiesEnum = StaticEnum<EPCGSplineStructProperties>())
80   Перебор — for (const EPCGSplineStructProperties Attribute : Constants::AllSplineProperties)
82     Объявляет — const FName DisplayName = FName(SplinePropertiesEnum->GetNameStringByValue(static_cast<int32>(Attribute)));
83     Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(DisplayName, PCGSplineData::ControlPointDomainName))
```

<a id="sym-564174"></a>

## FPCGDataViewBasePointDataPropertySelector::GetSelection

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativePropertySelectors.cpp, строка 90 · function

```
TArray<FPCGAttributePropertySelector> FPCGDataViewBasePointDataPropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

AST · строки 90–95

```
92 Объявляет — TArray<FPCGAttributePropertySelector> Selectors;
93 Вызывает PCGDataView::Helpers::AppendAllPointPropertySelectors(Selectors)
94 Возвращает Selectors
```

<a id="sym-564175"></a>

## FPCGDataViewSplinePropertySelector::GetSelection

Plugins/PCG/Source/PCG/Private/Data/DataView/PCGDataViewNativePropertySelectors.cpp, строка 97 · function

```
TArray<FPCGAttributePropertySelector> FPCGDataViewSplinePropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

AST · строки 97–102

```
99 Объявляет — TArray<FPCGAttributePropertySelector> Selectors;
100 Вызывает PCGDataView::Helpers::AppendAllSplinePropertySelectors(Selectors)
101 Возвращает Selectors
```

<a id="sym-564176"></a>

## PCGPointHelpers::GetDistanceRatios

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 40 · function

```
bool PCGPointHelpers::GetDistanceRatios(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax,const float InSteepness,const FVector & InPosition,FVector & OutRatios)
```

AST · строки 40–68

```
42 Объявляет — FVector LocalPosition = InTransform.InverseTransformPosition(InPosition);
43 Обновляет LocalPosition операцией -= с (InBoundsMax + InBoundsMin) / 2
44 Обновляет LocalPosition операцией /= с PCGPointHelpers::GetExtents(InBoundsMin, InBoundsMax)
47 Объявляет — const FVector::FReal LowerBound = InSteepness - 2;
48 Объявляет — const FVector::FReal HigherBound = 2 - InSteepness;
50 Если (LocalPosition.X <= LowerBound || LocalPosition.X > HigherBound || LocalPosition.Y <= LowerBound || LocalPosition.Y > HigherBound || LocalPosition.Z <= LowerBound || LocalPosition.Z > HigherBound)
54   Возвращает false
58 Объявляет — const FVector::FReal XDist = FMath::Max(0, FMath::Abs(LocalPosition.X) - InSteepness);
59 Объявляет — const FVector::FReal YDist = FMath::Max(0, FMath::Abs(LocalPosition.Y) - InSteepness);
60 Объявляет — const FVector::FReal ZDist = FMath::Max(0, FMath::Abs(LocalPosition.Z) - InSteepness);
62 Объявляет — const FVector::FReal DistanceScale = FMath::Max(2 - 2 * InSteepness, KINDA_SMALL_NUMBER);
64 Записывает в OutRatios.X значение XDist / DistanceScale
65 Записывает в OutRatios.Y значение YDist / DistanceScale
66 Записывает в OutRatios.Z значение ZDist / DistanceScale
67 Возвращает true
```

<a id="sym-564177"></a>

## PCGPointHelpers::ManhattanDensity

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 70 · function

```
FVector::FReal PCGPointHelpers::ManhattanDensity(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax,const float InSteepness,const float InDensity,const FVector & InPosition)
```

AST · строки 70–81

```
72 Объявляет — FVector Ratios;
73 Если (GetDistanceRatios(InTransform, InBoundsMin, InBoundsMax, InSteepness, InPosition, Ratios))
75   Возвращает InDensity * (1 - Ratios.X) * (1 - Ratios.Y) * (1 - Ratios.Z)
77 Иначе
79   Возвращает 0
```

<a id="sym-564178"></a>

## PCGPointHelpers::InverseEuclidianDistance

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 83 · function

```
FVector::FReal PCGPointHelpers::InverseEuclidianDistance(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax,const float InSteepness,const FVector & InPosition)
```

AST · строки 83–94

```
85 Объявляет — FVector Ratios;
86 Если (GetDistanceRatios(InTransform, InBoundsMin, InBoundsMax, InSteepness, InPosition, Ratios))
88   Возвращает 1.0 - Ratios.Length()
90 Иначе
92   Возвращает 0
```

<a id="sym-564179"></a>

## PCGPointHelpers::ComputeOverlapRatio

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 100 · function

```
FVector::FReal PCGPointHelpers::ComputeOverlapRatio(const FBox & Numerator,const FBox & Denominator)
```

AST · строки 100–108

```
102 Объявляет — const FVector NumeratorExtent = Numerator.GetExtent();
103 Объявляет — const FVector DenominatorExtent = Denominator.GetExtent();
105 Возвращает (FVector::FReal)((DenominatorExtent.X > 0 ? NumeratorExtent.X / DenominatorExtent.X : 1.0) * (DenominatorExtent.Y > 0 ? NumeratorExtent.Y / DenominatorExtent.Y : 1.0) * (DenominatorExtent.Z > 0 ? NumeratorExtent.Z / DenominatorExtent.Z : 1.0))
```

<a id="sym-564180"></a>

## PCGPointHelpers::VolumeOverlap

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 110 · function

```
FVector::FReal PCGPointHelpers::VolumeOverlap(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax,const float InSteepness,const FBox & InBounds,const FMatrix & InInverseTransform)
```

AST · строки 110–137

```
116 Объявляет — const FBox PointBounds = PCGPointHelpers::GetLocalDensityBounds(InSteepness, InBoundsMin, InBoundsMax);
118 Объявляет — FMatrix PointTransformToInTransform = InTransform.ToMatrixWithScale() * InInverseTransform;
119 Объявляет — const FBox PointBoundsTransformed = PointBounds.TransformBy(PointTransformToInTransform);
121 Объявляет — const FBox FirstOverlap = InBounds.Overlap(PointBoundsTransformed);
122 Если (!FirstOverlap.IsValid)
124   Возвращает 0
127 Объявляет — FMatrix InTransformToPointTransform = PointTransformToInTransform.Inverse();
128 Объявляет — const FBox InBoundsTransformed = InBounds.TransformBy(InTransformToPointTransform);
130 Объявляет — const FBox SecondOverlap = InBoundsTransformed.Overlap(PointBounds);
131 Если (!SecondOverlap.IsValid)
133   Возвращает 0
136 Возвращает FMath::Min(ComputeOverlapRatio(FirstOverlap, InBounds), ComputeOverlapRatio(SecondOverlap, InBoundsTransformed))
```

<a id="sym-564181"></a>

## PCGPointHelpers::AddQuatWithWeight

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 140 · function

```
FQuat PCGPointHelpers::AddQuatWithWeight(const FQuat & Q,const FQuat & V,float Weight)
```

AST · строки 140–148

```
142 Объявляет — FQuat BlendQuat = V * Weight;
144 Если ((Q | BlendQuat) >= 0.0f)
145   Возвращает Q + BlendQuat
146 Иначе
147   Возвращает Q - BlendQuat
```

<a id="sym-564182"></a>

## PCGBasePointData::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 153 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGBasePointData::CreatePropertyAccessor(UPCGBasePointData * PointData,EPCGPointNativeProperties NativeProperty,bool bQuiet)
```

AST · строки 153–177

```
155 Выбор ветви — switch (NativeProperty)
157   Ветка EPCGPointNativeProperties::Transform
158     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::Transform>>(PointData)
159   Ветка EPCGPointNativeProperties::Density
160     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::Density>>(PointData)
161   Ветка EPCGPointNativeProperties::Steepness
162     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::Steepness>>(PointData)
163   Ветка EPCGPointNativeProperties::BoundsMin
164     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::BoundsMin>>(PointData)
165   Ветка EPCGPointNativeProperties::BoundsMax
166     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::BoundsMax>>(PointData)
167   Ветка EPCGPointNativeProperties::Color
168     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::Color>>(PointData)
169   Ветка EPCGPointNativeProperties::Seed
170     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::Seed>>(PointData)
171   Ветка EPCGPointNativeProperties::MetadataEntry
172     Возвращает MakeUnique<FPCGNativePointPropertyEnumAccessor<EPCGPointNativeProperties::MetadataEntry>>(PointData)
173   Ветка default
174     Вызывает UE_LOGF(LogPCG, Error, "EPCGPointNativeProperty value '%d' does not exist.", EnumToUnderlyingType(NativeProperty))
175     Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564183"></a>

## PCGBasePointData::CreateConstPropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 179 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGBasePointData::CreateConstPropertyAccessor(const UPCGBasePointData * PointData,EPCGPointNativeProperties NativeProperty,bool bQuiet)
```

AST · строки 179–203

```
181 Выбор ветви — switch (NativeProperty)
183   Ветка EPCGPointNativeProperties::Transform
184     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::Transform>>(PointData)
185   Ветка EPCGPointNativeProperties::Density
186     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::Density>>(PointData)
187   Ветка EPCGPointNativeProperties::Steepness
188     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::Steepness>>(PointData)
189   Ветка EPCGPointNativeProperties::BoundsMin
190     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::BoundsMin>>(PointData)
191   Ветка EPCGPointNativeProperties::BoundsMax
192     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::BoundsMax>>(PointData)
193   Ветка EPCGPointNativeProperties::Color
194     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::Color>>(PointData)
195   Ветка EPCGPointNativeProperties::Seed
196     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::Seed>>(PointData)
197   Ветка EPCGPointNativeProperties::MetadataEntry
198     Возвращает MakeUnique<FPCGNativePointPropertyEnumConstAccessor<EPCGPointNativeProperties::MetadataEntry>>(PointData)
199   Ветка default
200     Вызывает UE_LOGF(LogPCG, Error, "EPCGPointNativeProperty value '%d' does not exist.", EnumToUnderlyingType(NativeProperty))
201     Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564184"></a>

## PCGBasePointData::CreateCustomPropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 205 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGBasePointData::CreateCustomPropertyAccessor(UPCGBasePointData * PointData,FName Name)
```

AST · строки 205–296

```
207 Если (Name == PCGPointCustomPropertyNames::ExtentsName)
209   Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointBoundsMin::ValueRange, FPCGPointBoundsMax::ValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ValueRange& BoundsMin, const FPCGPointBoundsMax::ValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetExtents(BoundsMin[Index], BoundsMax[Index]); return true; }, [](int32 Index, const FVector& InValue, FPCGPointBoundsMin::ValueRange BoundsMin, FPCGPointBoundsMax::ValueRange BoundsMax) { PCGPointHelpers::SetExtents(InValue, BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetBoundsMinValueRange(), PointData->GetBoundsMaxValueRange() )
225 Иначе
225   Если (Name == PCGPointCustomPropertyNames::LocalCenterName)
227     Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointBoundsMin::ValueRange, FPCGPointBoundsMax::ValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ValueRange& BoundsMin, const FPCGPointBoundsMax::ValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetLocalCenter(BoundsMin[Index], BoundsMax[Index]); return true; }, [](int32 Index, const FVector& InValue, FPCGPointBoundsMin::ValueRange BoundsMin, FPCGPointBoundsMax::ValueRange BoundsMax) { PCGPointHelpers::SetLocalCenter(InValue, BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetBoundsMinValueRange(), PointData->GetBoundsMaxValueRange() )
243   Иначе
243     Если (Name == PCGPointCustomPropertyNames::PositionName)
245       Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointTransform::ValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointTransform::ValueRange& Transform) { OutValue = Transform[Index].GetLocation(); return true; }, [](int32 Index, const FVector& InValue, FPCGPointTransform::ValueRange Transform) { Transform[Index].SetLocation(InValue); return true; }, PointData->GetTransformValueRange() )
260     Иначе
260       Если (Name == PCGPointCustomPropertyNames::RotationName)
262         Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FQuat, FPCGPointTransform::ValueRange>>( PointData, [](int32 Index, FQuat& OutValue, const FPCGPointTransform::ValueRange& Transform) { OutValue = Transform[Index].GetRotation(); return true; }, [](int32 Index, const FQuat& InValue, FPCGPointTransform::ValueRange Transform) { Transform[Index].SetRotation(InValue); return true; }, PointData->GetTransformValueRange() )
277       Иначе
277         Если (Name == PCGPointCustomPropertyNames::ScaleName)
279           Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointTransform::ValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointTransform::ValueRange& Transform) { OutValue = Transform[Index].GetScale3D(); return true; }, [](int32 Index, const FVector& InValue, FPCGPointTransform::ValueRange Transform) { Transform[Index].SetScale3D(InValue); return true; }, PointData->GetTransformValueRange() )
295 Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564185"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50102

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 212 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50102(int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ValueRange& BoundsMin, const FPCGPointBoundsMax::ValueRange& BoundsMax)
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — []
213 Записывает в OutValue значение PCGPointHelpers::GetExtents(BoundsMin[Index], BoundsMax[Index])
214 Возвращает true
```

<a id="sym-564186"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50202

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 217 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50202(int32 Index, const FVector& InValue, FPCGPointBoundsMin::ValueRange BoundsMin, FPCGPointBoundsMax::ValueRange BoundsMax)
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — []
218 Вызывает PCGPointHelpers::SetExtents(InValue, BoundsMin[Index], BoundsMax[Index])
219 Возвращает true
```

<a id="sym-564187"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50302

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 230 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50302(int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ValueRange& BoundsMin, const FPCGPointBoundsMax::ValueRange& BoundsMax)
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — []
231 Записывает в OutValue значение PCGPointHelpers::GetLocalCenter(BoundsMin[Index], BoundsMax[Index])
232 Возвращает true
```

<a id="sym-564188"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50402

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 235 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50402(int32 Index, const FVector& InValue, FPCGPointBoundsMin::ValueRange BoundsMin, FPCGPointBoundsMax::ValueRange BoundsMax)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — []
236 Вызывает PCGPointHelpers::SetLocalCenter(InValue, BoundsMin[Index], BoundsMax[Index])
237 Возвращает true
```

<a id="sym-564189"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50502

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 248 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50502(int32 Index, FVector& OutValue, const FPCGPointTransform::ValueRange& Transform)
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — []
249 Записывает в OutValue значение Transform[Index].GetLocation()
250 Возвращает true
```

<a id="sym-564190"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50602

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 253 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50602(int32 Index, const FVector& InValue, FPCGPointTransform::ValueRange Transform)
```

Лямбда AST · строки 253–256

```
252 Захват лямбды — []
254 Вызывает Transform[Index].SetLocation(InValue)
255 Возвращает true
```

<a id="sym-564191"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50702

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 265 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50702(int32 Index, FQuat& OutValue, const FPCGPointTransform::ValueRange& Transform)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — []
266 Записывает в OutValue значение Transform[Index].GetRotation()
267 Возвращает true
```

<a id="sym-564192"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50802

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 270 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50802(int32 Index, const FQuat& InValue, FPCGPointTransform::ValueRange Transform)
```

Лямбда AST · строки 270–273

```
269 Захват лямбды — []
271 Вызывает Transform[Index].SetRotation(InValue)
272 Возвращает true
```

<a id="sym-564193"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50902

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 282 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50902(int32 Index, FVector& OutValue, const FPCGPointTransform::ValueRange& Transform)
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — []
283 Записывает в OutValue значение Transform[Index].GetScale3D()
284 Возвращает true
```

<a id="sym-564194"></a>

## PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50a02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 287 · function

```
PCGBasePointData::CreateCustomPropertyAccessor::__anon9595bde50a02(int32 Index, const FVector& InValue, FPCGPointTransform::ValueRange Transform)
```

Лямбда AST · строки 287–290

```
286 Захват лямбды — []
288 Вызывает Transform[Index].SetScale3D(InValue)
289 Возвращает true
```

<a id="sym-564195"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 298 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGBasePointData::CreateConstCustomPropertyAccessor(const UPCGBasePointData * PointData,FName Name)
```

AST · строки 298–391

```
300 Если (Name == PCGPointCustomPropertyNames::ExtentsName)
302   Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointBoundsMin::ConstValueRange, FPCGPointBoundsMax::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetExtents(BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetConstBoundsMinValueRange(), PointData->GetConstBoundsMaxValueRange() )
313 Иначе
313   Если (Name == PCGPointCustomPropertyNames::LocalCenterName)
315     Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointBoundsMin::ConstValueRange, FPCGPointBoundsMax::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetLocalCenter(BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetConstBoundsMinValueRange(), PointData->GetConstBoundsMaxValueRange() )
326   Иначе
326     Если (Name == PCGPointCustomPropertyNames::PositionName)
328       Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointTransform::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform) { OutValue = Transform[Index].GetLocation(); return true; }, PointData->GetConstTransformValueRange() )
338     Иначе
338       Если (Name == PCGPointCustomPropertyNames::RotationName)
340         Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FQuat, FPCGPointTransform::ConstValueRange>>( PointData, [](int32 Index, FQuat& OutValue, const FPCGPointTransform::ConstValueRange& Transform) { OutValue = Transform[Index].GetRotation(); return true; }, PointData->GetConstTransformValueRange() )
350       Иначе
350         Если (Name == PCGPointCustomPropertyNames::ScaleName)
352           Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointTransform::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform) { OutValue = Transform[Index].GetScale3D(); return true; }, PointData->GetConstTransformValueRange() )
362         Иначе
362           Если (Name == PCGPointCustomPropertyNames::LocalSizeName)
364             Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointBoundsMin::ConstValueRange, FPCGPointBoundsMax::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetLocalSize(BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetConstBoundsMinValueRange(), PointData->GetConstBoundsMaxValueRange() )
375           Иначе
375             Если (Name == PCGPointCustomPropertyNames::ScaledLocalSizeName)
377               Возвращает MakeUnique<FPCGCustomPointPropertyAccessor<FVector, FPCGPointTransform::ConstValueRange, FPCGPointBoundsMin::ConstValueRange, FPCGPointBoundsMax::ConstValueRange>>( PointData, [](int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax) { OutValue = PCGPointHelpers::GetScaledLocalSize(Transform[Index], BoundsMin[Index], BoundsMax[Index]); return true; }, PointData->GetConstTransformValueRange(), PointData->GetConstBoundsMinValueRange(), PointData->GetConstBoundsMaxValueRange() )
390 Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564196"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50b02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 305 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50b02(int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax)
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — []
306 Записывает в OutValue значение PCGPointHelpers::GetExtents(BoundsMin[Index], BoundsMax[Index])
307 Возвращает true
```

<a id="sym-564197"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50c02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 318 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50c02(int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax)
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — []
319 Записывает в OutValue значение PCGPointHelpers::GetLocalCenter(BoundsMin[Index], BoundsMax[Index])
320 Возвращает true
```

<a id="sym-564198"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50d02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 331 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50d02(int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform)
```

Лямбда AST · строки 331–334

```
330 Захват лямбды — []
332 Записывает в OutValue значение Transform[Index].GetLocation()
333 Возвращает true
```

<a id="sym-564199"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50e02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 343 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50e02(int32 Index, FQuat& OutValue, const FPCGPointTransform::ConstValueRange& Transform)
```

Лямбда AST · строки 343–346

```
342 Захват лямбды — []
344 Записывает в OutValue значение Transform[Index].GetRotation()
345 Возвращает true
```

<a id="sym-564200"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50f02

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 355 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde50f02(int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform)
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — []
356 Записывает в OutValue значение Transform[Index].GetScale3D()
357 Возвращает true
```

<a id="sym-564201"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde51002

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 367 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde51002(int32 Index, FVector& OutValue, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax)
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — []
368 Записывает в OutValue значение PCGPointHelpers::GetLocalSize(BoundsMin[Index], BoundsMax[Index])
369 Возвращает true
```

<a id="sym-564202"></a>

## PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde51102

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 380 · function

```
PCGBasePointData::CreateConstCustomPropertyAccessor::__anon9595bde51102(int32 Index, FVector& OutValue, const FPCGPointTransform::ConstValueRange& Transform, const FPCGPointBoundsMin::ConstValueRange& BoundsMin, const FPCGPointBoundsMax::ConstValueRange& BoundsMax)
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — []
381 Записывает в OutValue значение PCGPointHelpers::GetScaledLocalSize(Transform[Index], BoundsMin[Index], BoundsMax[Index])
382 Возвращает true
```

<a id="sym-564203"></a>

## PCGBasePointData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 393 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGBasePointData::CreateStaticAccessor(const UPCGBasePointData * PointData,const FPCGAttributePropertySelector & InSelector,bool bQuiet,bool bConst)
```

AST · строки 393–432

```
395 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor;
397 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property)
399   Объявляет — const FName PropertyName = InSelector.GetPropertyName();
401   Если (const int64 EnumValue = StaticEnum<EPCGPointNativeProperties>()->GetValueByName(PropertyName); EnumValue != INDEX_NONE)
403     Объявляет — const EPCGPointNativeProperties NativeProperty = (EPCGPointNativeProperties)EnumValue;
404     Если (bConst)
406       Записывает в Accessor значение CreateConstPropertyAccessor(PointData, NativeProperty, bQuiet)
408     Иначе
410       Записывает в Accessor значение CreatePropertyAccessor(const_cast<UPCGBasePointData*>(PointData), NativeProperty, bQuiet)
413   Иначе
413     Если (PCGPointCustomPropertyNames::IsCustomPropertyName(PropertyName))
415       Если (bConst)
417         Записывает в Accessor значение CreateConstCustomPropertyAccessor(PointData, PropertyName)
419       Иначе
421         Записывает в Accessor значение CreateCustomPropertyAccessor(const_cast<UPCGBasePointData*>(PointData), PropertyName)
425 Иначе
425   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute && !bConst)
428     Вызывает const_cast<UPCGBasePointData*>(PointData)->AllocateProperties(EPCGPointNativeProperties::MetadataEntry)
431 Возвращает Accessor
```

<a id="sym-564204"></a>

## PCGBasePointData::IsValidRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 435 · function

```
bool PCGBasePointData::IsValidRange(const FPCGPointInputRange & Range,const typename TPCGPointNativeProperty<PointProperty>::ConstValueRange & ValueRange)
```

AST · строки 435–438

```
437 Возвращает Range.RangeSize > 0 && ValueRange.IsValidIndex(Range.RangeStartIndex) && ValueRange.IsValidIndex(Range.RangeStartIndex + Range.RangeSize - 1)
```

<a id="sym-564205"></a>

## PCGBasePointData::GetInputRangeValues

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 441 · function

```
TArray<typename TPCGPointNativeProperty<PointProperty>::Type> PCGBasePointData::GetInputRangeValues(const FPCGPointInputRange & Range)
```

AST · строки 441–466

```
443 Если (!Range.PointData)
445   Вызывает UE_LOGF(LogPCG, Error, "GetInputRangeValues '%ls' called with invalid point data.", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty))
446   Возвращает {}
449 Объявляет — const typename TPCGPointNativeProperty<PointProperty>::ConstValueRange ValueRange = Range.PointData->GetConstValueRange<PointProperty>();
451 Если (!PCGBasePointData::IsValidRange<PointProperty>(Range, ValueRange))
453   Вызывает UE_LOGF(LogPCG, Error, "GetInputRangeValues '%ls' called with input range [%d, %d[ when valid range is [0, %d].", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty), Range.RangeStartIndex, Range.RangeSize, Range.PointData->GetNumPoints()-1)
454   Возвращает {}
457 Объявляет — TArray<typename TPCGPointNativeProperty<PointProperty>::Type> Values;
458 Вызывает Values.Reserve(Range.RangeSize)
460 Цикл — for (int32 Index = 0; Index < Range.RangeSize; ++Index)
462   Вызывает Values.Add(ValueRange[Range.RangeStartIndex + Index])
465 Возвращает Values
```

<a id="sym-564206"></a>

## PCGBasePointData::IsValidRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 469 · function

```
bool PCGBasePointData::IsValidRange(const FPCGPointOutputRange & Range,const typename TPCGPointNativeProperty<PointProperty>::ValueRange & ValueRange)
```

AST · строки 469–472

```
471 Возвращает Range.RangeSize > 0 && ValueRange.IsValidIndex(Range.RangeStartIndex) && ValueRange.IsValidIndex(Range.RangeStartIndex + Range.RangeSize - 1)
```

<a id="sym-564207"></a>

## PCGBasePointData::SetOutputRangeValues

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 475 · function

```
void PCGBasePointData::SetOutputRangeValues(FPCGPointOutputRange & Range,const TArray<typename TPCGPointNativeProperty<PointProperty>::Type> & Values)
```

AST · строки 475–507

```
477 Если (!IsValid(Range.PointData))
479   Вызывает UE_LOGF(LogPCG, Error, "SetOutputRangeValues '%ls' called with invalid point data.", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty))
480   Завершает вызов без значения
483 Если (!EnumHasAnyFlags(Range.PointData->GetAllocatedProperties(/*bWithInheritance=*/false), PointProperty))
485   Вызывает UE_LOGF(LogPCG, Error, "SetOutputRangeValues '%ls' called on non-allocated property.", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty))
486   Завершает вызов без значения
489 Объявляет — typename TPCGPointNativeProperty<PointProperty>::ValueRange ValueRange = Range.PointData->GetValueRange<PointProperty>(/*bAllocate=*/false);
491 Если (!PCGBasePointData::IsValidRange<PointProperty>(Range, ValueRange))
493   Вызывает UE_LOGF(LogPCG, Error, "SetOutputRangeValues '%ls' called with output range [%d, %d[ when valid range is [0, %d].", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty), Range.RangeStartIndex, Range.RangeSize, Range.PointData->GetNumPoints()-1)
494   Завершает вызов без значения
497 Если (Values.Num() > Range.RangeSize)
499   Вызывает UE_LOGF(LogPCG, Error, "SetOutputRangeValues '%ls' called with invalid values array size '%d' when max array size '%d'.", *StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)PointProperty), Values.Num(), Range.RangeSize)
500   Завершает вызов без значения
503 Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
505   Записывает в ValueRange[Range.RangeStartIndex + Index] значение Values[Index]
```

<a id="sym-564208"></a>

## FPCGDataTypeInfoPoint::SupportsConversionTo

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 510 · function

```
bool FPCGDataTypeInfoPoint::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

AST · строки 510–526

```
513 Если (OutputType.IsSameType(EPCGDataType::Param))
515   Если (OptionalOutConversionSettings)
517     Записывает в *OptionalOutConversionSettings значение UPCGConvertToAttributeSetSettings::StaticClass()
520   Возвращает true
522 Иначе
524   Возвращает FPCGDataTypeInfoConcrete::SupportsConversionTo(ThisType, OutputType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-564209"></a>

## UPCGBasePointData::UPCGBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 528 · function

```
UPCGBasePointData::UPCGBasePointData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 528–538

```
529 Инициализирует — : Super(ObjectInitializer)
531 Вызывает check(Metadata)
532 Вызывает Metadata->SetupDomain(PCGMetadataDomainID::Elements, /*bIsDefault=*/true)
535 Объявляет — FPCGAttributePropertySelector DefaultSelector;
536 Вызывает DefaultSelector.SetPointProperty(EPCGPointProperties::Position)
537 Вызывает UPCGSpatialData::SetLastSelector(DefaultSelector)
```

<a id="sym-564210"></a>

## UPCGBasePointData::GetPointAccessorMethods

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 540 · function

```
FPCGAttributeAccessorMethods UPCGBasePointData::GetPointAccessorMethods()
```

AST · строки 540–595

```
542 Объявляет — auto CreateAccessorFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) { return PCGBasePointData::CreateStaticAccessor(CastChecked<UPCGBasePointData>(InData), InSelector, bQuiet, false); };
547 Объявляет — auto CreateConstAccessorFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessor> { return PCGBasePointData::CreateStaticAccessor(CastChecked<UPCGBasePointData>(InData), InSelector, bQuiet, true); };
552 Объявляет — auto CreateAccessorKeysFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessorKeys> { const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector); if (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) { UPCGBasePointData* PointData = CastChecked<UPCGBasePointData>(InData); // If we know the keys are used with a selector of an attribute, allocate the entries. return MakeUnique<FPCGAttributeAccessorKeysPointIndices>(PointData, /*bAllocateMetadataEntries=*/InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute); } else { return {}; } };
568 Объявляет — auto CreateConstAccessorKeysFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessorKeys> { const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector); if (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) { const UPCGBasePointData* PointData = CastChecked<UPCGBasePointData>(InData); return MakeUnique<const FPCGAttributeAccessorKeysPointIndices>(PointData); } else { return {}; } };
582 Объявляет — FPCGAttributeAccessorMethods Methods { .CreateAccessorFunc = CreateAccessorFunc, .CreateConstAccessorFunc = CreateConstAccessorFunc, .CreateAccessorKeysFunc = CreateAccessorKeysFunc, .CreateConstAccessorKeysFunc = CreateConstAccessorKeysFunc };
590 Ветка препроцессора — #if WITH_EDITOR
591   Вызывает Methods.FillSelectorMenuEntryFromEnum<EPCGPointProperties>({LOCTEXT("PointSelectorMenuEntry", "Point")})
594 Возвращает Methods
```

<a id="sym-564211"></a>

## UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51202

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 543 · function

```
UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51202(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — []
544 Возвращает PCGBasePointData::CreateStaticAccessor(CastChecked<UPCGBasePointData>(InData), InSelector, bQuiet, false)
```

<a id="sym-564212"></a>

## UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51302

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 548 · function

```
TUniquePtr<const IPCGAttributeAccessor> UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51302(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 548–550

```
547 Захват лямбды — []
549 Возвращает PCGBasePointData::CreateStaticAccessor(CastChecked<UPCGBasePointData>(InData), InSelector, bQuiet, true)
```

<a id="sym-564213"></a>

## UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51402

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 553 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51402(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 553–566

```
552 Захват лямбды — []
554 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
555 Если (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements)
557   Объявляет — UPCGBasePointData* PointData = CastChecked<UPCGBasePointData>(InData);
560   Возвращает MakeUnique<FPCGAttributeAccessorKeysPointIndices>(PointData, /*bAllocateMetadataEntries=*/InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute)
562 Иначе
564   Возвращает {}
```

<a id="sym-564214"></a>

## UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51502

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 569 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGBasePointData::GetPointAccessorMethods::__anon9595bde51502(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 569–580

```
568 Захват лямбды — []
570 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
571 Если (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements)
573   Объявляет — const UPCGBasePointData* PointData = CastChecked<UPCGBasePointData>(InData);
574   Возвращает MakeUnique<const FPCGAttributeAccessorKeysPointIndices>(PointData)
576 Иначе
578   Возвращает {}
```

<a id="sym-564215"></a>

## UPCGBasePointData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 597 · function

```
FBox UPCGBasePointData::GetBounds() const
```

AST · строки 597–602

```
599 Вызывает RecomputeBoundsIfNeeded()
601 Возвращает Bounds
```

<a id="sym-564216"></a>

## UPCGBasePointData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 604 · function

```
void UPCGBasePointData::CopyPropertiesTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

AST · строки 604–677

```
606 Если (EPCGPointNativeProperties::None == Properties || Count <= 0)
608   Завершает вызов без значения
611 Объявляет — const TConstPCGValueRange<FTransform> FromTransformRange = GetConstTransformValueRange();
612 Объявляет — const TConstPCGValueRange<float> FromSteepnessRange = GetConstSteepnessValueRange();
613 Объявляет — const TConstPCGValueRange<float> FromDensityRange = GetConstDensityValueRange();
614 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMinRange = GetConstBoundsMinValueRange();
615 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMaxRange = GetConstBoundsMaxValueRange();
616 Объявляет — const TConstPCGValueRange<FVector4> FromColorRange = GetConstColorValueRange();
617 Объявляет — const TConstPCGValueRange<int64> FromMetadataEntryRange = GetConstMetadataEntryValueRange();
618 Объявляет — const TConstPCGValueRange<int32> FromSeedRange = GetConstSeedValueRange();
620 Вызывает To->AllocateProperties(Properties)
622 Объявляет — TPCGValueRange<FTransform> ToTransformRange = To->GetTransformValueRange(/*bAllocate=*/false);
623 Объявляет — TPCGValueRange<float> ToSteepnessRange = To->GetSteepnessValueRange(/*bAllocate=*/false);
624 Объявляет — TPCGValueRange<float> ToDensityRange = To->GetDensityValueRange(/*bAllocate=*/false);
625 Объявляет — TPCGValueRange<FVector> ToBoundsMinRange = To->GetBoundsMinValueRange(/*bAllocate=*/false);
626 Объявляет — TPCGValueRange<FVector> ToBoundsMaxRange = To->GetBoundsMaxValueRange(/*bAllocate=*/false);
627 Объявляет — TPCGValueRange<FVector4> ToColorRange = To->GetColorValueRange(/*bAllocate=*/false);
628 Объявляет — TPCGValueRange<int64> ToMetadataEntryRange = To->GetMetadataEntryValueRange(/*bAllocate=*/false);
629 Объявляет — TPCGValueRange<int32> ToSeedRange = To->GetSeedValueRange(/*bAllocate=*/false);
631 Вызывает check(ReadStartIndex + Count <= GetNumPoints() && WriteStartIndex + Count <= To->GetNumPoints())
633 Если (EPCGPointNativeProperties::All == Properties)
635   Цикл — for (int32 Index = 0; Index < Count; ++Index)
637     Объявляет — const int32 ReadIndex = ReadStartIndex + Index;
638     Объявляет — const int32 WriteIndex = WriteStartIndex + Index;
640     Записывает в ToTransformRange[WriteIndex] значение FromTransformRange[ReadIndex]
641     Записывает в ToDensityRange[WriteIndex] значение FromDensityRange[ReadIndex]
642     Записывает в ToBoundsMinRange[WriteIndex] значение FromBoundsMinRange[ReadIndex]
643     Записывает в ToBoundsMaxRange[WriteIndex] значение FromBoundsMaxRange[ReadIndex]
644     Записывает в ToColorRange[WriteIndex] значение FromColorRange[ReadIndex]
645     Записывает в ToSteepnessRange[WriteIndex] значение FromSteepnessRange[ReadIndex]
646     Записывает в ToSeedRange[WriteIndex] значение FromSeedRange[ReadIndex]
647     Записывает в ToMetadataEntryRange[WriteIndex] значение FromMetadataEntryRange[ReadIndex]
650 Иначе
652   Объявляет — auto CopyRangeIf = [ReadStartIndex, WriteStartIndex, Count, Properties]<typename T>(TPCGValueRange<T>& ToRange, const TConstPCGValueRange<T>& FromRange, EPCGPointNativeProperties Property) { if (EnumHasAllFlags(Properties, Property)) { for (int32 Index = 0; Index < Count; ++Index) { const int32 ReadIndex = ReadStartIndex + Index; const int32 WriteIndex = WriteStartIndex + Index; ToRange[WriteIndex] = FromRange[ReadIndex]; } } };
666   Вызывает CopyRangeIf(ToTransformRange, FromTransformRange, EPCGPointNativeProperties::Transform)
667   Вызывает CopyRangeIf(ToDensityRange, FromDensityRange, EPCGPointNativeProperties::Density)
668   Вызывает CopyRangeIf(ToBoundsMinRange, FromBoundsMinRange, EPCGPointNativeProperties::BoundsMin)
669   Вызывает CopyRangeIf(ToBoundsMaxRange, FromBoundsMaxRange, EPCGPointNativeProperties::BoundsMax)
670   Вызывает CopyRangeIf(ToColorRange, FromColorRange, EPCGPointNativeProperties::Color)
671   Вызывает CopyRangeIf(ToSteepnessRange, FromSteepnessRange, EPCGPointNativeProperties::Steepness)
672   Вызывает CopyRangeIf(ToSeedRange, FromSeedRange, EPCGPointNativeProperties::Seed)
673   Вызывает CopyRangeIf(ToMetadataEntryRange, FromMetadataEntryRange, EPCGPointNativeProperties::MetadataEntry)
676 Вызывает To->DirtyCache()
```

<a id="sym-564217"></a>

## UPCGBasePointData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 679 · function

```
void UPCGBasePointData::CopyPropertiesTo(UPCGBasePointData * To,const TArrayView<const int32> & ReadIndices,const TArrayView<const int32> & WriteIndices,EPCGPointNativeProperties Properties) const
```

AST · строки 679–733

```
681 Если (EPCGPointNativeProperties::None == Properties || ReadIndices.Num() == 0 || ReadIndices.Num() != WriteIndices.Num())
683   Вызывает check(ReadIndices.Num() == WriteIndices.Num())
684   Завершает вызов без значения
687 Объявляет — const int32 Count = ReadIndices.Num();
689 Объявляет — const TConstPCGValueRange<FTransform> FromTransformRange = GetConstTransformValueRange();
690 Объявляет — const TConstPCGValueRange<float> FromSteepnessRange = GetConstSteepnessValueRange();
691 Объявляет — const TConstPCGValueRange<float> FromDensityRange = GetConstDensityValueRange();
692 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMinRange = GetConstBoundsMinValueRange();
693 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMaxRange = GetConstBoundsMaxValueRange();
694 Объявляет — const TConstPCGValueRange<FVector4> FromColorRange = GetConstColorValueRange();
695 Объявляет — const TConstPCGValueRange<int64> FromMetadataEntryRange = GetConstMetadataEntryValueRange();
696 Объявляет — const TConstPCGValueRange<int32> FromSeedRange = GetConstSeedValueRange();
698 Вызывает To->AllocateProperties(Properties)
700 Объявляет — TPCGValueRange<FTransform> ToTransformRange = To->GetTransformValueRange(/*bAllocate=*/false);
701 Объявляет — TPCGValueRange<float> ToSteepnessRange = To->GetSteepnessValueRange(/*bAllocate=*/false);
702 Объявляет — TPCGValueRange<float> ToDensityRange = To->GetDensityValueRange(/*bAllocate=*/false);
703 Объявляет — TPCGValueRange<FVector> ToBoundsMinRange = To->GetBoundsMinValueRange(/*bAllocate=*/false);
704 Объявляет — TPCGValueRange<FVector> ToBoundsMaxRange = To->GetBoundsMaxValueRange(/*bAllocate=*/false);
705 Объявляет — TPCGValueRange<FVector4> ToColorRange = To->GetColorValueRange(/*bAllocate=*/false);
706 Объявляет — TPCGValueRange<int64> ToMetadataEntryRange = To->GetMetadataEntryValueRange(/*bAllocate=*/false);
707 Объявляет — TPCGValueRange<int32> ToSeedRange = To->GetSeedValueRange(/*bAllocate=*/false);
709 Объявляет — auto CopyRangeIf = [&ReadIndices, &WriteIndices, Properties, Count]<typename T>(TPCGValueRange<T>& ToRange, const TConstPCGValueRange<T>& FromRange, EPCGPointNativeProperties Property) { if (EnumHasAllFlags(Properties, Property)) { for (int32 Index = 0; Index < Count; ++Index) { const int32& ReadIndex = ReadIndices[Index]; const int32& WriteIndex = WriteIndices[Index]; ToRange[WriteIndex] = FromRange[ReadIndex]; } } };
723 Вызывает CopyRangeIf(ToTransformRange, FromTransformRange, EPCGPointNativeProperties::Transform)
724 Вызывает CopyRangeIf(ToDensityRange, FromDensityRange, EPCGPointNativeProperties::Density)
725 Вызывает CopyRangeIf(ToBoundsMinRange, FromBoundsMinRange, EPCGPointNativeProperties::BoundsMin)
726 Вызывает CopyRangeIf(ToBoundsMaxRange, FromBoundsMaxRange, EPCGPointNativeProperties::BoundsMax)
727 Вызывает CopyRangeIf(ToColorRange, FromColorRange, EPCGPointNativeProperties::Color)
728 Вызывает CopyRangeIf(ToSteepnessRange, FromSteepnessRange, EPCGPointNativeProperties::Steepness)
729 Вызывает CopyRangeIf(ToSeedRange, FromSeedRange, EPCGPointNativeProperties::Seed)
730 Вызывает CopyRangeIf(ToMetadataEntryRange, FromMetadataEntryRange, EPCGPointNativeProperties::MetadataEntry)
732 Вызывает To->DirtyCache()
```

<a id="sym-564218"></a>

## UPCGBasePointData::CopyPointsTo

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 735 · function

```
void UPCGBasePointData::CopyPointsTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count) const
```

Передаёт управление CopyPropertiesTo с аргументами To, ReadStartIndex, WriteStartIndex, Count, EPCGPointNativeProperties::All. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает CopyPropertiesTo(To, ReadStartIndex, WriteStartIndex, Count, EPCGPointNativeProperties::All)
```

<a id="sym-564219"></a>

## UPCGBasePointData::CopyPointsTo

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 740 · function

```
void UPCGBasePointData::CopyPointsTo(UPCGBasePointData * To,const TArrayView<const int32> & ReadIndices,const TArrayView<const int32> & WriteIndices) const
```

Передаёт управление CopyPropertiesTo с аргументами To, ReadIndices, WriteIndices, EPCGPointNativeProperties::All. Сам вызов записан как отдельная инструкция.

AST · строки 740–743

```
742 Вызывает CopyPropertiesTo(To, ReadIndices, WriteIndices, EPCGPointNativeProperties::All)
```

<a id="sym-564220"></a>

## UPCGBasePointData::BP_SetPointsFrom

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 745 · function

```
void UPCGBasePointData::BP_SetPointsFrom(const UPCGBasePointData * InData,const TArray<int32> & InDataIndices)
```

Возвращает результат SetPoints с аргументами InData, this, InDataIndices, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает SetPoints(InData, this, InDataIndices, false)
```

<a id="sym-564221"></a>

## UPCGBasePointData::SetPointsFrom

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 750 · function

```
void UPCGBasePointData::SetPointsFrom(const UPCGBasePointData * InData,const TArrayView<const int32> & InDataIndices)
```

Возвращает результат SetPoints с аргументами InData, this, InDataIndices, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает SetPoints(InData, this, InDataIndices, false)
```

<a id="sym-564222"></a>

## UPCGBasePointData::SetPoints

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 755 · function

```
void UPCGBasePointData::SetPoints(const UPCGBasePointData * From,UPCGBasePointData * To,const TArrayView<const int32> & InDataIndices,bool bCopyAll)
```

AST · строки 755–803

```
757 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGBasePointData::SetPoints)
758 Вызывает check(From)
760 Объявляет — const int32 NumPoints = bCopyAll ? From->GetNumPoints() : InDataIndices.Num();
761 Вызывает To->SetNumPoints(NumPoints, /*bInitializeValues=*/false)
762 Вызывает To->AllocateProperties(From->GetAllocatedProperties())
764 Если (NumPoints == 0)
766   Вызывает To->DirtyCache()
767   Завершает вызов без значения
770 Объявляет — const TConstPCGValueRange<FTransform> FromTransformRange = From->GetConstTransformValueRange();
771 Объявляет — const TConstPCGValueRange<float> FromSteepnessRange = From->GetConstSteepnessValueRange();
772 Объявляет — const TConstPCGValueRange<float> FromDensityRange = From->GetConstDensityValueRange();
773 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMinRange = From->GetConstBoundsMinValueRange();
774 Объявляет — const TConstPCGValueRange<FVector> FromBoundsMaxRange = From->GetConstBoundsMaxValueRange();
775 Объявляет — const TConstPCGValueRange<FVector4> FromColorRange = From->GetConstColorValueRange();
776 Объявляет — const TConstPCGValueRange<int64> FromMetadataEntryRange = From->GetConstMetadataEntryValueRange();
777 Объявляет — const TConstPCGValueRange<int32> FromSeedRange = From->GetConstSeedValueRange();
779 Объявляет — TPCGValueRange<FTransform> ToTransformRange = To->GetTransformValueRange(/*bAllocate=*/false);
780 Объявляет — TPCGValueRange<float> ToSteepnessRange = To->GetSteepnessValueRange(/*bAllocate=*/false);
781 Объявляет — TPCGValueRange<float> ToDensityRange = To->GetDensityValueRange(/*bAllocate=*/false);
782 Объявляет — TPCGValueRange<FVector> ToBoundsMinRange = To->GetBoundsMinValueRange(/*bAllocate=*/false);
783 Объявляет — TPCGValueRange<FVector> ToBoundsMaxRange = To->GetBoundsMaxValueRange(/*bAllocate=*/false);
784 Объявляет — TPCGValueRange<FVector4> ToColorRange = To->GetColorValueRange(/*bAllocate=*/false);
785 Объявляет — TPCGValueRange<int64> ToMetadataEntryRange = To->GetMetadataEntryValueRange(/*bAllocate=*/false);
786 Объявляет — TPCGValueRange<int32> ToSeedRange = To->GetSeedValueRange(/*bAllocate=*/false);
788 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
790   Объявляет — const int32 PointIndex = bCopyAll ? Index : InDataIndices[Index];
792   Записывает в ToTransformRange[Index] значение FromTransformRange[PointIndex]
793   Записывает в ToSteepnessRange[Index] значение FromSteepnessRange[PointIndex]
794   Записывает в ToDensityRange[Index] значение FromDensityRange[PointIndex]
795   Записывает в ToBoundsMinRange[Index] значение FromBoundsMinRange[PointIndex]
796   Записывает в ToBoundsMaxRange[Index] значение FromBoundsMaxRange[PointIndex]
797   Записывает в ToColorRange[Index] значение FromColorRange[PointIndex]
798   Записывает в ToMetadataEntryRange[Index] значение FromMetadataEntryRange[PointIndex]
799   Записывает в ToSeedRange[Index] значение FromSeedRange[PointIndex]
802 Вызывает To->DirtyCache()
```

<a id="sym-564223"></a>

## UPCGBasePointData::RecomputeBounds

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 805 · function

```
void UPCGBasePointData::RecomputeBounds() const
```

AST · строки 805–827

```
807 Объявляет — PCG::TScopeLock Lock(CachedDataLock);
808 Если (!bBoundsAreDirty)
810   Завершает вызов без значения
813 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
814 Объявляет — const TConstPCGValueRange<float> SteepnessRange = GetConstSteepnessValueRange();
815 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
816 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
818 Объявляет — FBox NewBounds(EForceInit::ForceInit);
819 Цикл — for (int32 PointIndex = 0; PointIndex < GetNumPoints(); ++PointIndex)
821   Объявляет — FBoxSphereBounds PointBounds = PCGPointHelpers::GetDensityBounds(TransformRange[PointIndex], SteepnessRange[PointIndex], BoundsMinRange[PointIndex], BoundsMaxRange[PointIndex]);
822   Обновляет NewBounds операцией += с FBox::BuildAABB(PointBounds.Origin, PointBounds.BoxExtent)
825 Записывает в Bounds значение NewBounds
826 Записывает в bBoundsAreDirty значение false
```

<a id="sym-564224"></a>

## UPCGBasePointData::GetPointOctree

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 829 · function

```
const PCGPointOctree::FPointOctree & UPCGBasePointData::GetPointOctree() const
```

Границы Ctags · строки 829–835

```
831 Вызывает RebuildOctreeIfNeeded()
833 Вызывает check(PCGPointOctree)
834 Возвращает *PCGPointOctree
```

<a id="sym-564225"></a>

## UPCGBasePointData::RebuildOctree

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 837 · function

```
void UPCGBasePointData::RebuildOctree() const
```

AST с фрагментами · строки 837–873

```
839 Объявляет — PCG::TScopeLock Lock(CachedDataLock);
840 Если (!bOctreeIsDirty && PCGPointOctree.IsValid())
842   Завершает вызов без значения
845 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGBasePointData::RebuildOctree)
847 Объявляет — FBox PointBounds = GetBounds();
848 Объявляет — const bool bHasInvalidBounds = PointBounds.ContainsNaN();
850 Если (bHasInvalidBounds)
852   Вызывает UE_LOGF(LogPCG, Error, "Invalid bounds in the point data makes it impossible to create a valid Octree.")
853   Записывает в PointBounds значение FBox(EForceInit::ForceInit)
856 Объявляет — PCGPointOctree::FPointOctree NewOctree(PointBounds.GetCenter(), PointBounds.GetExtent().Length());
858 Если (!bHasInvalidBounds)
860   Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
861   Объявляет — const TConstPCGValueRange<float> SteepnessRange = GetConstSteepnessValueRange();
862   Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
863   Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
865   Цикл — for (int32 PointIndex = 0; PointIndex < GetNumPoints(); ++PointIndex)
867     Вызывает NewOctree.AddElement(PCGPointOctree::FPointRef(PointIndex, PCGPointHelpers::GetDensityBounds(TransformRange[PointIndex], SteepnessRange[PointIndex], BoundsMinRange[PointIndex], BoundsMaxRange[PointIndex])))
871 Записывает в PCGPointOctree значение MakeUnique<PCGPointOctree::FPointOctree>(MoveTemp(NewOctree))
872 Записывает в bOctreeIsDirty значение false
```

<a id="sym-564226"></a>

## UPCGBasePointData::SetTransform

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 875 · function

```
void UPCGBasePointData::SetTransform(const FPCGPointTransform::Type & InTransform)
```

AST · строки 875–878

```
877 Вызывает SetPointPropertyValues<FPCGPointTransform::EnumValue>(InTransform)
```

<a id="sym-564227"></a>

## UPCGBasePointData::SetDensity

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 880 · function

```
void UPCGBasePointData::SetDensity(FPCGPointDensity::Type InDensity)
```

AST · строки 880–883

```
882 Вызывает SetPointPropertyValues<FPCGPointDensity::EnumValue>(InDensity)
```

<a id="sym-564228"></a>

## UPCGBasePointData::SetBoundsMin

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 885 · function

```
void UPCGBasePointData::SetBoundsMin(const FPCGPointBoundsMin::Type & InBoundsMin)
```

AST · строки 885–888

```
887 Вызывает SetPointPropertyValues<FPCGPointBoundsMin::EnumValue>(InBoundsMin)
```

<a id="sym-564229"></a>

## UPCGBasePointData::SetBoundsMax

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 890 · function

```
void UPCGBasePointData::SetBoundsMax(const FPCGPointBoundsMax::Type & InBoundsMax)
```

AST · строки 890–893

```
892 Вызывает SetPointPropertyValues<FPCGPointBoundsMax::EnumValue>(InBoundsMax)
```

<a id="sym-564230"></a>

## UPCGBasePointData::SetColor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 895 · function

```
void UPCGBasePointData::SetColor(const FPCGPointColor::Type & InColor)
```

AST · строки 895–898

```
897 Вызывает SetPointPropertyValues<FPCGPointColor::EnumValue>(InColor)
```

<a id="sym-564231"></a>

## UPCGBasePointData::SetSteepness

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 900 · function

```
void UPCGBasePointData::SetSteepness(FPCGPointSteepness::Type InSteepness)
```

AST · строки 900–903

```
902 Вызывает SetPointPropertyValues<FPCGPointSteepness::EnumValue>(InSteepness)
```

<a id="sym-564232"></a>

## UPCGBasePointData::SetSeed

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 905 · function

```
void UPCGBasePointData::SetSeed(FPCGPointSeed::Type InSeed)
```

AST · строки 905–908

```
907 Вызывает SetPointPropertyValues<FPCGPointSeed::EnumValue>(InSeed)
```

<a id="sym-564233"></a>

## UPCGBasePointData::SetMetadataEntry

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 910 · function

```
void UPCGBasePointData::SetMetadataEntry(FPCGPointMetadataEntry::Type InMetadataEntry)
```

AST · строки 910–913

```
912 Вызывает SetPointPropertyValues<FPCGPointMetadataEntry::EnumValue>(InMetadataEntry)
```

<a id="sym-564234"></a>

## UPCGBasePointData::SetExtents

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 915 · function

```
void UPCGBasePointData::SetExtents(const FVector & InExtents)
```

AST · строки 915–938

```
919 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
920 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
922 Вызывает check(BoundsMinRange.Num() == BoundsMaxRange.Num())
924 Если (BoundsMinRange.ViewNum() != BoundsMaxRange.ViewNum())
926   Вызывает AllocateProperties(EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax)
931 Объявляет — TPCGValueRange<FVector> BoundsMinRange = GetBoundsMinValueRange(/*bAllocate=*/false);
932 Объявляет — TPCGValueRange<FVector> BoundsMaxRange = GetBoundsMaxValueRange(/*bAllocate=*/false);
934 Цикл — for (int32 PointIndex = 0; PointIndex < BoundsMinRange.ViewNum(); ++PointIndex)
936   Вызывает PCGPointHelpers::SetExtents(InExtents, BoundsMinRange[PointIndex], BoundsMaxRange[PointIndex])
```

<a id="sym-564235"></a>

## UPCGBasePointData::SetLocalCenter

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 940 · function

```
void UPCGBasePointData::SetLocalCenter(const FVector & InLocalCenter)
```

AST · строки 940–963

```
944 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
945 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
947 Вызывает check(BoundsMinRange.Num() == BoundsMaxRange.Num())
949 Если (BoundsMinRange.ViewNum() != BoundsMaxRange.ViewNum())
951   Вызывает AllocateProperties(EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax)
956 Объявляет — TPCGValueRange<FVector> BoundsMinRange = GetBoundsMinValueRange(/*bAllocate=*/false);
957 Объявляет — TPCGValueRange<FVector> BoundsMaxRange = GetBoundsMaxValueRange(/*bAllocate=*/false);
959 Цикл — for (int32 PointIndex = 0; PointIndex < BoundsMinRange.ViewNum(); ++PointIndex)
961   Вызывает PCGPointHelpers::SetLocalCenter(InLocalCenter, BoundsMinRange[PointIndex], BoundsMaxRange[PointIndex])
```

<a id="sym-564236"></a>

## UPCGBasePointData::GetTransform

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 965 · function

```
const FPCGPointTransform::Type & UPCGBasePointData::GetTransform(int32 InPointIndex) const
```

Границы Ctags · строки 965–968

```
967 Возвращает GetPointPropertyValue<FPCGPointTransform::EnumValue>(InPointIndex)
```

<a id="sym-564237"></a>

## UPCGBasePointData::GetDensity

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 970 · function

```
const FPCGPointDensity::Type & UPCGBasePointData::GetDensity(int32 InPointIndex) const
```

Границы Ctags · строки 970–973

```
972 Возвращает GetPointPropertyValue<FPCGPointDensity::EnumValue>(InPointIndex)
```

<a id="sym-564238"></a>

## UPCGBasePointData::GetBoundsMin

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 975 · function

```
const FPCGPointBoundsMin::Type & UPCGBasePointData::GetBoundsMin(int32 InPointIndex) const
```

Границы Ctags · строки 975–978

```
977 Возвращает GetPointPropertyValue<FPCGPointBoundsMin::EnumValue>(InPointIndex)
```

<a id="sym-564239"></a>

## UPCGBasePointData::GetBoundsMax

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 980 · function

```
const FPCGPointBoundsMax::Type & UPCGBasePointData::GetBoundsMax(int32 InPointIndex) const
```

Границы Ctags · строки 980–983

```
982 Возвращает GetPointPropertyValue<FPCGPointBoundsMax::EnumValue>(InPointIndex)
```

<a id="sym-564240"></a>

## UPCGBasePointData::GetColor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 985 · function

```
const FPCGPointColor::Type & UPCGBasePointData::GetColor(int32 InPointIndex) const
```

Границы Ctags · строки 985–988

```
987 Возвращает GetPointPropertyValue<FPCGPointColor::EnumValue>(InPointIndex)
```

<a id="sym-564241"></a>

## UPCGBasePointData::GetSteepness

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 990 · function

```
const FPCGPointSteepness::Type & UPCGBasePointData::GetSteepness(int32 InPointIndex) const
```

Границы Ctags · строки 990–993

```
992 Возвращает GetPointPropertyValue<FPCGPointSteepness::EnumValue>(InPointIndex)
```

<a id="sym-564242"></a>

## UPCGBasePointData::GetSeed

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 995 · function

```
const FPCGPointSeed::Type & UPCGBasePointData::GetSeed(int32 InPointIndex) const
```

Границы Ctags · строки 995–998

```
997 Возвращает GetPointPropertyValue<FPCGPointSeed::EnumValue>(InPointIndex)
```

<a id="sym-564243"></a>

## UPCGBasePointData::GetMetadataEntry

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1000 · function

```
const FPCGPointMetadataEntry::Type & UPCGBasePointData::GetMetadataEntry(int32 InPointIndex) const
```

Границы Ctags · строки 1000–1003

```
1002 Возвращает GetPointPropertyValue<FPCGPointMetadataEntry::EnumValue>(InPointIndex)
```

<a id="sym-564244"></a>

## UPCGBasePointData::GetDensityBounds

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1005 · function

```
FBoxSphereBounds UPCGBasePointData::GetDensityBounds(int32 InPointIndex) const
```

AST · строки 1005–1013

```
1007 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
1008 Объявляет — const TConstPCGValueRange<float> SteepnessRange = GetConstSteepnessValueRange();
1009 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1010 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1012 Возвращает PCGPointHelpers::GetDensityBounds(TransformRange[InPointIndex], SteepnessRange[InPointIndex], BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564245"></a>

## UPCGBasePointData::GetLocalDensityBounds

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1015 · function

```
FBox UPCGBasePointData::GetLocalDensityBounds(int32 InPointIndex) const
```

AST · строки 1015–1022

```
1017 Объявляет — const TConstPCGValueRange<float> SteepnessRange = GetConstSteepnessValueRange();
1018 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1019 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1021 Возвращает PCGPointHelpers::GetLocalDensityBounds(SteepnessRange[InPointIndex], BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564246"></a>

## UPCGBasePointData::GetLocalBounds

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1024 · function

```
FBox UPCGBasePointData::GetLocalBounds(int32 InPointIndex) const
```

AST · строки 1024–1030

```
1026 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1027 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1029 Возвращает PCGPointHelpers::GetLocalBounds(BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564247"></a>

## UPCGBasePointData::GetLocalCenter

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1032 · function

```
FVector UPCGBasePointData::GetLocalCenter(int32 InPointIndex) const
```

AST · строки 1032–1038

```
1034 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1035 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1037 Возвращает PCGPointHelpers::GetLocalCenter(BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564248"></a>

## UPCGBasePointData::GetExtents

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1040 · function

```
FVector UPCGBasePointData::GetExtents(int32 InPointIndex) const
```

AST · строки 1040–1046

```
1042 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1043 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1045 Возвращает PCGPointHelpers::GetExtents(BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564249"></a>

## UPCGBasePointData::GetScaledExtents

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1048 · function

```
FVector UPCGBasePointData::GetScaledExtents(int32 InPointIndex) const
```

AST · строки 1048–1055

```
1050 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
1051 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1052 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1054 Возвращает PCGPointHelpers::GetScaledExtents(TransformRange[InPointIndex], BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564250"></a>

## UPCGBasePointData::GetLocalSize

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1057 · function

```
FVector UPCGBasePointData::GetLocalSize(int32 InPointIndex) const
```

AST · строки 1057–1063

```
1059 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1060 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1062 Возвращает PCGPointHelpers::GetLocalSize(BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564251"></a>

## UPCGBasePointData::GetScaledLocalSize

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1065 · function

```
FVector UPCGBasePointData::GetScaledLocalSize(int32 InPointIndex) const
```

AST · строки 1065–1072

```
1067 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
1068 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1069 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1071 Возвращает PCGPointHelpers::GetScaledLocalSize(TransformRange[InPointIndex], BoundsMinRange[InPointIndex], BoundsMaxRange[InPointIndex])
```

<a id="sym-564252"></a>

## UPCGBasePointData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1074 · function

```
void UPCGBasePointData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1074–1081

```
1076 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
1078 Объявляет — const SIZE_T OctreeSize = PCGPointOctree.IsValid() ? sizeof(*PCGPointOctree) + PCGPointOctree->GetSizeBytes() : 0;
1080 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(OctreeSize + sizeof(Bounds))
```

<a id="sym-564253"></a>

## UPCGBasePointData::InitializeFromActor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1083 · function

```
void UPCGBasePointData::InitializeFromActor(AActor * InActor,bool * bOutOptionalSanitizedTagAttributeName)
```

AST · строки 1083–1089

```
1085 Вызывает check(InActor)
1086 Вызывает check(Metadata && Metadata->GetAttributeCount() == 0)
1088 Вызывает AddSinglePointFromActor(InActor, bOutOptionalSanitizedTagAttributeName)
```

<a id="sym-564254"></a>

## UPCGBasePointData::AddSinglePointFromActor

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1091 · function

```
void UPCGBasePointData::AddSinglePointFromActor(AActor * InActor,bool * bOutOptionalSanitizedTagAttributeName)
```

AST · строки 1091–1176

```
1093 Вызывает check(InActor)
1095 Объявляет — const int32 PointIndex = GetNumPoints();
1096 Вызывает SetNumPoints(PointIndex + 1)
1098 Объявляет — EPCGPointNativeProperties PropertiesToAllocate = EPCGPointNativeProperties::None;
1101 Объявляет — const float PointSteepness = 1.0f;
1102 Объявляет — const FTransform PointTransform = InActor->GetActorTransform();
1103 Объявляет — const FVector& Position = PointTransform.GetLocation();
1104 Объявляет — const int32 PointSeed = PCGHelpers::ComputeSeed((int)Position.X, (int)Position.Y, (int)Position.Z);
1105 Объявляет — const FBox LocalBounds = PCGHelpers::GetActorLocalBounds(InActor);
1106 Объявляет — const FVector PointBoundsMin = LocalBounds.Min;
1107 Объявляет — const FVector PointBoundsMax = LocalBounds.Max;
1108 Объявляет — const int64 PointMetadataEntry = Metadata->AddEntry();
1111 Объявляет — const TConstPCGValueRange<float> ConstSteepnessRange = GetConstSteepnessValueRange();
1112 Объявляет — TOptional<const float> SteepnessSingleValue = ConstSteepnessRange.GetSingleValue();
1113 Объявляет — const bool bAllocateSteepness = SteepnessSingleValue.IsSet() && SteepnessSingleValue.GetValue() != PointSteepness;
1114 Объявляет — TPCGValueRange<float> SteepnessRange = GetSteepnessValueRange(bAllocateSteepness);
1117 Объявляет — const TConstPCGValueRange<FTransform> ConstTransformRange = GetConstTransformValueRange();
1118 Объявляет — TOptional<const FTransform> TransformSingleValue = ConstTransformRange.GetSingleValue();
1119 Объявляет — const bool bAllocateTransform = TransformSingleValue.IsSet() && !TransformSingleValue.GetValue().Equals(PointTransform);
1120 Объявляет — TPCGValueRange<FTransform> TransformRange = GetTransformValueRange(bAllocateTransform);
1123 Объявляет — const TConstPCGValueRange<int32> ConstSeedRange = GetConstSeedValueRange();
1124 Объявляет — TOptional<const int32> SeedSingleValue = ConstSeedRange.GetSingleValue();
1125 Объявляет — const bool bAllocateSeed = SeedSingleValue.IsSet() && SeedSingleValue.GetValue() != PointSeed;
1126 Объявляет — TPCGValueRange<int32> SeedRange = GetSeedValueRange(bAllocateSeed);
1129 Объявляет — const TConstPCGValueRange<FVector> ConstBoundsMinRange = GetConstBoundsMinValueRange();
1130 Объявляет — TOptional<const FVector> BoundsMinSingleValue = ConstBoundsMinRange.GetSingleValue();
1131 Объявляет — const bool bAllocateBoundsMin = BoundsMinSingleValue.IsSet() && BoundsMinSingleValue.GetValue() != PointBoundsMin;
1132 Объявляет — TPCGValueRange<FVector> BoundsMinRange = GetBoundsMinValueRange(bAllocateBoundsMin);
1135 Объявляет — const TConstPCGValueRange<FVector> ConstBoundsMaxRange = GetConstBoundsMaxValueRange();
1136 Объявляет — TOptional<const FVector> BoundsMaxSingleValue = ConstBoundsMaxRange.GetSingleValue();
1137 Объявляет — const bool bAllocateBoundsMax = BoundsMaxSingleValue.IsSet() && BoundsMaxSingleValue.GetValue() != PointBoundsMax;
1138 Объявляет — TPCGValueRange<FVector> BoundsMaxRange = GetBoundsMaxValueRange(bAllocateBoundsMax);
1141 Объявляет — const TConstPCGValueRange<int64> ConstMetadataEntryRange = GetConstMetadataEntryValueRange();
1142 Объявляет — TOptional<const int64> MetadataEntrySingleValue = ConstMetadataEntryRange.GetSingleValue();
1143 Объявляет — const bool bAllocateMetadataEntry = MetadataEntrySingleValue.IsSet() && MetadataEntrySingleValue.GetValue() != PointMetadataEntry;
1144 Объявляет — TPCGValueRange<int64> MetadataEntryRange = GetMetadataEntryValueRange(bAllocateMetadataEntry);
1147 Записывает в SteepnessRange[PointIndex] значение PointSteepness
1148 Записывает в TransformRange[PointIndex] значение PointTransform
1149 Записывает в SeedRange[PointIndex] значение PointSeed
1150 Записывает в BoundsMinRange[PointIndex] значение PointBoundsMin
1151 Записывает в BoundsMaxRange[PointIndex] значение PointBoundsMax
1152 Записывает в MetadataEntryRange[PointIndex] значение PointMetadataEntry
1154 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* ActorReferenceAttribute = Metadata->FindOrCreateAttribute(PCGPointDataConstants::ActorReferenceAttribute, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/false);
1155 Если (ActorReferenceAttribute)
1157   Вызывает ActorReferenceAttribute->SetValue(PointMetadataEntry, FSoftObjectPath(InActor))
1160 Объявляет — bool bSanitizedAttributeNames = false;
1163 Перебор — for (FName Tag : InActor->Tags)
1165   Объявляет — PCG::Private::FParseTagResult TagData(Tag);
1166   Если (PCG::Private::SetAttributeFromTag(TagData, Metadata, PointMetadataEntry, PCG::Private::ESetAttributeFromTagFlags::CreateAttribute))
1168     Обновляет bSanitizedAttributeNames операцией |= с TagData.HasBeenSanitized()
1172 Если (bOutOptionalSanitizedTagAttributeName)
1174   Записывает в *bOutOptionalSanitizedTagAttributeName значение bSanitizedAttributeNames
```

<a id="sym-564255"></a>

## UPCGBasePointData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1178 · function

```
bool UPCGBasePointData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 1178–1187

```
1181 Объявляет — FPCGProjectionParams Params{};
1182 Записывает в Params.bProjectPositions значение Params.bProjectRotations = Params.bProjectScales = false
1183 Записывает в Params.ColorBlendMode значение EPCGProjectionColorBlendMode::SourceValue
1186 Возвращает ProjectPoint(InTransform, InBounds, Params, OutPoint, OutMetadata)
```

<a id="sym-564256"></a>

## UPCGBasePointData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1189 · function

```
bool UPCGBasePointData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Возвращает результат ProjectPoint с аргументами InTransform, InBounds, InParams, OutPoint, OutMetadata, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1189–1192

```
1191 Возвращает ProjectPoint(InTransform, InBounds, InParams, OutPoint, OutMetadata, true)
```

<a id="sym-564257"></a>

## UPCGBasePointData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1194 · function

```
FPCGMetadataDomainID UPCGBasePointData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 1194–1206

```
1196 Объявляет — const FName DomainName = InSelector.GetDomainName();
1198 Если (DomainName == PCGPointDataConstants::ElementsDomainName)
1200   Возвращает PCGMetadataDomainID::Elements
1202 Иначе
1204   Возвращает Super::GetMetadataDomainIDFromSelector(InSelector)
```

<a id="sym-564258"></a>

## UPCGBasePointData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1208 · function

```
bool UPCGBasePointData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

AST · строки 1208–1219

```
1210 Если (InDomainID == PCGMetadataDomainID::Elements)
1212   Вызывает InOutSelector.SetDomainName(PCGPointDataConstants::ElementsDomainName, /*bResetExtraNames=*/false)
1213   Возвращает true
1215 Иначе
1217   Возвращает Super::SetDomainFromDomainID(InDomainID, InOutSelector)
```

<a id="sym-564259"></a>

## UPCGBasePointData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1221 · function

```
bool UPCGBasePointData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,bool bUseBounds) const
```

AST · строки 1221–1393

```
1224 Вызывает RebuildOctreeIfNeeded()
1225 Вызывает check(PCGPointOctree.IsValid())
1227 Объявляет — TArray<TPair<int32, FVector::FReal>, TInlineAllocator<4>> Contributions;
1228 Объявляет — const bool bSampleInVolume = (InBounds.GetExtent() != FVector::ZeroVector);
1230 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetConstTransformValueRange();
1231 Объявляет — const TConstPCGValueRange<float> SteepnessRange = GetConstSteepnessValueRange();
1232 Объявляет — const TConstPCGValueRange<float> DensityRange = GetConstDensityValueRange();
1233 Объявляет — const TConstPCGValueRange<FVector> BoundsMinRange = GetConstBoundsMinValueRange();
1234 Объявляет — const TConstPCGValueRange<FVector> BoundsMaxRange = GetConstBoundsMaxValueRange();
1235 Объявляет — const TConstPCGValueRange<FVector4> ColorRange = GetConstColorValueRange();
1236 Объявляет — const TConstPCGValueRange<int64> MetadataEntryRange = GetConstMetadataEntryValueRange();
1238 Если (!bSampleInVolume)
1240   Объявляет — const FVector InPosition = InTransform.GetLocation();
1241   Вызывает PCGPointOctree->FindElementsWithBoundsTest(FBoxCenterAndExtent(InPosition, FVector::Zero()), [this, &InPosition, &Contributions, &TransformRange, &BoundsMinRange, &BoundsMaxRange, &SteepnessRange](const PCGPointOctree::FPointRef& InPointRef) { Contributions.Emplace(InPointRef.Index, PCGPointHelpers::InverseEuclidianDistance(TransformRange[InPointRef.Index], BoundsMinRange[InPointRef.Index], BoundsMaxRange[InPointRef.Index], SteepnessRange[InPointRef.Index], InPosition)); })
1246 Иначе
1248   Объявляет — FBox TransformedBounds = InBounds.TransformBy(InTransform);
1249   Объявляет — FMatrix InTransformInverseMatrix = InTransform.ToMatrixWithScale().Inverse();
1251   Вызывает PCGPointOctree->FindElementsWithBoundsTest(FBoxCenterAndExtent(TransformedBounds.GetCenter(), TransformedBounds.GetExtent()), [this, bUseBounds, &InBounds, &InTransformInverseMatrix, &Contributions, &TransformRange, &BoundsMinRange, &BoundsMaxRange, &SteepnessRange](const PCGPointOctree::FPointRef& InPointRef) { const FVector::FReal Contribution = bUseBounds ? PCGPointHelpers::VolumeOverlap(TransformRange[InPointRef.Index], BoundsMinRange[InPointRef.Index], BoundsMaxRange[InPointRef.Index], SteepnessRange[InPointRef.Index], InBounds, InTransformInverseMatrix) : 1.0; if (Contribution > 0) { Contributions.Emplace(InPointRef.Index, Contribution); } })
1262 Объявляет — FVector::FReal SumContributions = 0;
1263 Объявляет — FVector::FReal MaxContribution = 0;
1264 Объявляет — int32 MaxContributor = INDEX_NONE;
1266 Перебор — for (const TPair<int32, FVector::FReal>& Contribution : Contributions)
1268   Обновляет SumContributions операцией += с Contribution.Value
1270   Если (Contribution.Value > MaxContribution)
1272     Записывает в MaxContribution значение Contribution.Value
1273     Записывает в MaxContributor значение Contribution.Key
1277 Если (SumContributions <= 0)
1279   Возвращает false
1289 Объявляет — const FVector::FReal DensityNormalizationFactor = ((SumContributions > 1.0) ? (1.0 / SumContributions) : 1.0);
1291 Объявляет — TArray<TPair<PCGMetadataEntryKey, float>, TInlineAllocator<4>> ContributionsForMetadata;
1294 Объявляет — FVector WeightedPosition = FVector::ZeroVector;
1295 Объявляет — FQuat WeightedQuat = FQuat(0.0, 0.0, 0.0, 0.0);
1296 Объявляет — FVector WeightedScale = FVector::ZeroVector;
1297 Объявляет — FVector::FReal WeightedDensity = 0;
1298 Объявляет — FVector WeightedBoundsMin = FVector::ZeroVector;
1299 Объявляет — FVector WeightedBoundsMax = FVector::ZeroVector;
1300 Объявляет — FVector4 WeightedColor = FVector4::Zero();
1301 Объявляет — float WeightedSteepness = 0;
1303 Объявляет — TArray<int64> MetadataEntries;
1305 Перебор — for (const TPair<int32, FVector::FReal>& Contribution : Contributions)
1307   Объявляет — const int32 SourcePointIndex = Contribution.Key;
1308   Объявляет — const FVector::FReal Weight = Contribution.Value / SumContributions;
1310   Объявляет — const FTransform& SourcePointTransform = TransformRange[SourcePointIndex];
1311   Объявляет — const float& SourcePointSteepness = SteepnessRange[SourcePointIndex];
1312   Объявляет — const float& SourcePointDensity = DensityRange[SourcePointIndex];
1313   Объявляет — const FVector& SourcePointBoundsMin = BoundsMinRange[SourcePointIndex];
1314   Объявляет — const FVector& SourcePointBoundsMax = BoundsMaxRange[SourcePointIndex];
1315   Объявляет — const FVector4& SourcePointColor = ColorRange[SourcePointIndex];
1316   Объявляет — const int64& SourcePointMetadataEntry = MetadataEntryRange[SourcePointIndex];
1318   Обновляет WeightedPosition операцией += с SourcePointTransform.GetLocation() * Weight
1319   Записывает в WeightedQuat значение PCGPointHelpers::AddQuatWithWeight(WeightedQuat, SourcePointTransform.GetRotation(), Weight)
1320   Обновляет WeightedScale операцией += с SourcePointTransform.GetScale3D() * Weight
1322   Если (!bSampleInVolume)
1324     Обновляет WeightedDensity операцией += с PCGPointHelpers::ManhattanDensity(SourcePointTransform, SourcePointBoundsMin, SourcePointBoundsMax, SourcePointSteepness, SourcePointDensity, InTransform.GetLocation())
1326   Иначе
1328     Обновляет WeightedDensity операцией += с SourcePointDensity * (bUseBounds ? (Contribution.Value * DensityNormalizationFactor) : Weight)
1331   Обновляет WeightedBoundsMin операцией += с SourcePointBoundsMin * Weight
1332   Обновляет WeightedBoundsMax операцией += с SourcePointBoundsMax * Weight
1333   Обновляет WeightedColor операцией += с SourcePointColor * Weight
1334   Обновляет WeightedSteepness операцией += с SourcePointSteepness * Weight
1336   Вызывает ContributionsForMetadata.Emplace(SourcePointMetadataEntry, static_cast<float>(Weight))
1340 Если (InParams.bProjectPositions)
1342   Вызывает OutPoint.Transform.SetLocation(bSampleInVolume ? WeightedPosition : InTransform.GetLocation())
1344 Иначе
1346   Вызывает OutPoint.Transform.SetLocation(InTransform.GetLocation())
1349 Если (InParams.bProjectRotations)
1351   Вызывает WeightedQuat.Normalize()
1352   Вызывает OutPoint.Transform.SetRotation(WeightedQuat)
1354 Иначе
1356   Вызывает OutPoint.Transform.SetRotation(InTransform.GetRotation())
1359 Если (InParams.bProjectScales)
1361   Вызывает OutPoint.Transform.SetScale3D(WeightedScale)
1363 Иначе
1365   Вызывает OutPoint.Transform.SetScale3D(InTransform.GetScale3D())
1368 Записывает в OutPoint.Density значение static_cast<float>(WeightedDensity)
1369 Записывает в OutPoint.BoundsMin значение WeightedBoundsMin
1370 Записывает в OutPoint.BoundsMax значение WeightedBoundsMax
1371 Записывает в OutPoint.Color значение WeightedColor
1372 Записывает в OutPoint.Steepness значение WeightedSteepness
1375 Если (FPCGMetadataDomain* OutDomain = OutMetadata ? OutMetadata->GetMetadataDomain(PCGMetadataDomainID::Elements) : nullptr)
1379   Объявляет — const FPCGMetadataDomain* ThisDomain = ConstMetadata() ? ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements) : nullptr;
1380   Записывает в OutPoint.MetadataEntry значение OutDomain->HasParent(ThisDomain) ? OutDomain->AddEntry(MetadataEntryRange[MaxContributor]) : OutDomain->AddEntry()
1382   Если (ContributionsForMetadata.Num() > 1)
1384     Вызывает OutDomain->ComputeWeightedAttribute(OutPoint.MetadataEntry, MakeArrayView(ContributionsForMetadata), ThisDomain)
1387 Иначе
1389   Записывает в OutPoint.MetadataEntry значение PCGInvalidEntryKey
1392 Возвращает true
```

<a id="sym-564260"></a>

## UPCGBasePointData::ProjectPoint::__anon9595bde51602

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1242 · function

```
UPCGBasePointData::ProjectPoint::__anon9595bde51602(const PCGPointOctree::FPointRef& InPointRef)
```

Лямбда AST · строки 1242–1244

```
1241 Захват лямбды — [this, &InPosition, &Contributions, &TransformRange, &BoundsMinRange, &BoundsMaxRange, &SteepnessRange]
1243 Вызывает Contributions.Emplace(InPointRef.Index, PCGPointHelpers::InverseEuclidianDistance(TransformRange[InPointRef.Index], BoundsMinRange[InPointRef.Index], BoundsMaxRange[InPointRef.Index], SteepnessRange[InPointRef.Index], InPosition))
```

<a id="sym-564261"></a>

## UPCGBasePointData::ProjectPoint::__anon9595bde51702

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1253 · function

```
UPCGBasePointData::ProjectPoint::__anon9595bde51702(const PCGPointOctree::FPointRef& InPointRef)
```

Лямбда AST · строки 1253–1259

```
1252 Захват лямбды — [this, bUseBounds, &InBounds, &InTransformInverseMatrix, &Contributions, &TransformRange, &BoundsMinRange, &BoundsMaxRange, &SteepnessRange]
1254 Объявляет — const FVector::FReal Contribution = bUseBounds ? PCGPointHelpers::VolumeOverlap(TransformRange[InPointRef.Index], BoundsMinRange[InPointRef.Index], BoundsMaxRange[InPointRef.Index], SteepnessRange[InPointRef.Index], InBounds, InTransformInverseMatrix) : 1.0;
1255 Если (Contribution > 0)
1257   Вызывает Contributions.Emplace(InPointRef.Index, Contribution)
```

<a id="sym-564262"></a>

## UPCGBasePointData::Flatten

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1395 · function

```
void UPCGBasePointData::Flatten()
```

AST · строки 1395–1456

```
1397 Если (!Metadata)
1399   Завершает вызов без значения
1403 Если (Metadata->GetAttributeCount() == 0)
1405   Объявляет — TConstPCGValueRange<int64> ConstMetadataEntryRange = GetConstMetadataEntryValueRange();
1406   Объявляет — TOptional<const int64> MetadataEntrySingleValue = ConstMetadataEntryRange.GetSingleValue();
1409   Если (!MetadataEntrySingleValue.IsSet() || MetadataEntrySingleValue.GetValue() != PCGInvalidEntryKey)
1411     Вызывает Modify()
1415   Вызывает FreeProperties(EPCGPointNativeProperties::MetadataEntry)
1418   Объявляет — TPCGValueRange<int64> MetadataEntryRange = GetMetadataEntryValueRange(/*bAllocate=*/false);
1419   Цикл — for (int32 Index = 0; Index < MetadataEntryRange.ViewNum(); ++Index)
1421     Записывает в MetadataEntryRange[Index] значение PCGInvalidEntryKey
1424   Завершает вызов без значения
1428 Объявляет — const TConstPCGValueRange<int64> ConstMetadataEntryRange = GetConstMetadataEntryValueRange();
1429 Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
1430 Вызывает EntryKeys.Reserve(GetNumPoints())
1431 Перебор — for (const int64& MetadataEntry : ConstMetadataEntryRange)
1433   Если (MetadataEntry != PCGInvalidEntryKey)
1435     Вызывает EntryKeys.Add(MetadataEntry)
1441 Если (Metadata->FlattenAndCompress({{PCGMetadataDomainID::Elements, EntryKeys}}))
1443   Вызывает Modify()
1446   Объявляет — TPCGValueRange<int64> MetadataEntryRange = GetMetadataEntryValueRange();
1447   Объявляет — PCGMetadataEntryKey CurrentEntryKey = 0;
1448   Перебор — for (int64& MetadataEntry : MetadataEntryRange)
1450     Если (MetadataEntry != PCGInvalidEntryKey)
1452       Записывает в MetadataEntry значение CurrentEntryKey++
```

<a id="sym-564263"></a>

## UPCGBasePointData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1458 · function

```
void UPCGBasePointData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 1458–1510

```
1460 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
1463 Если (!bFullDataCrc || !CVarCacheFullPointDataCrc.GetValueOnAnyThread())
1466   Вызывает AddUIDToCrc(Ar)
1467   Завершает вызов без значения
1470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGBasePointData::AddToCrc)
1472 Объявляет — FString ClassName = StaticClass()->GetPathName();
1473 Операция — Ar << ClassName
1475 Объявляет — int32 NumPoints = GetNumPoints();
1476 Если (NumPoints == 0)
1478   Завершает вызов без значения
1481 Операция — Ar << NumPoints
1485 Объявляет — auto CrcRange = [] <class T> (FArchiveCrc32 & Ar, const TConstPCGValueRange<T>&ValueRange) { for (int32 Index = 0; Index < ValueRange.ViewNum(); ++Index) { Ar << const_cast<T&>(ValueRange[Index]); } };
1493 Объявляет — UPCGBasePointData* NonConstThis = const_cast<UPCGBasePointData*>(this);
1496 Вызывает CrcRange(Ar, NonConstThis->GetConstTransformValueRange())
1497 Вызывает CrcRange(Ar, NonConstThis->GetConstDensityValueRange())
1498 Вызывает CrcRange(Ar, NonConstThis->GetConstBoundsMinValueRange())
1499 Вызывает CrcRange(Ar, NonConstThis->GetConstBoundsMaxValueRange())
1500 Вызывает CrcRange(Ar, NonConstThis->GetConstSteepnessValueRange())
1501 Вызывает CrcRange(Ar, NonConstThis->GetConstSeedValueRange())
1502 Вызывает CrcRange(Ar, NonConstThis->GetConstColorValueRange())
1506 Если (const UPCGMetadata* PCGMetadata = ConstMetadata())
1508   Вызывает PCGMetadata->AddToCrc(Ar, bFullDataCrc)
```

<a id="sym-564264"></a>

## UPCGBasePointData::GetTransformValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1512 · function

```
TArray<FTransform> UPCGBasePointData::GetTransformValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1512–1515

```
1514 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::Transform>(InputRange)
```

<a id="sym-564265"></a>

## UPCGBasePointData::GetDensityValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1517 · function

```
TArray<float> UPCGBasePointData::GetDensityValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1517–1520

```
1519 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::Density>(InputRange)
```

<a id="sym-564266"></a>

## UPCGBasePointData::GetBoundsMinValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1522 · function

```
TArray<FVector> UPCGBasePointData::GetBoundsMinValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1522–1525

```
1524 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::BoundsMin>(InputRange)
```

<a id="sym-564267"></a>

## UPCGBasePointData::GetBoundsMaxValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1527 · function

```
TArray<FVector> UPCGBasePointData::GetBoundsMaxValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1527–1530

```
1529 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::BoundsMax>(InputRange)
```

<a id="sym-564268"></a>

## UPCGBasePointData::GetColorValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1532 · function

```
TArray<FVector4> UPCGBasePointData::GetColorValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1532–1535

```
1534 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::Color>(InputRange)
```

<a id="sym-564269"></a>

## UPCGBasePointData::GetSteepnessValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1537 · function

```
TArray<float> UPCGBasePointData::GetSteepnessValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1537–1540

```
1539 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::Steepness>(InputRange)
```

<a id="sym-564270"></a>

## UPCGBasePointData::GetSeedValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1542 · function

```
TArray<int32> UPCGBasePointData::GetSeedValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1542–1545

```
1544 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::Seed>(InputRange)
```

<a id="sym-564271"></a>

## UPCGBasePointData::GetMetadataEntryValuesFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1547 · function

```
TArray<int64> UPCGBasePointData::GetMetadataEntryValuesFromRange(const FPCGPointInputRange & InputRange)
```

AST · строки 1547–1550

```
1549 Возвращает PCGBasePointData::GetInputRangeValues<EPCGPointNativeProperties::MetadataEntry>(InputRange)
```

<a id="sym-564272"></a>

## UPCGBasePointData::SetTransformValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1552 · function

```
void UPCGBasePointData::SetTransformValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FTransform> & Values)
```

AST · строки 1552–1555

```
1554 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::Transform>(OutputRange, Values)
```

<a id="sym-564273"></a>

## UPCGBasePointData::SetDensityValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1557 · function

```
void UPCGBasePointData::SetDensityValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<float> & Values)
```

AST · строки 1557–1560

```
1559 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::Density>(OutputRange, Values)
```

<a id="sym-564274"></a>

## UPCGBasePointData::SetBoundsMinValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1562 · function

```
void UPCGBasePointData::SetBoundsMinValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector> & Values)
```

AST · строки 1562–1565

```
1564 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::BoundsMin>(OutputRange, Values)
```

<a id="sym-564275"></a>

## UPCGBasePointData::SetBoundsMaxValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1567 · function

```
void UPCGBasePointData::SetBoundsMaxValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector> & Values)
```

AST · строки 1567–1570

```
1569 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::BoundsMax>(OutputRange, Values)
```

<a id="sym-564276"></a>

## UPCGBasePointData::SetColorValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1572 · function

```
void UPCGBasePointData::SetColorValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector4> & Values)
```

AST · строки 1572–1575

```
1574 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::Color>(OutputRange, Values)
```

<a id="sym-564277"></a>

## UPCGBasePointData::SetSteepnessValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1577 · function

```
void UPCGBasePointData::SetSteepnessValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<float> & Values)
```

AST · строки 1577–1580

```
1579 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::Steepness>(OutputRange, Values)
```

<a id="sym-564278"></a>

## UPCGBasePointData::SetSeedValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1582 · function

```
void UPCGBasePointData::SetSeedValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<int32> & Values)
```

AST · строки 1582–1585

```
1584 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::Seed>(OutputRange, Values)
```

<a id="sym-564279"></a>

## UPCGBasePointData::SetMetadataEntryValuesOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1587 · function

```
void UPCGBasePointData::SetMetadataEntryValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<int64> & Values)
```

AST · строки 1587–1590

```
1589 Вызывает PCGBasePointData::SetOutputRangeValues<EPCGPointNativeProperties::MetadataEntry>(OutputRange, Values)
```

<a id="sym-564280"></a>

## UPCGBasePointData::GetPointFromRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1592 · function

```
FPCGPoint UPCGBasePointData::GetPointFromRange(const FPCGPointInputRange & InputRange,int32 Index)
```

AST · строки 1592–1622

```
1594 Если (InputRange.RangeStartIndex < 0)
1596   Вызывает UE_LOGF(LogPCG, Error, "GetPointFromRange called with invalid InputRange RangeStartIndex '%d'.", InputRange.RangeStartIndex)
1597   Возвращает FPCGPoint()
1600 Если (Index < 0 || Index >= InputRange.RangeSize)
1602   Вызывает UE_LOGF(LogPCG, Error, "GetPointFromRange called with invalid Index '%d' when valid InputRange is [0, %d].", Index, InputRange.RangeSize - 1)
1603   Возвращает FPCGPoint()
1606 Если (!InputRange.PointData)
1608   Вызывает UE_LOGF(LogPCG, Error, "GetPointFromRange called with invalid InputRange PointData.")
1609   Возвращает FPCGPoint()
1612 Объявляет — const int32 FinalIndex = InputRange.RangeStartIndex + Index;
1614 Если (FinalIndex < 0 || FinalIndex >= InputRange.PointData->GetNumPoints())
1616   Вызывает UE_LOGF(LogPCG, Error, "GetPointFromRange called with invalid index '%d' when valid range is [0, %d].", FinalIndex, InputRange.PointData->GetNumPoints()-1)
1617   Возвращает FPCGPoint()
1620 Объявляет — const FConstPCGPointValueRanges PointRanges(InputRange.PointData);
1621 Возвращает PointRanges.GetPoint(FinalIndex)
```

<a id="sym-564281"></a>

## UPCGBasePointData::SetPointOnRange

Plugins/PCG/Source/PCG/Private/Data/PCGBasePointData.cpp, строка 1624 · function

```
void UPCGBasePointData::SetPointOnRange(FPCGPointOutputRange & OutputRange,int32 Index,const FPCGPoint & Point)
```

AST · строки 1624–1654

```
1626 Если (OutputRange.RangeStartIndex < 0)
1628   Вызывает UE_LOGF(LogPCG, Error, "SetPointOnRange called with invalid OutputRange RangeStartIndex '%d'.", OutputRange.RangeStartIndex)
1629   Завершает вызов без значения
1632 Если (Index < 0 || Index >= OutputRange.RangeSize)
1634   Вызывает UE_LOGF(LogPCG, Error, "SetPointOnRange called with invalid Index '%d' when valid OutputRange is [0, %d].", Index, OutputRange.RangeSize-1)
1635   Завершает вызов без значения
1638 Если (!OutputRange.PointData)
1640   Вызывает UE_LOGF(LogPCG, Error, "SetPointOnRange called with invalid OutputRange PointData.")
1641   Завершает вызов без значения
1644 Объявляет — const int32 FinalIndex = OutputRange.RangeStartIndex + Index;
1646 Если (FinalIndex < 0 || FinalIndex >= OutputRange.PointData->GetNumPoints())
1648   Вызывает UE_LOGF(LogPCG, Error, "SetPointOnRange called with invalid index '%d' when valid range is [0, %d].", FinalIndex, OutputRange.PointData->GetNumPoints()-1)
1649   Завершает вызов без значения
1652 Объявляет — FPCGPointValueRanges PointRanges(OutputRange.PointData, /*bAllocate=*/false);
1653 Вызывает PointRanges.SetFromPoint(FinalIndex, Point)
```

<a id="sym-564282"></a>

## FPCGCollisionShape::FPCGCollisionShape

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShape.cpp, строка 10 · function

```
FPCGCollisionShape::FPCGCollisionShape(const FCollisionShape InShape,const FPCGContext * InOptionalContext)
```

AST · строки 10–32

```
12 Выбор ветви — switch (InShape.ShapeType)
14   Ветка ECollisionShape::Line
15     Выходит из ближайшего цикла или switch — break;
16   Ветка ECollisionShape::Box
17     Записывает в ShapeType значение EPCGCollisionShapeType::Box
18     Записывает в BoxHalfExtent значение InShape.GetBox()
19     Выходит из ближайшего цикла или switch — break;
20   Ветка ECollisionShape::Sphere
21     Записывает в ShapeType значение EPCGCollisionShapeType::Sphere
22     Записывает в SphereRadius значение InShape.GetSphereRadius()
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ECollisionShape::Capsule
25     Записывает в ShapeType значение EPCGCollisionShapeType::Capsule
26     Записывает в CapsuleRadius значение InShape.GetCapsuleRadius()
27     Записывает в CapsuleHalfHeight значение InShape.GetCapsuleHalfHeight()
28     Выходит из ближайшего цикла или switch — break;
29   Ветка default
30     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidFCollisionShape", "Invalid FCollisionShape shape type."), InOptionalContext)
```

<a id="sym-564283"></a>

## FPCGCollisionShape::ToCollisionShape

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShape.cpp, строка 34 · function

```
FCollisionShape FPCGCollisionShape::ToCollisionShape(const FPCGContext * InOptionalContext) const
```

AST · строки 34–64

```
36 Объявляет — FCollisionShape Shape;
39 Выбор ветви — switch (ShapeType)
41   Ветка EPCGCollisionShapeType::Line
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EPCGCollisionShapeType::Box
44     Вызывает Shape.SetBox(FVector3f(BoxHalfExtent))
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EPCGCollisionShapeType::Sphere
47     Вызывает Shape.SetSphere(SphereRadius)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EPCGCollisionShapeType::Capsule
50     Вызывает Shape.SetCapsule(CapsuleRadius, CapsuleHalfHeight)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка default
53     Вызывает PCGLog::LogErrorOnGraph( FText::Format( LOCTEXT("InvalidEPCGCollisionShape", "Invalid EPCGCollisionShapeType '{0}'."), StaticEnum<EPCGCollisionShapeType>() ? StaticEnum<EPCGCollisionShapeType>()->GetDisplayNameTextByIndex(static_cast<int64>(ShapeType)) : LOCTEXT("UnknownEnum", "Unknown")), InOptionalContext)
60     Выходит из ближайшего цикла или switch — break;
63 Возвращает Shape
```

<a id="sym-564284"></a>

## UPCGCollisionShapeData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 19 · function

```
void UPCGCollisionShapeData::Initialize(UShapeComponent * InComponent)
```

AST · строки 19–30

```
21 Вызывает check(InComponent && IsSupported(InComponent))
22 Записывает в Shape значение InComponent->GetCollisionShape()
23 Записывает в Transform значение InComponent->GetComponentTransform()
26 Записывает в ShapeAdapter значение MakeUnique<FPhysicsShapeAdapter>(Transform.GetRotation(), Shape)
28 Записывает в CachedBounds значение InComponent->Bounds.GetBox()
29 Записывает в CachedStrictBounds значение CachedBounds
```

<a id="sym-564285"></a>

## UPCGCollisionShapeData::IsSupported

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 32 · function

```
bool UPCGCollisionShapeData::IsSupported(UShapeComponent * InComponent)
```

AST · строки 32–45

```
34 Если (!InComponent)
36   Возвращает false
39 Если (InComponent->IsA<UBoxComponent>() || InComponent->IsA<UCapsuleComponent>() || InComponent->IsA<USphereComponent>())
41   Возвращает true
44 Возвращает false
```

<a id="sym-564286"></a>

## UPCGCollisionShapeData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 47 · function

```
void UPCGCollisionShapeData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 47–78

```
49 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
53 Объявляет — FString ClassName = StaticClass()->GetPathName();
54 Операция — Ar << ClassName
56 Операция — Ar << const_cast<FTransform&>(Transform)
59 Объявляет — uint32 ShapeType = static_cast<uint32>(Shape.ShapeType);
60 Операция — Ar << ShapeType
62 Если (Shape.IsSphere())
64   Операция — Ar << const_cast<float&>(Shape.Sphere.Radius)
66 Иначе
66   Если (Shape.IsCapsule())
68     Операция — Ar << const_cast<float&>(Shape.Capsule.Radius)
69     Операция — Ar << const_cast<float&>(Shape.Capsule.HalfHeight)
71   Иначе
74     Операция — Ar << const_cast<float&>(Shape.Box.HalfExtentX)
75     Операция — Ar << const_cast<float&>(Shape.Box.HalfExtentY)
76     Операция — Ar << const_cast<float&>(Shape.Box.HalfExtentZ)
```

<a id="sym-564287"></a>

## UPCGCollisionShapeData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 80 · function

```
bool UPCGCollisionShapeData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 80–96

```
82 Объявляет — FCollisionShape CollisionShape;
83 Вызывает CollisionShape.SetBox(FVector3f(InBounds.GetExtent() * InTransform.GetScale3D()))
84 Объявляет — FPhysicsShapeAdapter PointAdapter(InTransform.GetRotation(), CollisionShape);
86 Если (Chaos::Utilities::CastHelper(PointAdapter.GetGeometry(), PointAdapter.GetGeomPose(InTransform.GetTranslation()), [this](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(ShapeAdapter->GetGeometry(), ShapeAdapter->GetGeomPose(Transform.GetTranslation()), Downcast, FullGeomTransform, /*Thickness=*/0); }))
88   Операция — new(&OutPoint) FPCGPoint(InTransform, /*Density=*/1.0f, /*Seed=*/0)
89   Вызывает OutPoint.SetLocalBounds(InBounds)
90   Возвращает true
92 Иначе
94   Возвращает false
```

<a id="sym-564288"></a>

## UPCGCollisionShapeData::SamplePoint::__anon89db9ddd0102

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 86 · function

```
UPCGCollisionShapeData::SamplePoint::__anon89db9ddd0102(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Возвращает Chaos::OverlapQuery(ShapeAdapter->GetGeometry(), ShapeAdapter->GetGeomPose(Transform.GetTranslation()), Downcast, FullGeomTransform, /*Thickness=*/0)
```

<a id="sym-564289"></a>

## UPCGCollisionShapeData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 98 · function

```
const UPCGPointData * UPCGCollisionShapeData::CreatePointData(FPCGContext * Context) const
```

AST · строки 98–103

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCollisionShapeData::CreatePointData)
102 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564290"></a>

## UPCGCollisionShapeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 105 · function

```
const UPCGPointArrayData * UPCGCollisionShapeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 105–110

```
107 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCollisionShapeData::CreatePointArrayData)
109 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564291"></a>

## UPCGCollisionShapeData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 112 · function

```
const UPCGBasePointData * UPCGCollisionShapeData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 112–124

```
114 Объявляет — const PCGVolumeSampler::FVolumeSamplerParams SamplerParams;
116 Объявляет — const UPCGBasePointData* Data = PCGVolumeSampler::SampleVolume(Context, PointDataClass, SamplerParams, this);
118 Если (Data)
120   Вызывает UE_LOGF(LogPCG, Verbose, "Shape extracted %d points", Data->GetNumPoints())
123 Возвращает Data
```

<a id="sym-564292"></a>

## UPCGCollisionShapeData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionShapeData.cpp, строка 126 · function

```
UPCGSpatialData * UPCGCollisionShapeData::CopyInternal(FPCGContext * Context) const
```

AST · строки 126–137

```
128 Объявляет — UPCGCollisionShapeData* NewShapeData = FPCGContext::NewObject_AnyThread<UPCGCollisionShapeData>(Context);
130 Записывает в NewShapeData->Transform значение Transform
131 Записывает в NewShapeData->Shape значение Shape
132 Записывает в NewShapeData->ShapeAdapter значение MakeUnique<FPhysicsShapeAdapter>(NewShapeData->Transform.GetRotation(), NewShapeData->Shape)
133 Записывает в NewShapeData->CachedBounds значение CachedBounds
134 Записывает в NewShapeData->CachedStrictBounds значение CachedStrictBounds
136 Возвращает NewShapeData
```

<a id="sym-564293"></a>

## FPCGCollisionWrapper::~FPCGCollisionWrapper

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 19 · function

```
FPCGCollisionWrapper::~FPCGCollisionWrapper()
```

Передаёт управление Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Uninitialize()
```

<a id="sym-564294"></a>

## FPCGCollisionWrapper::Uninitialize

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 24 · function

```
void FPCGCollisionWrapper::Uninitialize()
```

AST · строки 24–41

```
27 Перебор — for (FBodyInstance* BodyInstance : BodyInstances)
29   Если (BodyInstance && BodyInstance->IsValidBodyInstance())
31     Вызывает BodyInstance->TermBody()
34   Операция — delete BodyInstance
37 Вызывает BodyInstances.Reset()
38 Вызывает IndexToBodyInstance.Reset()
40 Записывает в bInitialized значение false
```

<a id="sym-564295"></a>

## FPCGCollisionWrapper::Prepare

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 43 · function

```
bool FPCGCollisionWrapper::Prepare(const IPCGAttributeAccessor * Accessor,const IPCGAttributeAccessorKeys * Keys,TArray<FSoftObjectPath> & MeshPathsToLoad)
```

AST · строки 43–71

```
45 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGCollisionWrapper::Prepare)
46 Вызывает MeshPathsToLoad.Reset()
48 Если (!ensure(!bInitialized))
50   Возвращает true
53 Вызывает IndexToBodyInstance.Reset()
55 Если (!Accessor || !Keys)
57   Возвращает false
60 Объявляет — auto GatherMeshPathsAndCreateMap = [this, &MeshPathsToLoad](const TArrayView<FSoftObjectPath>& Meshes, int Start, int Range) { for (const FSoftObjectPath& Mesh : Meshes) { IndexToBodyInstance.Add(Mesh.IsNull() ? INDEX_NONE : MeshPathsToLoad.AddUnique(Mesh)); } };
69 Вызывает PCGMetadataElementCommon::ApplyOnAccessorRange<FSoftObjectPath>(*Keys, *Accessor, GatherMeshPathsAndCreateMap, EPCGAttributeAccessorFlags::AllowBroadcast | EPCGAttributeAccessorFlags::AllowConstructible)
70 Возвращает true
```

<a id="sym-564296"></a>

## FPCGCollisionWrapper::Prepare::__anona01f27ed0102

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 61 · function

```
FPCGCollisionWrapper::Prepare::__anona01f27ed0102(const TArrayView<FSoftObjectPath>& Meshes, int Start, int Range)
```

Лямбда AST · строки 61–66

```
60 Захват лямбды — [this, &MeshPathsToLoad]
62 Перебор — for (const FSoftObjectPath& Mesh : Meshes)
64   Вызывает IndexToBodyInstance.Add(Mesh.IsNull() ? INDEX_NONE : MeshPathsToLoad.AddUnique(Mesh))
```

<a id="sym-564297"></a>

## FPCGCollisionWrapper::CreateBodyInstances

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 73 · function

```
void FPCGCollisionWrapper::CreateBodyInstances(const TArray<FSoftObjectPath> & MeshPaths)
```

AST · строки 73–116

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGCollisionWrapper::CreateBodyInstances)
76 Если (!ensure(!bInitialized))
78   Завершает вызов без значения
81 Вызывает check(BodyInstances.IsEmpty())
82 Вызывает BodyInstances.Reserve(MeshPaths.Num())
84 Перебор — for (const FSoftObjectPath& MeshPath : MeshPaths)
86   Объявляет — FBodyInstance* BodyInstance = nullptr;
88   Объявляет — TSoftObjectPtr<UStaticMesh> Mesh(MeshPath);
89   Объявляет — UStaticMesh* MeshPtr = nullptr;
93   Записывает в MeshPtr значение Mesh.LoadSynchronous()
96   Если (MeshPtr && MeshPtr->GetBodySetup() && MeshPtr->GetBodySetup()->AggGeom.GetElementCount() > 0)
99     Записывает в BodyInstance значение new FBodyInstance()
100     Записывает в BodyInstance->bAutoWeld значение false
101     Записывает в BodyInstance->bSimulatePhysics значение false
102     Вызывает BodyInstance->InitBody(MeshPtr->GetBodySetup(), FTransform::Identity, nullptr, nullptr)
104     Если (!BodyInstance->IsValidBodyInstance() || !ensure(BodyInstance->GetBodySetup()))
107       Операция — delete BodyInstance
108       Записывает в BodyInstance значение nullptr
112   Вызывает BodyInstances.Add(BodyInstance)
115 Записывает в bInitialized значение !MeshPaths.IsEmpty()
```

<a id="sym-564298"></a>

## FPCGCollisionWrapper::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 118 · function

```
bool FPCGCollisionWrapper::Initialize(const IPCGAttributeAccessor * Accessor,const IPCGAttributeAccessorKeys * Keys)
```

AST · строки 118–133

```
120 Если (!ensure(!bInitialized))
122   Возвращает true
125 Объявляет — TArray<FSoftObjectPath> MeshPathsToLoad;
126 Если (!Prepare(Accessor, Keys, MeshPathsToLoad))
128   Возвращает false
131 Вызывает CreateBodyInstances(MeshPathsToLoad)
132 Возвращает true
```

<a id="sym-564299"></a>

## FPCGCollisionWrapper::GetBodyInstance

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 135 · function

```
FBodyInstance * FPCGCollisionWrapper::GetBodyInstance(int32 EntryIndex) const
```

AST · строки 135–138

```
137 Возвращает ((bInitialized && IndexToBodyInstance[EntryIndex] != INDEX_NONE) ? BodyInstances[IndexToBodyInstance[EntryIndex]] : nullptr)
```

<a id="sym-564300"></a>

## FPCGCollisionWrapper::GetShapeArray

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 140 · function

```
void FPCGCollisionWrapper::GetShapeArray(int32 EntryIndex,EPCGCollisionQueryFlag QueryFlag,PhysicsInterfaceTypes::FInlineShapeArray & OutShapeArray) const
```

AST · строки 140–143

```
142 Вызывает GetShapeArray(GetBodyInstance(EntryIndex), QueryFlag, OutShapeArray)
```

<a id="sym-564301"></a>

## FPCGCollisionWrapper::GetShapeArray

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 145 · function

```
bool FPCGCollisionWrapper::GetShapeArray(FBodyInstance * Body,EPCGCollisionQueryFlag QueryFlag,PhysicsInterfaceTypes::FInlineShapeArray & OutShapeArray)
```

AST · строки 145–183

```
147 Вызывает OutShapeArray.Reset()
149 Если (!Body)
151   Возвращает true
154 Объявляет — PhysicsInterfaceTypes::FInlineShapeArray AllShapes;
155 Вызывает FillInlineShapeArray_AssumesLocked(AllShapes, Body->GetPhysicsActor())
157 Перебор — for (auto& Shape : AllShapes)
159   Если (!Shape.Shape)
161     Переходит к следующей итерации — continue;
164   Объявляет — const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape.Shape->GetShapeFilterData();
165   Объявляет — const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision);
166   Объявляет — const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision);
168   Если ((bShapeIsSimple && (QueryFlag == EPCGCollisionQueryFlag::Simple || QueryFlag == EPCGCollisionQueryFlag::SimpleFirst)) || (bShapeIsComplex && (QueryFlag == EPCGCollisionQueryFlag::Complex || QueryFlag == EPCGCollisionQueryFlag::ComplexFirst)))
171     Вызывает OutShapeArray.Add(Shape)
175 Если (!OutShapeArray.IsEmpty() || QueryFlag == EPCGCollisionQueryFlag::Simple || QueryFlag == EPCGCollisionQueryFlag::Complex)
177   Возвращает true
181 Записывает в OutShapeArray значение AllShapes
182 Возвращает false
```

<a id="sym-564302"></a>

## UPCGCollisionWrapperData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 185 · function

```
bool UPCGCollisionWrapperData::Initialize(const UPCGBasePointData * InPointData,const FPCGAttributePropertyInputSelector & InCollisionSelector,EPCGCollisionQueryFlag InCollisionQueryFlag)
```

AST · строки 185–197

```
187 Объявляет — TArray<FSoftObjectPath> MeshesToLoad;
188 Если (PreInitializeAndGatherMeshesEx(InPointData, InCollisionSelector, InCollisionQueryFlag, MeshesToLoad))
190   Вызывает FinalizeInitializationEx(MeshesToLoad)
191   Возвращает true
193 Иначе
195   Возвращает false
```

<a id="sym-564303"></a>

## UPCGCollisionWrapperData::PreInitializeAndGatherMeshesEx

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 199 · function

```
bool UPCGCollisionWrapperData::PreInitializeAndGatherMeshesEx(const UPCGBasePointData * InPointData,const FPCGAttributePropertyInputSelector & InCollisionSelector,EPCGCollisionQueryFlag InCollisionQueryFlag,TArray<FSoftObjectPath> & OutMeshesToLoad)
```

AST · строки 199–226

```
201 Вызывает CollisionWrapper.Uninitialize()
203 Вызывает check(InPointData)
204 Записывает в PointData значение InPointData
205 Ветка препроцессора — #if WITH_EDITOR
206   Записывает в RawPointData значение InPointData
209 Записывает в CollisionSelector значение InCollisionSelector
210 Записывает в CollisionQueryFlag значение InCollisionQueryFlag
214 Объявляет — FPCGAttributePropertyInputSelector InputSelector;
215 Записывает в InputSelector значение InCollisionSelector.CopyAndFixLast(InPointData)
217 Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InPointData, InputSelector);
218 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InPointData, InputSelector);
220 Если (!InputAccessor.IsValid() || !InputKeys.IsValid())
222   Возвращает false
225 Возвращает CollisionWrapper.Prepare(InputAccessor.Get(), InputKeys.Get(), OutMeshesToLoad)
```

<a id="sym-564304"></a>

## UPCGCollisionWrapperData::FinalizeInitializationEx

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 228 · function

```
void UPCGCollisionWrapperData::FinalizeInitializationEx(const TArray<FSoftObjectPath> & InMeshPaths)
```

AST · строки 228–249

```
230 Объявляет — const bool bWasInitialized = CollisionWrapper.bInitialized;
232 Вызывает CollisionWrapper.CreateBodyInstances(InMeshPaths)
235 Если (!bWasInitialized && CollisionWrapper.bInitialized)
237   Вызывает CachedShapes.Reset()
238   Вызывает CachedShapes.Reserve(CollisionWrapper.BodyInstances.Num())
240   Перебор — for (FBodyInstance* BodyInstance : CollisionWrapper.BodyInstances)
242     Объявляет — PhysicsInterfaceTypes::FInlineShapeArray& Shapes = CachedShapes.Emplace_GetRef();
243     Если (BodyInstance)
245       Вызывает CollisionWrapper.GetShapeArray(BodyInstance, CollisionQueryFlag, Shapes)
```

<a id="sym-564305"></a>

## UPCGCollisionWrapperData::GetCachedShapes

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 251 · function

```
const PhysicsInterfaceTypes::FInlineShapeArray & UPCGCollisionWrapperData::GetCachedShapes(int32 EntryIndex) const
```

Границы Ctags · строки 251–262

```
253 Объявляет — static PhysicsInterfaceTypes::FInlineShapeArray EmptyArray;
254 Если (!CollisionWrapper.bInitialized || CollisionWrapper.IndexToBodyInstance[EntryIndex] == INDEX_NONE)
256   Возвращает EmptyArray
258 Иначе
260   Возвращает CachedShapes[CollisionWrapper.IndexToBodyInstance[EntryIndex]]
```

<a id="sym-564306"></a>

## UPCGCollisionWrapperData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 264 · function

```
FPCGCrc UPCGCollisionWrapperData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 264–275

```
266 Объявляет — FArchiveCrc32 Ar;
268 Вызывает AddToCrc(Ar, bFullDataCrc)
269 Если (GetPointData())
271   Вызывает GetPointData()->AddToCrc(Ar, bFullDataCrc)
274 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564307"></a>

## UPCGCollisionWrapperData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 277 · function

```
void UPCGCollisionWrapperData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 277–290

```
279 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
283 Объявляет — FString ClassName = StaticClass()->GetPathName();
284 Операция — Ar << ClassName
286 Вызывает CollisionSelector.AddToCrc(Ar)
288 Объявляет — uint32 CollisionFlag = static_cast<int32>(CollisionQueryFlag);
289 Операция — Ar << CollisionFlag
```

<a id="sym-564308"></a>

## UPCGCollisionWrapperData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 292 · function

```
void UPCGCollisionWrapperData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 292–298

```
294 Если (GetPointData())
296   Вызывает const_cast<UPCGBasePointData*>(GetPointData())->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-564309"></a>

## UPCGCollisionWrapperData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 300 · function

```
FBox UPCGCollisionWrapperData::GetBounds() const
```

AST · строки 300–303

```
302 Возвращает GetPointData()->GetBounds()
```

<a id="sym-564310"></a>

## UPCGCollisionWrapperData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 305 · function

```
FBox UPCGCollisionWrapperData::GetStrictBounds() const
```

AST · строки 305–308

```
307 Возвращает GetPointData()->GetStrictBounds()
```

<a id="sym-564311"></a>

## UPCGCollisionWrapperData::ToPointData

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 310 · function

```
const UPCGPointData * UPCGCollisionWrapperData::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 310–313

```
312 Возвращает GetPointData()->ToPointData(Context, InBounds)
```

<a id="sym-564312"></a>

## UPCGCollisionWrapperData::ToPointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 315 · function

```
const UPCGPointArrayData * UPCGCollisionWrapperData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 315–318

```
317 Возвращает GetPointData()->ToPointArrayData(Context, InBounds)
```

<a id="sym-564313"></a>

## UPCGCollisionWrapperData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 320 · function

```
bool UPCGCollisionWrapperData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 320–398

```
322 Если (!CollisionWrapper.bInitialized)
324   Возвращает GetPointData()->SamplePoint(InTransform, InBounds, OutPoint, OutMetadata)
331 Объявляет — const PCGPointOctree::FPointOctree& Octree = GetPointData()->GetPointOctree();
332 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = GetPointData()->GetConstTransformValueRange();
333 Объявляет — const TConstPCGValueRange<float> DensityRange = GetPointData()->GetConstDensityValueRange();
335 Объявляет — float Density = 0;
336 Объявляет — FBox TransformedBounds = InBounds.TransformBy(InTransform);
338 Вызывает Octree.FindElementsWithBoundsTest(FBoxCenterAndExtent(TransformedBounds.GetCenter(), TransformedBounds.GetExtent()), [this, &TransformRange, &DensityRange, &InTransform, &InBounds, &Density](const PCGPointOctree::FPointRef& InPointRef) { const float PointDensity = DensityRange[InPointRef.Index]; if (PointDensity < Density) { return; } bool bHasOverlap = false; FTransform RelativeTransform = InTransform.GetRelativeTransform(TransformRange[InPointRef.Index]); FCollisionShape CollisionShape; CollisionShape.SetBox(FVector3f(InBounds.GetExtent() * RelativeTransform.GetScale3D())); FPhysicsShapeAdapter CollAdapter(RelativeTransform.GetRotation(), CollisionShape); const FPhysicsGeometry& Geom = CollAdapter.GetGeometry(); FTransform GeomTransform = CollAdapter.GetGeomPose(RelativeTransform.GetLocation()); const int32 EntryIndex = InPointRef.Index; const PhysicsInterfaceTypes::FInlineShapeArray& Shapes = GetCachedShapes(EntryIndex); if (!Shapes.IsEmpty()) { for (const FPhysicsShapeHandle& Shape : Shapes) { if (Chaos::Utilities::CastHelper(Geom, GeomTransform, [&Shape](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(*Shape.Shape->GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform); })) { bHasOverlap = true; break; } } } else { FCollisionShape ThisSimpleShape; ThisSimpleShape.SetBox(FVector3f(InPointRef.Bounds.BoxExtent)); FPhysicsShapeAdapter ThisAdapter(FQuat::Identity, ThisSimpleShape); bHasOverlap = Chaos::Utilities::CastHelper(Geom, GeomTransform, [&ThisAdapter](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(ThisAdapter.GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform, /*Thickness=*/0); }); } if (bHasOverlap) { Density = PointDensity; } })
385 Если (Density > 0)
387   Записывает в OutPoint значение FPCGPoint()
388   Записывает в OutPoint.Transform значение InTransform
389   Вызывает OutPoint.SetLocalBounds(InBounds)
390   Записывает в OutPoint.Density значение Density
392   Возвращает true
394 Иначе
396   Возвращает false
```

<a id="sym-564314"></a>

## UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 339 · function

```
UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202(const PCGPointOctree::FPointRef& InPointRef)
```

Лямбда AST · строки 339–383

```
338 Захват лямбды — [this, &TransformRange, &DensityRange, &InTransform, &InBounds, &Density]
340 Объявляет — const float PointDensity = DensityRange[InPointRef.Index];
342 Если (PointDensity < Density)
344   Завершает вызов без значения
347 Объявляет — bool bHasOverlap = false;
349 Объявляет — FTransform RelativeTransform = InTransform.GetRelativeTransform(TransformRange[InPointRef.Index]);
350 Объявляет — FCollisionShape CollisionShape;
351 Вызывает CollisionShape.SetBox(FVector3f(InBounds.GetExtent() * RelativeTransform.GetScale3D()))
352 Объявляет — FPhysicsShapeAdapter CollAdapter(RelativeTransform.GetRotation(), CollisionShape);
353 Объявляет — const FPhysicsGeometry& Geom = CollAdapter.GetGeometry();
354 Объявляет — FTransform GeomTransform = CollAdapter.GetGeomPose(RelativeTransform.GetLocation());
356 Объявляет — const int32 EntryIndex = InPointRef.Index;
357 Объявляет — const PhysicsInterfaceTypes::FInlineShapeArray& Shapes = GetCachedShapes(EntryIndex);
359 Если (!Shapes.IsEmpty())
361   Перебор — for (const FPhysicsShapeHandle& Shape : Shapes)
363     Если (Chaos::Utilities::CastHelper(Geom, GeomTransform, [&Shape](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(*Shape.Shape->GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform); }))
365       Записывает в bHasOverlap значение true
366       Выходит из ближайшего цикла или switch — break;
370 Иначе
372   Объявляет — FCollisionShape ThisSimpleShape;
373   Вызывает ThisSimpleShape.SetBox(FVector3f(InPointRef.Bounds.BoxExtent))
374   Объявляет — FPhysicsShapeAdapter ThisAdapter(FQuat::Identity, ThisSimpleShape);
376   Записывает в bHasOverlap значение Chaos::Utilities::CastHelper(Geom, GeomTransform, [&ThisAdapter](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(ThisAdapter.GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform, /*Thickness=*/0); })
379 Если (bHasOverlap)
381   Записывает в Density значение PointDensity
```

<a id="sym-564315"></a>

## UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202::__anona01f27ed0302

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 363 · function

```
UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202::__anona01f27ed0302(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [&Shape]
363 Возвращает Chaos::OverlapQuery(*Shape.Shape->GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform)
```

<a id="sym-564316"></a>

## UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202::__anona01f27ed0402

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 376 · function

```
UPCGCollisionWrapperData::SamplePoint::__anona01f27ed0202::__anona01f27ed0402(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [&ThisAdapter]
376 Возвращает Chaos::OverlapQuery(ThisAdapter.GetGeometry(), FTransform::Identity, Downcast, FullGeomTransform, /*Thickness=*/0)
```

<a id="sym-564317"></a>

## UPCGCollisionWrapperData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 400 · function

```
UPCGSpatialData * UPCGCollisionWrapperData::CopyInternal(FPCGContext * Context) const
```

AST · строки 400–445

```
402 Объявляет — UPCGCollisionWrapperData* NewCollisionWrapperData = FPCGContext::NewObject_AnyThread<UPCGCollisionWrapperData>(Context);
406 Записывает в NewCollisionWrapperData->PointData значение PointData
407 Ветка препроцессора — #if WITH_EDITOR
408   Записывает в NewCollisionWrapperData->RawPointData значение RawPointData
415 Объявляет — auto FinishWrapperDataInitialization = [WeakCollisionWrapperData = TWeakObjectPtr<UPCGCollisionWrapperData>(NewCollisionWrapperData), WeakPointData = TWeakObjectPtr<const UPCGBasePointData>(PointData), CollisionSelector = this->CollisionSelector, CollisionQueryFlag = this->CollisionQueryFlag](FPCGContext* InContext) { if (UPCGCollisionWrapperData* CollisionWrapperData = WeakCollisionWrapperData.Get()) { CollisionWrapperData->Initialize(WeakPointData.Get(), CollisionSelector, CollisionQueryFlag); } return true; };
425 Если (IsInGameThread())
427   Вызывает FinishWrapperDataInitialization(Context)
429 Иначе
431   Объявляет — FPCGScheduleGenericParams Params(FinishWrapperDataInitialization, Context->ExecutionSource.Get());
434   Записывает в Params.bCanExecuteOnlyOnMainThread значение true
436   Объявляет — FPCGTaskId MainThreadTaskId = Context->ScheduleGeneric(Params);
438   Если (MainThreadTaskId != InvalidPCGTaskId)
440     Вызывает Context->DynamicDependencies.Add(MainThreadTaskId)
444 Возвращает NewCollisionWrapperData
```

<a id="sym-564318"></a>

## UPCGCollisionWrapperData::CopyInternal::__anona01f27ed0502

Plugins/PCG/Source/PCG/Private/Data/PCGCollisionWrapperData.cpp, строка 416 · function

```
UPCGCollisionWrapperData::CopyInternal::__anona01f27ed0502(FPCGContext* InContext)
```

Лямбда AST · строки 416–423

```
415 Захват лямбды — [WeakCollisionWrapperData = TWeakObjectPtr<UPCGCollisionWrapperData>(NewCollisionWrapperData), WeakPointData = TWeakObjectPtr<const UPCGBasePointData>(PointData), CollisionSelector = this->CollisionSelector, CollisionQueryFlag = this->CollisionQueryFlag]
417 Если (UPCGCollisionWrapperData* CollisionWrapperData = WeakCollisionWrapperData.Get())
419   Вызывает CollisionWrapperData->Initialize(WeakPointData.Get(), CollisionSelector, CollisionQueryFlag)
422 Возвращает true
```

<a id="sym-564319"></a>

## FPCGDataPtrWrapper::~FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 11 · function

```
FPCGDataPtrWrapper::~FPCGDataPtrWrapper()
```

Передаёт управление DecRefCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает DecRefCount()
```

<a id="sym-564320"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 16 · function

```
FPCGDataPtrWrapper::FPCGDataPtrWrapper(const FPCGDataPtrWrapper & InWrapper)
```

AST · строки 16–21

```
18 Записывает в Data значение InWrapper.Data
19 Записывает в WeakData значение InWrapper.Data
20 Вызывает IncRefCount()
```

<a id="sym-564321"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 23 · function

```
FPCGDataPtrWrapper::FPCGDataPtrWrapper(FPCGDataPtrWrapper && InWrapper)
```

AST · строки 23–29

```
25 Записывает в Data значение InWrapper.Data
26 Записывает в WeakData значение InWrapper.WeakData
27 Записывает в InWrapper.Data значение nullptr
28 Записывает в InWrapper.WeakData значение nullptr
```

<a id="sym-564322"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 31 · function

```
FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(const FPCGDataPtrWrapper & InWrapper)
```

Границы Ctags · строки 31–41

```
33 Объявляет — TWeakObjectPtr<const UPCGData> PreviousWeakData = WeakData;
35 Записывает в Data значение InWrapper.Data
36 Записывает в WeakData значение InWrapper.WeakData
38 Вызывает IncRefCount()
39 Вызывает DecRefCount(PreviousWeakData)
40 Возвращает *this
```

<a id="sym-564323"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 43 · function

```
FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(FPCGDataPtrWrapper && InWrapper)
```

Границы Ctags · строки 43–55

```
45 Объявляет — TWeakObjectPtr<const UPCGData> PreviousWeakData = WeakData;
47 Записывает в Data значение InWrapper.Data
48 Записывает в WeakData значение InWrapper.WeakData
50 Записывает в InWrapper.Data значение nullptr
51 Записывает в InWrapper.WeakData значение nullptr
53 Вызывает DecRefCount(PreviousWeakData)
54 Возвращает *this
```

<a id="sym-564324"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 57 · function

```
FPCGDataPtrWrapper::FPCGDataPtrWrapper(const UPCGData * InData)
```

AST · строки 57–63

```
59 Записывает в Data значение InData
60 Записывает в WeakData значение InData
62 Вызывает IncRefCount()
```

<a id="sym-564325"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 65 · function

```
FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(const UPCGData * InData)
```

Границы Ctags · строки 65–75

```
67 Объявляет — TWeakObjectPtr<const UPCGData> PreviousWeakData = WeakData;
69 Записывает в Data значение InData
70 Записывает в WeakData значение InData
72 Вызывает IncRefCount()
73 Вызывает DecRefCount(PreviousWeakData)
74 Возвращает *this
```

<a id="sym-564326"></a>

## FPCGDataPtrWrapper::IncRefCount

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 77 · function

```
void FPCGDataPtrWrapper::IncRefCount(const UPCGData * InData)
```

AST · строки 77–83

```
79 Если (InData)
81   Вызывает InData->IncCollectionRefCount()
```

<a id="sym-564327"></a>

## FPCGDataPtrWrapper::IncRefCount

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 85 · function

```
void FPCGDataPtrWrapper::IncRefCount()
```

Передаёт управление IncRefCount с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает IncRefCount(Data)
```

<a id="sym-564328"></a>

## FPCGDataPtrWrapper::DecRefCount

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 90 · function

```
void FPCGDataPtrWrapper::DecRefCount(const TWeakObjectPtr<const UPCGData> & InWeakData)
```

AST · строки 90–109

```
92 Объявляет — bool bOutPinValid;
93 Если (TStrongObjectPtr<const UPCGData> InData = InWeakData.TryPin(bOutPinValid))
95   Вызывает InData->DecCollectionRefCount()
97 Иначе
97   Если (!bOutPinValid)
99     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [InWeakData]() { LLM_SCOPE_BYTAG(PCG); if (const UPCGData* InData = InWeakData.Get()) { InData->DecCollectionRefCount(); } })
```

<a id="sym-564329"></a>

## FPCGDataPtrWrapper::DecRefCount::__anonc9a26b970102

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 100 · function

```
FPCGDataPtrWrapper::DecRefCount::__anonc9a26b970102()
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [InWeakData]
101 Вызывает LLM_SCOPE_BYTAG(PCG)
103 Если (const UPCGData* InData = InWeakData.Get())
105   Вызывает InData->DecCollectionRefCount()
```

<a id="sym-564330"></a>

## FPCGDataPtrWrapper::DecRefCount

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 111 · function

```
void FPCGDataPtrWrapper::DecRefCount()
```

Передаёт управление DecRefCount с аргументами WeakData. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает DecRefCount(WeakData)
```

<a id="sym-564331"></a>

## FPCGDataPtrWrapper::Serialize

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 116 · function

```
bool FPCGDataPtrWrapper::Serialize(FArchive & Ar)
```

AST · строки 116–131

```
118 Вызывает LLM_SCOPE_BYTAG(PCG)
120 Объявляет — TWeakObjectPtr<const UPCGData> WeakDataBeforeSerialization = WeakData;
121 Операция — Ar << Data
123 Если (Ar.IsLoading())
125   Записывает в WeakData значение Data
126   Вызывает IncRefCount(Data)
127   Вызывает DecRefCount(WeakDataBeforeSerialization)
130 Возвращает true
```

<a id="sym-564332"></a>

## FPCGDataPtrWrapper::ImportTextItem

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 133 · function

```
bool FPCGDataPtrWrapper::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 133–143

```
135 Объявляет — TWeakObjectPtr<const UPCGData> WeakDataBeforeImport = WeakData;
136 Вызывает StaticStruct()->ImportText(Buffer, this, Parent, PortFlags, ErrorText, StaticStruct()->GetName(), false)
138 Записывает в WeakData значение Data
139 Вызывает IncRefCount(Data)
140 Вызывает DecRefCount(WeakDataBeforeImport)
142 Возвращает true
```

<a id="sym-564333"></a>

## FPCGDataPtrWrapper::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Private/Data/PCGDataPtrWrapper.cpp, строка 145 · function

```
bool FPCGDataPtrWrapper::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 145–160

```
147 Если (Tag.GetType().GetName() == NAME_ObjectProperty)
149   Объявляет — TObjectPtr<const UPCGData> DataPtr;
150   Операция — Slot << DataPtr
151   Записывает в Data значение DataPtr
152   Записывает в WeakData значение DataPtr
153   Вызывает IncRefCount()
154   Возвращает true
156 Иначе
158   Возвращает false
```

<a id="sym-564334"></a>

## PCGDifferenceDataUtils::ToUnionDensityFunction

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 20 · function

```
EPCGUnionDensityFunction PCGDifferenceDataUtils::ToUnionDensityFunction(EPCGDifferenceDensityFunction InDensityFunction)
```

AST · строки 20–34

```
22 Если (InDensityFunction == EPCGDifferenceDensityFunction::ClampedSubstraction)
24   Возвращает EPCGUnionDensityFunction::ClampedAddition
26 Иначе
26   Если (InDensityFunction == EPCGDifferenceDensityFunction::Binary)
28     Возвращает EPCGUnionDensityFunction::Binary
30   Иначе
32     Возвращает EPCGUnionDensityFunction::Maximum
```

<a id="sym-564335"></a>

## UPCGDifferenceData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 37 · function

```
void UPCGDifferenceData::Initialize(const UPCGSpatialData * InData)
```

AST · строки 37–46

```
39 Вызывает check(InData)
40 Записывает в Source значение InData
41 Записывает в TargetActor значение InData->TargetActor
43 Ветка препроцессора — #if WITH_EDITOR
44   Записывает в RawPointerSource значение Source
```

<a id="sym-564336"></a>

## UPCGDifferenceData::K2_AddDifference

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 48 · function

```
void UPCGDifferenceData::K2_AddDifference(const UPCGSpatialData * InDifference)
```

AST · строки 48–51

```
50 Возвращает AddDifference(UPCGBlueprintBaseElement::ResolveContext(), InDifference)
```

<a id="sym-564337"></a>

## UPCGDifferenceData::AddDifference

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 53 · function

```
void UPCGDifferenceData::AddDifference(FPCGContext * InContext,const UPCGSpatialData * InDifference)
```

AST · строки 53–90

```
55 Вызывает check(InDifference)
58 Если (!GetBounds().Intersect(InDifference->GetBounds()))
60   Завершает вызов без значения
64 Если (!Difference)
66   Записывает в Difference значение InDifference
68   Ветка препроцессора — #if WITH_EDITOR
69     Записывает в RawPointerDifference значение InDifference
72 Иначе
74   Если (!DifferencesUnion)
76     Записывает в DifferencesUnion значение FPCGContext::NewObject_AnyThread<UPCGUnionData>(InContext)
77     Вызывает DifferencesUnion->AddData(Difference)
78     Вызывает DifferencesUnion->SetDensityFunction(PCGDifferenceDataUtils::ToUnionDensityFunction(DensityFunction))
79     Записывает в Difference значение DifferencesUnion
81     Ветка препроцессора — #if WITH_EDITOR
82       Записывает в RawPointerDifference значение Difference
83       Записывает в RawPointerDifferencesUnion значение DifferencesUnion
87   Вызывает check(Difference == DifferencesUnion)
88   Вызывает DifferencesUnion->AddData(InDifference)
```

<a id="sym-564338"></a>

## UPCGDifferenceData::SetDensityFunction

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 92 · function

```
void UPCGDifferenceData::SetDensityFunction(EPCGDifferenceDensityFunction InDensityFunction)
```

AST · строки 92–100

```
94 Записывает в DensityFunction значение InDensityFunction
96 Если (GetDifferencesUnion())
98   Вызывает GetDifferencesUnion()->SetDensityFunction(PCGDifferenceDataUtils::ToUnionDensityFunction(DensityFunction))
```

<a id="sym-564339"></a>

## UPCGDifferenceData::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 103 · function

```
void UPCGDifferenceData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 103–111

```
105 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGDifferenceData, DensityFunction))
107   Вызывает SetDensityFunction(DensityFunction)
110 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-564340"></a>

## UPCGDifferenceData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 113 · function

```
void UPCGDifferenceData::PostLoad()
```

AST · строки 113–120

```
115 Вызывает Super::PostLoad()
117 Записывает в RawPointerSource значение Source
118 Записывает в RawPointerDifference значение Difference
119 Записывает в RawPointerDifferencesUnion значение DifferencesUnion
```

<a id="sym-564341"></a>

## UPCGDifferenceData::VisitDataNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 123 · function

```
void UPCGDifferenceData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

AST · строки 123–134

```
125 Если (GetSource())
127   Вызывает GetSource()->VisitDataNetwork(Action)
130 Если (GetDifference())
132   Вызывает GetDifference()->VisitDataNetwork(Action)
```

<a id="sym-564342"></a>

## UPCGDifferenceData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 136 · function

```
FPCGCrc UPCGDifferenceData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 136–154

```
138 Объявляет — FArchiveCrc32 Ar;
140 Вызывает AddToCrc(Ar, bFullDataCrc)
143 Вызывает check(GetSource())
144 Объявляет — uint32 SourceCrc = GetSource()->GetOrComputeCrc(bFullDataCrc).GetValue();
145 Операция — Ar << SourceCrc
147 Если (GetDifference())
149   Объявляет — uint32 DifferenceCrc = GetDifference()->GetOrComputeCrc(bFullDataCrc).GetValue();
150   Операция — Ar << DifferenceCrc
153 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564343"></a>

## UPCGDifferenceData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 156 · function

```
void UPCGDifferenceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 156–171

```
158 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
163 Объявляет — FString ClassName = StaticClass()->GetPathName();
164 Операция — Ar << ClassName
166 Объявляет — uint32 DiffMetadata = bDiffMetadata ? 1 : 0;
167 Операция — Ar << DiffMetadata
169 Объявляет — uint32 DensityFunctionValue = static_cast<uint32>(DensityFunction);
170 Операция — Ar << DensityFunctionValue
```

<a id="sym-564344"></a>

## UPCGDifferenceData::GetDimension

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 173 · function

```
int UPCGDifferenceData::GetDimension() const
```

AST · строки 173–176

```
175 Возвращает GetSource()->GetDimension()
```

<a id="sym-564345"></a>

## UPCGDifferenceData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 178 · function

```
FBox UPCGDifferenceData::GetBounds() const
```

AST · строки 178–181

```
180 Возвращает GetSource()->GetBounds()
```

<a id="sym-564346"></a>

## UPCGDifferenceData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 183 · function

```
FBox UPCGDifferenceData::GetStrictBounds() const
```

AST · строки 183–186

```
185 Возвращает GetDifference() ? FBox(EForceInit::ForceInit) : GetSource()->GetStrictBounds()
```

<a id="sym-564347"></a>

## UPCGDifferenceData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 188 · function

```
bool UPCGDifferenceData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 188–222

```
191 Вызывает check(GetSource())
193 Объявляет — FPCGPoint PointFromSource;
194 Если (!GetSource()->SamplePoint(InTransform, InBounds, PointFromSource, OutMetadata))
196   Возвращает false
199 Записывает в OutPoint значение PointFromSource
201 Объявляет — FPCGPoint PointFromDiff;
203 Если (GetDifference() && GetDifference()->SamplePoint(InTransform, InBounds, PointFromDiff, (bDiffMetadata ? OutMetadata : nullptr)))
205   Объявляет — const bool bBinaryDensity = (DensityFunction == EPCGDifferenceDensityFunction::Binary);
208   Записывает в OutPoint.Density значение bBinaryDensity ? 0 : FMath::Max(0, PointFromSource.Density - PointFromDiff.Density)
210   Если (bDiffMetadata && OutMetadata && OutPoint.Density > 0 && PointFromDiff.MetadataEntry != PCGInvalidEntryKey)
213     Вызывает OutMetadata->MergePointAttributesSubset(PointFromSource, OutMetadata, GetSource()->Metadata, PointFromDiff, OutMetadata, GetDifference()->Metadata, OutPoint, EPCGMetadataOp::Sub)
216   Возвращает OutPoint.Density > 0
218 Иначе
220   Возвращает true
```

<a id="sym-564348"></a>

## UPCGDifferenceData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 224 · function

```
bool UPCGDifferenceData::HasNonTrivialTransform() const
```

AST · строки 224–228

```
226 Вызывает check(GetSource())
227 Возвращает GetSource()->HasNonTrivialTransform()
```

<a id="sym-564349"></a>

## UPCGDifferenceData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 230 · function

```
const UPCGPointData * UPCGDifferenceData::CreatePointData(FPCGContext * Context) const
```

AST · строки 230–237

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDifferenceData::CreatePointData)
234 Объявляет — const UPCGBasePointData* SourcePointData = GetSource()->ToPointData(Context);
236 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, SourcePointData, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564350"></a>

## UPCGDifferenceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 239 · function

```
const UPCGPointArrayData * UPCGDifferenceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 239–246

```
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDifferenceData::CreatePointArrayData)
243 Объявляет — const UPCGBasePointData* SourcePointData = GetSource()->ToPointArrayData(Context);
245 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, SourcePointData, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564351"></a>

## UPCGDifferenceData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 248 · function

```
const UPCGBasePointData * UPCGDifferenceData::CreateBasePointData(FPCGContext * Context,const UPCGBasePointData * SourcePointData,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 248–372

```
250 Если (!SourcePointData)
252   Вызывает UE_LOGF(LogPCG, Error, "Difference unable to get source points")
253   Возвращает SourcePointData
256 Объявляет — const UPCGSpatialData* DifferenceData = GetDifference();
258 Если (!DifferenceData)
260   Вызывает UE_LOGF(LogPCG, Verbose, "Difference is trivial")
261   Возвращает SourcePointData
264 Объявляет — UPCGBasePointData* TargetPointData = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
265 Объявляет — const UPCGMetadata* SourceMetadata = SourcePointData->ConstMetadata();
267 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
268 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
270 Записывает в InitializeFromDataParams.SourceOverride значение SourcePointData
271 Вызывает TargetPointData->InitializeFromDataWithParams(InitializeFromDataParams)
273 Объявляет — UPCGMetadata* OutMetadata = TargetPointData->Metadata;
275 Объявляет — UPCGMetadata* TempDiffMetadata = nullptr;
276 Если (bDiffMetadata && OutMetadata)
278   Записывает в TempDiffMetadata значение FPCGContext::NewObject_AnyThread<UPCGMetadata>(Context)
279   Вызывает DifferenceData->InitializeTargetMetadata(FPCGInitializeFromDataParams{DifferenceData}, TempDiffMetadata)
282 Объявляет — constexpr int ChunkSize = FPCGSpatialDataProcessing::DefaultSamplePointsChunkSize;
284 Объявляет — auto ChunkSamplePoints = [this, SourceMetadata, TempDiffMetadata, OutMetadata](const TArrayView<TPair<FTransform, FBox>>& Samples, const UPCGBasePointData* SourcePointData, int32 SourceReadIndex, UPCGBasePointData* TargetPointData, int32 TargetWriteIndex) { int32 NumWritten = 0; FConstPCGPointValueRanges SourceRanges(SourcePointData); FPCGPointValueRanges TargetRanges(TargetPointData, /*bAllocate=*/false); const int32 NumPoints = Samples.Num(); TArray<FPCGPoint, TInlineAllocator<ChunkSize>> PointsFromDiff; PointsFromDiff.SetNum(NumPoints); check(GetDifference()); GetDifference()->SamplePoints(Samples, PointsFromDiff, TempDiffMetadata); struct FKeptPoint { int32 Index = 0; float Density = 0.f; }; TArray<FKeptPoint, TInlineAllocator<ChunkSize>> KeptPoints; TArray<int32, TInlineAllocator<ChunkSize>> RejectedPoints; const bool bBinaryDensity = (DensityFunction == EPCGDifferenceDensityFunction::Binary); for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex) { const int32 SourceIndex = SourceReadIndex + PointIndex; const FPCGPoint& PointFromDiff = PointsFromDiff[PointIndex]; const float Density = (bBinaryDensity && PointFromDiff.Density > 0) ? 0.0f : SourceRanges.DensityRange[SourceIndex] - PointFromDiff.Density; if (Density > 0) { KeptPoints.Add({ PointIndex, Density }); } else if (bKeepZeroDensityPoints) { RejectedPoints.Add(PointIndex); } } if (KeptPoints.Num() > 0) { for (const FKeptPoint& KeptPoint : KeptPoints) { const int32 WriteIndex = TargetWriteIndex + NumWritten; const int32 ReadIndex = SourceReadIndex + KeptPoint.Index; const FPCGPoint& PointFromDiff = PointsFromDiff[KeptPoint.Index]; TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex); TargetRanges.DensityRange[WriteIndex] = KeptPoint.Density; if (TempDiffMetadata && PointFromDiff.MetadataEntry != PCGInvalidEntryKey) { OutMetadata->MergeAttributesSubset(SourceRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromDiff.MetadataEntry, TempDiffMetadata, TempDiffMetadata, TargetRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Sub); } ++NumWritten; } } if (RejectedPoints.Num() > 0) { for (int32 RejectedIndex : RejectedPoints) { const int32 WriteIndex = TargetWriteIndex + NumWritten; const int32 ReadIndex = SourceReadIndex + RejectedIndex; TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex); TargetRanges.DensityRange[WriteIndex] = 0.f; ++NumWritten; } } return NumWritten; };
366 Объявляет — const EPCGPointNativeProperties PropertiesToAllocate = SourcePointData->GetAllocatedProperties() | EPCGPointNativeProperties::Density | EPCGPointNativeProperties::MetadataEntry;
368 Вызывает FPCGSpatialDataProcessing::SampleBasedRangeProcessing<ChunkSize>(Context ? &Context->AsyncState : nullptr, ChunkSamplePoints, SourcePointData, TargetPointData, PropertiesToAllocate)
370 Вызывает UE_LOGF(LogPCG, Verbose, "Difference generated %d points from %d source points", TargetPointData->GetNumPoints(), SourcePointData->GetNumPoints())
371 Возвращает TargetPointData
```

<a id="sym-564352"></a>

## UPCGDifferenceData::CreateBasePointData::__anon3b909e2b0102

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 285 · function

```
UPCGDifferenceData::CreateBasePointData::__anon3b909e2b0102(const TArrayView<TPair<FTransform, FBox>>& Samples, const UPCGBasePointData* SourcePointData, int32 SourceReadIndex, UPCGBasePointData* TargetPointData, int32 TargetWriteIndex)
```

Лямбда AST · строки 285–364

```
284 Захват лямбды — [this, SourceMetadata, TempDiffMetadata, OutMetadata]
286 Объявляет — int32 NumWritten = 0;
288 Объявляет — FConstPCGPointValueRanges SourceRanges(SourcePointData);
289 Объявляет — FPCGPointValueRanges TargetRanges(TargetPointData, /*bAllocate=*/false);
291 Объявляет — const int32 NumPoints = Samples.Num();
293 Объявляет — TArray<FPCGPoint, TInlineAllocator<ChunkSize>> PointsFromDiff;
294 Вызывает PointsFromDiff.SetNum(NumPoints)
296 Вызывает check(GetDifference())
297 Вызывает GetDifference()->SamplePoints(Samples, PointsFromDiff, TempDiffMetadata)
299 Операция — struct FKeptPoint { int32 Index = 0; float Density = 0.f; }
305 Объявляет — TArray<FKeptPoint, TInlineAllocator<ChunkSize>> KeptPoints;
306 Объявляет — TArray<int32, TInlineAllocator<ChunkSize>> RejectedPoints;
308 Объявляет — const bool bBinaryDensity = (DensityFunction == EPCGDifferenceDensityFunction::Binary);
310 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
312   Объявляет — const int32 SourceIndex = SourceReadIndex + PointIndex;
314   Объявляет — const FPCGPoint& PointFromDiff = PointsFromDiff[PointIndex];
316   Объявляет — const float Density = (bBinaryDensity && PointFromDiff.Density > 0) ? 0.0f : SourceRanges.DensityRange[SourceIndex] - PointFromDiff.Density;
318   Если (Density > 0)
320     Вызывает KeptPoints.Add({ PointIndex, Density })
322   Иначе
322     Если (bKeepZeroDensityPoints)
324       Вызывает RejectedPoints.Add(PointIndex)
328 Если (KeptPoints.Num() > 0)
330   Перебор — for (const FKeptPoint& KeptPoint : KeptPoints)
332     Объявляет — const int32 WriteIndex = TargetWriteIndex + NumWritten;
333     Объявляет — const int32 ReadIndex = SourceReadIndex + KeptPoint.Index;
335     Объявляет — const FPCGPoint& PointFromDiff = PointsFromDiff[KeptPoint.Index];
337     Вызывает TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex)
338     Записывает в TargetRanges.DensityRange[WriteIndex] значение KeptPoint.Density
340     Если (TempDiffMetadata && PointFromDiff.MetadataEntry != PCGInvalidEntryKey)
342       Вызывает OutMetadata->MergeAttributesSubset(SourceRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromDiff.MetadataEntry, TempDiffMetadata, TempDiffMetadata, TargetRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Sub)
345     Операция — ++NumWritten
349 Если (RejectedPoints.Num() > 0)
351   Перебор — for (int32 RejectedIndex : RejectedPoints)
353     Объявляет — const int32 WriteIndex = TargetWriteIndex + NumWritten;
354     Объявляет — const int32 ReadIndex = SourceReadIndex + RejectedIndex;
356     Вызывает TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex)
357     Записывает в TargetRanges.DensityRange[WriteIndex] значение 0.f
359     Операция — ++NumWritten
363 Возвращает NumWritten
```

<a id="sym-564353"></a>

## UPCGDifferenceData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 374 · function

```
UPCGSpatialData * UPCGDifferenceData::CopyInternal(FPCGContext * Context) const
```

AST · строки 374–396

```
376 Объявляет — UPCGDifferenceData* NewDifferenceData = FPCGContext::NewObject_AnyThread<UPCGDifferenceData>(Context);
378 Записывает в NewDifferenceData->Source значение Source
379 Записывает в NewDifferenceData->Difference значение Difference
380 Записывает в NewDifferenceData->DensityFunction значение DensityFunction
381 Если (DifferencesUnion)
383   Записывает в NewDifferenceData->DifferencesUnion значение static_cast<UPCGUnionData*>(DifferencesUnion->DuplicateData(Context))
385   Ветка препроцессора — #if WITH_EDITOR
386     Записывает в NewDifferenceData->RawPointerDifferencesUnion значение NewDifferenceData->DifferencesUnion
390 Ветка препроцессора — #if WITH_EDITOR
391   Записывает в NewDifferenceData->RawPointerSource значение NewDifferenceData->Source
392   Записывает в NewDifferenceData->RawPointerDifference значение NewDifferenceData->Difference
395 Возвращает NewDifferenceData
```

<a id="sym-564354"></a>

## UPCGDifferenceData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGDifferenceData.cpp, строка 398 · function

```
void UPCGDifferenceData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 398–422

```
400 Вызывает check(InParams.bInheritMetadata)
401 Вызывает check(MetadataToInitialize)
404 Если (InParams.bIsDuplicatingData)
406   Вызывает UPCGSpatialData::InitializeTargetMetadata(InParams, MetadataToInitialize)
407   Завершает вызов без значения
412 Если (Source)
414   Объявляет — FPCGInitializeFromDataParams CopyParams = InParams;
415   Записывает в CopyParams.SourceOverride значение nullptr
417   Записывает в CopyParams.Source значение InParams.SourceOverride ? InParams.SourceOverride : Source
418   Вызывает CopyParams.Source->InitializeTargetMetadata(CopyParams, MetadataToInitialize)
421 Вызывает MetadataToInitialize->AddAttributes(Metadata)
```

<a id="sym-564355"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 19 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoDynamicMesh,UPCGDynamicMeshData)
```

Границы Ctags · строки 19–25

```
24 Записывает в DynamicMesh значение ObjectInitializer.CreateDefaultSubobject<UDynamicMesh>(this, TEXT("DynamicMesh"))
```

<a id="sym-564356"></a>

## UPCGDynamicMeshData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 27 · function

```
void UPCGDynamicMeshData::Initialize(UDynamicMesh * InMesh,bool bCanTakeOwnership,const TArray<UMaterialInterface * > & InMaterials)
```

AST · строки 27–46

```
29 Вызывает check(DynamicMesh)
31 Если (!InMesh)
33   Вызывает UE_LOGF(LogPCG, Error, "Dynamic Mesh initialization failed because InMesh is null.")
34   Завершает вызов без значения
37 Если (bCanTakeOwnership)
39   Вызывает Initialize(std::move(InMesh->GetMeshRef()), InMaterials)
41 Иначе
44   Вызывает Initialize(UE::Geometry::FDynamicMesh3(InMesh->GetMeshRef()), InMaterials)
```

<a id="sym-564357"></a>

## UPCGDynamicMeshData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 48 · function

```
void UPCGDynamicMeshData::Initialize(UE::Geometry::FDynamicMesh3 && InMesh,const TArray<UMaterialInterface * > & InMaterials)
```

AST · строки 48–57

```
50 Вызывает check(DynamicMesh)
51 Вызывает DynamicMesh->SetMesh(std::move(InMesh))
52 Вызывает ResetBounds()
54 Записывает в bDynamicMeshOctreeIsDirty значение true
56 Вызывает SetMaterials(InMaterials)
```

<a id="sym-564358"></a>

## UPCGDynamicMeshData::ResetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 59 · function

```
void UPCGDynamicMeshData::ResetBounds() const
```

AST · строки 59–64

```
61 Вызывает check(DynamicMesh)
62 Записывает в CachedBounds значение static_cast<FBox>(DynamicMesh->GetMeshRef().GetBounds())
63 Записывает в bDynamicMeshBoundsAreDirty значение false
```

<a id="sym-564359"></a>

## UPCGDynamicMeshData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 66 · function

```
FBox UPCGDynamicMeshData::GetBounds() const
```

AST · строки 66–78

```
68 Если (bDynamicMeshBoundsAreDirty)
70   Объявляет — PCG::TScopeLock Lock(DynamicMeshBoundsLock);
71   Если (bDynamicMeshBoundsAreDirty)
73     Вызывает ResetBounds()
77 Возвращает CachedBounds
```

<a id="sym-564360"></a>

## UPCGDynamicMeshData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 80 · function

```
void UPCGDynamicMeshData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 80–100

```
82 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
84 Если (bFullDataCrc)
86   Если (Metadata)
88     Вызывает Metadata->Serialize(Ar)
91   Объявляет — FString ClassName = StaticClass()->GetPathName();
92   Операция — Ar << ClassName
94   Операция — Ar << DynamicMesh->GetMeshRef()
96 Иначе
98   Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564361"></a>

## UPCGDynamicMeshData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 102 · function

```
bool UPCGDynamicMeshData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 102–141

```
104 Если (!DynamicMesh)
106   Возвращает false
109 Объявляет — const FVector BoxCenter = InTransform.TransformPosition(InBounds.GetCenter());
110 Объявляет — const FVector HalfScaledExtents(InBounds.GetExtent() * InTransform.GetScale3D());
111 Объявляет — const UE::Geometry::FAxisAlignedBox3d ScaledBounds(BoxCenter - HalfScaledExtents, BoxCenter + HalfScaledExtents);
113 Если (!ScaledBounds.Intersects(GetBounds()))
115   Возвращает false
118 Объявляет — const UE::Geometry::FDynamicMeshOctree3& Octree = GetDynamicMeshOctree();
119 Объявляет — const UE::Geometry::FDynamicMesh3& MeshRef = DynamicMesh->GetMeshRef();
123 Объявляет — auto TriangleIntersectionTest = [this, &ScaledBounds, MeshRef](int32 TriangleID) -> bool { return ScaledBounds.Intersects(MeshRef.GetTriBounds(TriangleID)); };
128 Объявляет — const bool bIntersect = Octree.ParallelOverlapAnyQuery(ScaledBounds, TriangleIntersectionTest) != INDEX_NONE;
130 Если (bIntersect)
132   Записывает в OutPoint.Transform значение InTransform
133   Вызывает OutPoint.SetLocalBounds(InBounds)
134   Записывает в OutPoint.Density значение 1.0f
135   Возвращает true
137 Иначе
139   Возвращает false
```

<a id="sym-564362"></a>

## UPCGDynamicMeshData::SamplePoint::__anon5a3d60720102

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 124 · function

```
bool UPCGDynamicMeshData::SamplePoint::__anon5a3d60720102(int32 TriangleID)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [this, &ScaledBounds, MeshRef]
125 Возвращает ScaledBounds.Intersects(MeshRef.GetTriBounds(TriangleID))
```

<a id="sym-564363"></a>

## UPCGDynamicMeshData::GetDynamicMeshOctree

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 143 · function

```
const UE::Geometry::FDynamicMeshOctree3 & UPCGDynamicMeshData::GetDynamicMeshOctree() const
```

Границы Ctags · строки 143–172

```
145 Если (DynamicMesh && bDynamicMeshOctreeIsDirty)
147   Объявляет — PCG::TScopeLock Lock(DynamicMeshOctreeLock);
149   Если (bDynamicMeshOctreeIsDirty)
151     Если (DynamicMeshOctree.Mesh != DynamicMesh->GetMeshPtr())
154       Если (DynamicMeshOctree.Mesh)
156         Записывает в DynamicMeshOctree значение UE::Geometry::FDynamicMeshOctree3{}
159       Вызывает DynamicMeshOctree.Initialize(&DynamicMesh->GetMeshRef())
161     Иначе
164       Вызывает DynamicMeshOctree.ReinsertTriangles(DynamicMesh->GetMeshRef().TriangleIndicesItr())
167     Записывает в bDynamicMeshOctreeIsDirty значение false
171 Возвращает DynamicMeshOctree
```

<a id="sym-564364"></a>

## UPCGDynamicMeshData::ToBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 174 · function

```
const UPCGBasePointData * UPCGDynamicMeshData::ToBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 174–217

```
176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDynamicMeshData::CreatePointData)
178 Вызывает check(DynamicMesh)
180 Объявляет — TArray<FVector> Vertices;
182 Вызывает DynamicMesh->ProcessMesh([&Vertices](const FDynamicMesh3& ReadMesh) { Vertices.Reserve(ReadMesh.VertexCount()); for (int32 vid : ReadMesh.VertexIndicesItr()) { Vertices.Add(ReadMesh.GetVertex(vid)); } })
191 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
192 Вызывает Data->SetNumPoints(Vertices.Num())
193 Вызывает Data->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Seed)
194 Вызывает Data->MutableMetadata()->Initialize(ConstMetadata())
196 Объявляет — int32 NumWritten = 0;
197 Объявляет — FPCGPointValueRanges OutRanges(Data, /*bAllocate=*/false);
199 Перебор — for (const FVector& Vertex : Vertices)
201   Если (InBounds.IsValid && !InBounds.IsInside(Vertex))
203     Переходит к следующей итерации — continue;
206   Вызывает OutRanges.TransformRange[NumWritten].SetLocation(Vertex)
207   Записывает в OutRanges.SeedRange[NumWritten] значение PCGHelpers::ComputeSeedFromPosition(Vertex)
209   Операция — ++NumWritten
212 Вызывает Data->SetNumPoints(NumWritten)
214 Вызывает UE_LOGF(LogPCG, Verbose, "Dynamic Mesh extracted %d points", NumWritten)
216 Возвращает Data
```

<a id="sym-564365"></a>

## UPCGDynamicMeshData::ToBasePointData::__anon5a3d60720202

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 183 · function

```
UPCGDynamicMeshData::ToBasePointData::__anon5a3d60720202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 183–189

```
182 Захват лямбды — [&Vertices]
184 Вызывает Vertices.Reserve(ReadMesh.VertexCount())
185 Перебор — for (int32 vid : ReadMesh.VertexIndicesItr())
187   Вызывает Vertices.Add(ReadMesh.GetVertex(vid))
```

<a id="sym-564366"></a>

## UPCGDynamicMeshData::ToPointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 219 · function

```
const UPCGPointArrayData * UPCGDynamicMeshData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 219–222

```
221 Возвращает CastChecked<UPCGPointArrayData>(ToBasePointData(Context, InBounds, UPCGPointArrayData::StaticClass()))
```

<a id="sym-564367"></a>

## UPCGDynamicMeshData::ToPointData

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 224 · function

```
const UPCGPointData * UPCGDynamicMeshData::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 224–227

```
226 Возвращает CastChecked<UPCGPointData>(ToBasePointData(Context, InBounds, UPCGPointData::StaticClass()))
```

<a id="sym-564368"></a>

## UPCGDynamicMeshData::SetMaterials

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 229 · function

```
void UPCGDynamicMeshData::SetMaterials(const TArray<UMaterialInterface * > & InMaterials)
```

Выполняет присваивание Materials из InMaterials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в Materials значение InMaterials
```

<a id="sym-564369"></a>

## UPCGDynamicMeshData::SetMaterials

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 234 · function

```
void UPCGDynamicMeshData::SetMaterials(TArray<UMaterialInterface * > && InMaterials)
```

AST · строки 234–237

```
236 Записывает в Materials значение MoveTemp(InMaterials)
```

<a id="sym-564370"></a>

## UPCGDynamicMeshData::InitializeDynamicMeshComponentFromData

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 239 · function

```
void UPCGDynamicMeshData::InitializeDynamicMeshComponentFromData(UDynamicMeshComponent * InComponent) const
```

AST · строки 239–248

```
241 Вызывает check(InComponent)
243 Вызывает InComponent->SetMesh(UE::Geometry::FDynamicMesh3(DynamicMesh->GetMeshRef()))
244 Цикл — for (int32 i = 0; i < Materials.Num(); ++i)
246   Вызывает InComponent->SetMaterial(i, Materials[i])
```

<a id="sym-564371"></a>

## UPCGDynamicMeshData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGDynamicMeshData.cpp, строка 250 · function

```
UPCGSpatialData * UPCGDynamicMeshData::CopyInternal(FPCGContext * Context) const
```

AST · строки 250–258

```
252 Объявляет — UPCGDynamicMeshData* NewDynamicMeshData = FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(Context);
254 Вызывает NewDynamicMeshData->Initialize(DynamicMesh, /*bCanTakeOwnership=*/false)
255 Записывает в NewDynamicMeshData->Materials значение Materials
257 Возвращает NewDynamicMeshData
```

<a id="sym-564372"></a>

## PCGIntersectionDataMaths::ComputeDensity

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 19 · function

```
float PCGIntersectionDataMaths::ComputeDensity(float InDensityA,float InDensityB,EPCGIntersectionDensityFunction InDensityFunction)
```

AST · строки 19–29

```
21 Если (InDensityFunction == EPCGIntersectionDensityFunction::Minimum)
23   Возвращает FMath::Min(InDensityA, InDensityB)
25 Иначе
27   Возвращает InDensityA * InDensityB
```

<a id="sym-564373"></a>

## UPCGIntersectionData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 32 · function

```
void UPCGIntersectionData::Initialize(const UPCGSpatialData * InA,const UPCGSpatialData * InB)
```

AST · строки 32–46

```
34 Вызывает check(InA && InB)
35 Записывает в A значение InA
36 Записывает в B значение InB
37 Записывает в TargetActor значение A->TargetActor
39 Ветка препроцессора — #if WITH_EDITOR
40   Записывает в RawPointerA значение A
41   Записывает в RawPointerB значение B
44 Записывает в CachedBounds значение PCGHelpers::OverlapBounds(GetA()->GetBounds(), GetB()->GetBounds())
45 Записывает в CachedStrictBounds значение PCGHelpers::OverlapBounds(GetA()->GetStrictBounds(), GetB()->GetStrictBounds())
```

<a id="sym-564374"></a>

## UPCGIntersectionData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 49 · function

```
void UPCGIntersectionData::PostLoad()
```

AST · строки 49–55

```
51 Вызывает Super::PostLoad()
53 Записывает в RawPointerA значение A
54 Записывает в RawPointerB значение B
```

<a id="sym-564375"></a>

## UPCGIntersectionData::VisitDataNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 58 · function

```
void UPCGIntersectionData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

AST · строки 58–63

```
60 Вызывает check(GetA() && GetB())
61 Вызывает GetA()->VisitDataNetwork(Action)
62 Вызывает GetB()->VisitDataNetwork(Action)
```

<a id="sym-564376"></a>

## UPCGIntersectionData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 65 · function

```
FPCGCrc UPCGIntersectionData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 65–79

```
67 Объявляет — FArchiveCrc32 Ar;
69 Вызывает AddToCrc(Ar, bFullDataCrc)
72 Вызывает check(GetA() && GetB())
73 Объявляет — uint32 CrcA = GetA()->GetOrComputeCrc(bFullDataCrc).GetValue();
74 Объявляет — uint32 CrcB = GetB()->GetOrComputeCrc(bFullDataCrc).GetValue();
75 Операция — Ar << CrcA
76 Операция — Ar << CrcB
78 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564377"></a>

## UPCGIntersectionData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 81 · function

```
void UPCGIntersectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 81–93

```
83 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
88 Объявляет — FString ClassName = StaticClass()->GetPathName();
89 Операция — Ar << ClassName
91 Объявляет — uint32 DensityFunctionValue = static_cast<uint32>(DensityFunction);
92 Операция — Ar << DensityFunctionValue
```

<a id="sym-564378"></a>

## UPCGIntersectionData::GetDimension

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 95 · function

```
int UPCGIntersectionData::GetDimension() const
```

AST · строки 95–99

```
97 Вызывает check(GetA() && GetB())
98 Возвращает FMath::Min(GetA()->GetDimension(), GetB()->GetDimension())
```

<a id="sym-564379"></a>

## UPCGIntersectionData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 101 · function

```
FBox UPCGIntersectionData::GetBounds() const
```

AST · строки 101–105

```
103 Вызывает check(GetA() && GetB())
104 Возвращает CachedBounds
```

<a id="sym-564380"></a>

## UPCGIntersectionData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 107 · function

```
FBox UPCGIntersectionData::GetStrictBounds() const
```

AST · строки 107–111

```
109 Вызывает check(GetA() && GetB())
110 Возвращает CachedStrictBounds
```

<a id="sym-564381"></a>

## UPCGIntersectionData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 113 · function

```
bool UPCGIntersectionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 113–154

```
116 Вызывает check(GetA() && GetB())
117 Объявляет — const UPCGSpatialData* X = (GetA()->HasNonTrivialTransform() || !GetB()->HasNonTrivialTransform()) ? GetA() : GetB();
118 Объявляет — const UPCGSpatialData* Y = (X == GetA()) ? GetB() : GetA();
120 Объявляет — FPCGPoint PointFromX;
121 Если (!X->SamplePoint(InTransform, InBounds, PointFromX, OutMetadata))
123   Возвращает false
126 Объявляет — FPCGPoint PointFromY;
127 Если (!Y->SamplePoint(PointFromX.Transform, InBounds, PointFromY, OutMetadata))
129   Возвращает false
133 Записывает в OutPoint значение PointFromY
134 Записывает в OutPoint.Density значение PCGIntersectionDataMaths::ComputeDensity(PointFromX.Density, PointFromY.Density, DensityFunction)
135 Записывает в OutPoint.Color значение PointFromX.Color * PointFromY.Color
137 Если (OutMetadata)
139   Если (PointFromX.MetadataEntry != PCGInvalidEntryKey && PointFromY.MetadataEntry != PCGInvalidEntryKey)
141     Вызывает OutMetadata->MergePointAttributesSubset(PointFromX, OutMetadata, X->Metadata, PointFromY, OutMetadata, Y->Metadata, OutPoint, EPCGMetadataOp::Min)
143   Иначе
143     Если (PointFromX.MetadataEntry != PCGInvalidEntryKey)
145       Записывает в OutPoint.MetadataEntry значение PointFromX.MetadataEntry
147     Иначе
149       Записывает в OutPoint.MetadataEntry значение PointFromY.MetadataEntry
153 Возвращает true
```

<a id="sym-564382"></a>

## UPCGIntersectionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 156 · function

```
bool UPCGIntersectionData::HasNonTrivialTransform() const
```

AST · строки 156–160

```
158 Вызывает check(GetA() && GetB())
159 Возвращает GetA()->HasNonTrivialTransform() || GetB()->HasNonTrivialTransform()
```

<a id="sym-564383"></a>

## UPCGIntersectionData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 162 · function

```
const UPCGSpatialData * UPCGIntersectionData::FindFirstConcreteShapeFromNetwork() const
```

AST · строки 162–172

```
164 Вызывает check(GetA() && GetB())
166 Если (const UPCGSpatialData* CandidateA = GetA()->FindFirstConcreteShapeFromNetwork())
168   Возвращает CandidateA
171 Возвращает GetB()->FindFirstConcreteShapeFromNetwork()
```

<a id="sym-564384"></a>

## UPCGIntersectionData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 174 · function

```
const UPCGPointData * UPCGIntersectionData::CreatePointData(FPCGContext * Context) const
```

AST · строки 174–178

```
176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGIntersectionData::CreatePointData)
177 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564385"></a>

## UPCGIntersectionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 180 · function

```
const UPCGPointArrayData * UPCGIntersectionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 180–184

```
182 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGIntersectionData::CreatePointArrayData)
183 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564386"></a>

## UPCGIntersectionData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 186 · function

```
UPCGBasePointData * UPCGIntersectionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 186–202

```
188 Объявляет — const UPCGSpatialData* DataA = GetA();
189 Объявляет — const UPCGSpatialData* DataB = GetB();
190 Вызывает check(DataA && DataB)
194 Если (DataA->GetDimension() <= DataB->GetDimension())
196   Возвращает CreateAndFilterPointData(Context, DataA, DataB, PointDataClass)
198 Иначе
200   Возвращает CreateAndFilterPointData(Context, DataB, DataA, PointDataClass)
```

<a id="sym-564387"></a>

## UPCGIntersectionData::CreateAndFilterPointData

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 204 · function

```
UPCGBasePointData * UPCGIntersectionData::CreateAndFilterPointData(FPCGContext * Context,const UPCGSpatialData * X,const UPCGSpatialData * Y,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 204–326

```
206 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGIntersectionData::CreateAndFilterPointData)
207 Вызывает check(X && Y)
208 Вызывает check(X->GetDimension() <= Y->GetDimension())
210 Объявляет — const UPCGBasePointData* SourcePointData = X->ToBasePointData(Context, CachedBounds);
212 Если (!SourcePointData)
214   Вызывает UE_LOGF(LogPCG, Error, "Intersection unable to get source points")
215   Возвращает nullptr
218 Объявляет — const UPCGMetadata* SourceMetadata = SourcePointData->ConstMetadata();
219 Объявляет — const UPCGMetadata* ThisMetadata = ConstMetadata();
221 Объявляет — UPCGBasePointData* OutputData = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
222 Объявляет — UPCGMetadata* OutputMetadata = OutputData->MutableMetadata();
224 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
225 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
227 Записывает в InitializeFromDataParams.SourceOverride значение SourcePointData
228 Вызывает OutputData->InitializeFromDataWithParams(InitializeFromDataParams)
230 Объявляет — UPCGMetadata* TempYMetadata = nullptr;
231 Если (Y && Y->ConstMetadata())
233   Записывает в TempYMetadata значение FPCGContext::NewObject_AnyThread<UPCGMetadata>(Context)
234   Вызывает Y->InitializeTargetMetadata(FPCGInitializeFromDataParams{Y}, TempYMetadata)
237 Объявляет — const bool bPointDataHasCommonAttributes = (SourceMetadata && TempYMetadata && SourceMetadata->HasCommonAttributes(TempYMetadata));
239 Объявляет — constexpr int ChunkSize = FPCGSpatialDataProcessing::DefaultSamplePointsChunkSize;
241 Объявляет — auto ChunkSamplePoints = [this, SourceMetadata, Y, TempYMetadata, bPointDataHasCommonAttributes](const TArrayView<TPair<FTransform, FBox>>& Samples, const UPCGBasePointData* SourcePointData, int32 SourceReadIndex, UPCGBasePointData* TargetPointData, int32 TargetWriteIndex) { int32 NumWritten = 0; const FConstPCGPointValueRanges SourceRanges(SourcePointData); FPCGPointValueRanges TargetRanges(TargetPointData, /*bAllocate=*/false); const int NumPoints = Samples.Num(); TArray<FPCGPoint, TInlineAllocator<ChunkSize>> PointsFromY; PointsFromY.SetNum(NumPoints); Y->SamplePoints(Samples, PointsFromY, TempYMetadata); TArray<int32, TInlineAllocator<ChunkSize>> KeptPoints; TArray<int32, TInlineAllocator<ChunkSize>> RejectedPoints; // Filter points based on output density for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex) { const int32 SourceIndex = SourceReadIndex + PointIndex; FPCGPoint& PointFromY = PointsFromY[PointIndex]; if (PointFromY.Density > 0) { KeptPoints.Add(PointIndex); // note: not the sampled point } else if (bKeepZeroDensityPoints) { RejectedPoints.Add(PointIndex); // note: not the sampled point } } if (KeptPoints.Num() > 0) { for (int32 KeptIndex : KeptPoints) { const int32 WriteIndex = TargetWriteIndex + NumWritten; const int32 ReadIndex = SourceReadIndex + KeptIndex; FPCGPoint& PointFromY = PointsFromY[KeptIndex]; TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex); TargetRanges.DensityRange[WriteIndex] = PCGIntersectionDataMaths::ComputeDensity(SourceRanges.DensityRange[ReadIndex], PointFromY.Density, DensityFunction); TargetRanges.ColorRange[WriteIndex] = SourceRanges.ColorRange[ReadIndex] * PointFromY.Color; // TODO: create an array-based MergePointsAttributeSubset.. // If either the point from Y has metadata or the merge would be a non-trivial value, then perform the full merge UPCGMetadata* TargetMetadata = TargetPointData->MutableMetadata(); if (TargetMetadata && (bPointDataHasCommonAttributes || PointFromY.MetadataEntry != PCGInvalidEntryKey)) { TargetMetadata->MergeAttributesSubset(SourceRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromY.MetadataEntry, TempYMetadata, TempYMetadata, TargetRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Min); } ++NumWritten; } } if (RejectedPoints.Num() > 0) { for (int32 RejectedIndex : RejectedPoints) { const int32 WriteIndex = TargetWriteIndex + NumWritten; const int32 ReadIndex = SourceReadIndex + RejectedIndex; TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex); TargetRanges.DensityRange[WriteIndex] = 0.f; ++NumWritten; } } return NumWritten; };
319 Объявляет — const EPCGPointNativeProperties PropertiesToAllocate = SourcePointData->GetAllocatedProperties() | EPCGPointNativeProperties::Density | EPCGPointNativeProperties::Color | EPCGPointNativeProperties::MetadataEntry;
321 Вызывает FPCGSpatialDataProcessing::SampleBasedRangeProcessing<ChunkSize>(Context ? &Context->AsyncState : nullptr, ChunkSamplePoints, SourcePointData, OutputData, PropertiesToAllocate)
323 Вызывает UE_LOGF(LogPCG, Verbose, "Intersection generated %d points from %d source points", OutputData->GetNumPoints(), SourcePointData->GetNumPoints())
325 Возвращает OutputData
```

<a id="sym-564388"></a>

## UPCGIntersectionData::CreateAndFilterPointData::__anon62d676f70102

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 242 · function

```
UPCGIntersectionData::CreateAndFilterPointData::__anon62d676f70102(const TArrayView<TPair<FTransform, FBox>>& Samples, const UPCGBasePointData* SourcePointData, int32 SourceReadIndex, UPCGBasePointData* TargetPointData, int32 TargetWriteIndex)
```

Лямбда AST · строки 242–317

```
241 Захват лямбды — [this, SourceMetadata, Y, TempYMetadata, bPointDataHasCommonAttributes]
243 Объявляет — int32 NumWritten = 0;
245 Объявляет — const FConstPCGPointValueRanges SourceRanges(SourcePointData);
246 Объявляет — FPCGPointValueRanges TargetRanges(TargetPointData, /*bAllocate=*/false);
248 Объявляет — const int NumPoints = Samples.Num();
250 Объявляет — TArray<FPCGPoint, TInlineAllocator<ChunkSize>> PointsFromY;
251 Вызывает PointsFromY.SetNum(NumPoints)
253 Вызывает Y->SamplePoints(Samples, PointsFromY, TempYMetadata)
255 Объявляет — TArray<int32, TInlineAllocator<ChunkSize>> KeptPoints;
256 Объявляет — TArray<int32, TInlineAllocator<ChunkSize>> RejectedPoints;
259 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
261   Объявляет — const int32 SourceIndex = SourceReadIndex + PointIndex;
263   Объявляет — FPCGPoint& PointFromY = PointsFromY[PointIndex];
265   Если (PointFromY.Density > 0)
267     Вызывает KeptPoints.Add(PointIndex)
269   Иначе
269     Если (bKeepZeroDensityPoints)
271       Вызывает RejectedPoints.Add(PointIndex)
275 Если (KeptPoints.Num() > 0)
277   Перебор — for (int32 KeptIndex : KeptPoints)
279     Объявляет — const int32 WriteIndex = TargetWriteIndex + NumWritten;
280     Объявляет — const int32 ReadIndex = SourceReadIndex + KeptIndex;
282     Объявляет — FPCGPoint& PointFromY = PointsFromY[KeptIndex];
284     Вызывает TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex)
286     Записывает в TargetRanges.DensityRange[WriteIndex] значение PCGIntersectionDataMaths::ComputeDensity(SourceRanges.DensityRange[ReadIndex], PointFromY.Density, DensityFunction)
287     Записывает в TargetRanges.ColorRange[WriteIndex] значение SourceRanges.ColorRange[ReadIndex] * PointFromY.Color
291     Объявляет — UPCGMetadata* TargetMetadata = TargetPointData->MutableMetadata();
292     Если (TargetMetadata && (bPointDataHasCommonAttributes || PointFromY.MetadataEntry != PCGInvalidEntryKey))
294       Вызывает TargetMetadata->MergeAttributesSubset(SourceRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromY.MetadataEntry, TempYMetadata, TempYMetadata, TargetRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Min)
297     Операция — ++NumWritten
301 Если (RejectedPoints.Num() > 0)
303   Перебор — for (int32 RejectedIndex : RejectedPoints)
305     Объявляет — const int32 WriteIndex = TargetWriteIndex + NumWritten;
306     Объявляет — const int32 ReadIndex = SourceReadIndex + RejectedIndex;
308     Вызывает TargetRanges.SetFromValueRanges(WriteIndex, SourceRanges, ReadIndex)
310     Записывает в TargetRanges.DensityRange[WriteIndex] значение 0.f
312     Операция — ++NumWritten
316 Возвращает NumWritten
```

<a id="sym-564389"></a>

## UPCGIntersectionData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 328 · function

```
UPCGSpatialData * UPCGIntersectionData::CopyInternal(FPCGContext * Context) const
```

AST · строки 328–344

```
330 Объявляет — UPCGIntersectionData* NewIntersectionData = FPCGContext::NewObject_AnyThread<UPCGIntersectionData>(Context);
332 Записывает в NewIntersectionData->DensityFunction значение DensityFunction
333 Записывает в NewIntersectionData->A значение A
334 Записывает в NewIntersectionData->B значение B
335 Записывает в NewIntersectionData->CachedBounds значение CachedBounds
336 Записывает в NewIntersectionData->CachedStrictBounds значение CachedStrictBounds
338 Ветка препроцессора — #if WITH_EDITOR
339   Записывает в NewIntersectionData->RawPointerA значение RawPointerA
340   Записывает в NewIntersectionData->RawPointerB значение RawPointerB
343 Возвращает NewIntersectionData
```

<a id="sym-564390"></a>

## UPCGIntersectionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGIntersectionData.cpp, строка 346 · function

```
void UPCGIntersectionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 346–376

```
348 Вызывает check(InParams.bInheritMetadata)
349 Вызывает check(MetadataToInitialize)
352 Если (InParams.bIsDuplicatingData)
354   Вызывает UPCGSpatialData::InitializeTargetMetadata(InParams, MetadataToInitialize)
355   Завершает вызов без значения
358 Вызывает check(GetA())
359 Вызывает check(GetB())
363 Объявляет — FPCGInitializeFromDataParams ParamsCopy = InParams;
364 Записывает в ParamsCopy.SourceOverride значение nullptr
366 Объявляет — const UPCGSpatialData* SourceData = (GetA()->GetDimension() <= GetB()->GetDimension()) ? GetA() : GetB();
367 Объявляет — const UPCGSpatialData* OtherData = SourceData == GetA() ? GetB() : GetA();
369 Записывает в ParamsCopy.Source значение InParams.SourceOverride ? InParams.SourceOverride.Get() : SourceData
370 Вызывает ParamsCopy.Source->InitializeTargetMetadata(ParamsCopy, MetadataToInitialize)
372 Записывает в ParamsCopy.Source значение OtherData
373 Вызывает ParamsCopy.Source->InitializeTargetMetadata(ParamsCopy, MetadataToInitialize)
375 Вызывает MetadataToInitialize->AddAttributes(Metadata)
```

<a id="sym-564391"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 36 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoLandscape,UPCGLandscapeData)
```

Границы Ctags · строки 36–82

```
40 Объявляет — TSet<ALandscapeProxy*> LandscapesToIgnore;
42 Перебор — for (TWeakObjectPtr<ALandscapeProxy> InLandscape : InLandscapes)
44   Если (InLandscape.IsValid() && InLandscape->GetLandscapeActor() != InLandscape.Get())
46     Вызывает LandscapesToIgnore.Add(InLandscape->GetLandscapeActor())
50 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> FilteredLandscapes;
51 Перебор — for (TWeakObjectPtr<ALandscapeProxy> InLandscape : InLandscapes)
53   Если (InLandscape.IsValid() && !LandscapesToIgnore.Contains(InLandscape.Get()))
55     Вызывает FilteredLandscapes.Add(InLandscape)
59 Перебор — for (TWeakObjectPtr<ALandscapeProxy> Landscape : FilteredLandscapes)
61   Вызывает check(Landscape.IsValid())
62   Вызывает Landscapes.Emplace(Landscape.Get())
65   Вызывает LandscapeInfos.AddUnique(Landscape->GetLandscapeInfo())
66   Вызывает BoundsToLandscapeInfos.Emplace(PCGHelpers::GetLandscapeBounds(Landscape.Get()), Landscape->GetLandscapeInfo())
69 Вызывает check(!Landscapes.IsEmpty())
71 Объявляет — ALandscapeProxy* FirstLandscape = Landscapes[0].Get();
72 Вызывает check(FirstLandscape)
74 Записывает в Bounds значение InBounds
75 Записывает в DataProps значение InDataProps
77 Записывает в Transform значение FirstLandscape->GetActorTransform()
80 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(FirstLandscape->GetWorld());
81 Записывает в LandscapeCache значение PCGSubsystem ? PCGSubsystem->GetLandscapeCache() : nullptr
```

<a id="sym-564392"></a>

## UPCGLandscapeData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 84 · function

```
void UPCGLandscapeData::PostLoad()
```

AST · строки 84–125

```
86 Вызывает Super::PostLoad()
88 Объявляет — ALandscapeProxy* FirstLandscape = nullptr;
90 Перебор — for (TSoftObjectPtr<ALandscapeProxy> Landscape : Landscapes)
92   Вызывает Landscape.LoadSynchronous()
93   Если (Landscape.Get())
95     Вызывает LandscapeInfos.AddUnique(Landscape->GetLandscapeInfo())
96     Вызывает BoundsToLandscapeInfos.Emplace(PCGHelpers::GetLandscapeBounds(Landscape.Get()), Landscape->GetLandscapeInfo())
98     Если (!FirstLandscape)
100       Записывает в FirstLandscape значение Landscape.Get()
103   Иначе
105     Вызывает UE_LOGF(LogPCG, Warning, "Was unable to load landscape in landscape data")
109 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(FirstLandscape ? FirstLandscape->GetWorld() : nullptr);
110 Записывает в LandscapeCache значение PCGSubsystem ? PCGSubsystem->GetLandscapeCache() : nullptr
112 Ветка препроцессора — #if WITH_EDITOR
113   Если (bHeightOnly_DEPRECATED)
115     Записывает в DataProps.bGetHeightOnly значение bHeightOnly_DEPRECATED
116     Записывает в bHeightOnly_DEPRECATED значение false
119   Если (!bUseMetadata_DEPRECATED)
121     Записывает в DataProps.bGetLayerWeights значение bUseMetadata_DEPRECATED
122     Записывает в bUseMetadata_DEPRECATED значение true
```

<a id="sym-564393"></a>

## UPCGLandscapeData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 127 · function

```
void UPCGLandscapeData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 127–133

```
129 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
132 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564394"></a>

## UPCGLandscapeData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 135 · function

```
FBox UPCGLandscapeData::GetBounds() const
```

AST · строки 135–138

```
137 Возвращает Bounds
```

<a id="sym-564395"></a>

## UPCGLandscapeData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 140 · function

```
FBox UPCGLandscapeData::GetStrictBounds() const
```

AST · строки 140–145

```
144 Возвращает Bounds
```

<a id="sym-564396"></a>

## UPCGLandscapeData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 147 · function

```
bool UPCGLandscapeData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 147–202

```
149 Объявляет — const ULandscapeInfo* LandscapeInfo = GetLandscapeInfo(InTransform.GetLocation());
150 Если (!LandscapeInfo || !LandscapeInfo->GetLandscapeProxy())
152   Возвращает false
155 Объявляет — const FTransform LandscapeTransform = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld();
158 Объявляет — const FTransform BoundsTransformInLanscapeSpace = InTransform.GetRelativeTransform(LandscapeTransform);
159 Объявляет — FBox BoundsInLanscapeSpace = InBounds.TransformBy(BoundsTransformInLanscapeSpace);
162 Объявляет — const int ComponentMapKeyMinX = FMath::FloorToInt(BoundsInLanscapeSpace.Min.X / LandscapeInfo->ComponentSizeQuads);
163 Объявляет — const int ComponentMapKeyMaxX = FMath::FloorToInt(BoundsInLanscapeSpace.Max.X / LandscapeInfo->ComponentSizeQuads);
164 Объявляет — const int ComponentMapKeyMinY = FMath::FloorToInt(BoundsInLanscapeSpace.Min.Y / LandscapeInfo->ComponentSizeQuads);
165 Объявляет — const int ComponentMapKeyMaxY = FMath::FloorToInt(BoundsInLanscapeSpace.Max.Y / LandscapeInfo->ComponentSizeQuads);
167 Объявляет — TArray<ULandscapeHeightfieldCollisionComponent*, TInlineAllocator<1>> LandscapeCollisionComponents;
169 Цикл — for (int X = ComponentMapKeyMinX; X <= ComponentMapKeyMaxX; ++X)
171   Цикл — for (int Y = ComponentMapKeyMinY; Y <= ComponentMapKeyMaxY; ++Y)
173     Объявляет — ULandscapeHeightfieldCollisionComponent* CollisionComponent = LandscapeInfo->XYtoCollisionComponentMap.FindRef(FIntPoint(X, Y));
175     Если (CollisionComponent)
177       Вызывает LandscapeCollisionComponents.AddUnique(CollisionComponent)
182 Объявляет — FCollisionShape CollisionShape;
183 Если (!LandscapeCollisionComponents.IsEmpty())
185   Вызывает CollisionShape.SetBox(FVector3f(InBounds.GetExtent() * InTransform.GetScale3D()))
189 Перебор — for (ULandscapeHeightfieldCollisionComponent* Component : LandscapeCollisionComponents)
191   Вызывает check(Component)
192   Объявляет — TArray<FOverlapResult> OutOverlap;
193   Если (Component->OverlapComponentWithResult(InTransform.GetLocation(), InTransform.GetRotation(), CollisionShape, OutOverlap))
195     Операция — new(&OutPoint) FPCGPoint(InTransform, /*Density=*/1.0f, /*Seed=*/0)
196     Вызывает OutPoint.SetLocalBounds(InBounds)
197     Возвращает true
201 Возвращает false
```

<a id="sym-564397"></a>

## UPCGLandscapeData::SamplePoints

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 204 · function

```
void UPCGLandscapeData::SamplePoints(const TArrayView<const TPair<FTransform,FBox>> & Samples,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

AST · строки 204–324

```
208 Объявляет — constexpr int32 ChunkSize = FPCGSpatialDataProcessing::DefaultSamplePointsChunkSize;
209 Объявляет — TMap<ULandscapeHeightfieldCollisionComponent*, TArray<int, TInlineAllocator<ChunkSize>>> LandscapeCollisionComponentsToSamples;
210 Объявляет — TMap<const ULandscapeInfo*, FTransform> LandscapeTransformsMap;
212 Цикл — for (int SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
214   Объявляет — const TPair<FTransform, FBox>& Sample = Samples[SampleIndex];
215   Объявляет — const ULandscapeInfo* LandscapeInfo = GetLandscapeInfo(Sample.Key.GetLocation());
218   Записывает в OutPoints[SampleIndex].Density значение 0
220   Если (!LandscapeInfo || !LandscapeInfo->GetLandscapeProxy())
222     Переходит к следующей итерации — continue;
225   Если (!LandscapeTransformsMap.Contains(LandscapeInfo))
227     Вызывает LandscapeTransformsMap.Add(LandscapeInfo, LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld())
230   Объявляет — const FTransform& LandscapeTransform = LandscapeTransformsMap[LandscapeInfo];
233   Объявляет — const FTransform BoundsTransformInLanscapeSpace = Sample.Key.GetRelativeTransform(LandscapeTransform);
234   Объявляет — FBox BoundsInLanscapeSpace = Sample.Value.TransformBy(BoundsTransformInLanscapeSpace);
238   Объявляет — const int ComponentMapKeyMinX = FMath::FloorToInt(BoundsInLanscapeSpace.Min.X / LandscapeInfo->ComponentSizeQuads);
239   Объявляет — const int ComponentMapKeyMaxX = FMath::FloorToInt(BoundsInLanscapeSpace.Max.X / LandscapeInfo->ComponentSizeQuads);
240   Объявляет — const int ComponentMapKeyMinY = FMath::FloorToInt(BoundsInLanscapeSpace.Min.Y / LandscapeInfo->ComponentSizeQuads);
241   Объявляет — const int ComponentMapKeyMaxY = FMath::FloorToInt(BoundsInLanscapeSpace.Max.Y / LandscapeInfo->ComponentSizeQuads);
243   Цикл — for (int X = ComponentMapKeyMinX; X <= ComponentMapKeyMaxX; ++X)
245     Цикл — for (int Y = ComponentMapKeyMinY; Y <= ComponentMapKeyMaxY; ++Y)
247       Если (ULandscapeHeightfieldCollisionComponent* CollisionComponent = LandscapeInfo->XYtoCollisionComponentMap.FindRef(FIntPoint(X, Y)))
249         Вызывает LandscapeCollisionComponentsToSamples.FindOrAdd(CollisionComponent).Add(SampleIndex)
255 Если (LandscapeCollisionComponentsToSamples.IsEmpty())
257   Завершает вызов без значения
260 Объявляет — TArray<FCollisionShape, TInlineAllocator<ChunkSize>> CollisionShapes;
261 Объявляет — TArray<FPhysicsShapeAdapter_Chaos, TInlineAllocator<ChunkSize>> CollisionShapeAdapters;
262 Объявляет — TBitArray<TInlineAllocator<ChunkSize>> KeptSamples(false, Samples.Num());
263 Вызывает CollisionShapes.Reserve(Samples.Num())
265 Перебор — for (const TPair<FTransform, FBox>& Sample : Samples)
267   Объявляет — FCollisionShape& CollisionShape = CollisionShapes.Emplace_GetRef();
268   Вызывает CollisionShape.SetBox(FVector3f(Sample.Value.GetExtent() * Sample.Key.GetScale3D()))
269   Вызывает CollisionShapeAdapters.Emplace(Sample.Key.GetRotation(), CollisionShape)
273 Объявляет — TArray<ChaosInterface::FOverlapHit> OverlapHits;
274 Перебор — for (const auto& ComponentToSamples : LandscapeCollisionComponentsToSamples)
276   Объявляет — ULandscapeHeightfieldCollisionComponent* Component = ComponentToSamples.Key;
277   Объявляет — const TArray<int, TInlineAllocator<ChunkSize>>& SampleIndices = ComponentToSamples.Value;
281   Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects = Component->GetAllPhysicsObjects();
282   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Objects);
283   Записывает в Objects значение Objects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
290   Объявляет — Chaos::FPhysicsObjectCollisionInterface_External CollisionInterface{ Interface.GetInterface() };
292   Перебор — for (int ShapeIndex : SampleIndices)
294     Если (KeptSamples[ShapeIndex])
296       Переходит к следующей итерации — continue;
299     Объявляет — const FPhysicsGeometry& Geometry = CollisionShapeAdapters[ShapeIndex].GetGeometry();
300     Объявляет — const FTransform& SampleTransform = Samples[ShapeIndex].Key;
302     Если (CollisionInterface.ShapeOverlap(Objects, Geometry, { SampleTransform.GetRotation(), SampleTransform.GetLocation() }, OverlapHits))
304       Если (!OverlapHits.IsEmpty())
306         Записывает в KeptSamples[ShapeIndex] значение true
309       Вызывает OverlapHits.Reset()
315 Цикл — for (int SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
317   Объявляет — FPCGPoint& OutPoint = OutPoints[SampleIndex];
318   Если (KeptSamples[SampleIndex])
320     Операция — new(&OutPoint) FPCGPoint(Samples[SampleIndex].Key, /*Density=*/1.0f, /*Seed=*/0)
321     Вызывает OutPoint.SetLocalBounds(Samples[SampleIndex].Value)
```

<a id="sym-564398"></a>

## UPCGLandscapeData::SamplePoints::__anon7eedf8cb0102

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 285 · function

```
UPCGLandscapeData::SamplePoints::__anon7eedf8cb0102(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&Interface]
286 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-564399"></a>

## UPCGLandscapeData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 326 · function

```
bool UPCGLandscapeData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 326–430

```
328 Если (!LandscapeCache)
330   Возвращает false
333 Объявляет — const ULandscapeInfo* LandscapeInfo = GetLandscapeInfo(InTransform.GetLocation());
334 Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo ? LandscapeInfo->GetLandscapeProxy() : nullptr;
335 Если (!LandscapeProxy)
337   Возвращает false
340 Объявляет — const FTransform LandscapeTransform = LandscapeProxy->LandscapeActorToWorld();
343 Объявляет — const FVector LocalPoint = LandscapeTransform.InverseTransformPosition(InTransform.GetLocation());
344 Объявляет — const FIntPoint ComponentMapKey(FMath::FloorToInt(LocalPoint.X / LandscapeInfo->ComponentSizeQuads), FMath::FloorToInt(LocalPoint.Y / LandscapeInfo->ComponentSizeQuads));
346 Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> LandscapeCacheEntry = LandscapeCache->GetCacheEntry(LandscapeInfo, ComponentMapKey);
348 Если (!LandscapeCacheEntry)
350   Возвращает false
353 Объявляет — const FVector2D ComponentLocalPoint(LocalPoint.X - ComponentMapKey.X * LandscapeInfo->ComponentSizeQuads, LocalPoint.Y - ComponentMapKey.Y * LandscapeInfo->ComponentSizeQuads);
355 Если (DataProps.bGetHeightOnly)
357   Вызывает LandscapeCacheEntry->GetInterpolatedPointHeightOnly(ComponentLocalPoint, OutPoint, DataProps.bGetLayerWeights ? OutMetadata : nullptr)
359 Иначе
361   Вызывает LandscapeCacheEntry->GetInterpolatedPoint(ComponentLocalPoint, OutPoint, DataProps.bGetLayerWeights ? OutMetadata : nullptr)
365 Вызывает LandscapeCacheEntry.Reset()
367 Объявляет — ULandscapeHeightfieldCollisionComponent* LandscapeCollisionComponent = LandscapeInfo->XYtoCollisionComponentMap.FindRef(ComponentMapKey);
369 Если (DataProps.bGetActorReference && OutMetadata && LandscapeCollisionComponent)
371   Если (FPCGMetadataAttribute<FSoftObjectPath>* ActorReferenceAttribute = OutMetadata->FindOrCreateAttribute<FSoftObjectPath>(PCGPointDataConstants::ActorReferenceAttribute))
374     Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
375     Вызывает ActorReferenceAttribute->SetValue(OutPoint.MetadataEntry, FSoftObjectPath(LandscapeCollisionComponent->GetOwner()))
379 Если (DataProps.bGetPhysicalMaterial && OutMetadata && LandscapeCollisionComponent)
381   Если (FPCGMetadataAttribute<FSoftObjectPath>* PhysicalMaterialAttribute = OutMetadata->FindOrCreateAttribute<FSoftObjectPath>(PCGWorldQueryConstants::PhysicalMaterialReferenceAttribute))
383     Если (UPhysicalMaterial* PhysicalMaterial = LandscapeCollisionComponent->GetPhysicalMaterial(static_cast<float>(ComponentLocalPoint.X), static_cast<float>(ComponentLocalPoint.Y), EHeightfieldSource::Complex))
385       Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
386       Вызывает PhysicalMaterialAttribute->SetValue(OutPoint.MetadataEntry, FSoftObjectPath(PhysicalMaterial))
391 Если (DataProps.bGetComponentCoordinates && OutMetadata)
393   Если (FPCGMetadataAttribute<int32>* ComponentXAttribute = OutMetadata->FindOrCreateAttribute<int32>(PCGLandscapeDataConstants::ComponentXAttribute))
395     Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
396     Вызывает ComponentXAttribute->SetValue(OutPoint.MetadataEntry, ComponentMapKey.X)
399   Если (FPCGMetadataAttribute<int32>* ComponentYAttribute = OutMetadata->FindOrCreateAttribute<int32>(PCGLandscapeDataConstants::ComponentYAttribute))
401     Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
402     Вызывает ComponentYAttribute->SetValue(OutPoint.MetadataEntry, ComponentMapKey.Y)
407 Если (!InParams.bProjectPositions)
409   Вызывает OutPoint.Transform.SetLocation(InTransform.GetLocation())
412 Если (!InParams.bProjectRotations)
414   Вызывает OutPoint.Transform.SetRotation(InTransform.GetRotation())
416 Иначе
419   Объявляет — FVector RotVector = InTransform.GetRotation().ToRotationVector();
420   Записывает в RotVector.X значение RotVector.Y = 0
421   Вызывает OutPoint.Transform.SetRotation(OutPoint.Transform.GetRotation() * FQuat::MakeFromRotationVector(RotVector))
424 Если (!InParams.bProjectScales)
426   Вызывает OutPoint.Transform.SetScale3D(InTransform.GetScale3D())
429 Возвращает true
```

<a id="sym-564400"></a>

## UPCGLandscapeData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 432 · function

```
const UPCGPointData * UPCGLandscapeData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 432–437

```
434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeData::CreatePointData)
436 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, InBounds, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564401"></a>

## UPCGLandscapeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 439 · function

```
const UPCGPointArrayData * UPCGLandscapeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 439–444

```
441 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeData::CreatePointArrayData)
443 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, InBounds, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564402"></a>

## UPCGLandscapeData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 446 · function

```
const UPCGBasePointData * UPCGLandscapeData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 446–587

```
448 Если (LandscapeInfos.IsEmpty() || !LandscapeCache)
450   Вызывает PCGLog::LogErrorOnGraph(NSLOCTEXT("PCGLandscapeData", "RequiredDataNotInitialized", "PCG Landscape cache or Landscape info are not initialized"), Context)
451   Возвращает nullptr
454 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
456 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
457 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
458 Вызывает Data->InitializeFromDataWithParams(InitializeFromDataParams)
461 Объявляет — EPCGPointNativeProperties PropertiesToAllocate = EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Seed | EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax;
463 Объявляет — FBox EffectiveBounds = Bounds;
464 Если (InBounds.IsValid)
466   Записывает в EffectiveBounds значение Bounds.Overlap(InBounds)
470 Если (!EffectiveBounds.IsValid)
472   Возвращает Data
476 Объявляет — UPCGMetadata* OutMetadata = DataProps.bGetLayerWeights ? Data->Metadata.Get() : nullptr;
477 Если (OutMetadata)
479   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::MetadataEntry
482 Объявляет — int32 NumPoints = 0;
486 Перебор — for (ULandscapeInfo* LandscapeInfo : LandscapeInfos)
488   Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo ? LandscapeInfo->GetLandscapeProxy() : nullptr;
489   Если (!LandscapeProxy)
491     Переходит к следующей итерации — continue;
494   Объявляет — const FTransform LandscapeTransform = LandscapeProxy->LandscapeActorToWorld();
495   Объявляет — const int32 ComponentSizeQuads = LandscapeInfo->ComponentSizeQuads;
498   Объявляет — const FVector MinPt = LandscapeTransform.InverseTransformPosition(EffectiveBounds.Min);
499   Объявляет — const FVector MaxPt = LandscapeTransform.InverseTransformPosition(EffectiveBounds.Max);
502   Объявляет — const int32 MinX = FMath::CeilToInt(MinPt.X);
503   Объявляет — const int32 MaxX = FMath::FloorToInt(MaxPt.X);
504   Объявляет — const int32 MinY = FMath::CeilToInt(MinPt.Y);
505   Объявляет — const int32 MaxY = FMath::FloorToInt(MaxPt.Y);
508   Если (MaxX < MinX || MaxY < MinY)
510     Переходит к следующей итерации — continue;
513   Объявляет — const int64 PointCountUpperBound = (1 + MaxX - MinX) * (1 + MaxY - MinY);
514   Объявляет — const int32 PointsBeforeNum = NumPoints;
515   Если (PointCountUpperBound > 0)
517     Вызывает Data->SetNumPoints(PointsBeforeNum + PointCountUpperBound)
518     Вызывает Data->AllocateProperties(PropertiesToAllocate)
521   Объявляет — FPCGPointValueRanges OutRanges(Data, /*bAllocate=*/false);
523   Объявляет — const int32 MinComponentX = MinX / ComponentSizeQuads;
524   Объявляет — const int32 MaxComponentX = MaxX / ComponentSizeQuads;
525   Объявляет — const int32 MinComponentY = MinY / ComponentSizeQuads;
526   Объявляет — const int32 MaxComponentY = MaxY / ComponentSizeQuads;
527   Объявляет — const FGuid LandscapeGuid = LandscapeProxy->GetOriginalLandscapeGuid();
529   Цикл — for (int32 ComponentX = MinComponentX; ComponentX <= MaxComponentX; ++ComponentX)
531     Цикл — for (int32 ComponentY = MinComponentY; ComponentY <= MaxComponentY; ++ComponentY)
533       Объявляет — FIntPoint ComponentMapKey(ComponentX, ComponentY);
535       Объявляет — const TSharedPtr<const FPCGLandscapeCacheEntry> LandscapeCacheEntry = LandscapeCache->GetCacheEntry(LandscapeInfo, ComponentMapKey);
537       Если (!LandscapeCacheEntry)
539         Переходит к следующей итерации — continue;
543       Объявляет — const int32 LocalMinX = FMath::Clamp(MinX - ComponentMapKey.X * ComponentSizeQuads, 0, ComponentSizeQuads - 1);
544       Объявляет — const int32 LocalMaxX = FMath::Clamp(MaxX - ComponentMapKey.X * ComponentSizeQuads, 0, ComponentSizeQuads - 1);
546       Объявляет — const int32 LocalMinY = FMath::Clamp(MinY - ComponentMapKey.Y * ComponentSizeQuads, 0, ComponentSizeQuads - 1);
547       Объявляет — const int32 LocalMaxY = FMath::Clamp(MaxY - ComponentMapKey.Y * ComponentSizeQuads, 0, ComponentSizeQuads - 1);
551       Цикл — for (int32 LocalX = LocalMinX; LocalX <= LocalMaxX; ++LocalX)
553         Цикл — for (int32 LocalY = LocalMinY; LocalY <= LocalMaxY; ++LocalY)
555           Объявляет — const int32 PointIndex = LocalX + LocalY * (ComponentSizeQuads + 1);
557           Объявляет — FPCGPoint Point;
558           Если (DataProps.bGetHeightOnly)
560             Вызывает LandscapeCacheEntry->GetPointHeightOnly(PointIndex, Point)
562           Иначе
564             Вызывает LandscapeCacheEntry->GetPoint(PointIndex, Point, OutMetadata)
566             Если (OutMetadata)
568               Записывает в OutRanges.MetadataEntryRange[NumPoints] значение Point.MetadataEntry
572           Записывает в OutRanges.TransformRange[NumPoints] значение Point.Transform
573           Записывает в OutRanges.SeedRange[NumPoints] значение Point.Seed
574           Записывает в OutRanges.BoundsMinRange[NumPoints] значение Point.BoundsMin
575           Записывает в OutRanges.BoundsMaxRange[NumPoints] значение Point.BoundsMax
576           Операция — ++NumPoints
582   Вызывает check(NumPoints - PointsBeforeNum <= PointCountUpperBound)
583   Вызывает UE_LOGF(LogPCG, Verbose, "Landscape %ls extracted %d of %lld potential points", *LandscapeProxy->GetFName().ToString(), NumPoints - PointsBeforeNum, PointCountUpperBound)
586 Возвращает Data
```

<a id="sym-564403"></a>

## UPCGLandscapeData::UseMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 589 · function

```
bool UPCGLandscapeData::UseMetadata() const
```

AST · строки 589–592

```
591 Возвращает DataProps.bGetActorReference || DataProps.bGetComponentCoordinates || DataProps.bGetLayerWeights || DataProps.bGetPhysicalMaterial
```

<a id="sym-564404"></a>

## UPCGLandscapeData::GetLandscapeInfo

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 594 · function

```
const ULandscapeInfo * UPCGLandscapeData::GetLandscapeInfo(const FVector & InPosition) const
```

AST · строки 594–615

```
596 Вызывает check(!LandscapeInfos.IsEmpty())
599 Если (LandscapeInfos.Num() == 1)
601   Возвращает LandscapeInfos[0]
606 Перебор — for (const TPair<FBox, ULandscapeInfo*>& LandscapeInfoPair : BoundsToLandscapeInfos)
608   Если (PCGHelpers::IsInsideBoundsXY(LandscapeInfoPair.Key, InPosition))
610     Возвращает LandscapeInfoPair.Value
614 Возвращает nullptr
```

<a id="sym-564405"></a>

## UPCGLandscapeData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 617 · function

```
UPCGSpatialData * UPCGLandscapeData::CopyInternal(FPCGContext * Context) const
```

AST · строки 617–631

```
619 Объявляет — UPCGLandscapeData* NewLandscapeData = FPCGContext::NewObject_AnyThread<UPCGLandscapeData>(Context);
621 Вызывает CopyBaseSurfaceData(NewLandscapeData)
623 Записывает в NewLandscapeData->Landscapes значение Landscapes
624 Записывает в NewLandscapeData->Bounds значение Bounds
625 Записывает в NewLandscapeData->DataProps значение DataProps
626 Записывает в NewLandscapeData->LandscapeInfos значение LandscapeInfos
627 Записывает в NewLandscapeData->BoundsToLandscapeInfos значение BoundsToLandscapeInfos
628 Записывает в NewLandscapeData->LandscapeCache значение LandscapeCache
630 Возвращает NewLandscapeData
```

<a id="sym-564406"></a>

## UPCGLandscapeData::PrepareForSpatialQuery

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 633 · function

```
TArray<FPCGTaskId> UPCGLandscapeData::PrepareForSpatialQuery(FPCGContext * InContext,const FBox & InBounds) const
```

AST · строки 633–699

```
635 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeData::PrepareForSpatialQuery)
636 Если (!PCGSpatialData::CVarEnablePrepareForSpatialQuery.GetValueOnAnyThread())
638   Возвращает {}
641 Если (!LandscapeCache)
643   Возвращает {}
646 Если (LandscapeCache->SerializationMode == EPCGLandscapeCacheSerializationMode::NeverSerialize && PCGHelpers::IsRuntimeOrPIE())
651   Возвращает {}
654 Объявляет — const ULandscapeInfo* LandscapeInfo = GetLandscapeInfo(InBounds.GetCenter());
655 Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo ? LandscapeInfo->GetLandscapeProxy() : nullptr;
656 Если (!LandscapeProxy)
658   Возвращает {}
661 Объявляет — const FTransform LandscapeTransform = LandscapeProxy->LandscapeActorToWorld();
663 Объявляет — FBox InverseTransformedBounds = InBounds.InverseTransformBy(LandscapeTransform);
665 Объявляет — const FVector MinPoint = InverseTransformedBounds.Min;
666 Объявляет — const FVector MaxPoint = InverseTransformedBounds.Max;
668 Объявляет — const FIntPoint MinComponentMapKey(FMath::FloorToInt(MinPoint.X / LandscapeInfo->ComponentSizeQuads), FMath::FloorToInt(MinPoint.Y / LandscapeInfo->ComponentSizeQuads));
669 Объявляет — const FIntPoint MaxComponentMapKey(FMath::FloorToInt(MaxPoint.X / LandscapeInfo->ComponentSizeQuads), FMath::FloorToInt(MaxPoint.Y / LandscapeInfo->ComponentSizeQuads));
672 Если (LandscapeCache->AreCacheEntriesReady(LandscapeInfo, MinComponentMapKey, MaxComponentMapKey))
674   Возвращает {}
677 Объявляет — FPCGScheduleGenericParams Params([WeakThis = TWeakObjectPtr<const UPCGLandscapeData>(this), WeakLandscapeInfo = TWeakObjectPtr<const ULandscapeInfo>(LandscapeInfo), MinComponentMapKey, MaxComponentMapKey](FPCGContext* InContext) { const ULandscapeInfo* LandscapeInfo = WeakLandscapeInfo.Get(); const UPCGLandscapeData* LandscapeData = WeakThis.Get(); if (LandscapeInfo && LandscapeData) { LandscapeData->LandscapeCache->PrimeCache(LandscapeInfo, MinComponentMapKey, MaxComponentMapKey); } return true; }, InContext->ExecutionSource.Get());
690 Ветка препроцессора — #if WITH_EDITOR
692   Записывает в Params.bCanExecuteOnlyOnMainThread значение true
693   Ветка препроцессора — #else
695     Записывает в Params.bCanExecuteOnlyOnMainThread значение false
698 Возвращает { InContext->ScheduleGeneric(Params) }
```

<a id="sym-564407"></a>

## UPCGLandscapeData::PrepareForSpatialQuery::__anon7eedf8cb0202

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 678 · function

```
UPCGLandscapeData::PrepareForSpatialQuery::__anon7eedf8cb0202(FPCGContext* InContext)
```

Лямбда AST · строки 678–687

```
677 Захват лямбды — [WeakThis = TWeakObjectPtr<const UPCGLandscapeData>(this), WeakLandscapeInfo = TWeakObjectPtr<const ULandscapeInfo>(LandscapeInfo), MinComponentMapKey, MaxComponentMapKey]
679 Объявляет — const ULandscapeInfo* LandscapeInfo = WeakLandscapeInfo.Get();
680 Объявляет — const UPCGLandscapeData* LandscapeData = WeakThis.Get();
681 Если (LandscapeInfo && LandscapeData)
683   Вызывает LandscapeData->LandscapeCache->PrimeCache(LandscapeInfo, MinComponentMapKey, MaxComponentMapKey)
686 Возвращает true
```

<a id="sym-564408"></a>

## UPCGLandscapeData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeData.cpp, строка 701 · function

```
void UPCGLandscapeData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 701–759

```
703 Вызывает check(MetadataToInitialize)
706 Вызывает Super::InitializeTargetMetadata(InParams, MetadataToInitialize)
708 Если (!UseMetadata())
711   Завершает вызов без значения
715 Объявляет — FPCGMetadataDomain* MetadataDomain = MetadataToInitialize->GetMetadataDomain(PCGMetadataDomainID::Elements);
716 Если (!MetadataDomain)
718   Завершает вызов без значения
722 Если (LandscapeCache)
724   Если (DataProps.bGetLayerWeights)
726     Объявляет — FGCScopeGuard Guard;
727     Перебор — for (TSoftObjectPtr<ALandscapeProxy> Landscape : Landscapes)
729       Объявляет — const TArray<FName> Layers = LandscapeCache->GetLayerNames(Landscape.Get());
731       Перебор — for (const FName& Layer : Layers)
733         Вызывает MetadataDomain->FindOrCreateAttribute<float>(Layer, 0.0f, /*bAllowInterpolation=*/true)
738 Иначе
740   Вызывает UE_LOGF(LogPCG, Error, "Landscape data is unable to access the landscape cache (Note: Will happen if there is no PCG world actor.")
744 Если (DataProps.bGetActorReference)
746   Вызывает MetadataDomain->FindOrCreateAttribute<FSoftObjectPath>(PCGPointDataConstants::ActorReferenceAttribute, FSoftObjectPath(), /*bAllowInterpolation=*/false, /*bOverrideParent=*/false)
749 Если (DataProps.bGetPhysicalMaterial)
751   Вызывает MetadataDomain->FindOrCreateAttribute<FSoftObjectPath>(PCGWorldQueryConstants::PhysicalMaterialReferenceAttribute, FSoftObjectPath(), /*bAllowInterpolation=*/false, /*bOverrideParent*/false)
754 Если (DataProps.bGetComponentCoordinates)
756   Вызывает MetadataDomain->FindOrCreateAttribute<int32>(PCGLandscapeDataConstants::ComponentXAttribute, 0, /*bAllowsInterpolation=*/false)
757   Вызывает MetadataDomain->FindOrCreateAttribute<int32>(PCGLandscapeDataConstants::ComponentYAttribute, 0, /*bAllowsInterpolation=*/false)
```

<a id="sym-564409"></a>

## PCGLandscapeDataHelpers::GetDensityInQuad

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 20 · function

```
FVector::FReal PCGLandscapeDataHelpers::GetDensityInQuad(const FVector & A,const FVector & B,const FVector & C,const FVector & D,const FVector & P)
```

AST · строки 20–40

```
24 Объявляет — const FVector::FReal Tolerance = UE_SMALL_NUMBER;
25 Объявляет — FVector BaryABC = FMath::GetBaryCentric2D(P, A, B, C);
27 Если (BaryABC.X >= -Tolerance && BaryABC.Y >= -Tolerance && BaryABC.Z >= -Tolerance)
29   Возвращает 1.0f - FMath::Max(BaryABC.Z, 0)
32 Объявляет — FVector BaryACD = FMath::GetBaryCentric2D(P, A, C, D);
34 Если (BaryACD.X >= -Tolerance && BaryACD.Y >= -Tolerance && BaryACD.Z >= -Tolerance)
36   Возвращает FMath::Max(BaryACD.X, 0)
39 Возвращает FVector::FReal(-1)
```

<a id="sym-564410"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 43 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoLandscapeSpline,UPCGLandscapeSplineData)
```

Границы Ctags · строки 43–61

```
47 Если (!Spline.IsValid())
49   Если (!bLoggedInvalidSpline)
51     Вызывает UE_LOGF(LogPCG, Warning, "Invalid landscape spline component")
52     Записывает в bLoggedInvalidSpline значение true
55   Возвращает false
57 Иначе
59   Возвращает true
```

<a id="sym-564411"></a>

## UPCGLandscapeSplineData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 63 · function

```
void UPCGLandscapeSplineData::Initialize(ULandscapeSplinesComponent * InSplineComponent)
```

AST · строки 63–69

```
65 Вызывает check(InSplineComponent)
66 Записывает в Spline значение InSplineComponent
68 Вызывает UpdateReparamTable()
```

<a id="sym-564412"></a>

## UPCGLandscapeSplineData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 71 · function

```
void UPCGLandscapeSplineData::PostLoad()
```

AST · строки 71–75

```
73 Вызывает Super::PostLoad()
74 Вызывает UpdateReparamTable()
```

<a id="sym-564413"></a>

## UPCGLandscapeSplineData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 77 · function

```
void UPCGLandscapeSplineData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 77–83

```
79 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
82 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564414"></a>

## UPCGLandscapeSplineData::GetTransform

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 85 · function

```
FTransform UPCGLandscapeSplineData::GetTransform() const
```

AST · строки 85–88

```
87 Возвращает CheckSpline() ? Spline->GetComponentTransform() : FTransform::Identity
```

<a id="sym-564415"></a>

## UPCGLandscapeSplineData::GetNumSegments

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 90 · function

```
int UPCGLandscapeSplineData::GetNumSegments() const
```

AST · строки 90–93

```
92 Возвращает CheckSpline() ? Spline->GetSegments().Num() : 0
```

<a id="sym-564416"></a>

## UPCGLandscapeSplineData::GetSegmentLength

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 95 · function

```
FVector::FReal UPCGLandscapeSplineData::GetSegmentLength(int SegmentIndex) const
```

AST · строки 95–98

```
97 Возвращает GetDistanceAtSegmentStart(SegmentIndex + 1) - GetDistanceAtSegmentStart(SegmentIndex)
```

<a id="sym-564417"></a>

## UPCGLandscapeSplineData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 100 · function

```
FTransform UPCGLandscapeSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace,FBox * OutBounds) const
```

AST · строки 100–166

```
102 Если (!CheckSpline() || GetNumSegments() == 0)
104   Возвращает GetTransform()
107 Объявляет — const int ClampedSegmentIndex = FMath::Clamp(SegmentIndex, 0, GetNumSegments()-1);
109 Объявляет — const ULandscapeSplineSegment* Segment = Spline->GetSegments()[ClampedSegmentIndex];
110 Вызывает check(Segment)
112 Объявляет — const TArray<FLandscapeSplineInterpPoint>& InterpPoints = Segment->GetPoints();
113 Объявляет — const int32 SecondToLastPointIndex = InterpPoints.Num() - 2;
115 Если (SecondToLastPointIndex < 0)
118   Возвращает GetTransform()
121 Объявляет — int32 PointIndex = 0;
122 Объявляет — FVector::FReal Alpha = 0.0f;
124 Если (ClampedSegmentIndex == SegmentIndex)
126   Вызывает GetInterpPointAtDistance(ClampedSegmentIndex, Distance, PointIndex, /*bComputeAlpha=*/true, Alpha)
129   Записывает в PointIndex значение FMath::Clamp(PointIndex, 0, SecondToLastPointIndex)
131 Иначе
131   Если (ClampedSegmentIndex < SegmentIndex)
134     Записывает в Alpha значение 1.0f
135     Записывает в PointIndex значение SecondToLastPointIndex
138 Объявляет — const FLandscapeSplineInterpPoint& PreviousPoint = InterpPoints[PointIndex];
139 Объявляет — const FLandscapeSplineInterpPoint& CurrentPoint = InterpPoints[PointIndex + 1];
141 Объявляет — const FVector XAxis = CurrentPoint.Center - PreviousPoint.Center;
142 Объявляет — const FVector PreviousYAxis = PreviousPoint.Right - PreviousPoint.Center;
143 Объявляет — const FVector CurrentYAxis = CurrentPoint.Right - CurrentPoint.Center;
144 Объявляет — const FVector PreviousZAxis = (XAxis ^ PreviousYAxis).GetSafeNormal(UE_SMALL_NUMBER, FVector::ZAxisVector);
145 Объявляет — const FVector CurrentZAxis = (XAxis ^ CurrentYAxis).GetSafeNormal(UE_SMALL_NUMBER, FVector::ZAxisVector);
147 Объявляет — FTransform PreviousTransform = FTransform(XAxis, PreviousYAxis, PreviousZAxis, PreviousPoint.Center);
148 Объявляет — FTransform CurrentTransform = FTransform(XAxis, CurrentYAxis, CurrentZAxis, CurrentPoint.Center);
150 Вызывает PreviousTransform.BlendWith(CurrentTransform, Alpha)
152 Если (OutBounds)
155   Записывает в *OutBounds значение FBox::BuildAABB(FVector::ZeroVector, FVector::OneVector)
156   Обновляет OutBounds->Min.Y операцией *= с (CurrentPoint.FalloffLeft - CurrentPoint.Center).Length() / (CurrentPoint.Left - CurrentPoint.Center).Length()
157   Обновляет OutBounds->Max.Y операцией *= с (CurrentPoint.FalloffRight - CurrentPoint.Center).Length() / (CurrentPoint.Right - CurrentPoint.Center).Length()
160 Если (bWorldSpace)
162   Обновляет PreviousTransform операцией *= с Spline->GetComponentTransform()
165 Возвращает PreviousTransform
```

<a id="sym-564418"></a>

## UPCGLandscapeSplineData::GetCurvatureAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 168 · function

```
FVector::FReal UPCGLandscapeSplineData::GetCurvatureAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

AST · строки 168–243

```
170 Если (!CheckSpline() || GetNumSegments() == 0)
172   Возвращает 0.0
175 Объявляет — const int ClampedSegmentIndex = FMath::Clamp(SegmentIndex, 0, GetNumSegments()-1);
177 Объявляет — const ULandscapeSplineSegment* Segment = Spline->GetSegments()[SegmentIndex];
178 Вызывает check(Segment)
180 Объявляет — const TArray<FLandscapeSplineInterpPoint>& InterpPoints = Segment->GetPoints();
183 Если (InterpPoints.Num() < 3)
185   Возвращает 0
188 Объявляет — int32 PointIndex = 0;
190 Если (ClampedSegmentIndex == SegmentIndex)
192   Объявляет — FVector::FReal Alpha;
193   Вызывает GetInterpPointAtDistance(ClampedSegmentIndex, Distance, PointIndex, /*bComputeAlpha=*/false, Alpha)
195 Иначе
195   Если (ClampedSegmentIndex < SegmentIndex)
197     Записывает в PointIndex значение FMath::Max(0, InterpPoints.Num() - 2)
201 Если (PointIndex == InterpPoints.Num() - 1)
203   Операция — --PointIndex
208 Объявляет — const FLandscapeSplineInterpPoint& PreviousPoint = InterpPoints[PointIndex];
209 Объявляет — const FLandscapeSplineInterpPoint& CurrentPoint = InterpPoints[PointIndex + 1];
211 Объявляет — FVector FirstDerivative = FVector::ZeroVector;
212 Объявляет — FVector SecondDerivative = FVector::ZeroVector;
217 Если (PointIndex >= InterpPoints.Num() - 2)
219   Объявляет — const FLandscapeSplineInterpPoint& PreviousPreviousPoint = InterpPoints[PointIndex - 1];
222   Записывает в FirstDerivative значение (CurrentPoint.Center - PreviousPoint.Center)
224   Записывает в SecondDerivative значение (CurrentPoint.Center - 2 * PreviousPoint.Center + PreviousPreviousPoint.Center)
227 Иначе
229   Объявляет — const FLandscapeSplineInterpPoint& NextPoint = InterpPoints[PointIndex + 2];
232   Записывает в FirstDerivative значение (NextPoint.Center - PreviousPoint.Center) / 2.0
234   Записывает в SecondDerivative значение NextPoint.Center - 2 * CurrentPoint.Center + PreviousPoint.Center
237 Объявляет — const FVector::FReal FirstDerivativeLength = FMath::Max(FirstDerivative.Length(), UE_DOUBLE_SMALL_NUMBER);
238 Объявляет — const FVector ForwardVector = FirstDerivative / FirstDerivativeLength;
239 Объявляет — const FVector CurvatureVector = SecondDerivative - (SecondDerivative | ForwardVector) * ForwardVector;
240 Объявляет — const FVector::FReal Curvature = CurvatureVector.Length() / FirstDerivativeLength;
242 Возвращает FMath::Sign(CurvatureVector | (CurrentPoint.Right - CurrentPoint.Center)) * Curvature
```

<a id="sym-564419"></a>

## UPCGLandscapeSplineData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 245 · function

```
float UPCGLandscapeSplineData::GetInputKeyAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

AST · строки 245–249

```
247 Объявляет — const float FullDistance = GetDistanceAtSegmentStart(SegmentIndex) + Distance;
248 Возвращает ReparamTable.Eval(FullDistance, 0.0f)
```

<a id="sym-564420"></a>

## UPCGLandscapeSplineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 251 · function

```
void UPCGLandscapeSplineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

AST · строки 251–271

```
253 Если (!CheckSpline())
255   Завершает вызов без значения
258 Объявляет — const TArray<TObjectPtr<ULandscapeSplineSegment>>& Segments = Spline->GetSegments();
260 Объявляет — const TObjectPtr<ULandscapeSplineSegment> PreviousSegment = SegmentIndex > 0 && Segments.IsValidIndex(SegmentIndex - 1) ? Segments[SegmentIndex - 1] : nullptr;
261 Объявляет — const TObjectPtr<ULandscapeSplineSegment> CurrentSegment = Segments.IsValidIndex(SegmentIndex) ? Segments[SegmentIndex] : nullptr;
264 Объявляет — const TObjectPtr<ULandscapeSplineControlPoint> ArrivePoint = PreviousSegment ? PreviousSegment->Connections[1].ControlPoint : nullptr;
267 Объявляет — const TObjectPtr<ULandscapeSplineControlPoint> LeavePoint = CurrentSegment ? CurrentSegment->Connections[0].ControlPoint : nullptr;
269 Записывает в OutArriveTangent значение ArrivePoint ? ArrivePoint->Rotation.Vector() * -PreviousSegment->Connections[1].TangentLen : FVector::Zero()
270 Записывает в OutLeaveTangent значение LeavePoint ? LeavePoint->Rotation.Vector() * CurrentSegment->Connections[0].TangentLen : FVector::Zero()
```

<a id="sym-564421"></a>

## UPCGLandscapeSplineData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 273 · function

```
FVector::FReal UPCGLandscapeSplineData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

AST · строки 273–293

```
275 Объявляет — FVector::FReal Distance = 0.0;
280 Цикл — for (int32 ReparamIndex = 0; ReparamIndex < ReparamTable.Points.Num(); ++ReparamIndex)
282   Объявляет — const FVector::FReal CurrentDistance = ReparamTable.Points[ReparamIndex].InVal;
284   Если (ReparamTable.Points[ReparamIndex].OutVal > SegmentIndex)
286     Выходит из ближайшего цикла или switch — break;
289   Записывает в Distance значение CurrentDistance
292 Возвращает Distance
```

<a id="sym-564422"></a>

## UPCGLandscapeSplineData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 295 · function

```
FVector UPCGLandscapeSplineData::GetLocationAtAlpha(float Alpha) const
```

AST · строки 295–300

```
297 Объявляет — const float InputKey = GetInputKeyAtAlpha(Alpha);
298 Объявляет — const int SegmentIndex = FMath::TruncToInt(InputKey);
299 Возвращает GetLocationAtDistance(SegmentIndex, FMath::Frac(InputKey) * GetSegmentLength(SegmentIndex))
```

<a id="sym-564423"></a>

## UPCGLandscapeSplineData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 302 · function

```
FTransform UPCGLandscapeSplineData::GetTransformAtAlpha(float Alpha) const
```

AST · строки 302–307

```
304 Объявляет — const float InputKey = GetInputKeyAtAlpha(Alpha);
305 Объявляет — const int SegmentIndex = FMath::TruncToInt(InputKey);
306 Возвращает GetTransformAtDistance(SegmentIndex, FMath::Frac(InputKey) * GetSegmentLength(SegmentIndex))
```

<a id="sym-564424"></a>

## UPCGLandscapeSplineData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 309 · function

```
const UPCGPointData * UPCGLandscapeSplineData::CreatePointData(FPCGContext * Context) const
```

AST · строки 309–314

```
311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeSplineData::CreatePointData)
313 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564425"></a>

## UPCGLandscapeSplineData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 316 · function

```
const UPCGPointArrayData * UPCGLandscapeSplineData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 316–321

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeSplineData::CreatePointArrayData)
320 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564426"></a>

## UPCGLandscapeSplineData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 323 · function

```
const UPCGBasePointData * UPCGLandscapeSplineData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 323–343

```
325 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
327 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
328 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
329 Вызывает Data->InitializeFromDataWithParams(InitializeFromDataParams)
331 Объявляет — FPCGSplineSamplerParams SamplerParams;
332 Записывает в SamplerParams.Mode значение EPCGSplineSamplingMode::Distance
333 Записывает в SamplerParams.Dimension значение EPCGSplineSamplingDimension::OnHorizontal
335 Вызывает PCGSplineSamplerHelpers::SampleLineData(Context, /*LineData=*/this, /*InBoundingShapeData=*/nullptr, /*InProjectionTarget=*/nullptr, /*InProjectionParams=*/{}, SamplerParams, Data)
337 Если (CheckSpline())
339   Вызывает UE_LOGF(LogPCG, Verbose, "Landscape spline %ls generated %d points", *Spline->GetFName().ToString(), Data->GetNumPoints())
342 Возвращает Data
```

<a id="sym-564427"></a>

## UPCGLandscapeSplineData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 345 · function

```
FBox UPCGLandscapeSplineData::GetBounds() const
```

AST · строки 345–365

```
347 Объявляет — FBox Bounds(EForceInit::ForceInit);
349 Если (!CheckSpline())
351   Возвращает Bounds
354 Перебор — for (const TObjectPtr<ULandscapeSplineSegment>& Segment : Spline->GetSegments())
356   Обновляет Bounds операцией += с Segment->GetBounds()
359 Если (Bounds.IsValid)
361   Записывает в Bounds значение Bounds.TransformBy(Spline->GetComponentToWorld())
364 Возвращает Bounds
```

<a id="sym-564428"></a>

## UPCGLandscapeSplineData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 367 · function

```
bool UPCGLandscapeSplineData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 367–432

```
374 Если (!CheckSpline())
376   Возвращает false
379 Объявляет — const ULandscapeSplinesComponent* SplinePtr = Spline.Get();
381 Записывает в OutPoint.Transform значение InTransform
382 Вызывает OutPoint.SetLocalBounds(InBounds)
384 Объявляет — const FVector Position = SplinePtr->GetComponentTransform().InverseTransformPosition(OutPoint.Transform.GetLocation());
386 Объявляет — float PointDensity = 0.0f;
388 Перебор — for(const TObjectPtr<ULandscapeSplineSegment>& Segment : SplinePtr->GetSegments())
392   Если (!Segment->GetBounds().IsInsideOrOnXY(Position))
394     Переходит к следующей итерации — continue;
397   Объявляет — const TArray<FLandscapeSplineInterpPoint>& InterpPoints = Segment->GetPoints();
399   Объявляет — float SegmentDensity = 0.0f;
401   Цикл — for (int PointIndex = 1; PointIndex < InterpPoints.Num(); ++PointIndex)
403     Объявляет — const FLandscapeSplineInterpPoint& Start = InterpPoints[PointIndex - 1];
404     Объявляет — const FLandscapeSplineInterpPoint& End = InterpPoints[PointIndex];
406     Объявляет — float Density = 0.0f;
413     Записывает в Density значение FMath::Max(Density, PCGLandscapeDataHelpers::GetDensityInQuad(Start.Center, End.Center, End.Left, Start.Left, Position) >= 0 ? 1.0f : 0.0f)
414     Записывает в Density значение FMath::Max(Density, PCGLandscapeDataHelpers::GetDensityInQuad(Start.Left, End.Left, End.FalloffLeft, Start.FalloffLeft, Position))
415     Записывает в Density значение FMath::Max(Density, PCGLandscapeDataHelpers::GetDensityInQuad(End.Center, Start.Center, Start.Right, End.Right, Position) >= 0 ? 1.0f : 0.0f)
416     Записывает в Density значение FMath::Max(Density, PCGLandscapeDataHelpers::GetDensityInQuad(End.Right, Start.Right, Start.FalloffRight, End.FalloffRight, Position))
418     Если (Density > SegmentDensity)
420       Записывает в SegmentDensity значение Density
424   Если (SegmentDensity > PointDensity)
426     Записывает в PointDensity значение SegmentDensity
430 Записывает в OutPoint.Density значение PointDensity
431 Возвращает OutPoint.Density > 0
```

<a id="sym-564429"></a>

## UPCGLandscapeSplineData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 434 · function

```
UPCGSpatialData * UPCGLandscapeSplineData::CopyInternal(FPCGContext * Context) const
```

AST · строки 434–442

```
436 Объявляет — UPCGLandscapeSplineData* NewLandscapeSplineData = FPCGContext::NewObject_AnyThread<UPCGLandscapeSplineData>(Context);
438 Записывает в NewLandscapeSplineData->Spline значение Spline
439 Записывает в NewLandscapeSplineData->ReparamTable значение ReparamTable
441 Возвращает NewLandscapeSplineData
```

<a id="sym-564430"></a>

## UPCGLandscapeSplineData::UpdateReparamTable

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 444 · function

```
void UPCGLandscapeSplineData::UpdateReparamTable()
```

AST · строки 444–488

```
446 Если (!CheckSpline())
448   Завершает вызов без значения
451 Объявляет — const TArray<TObjectPtr<ULandscapeSplineSegment>>& Segments = Spline->GetSegments();
452 Объявляет — const int32 NumSegments = Segments.Num();
454 Объявляет — FVector::FReal AccumulatedDistance = 0.0f;
457 Вызывает ReparamTable.Points.Emplace(AccumulatedDistance, /*InputKey=*/0, /*ArriveTangent=*/0.0f, /*LeaveTangent=*/0.0f, CIM_Linear)
460 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
462   Объявляет — const TObjectPtr<ULandscapeSplineSegment>& Segment = Segments[SegmentIndex];
463   Вызывает check(Segment)
465   Объявляет — const TArray<FLandscapeSplineInterpPoint>& InterpPoints = Segment->GetPoints();
466   Объявляет — const int32 NumPoints = InterpPoints.Num();
469   Цикл — for (int PointIndex = 1; PointIndex < NumPoints; ++PointIndex)
471     Объявляет — const FLandscapeSplineInterpPoint& Start = InterpPoints[PointIndex - 1];
472     Объявляет — const FLandscapeSplineInterpPoint& End = InterpPoints[PointIndex];
473     Объявляет — const FVector::FReal Distance = FVector::Distance(Start.Center, End.Center);
477     Если (FMath::IsNearlyZero(Distance, /*ErrorTolerance=*/UE_KINDA_SMALL_NUMBER))
479       Переходит к следующей итерации — continue;
482     Обновляет AccumulatedDistance операцией += с Distance
484     Объявляет — const float Param = PointIndex / (NumPoints - 1.0f);
485     Вызывает ReparamTable.Points.Emplace(AccumulatedDistance, SegmentIndex + Param, /*ArriveTangent=*/0.0f, /*LeaveTangent=*/0.0f, CIM_Linear)
```

<a id="sym-564431"></a>

## UPCGLandscapeSplineData::GetInterpPointAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGLandscapeSplineData.cpp, строка 490 · function

```
void UPCGLandscapeSplineData::GetInterpPointAtDistance(int SegmentIndex,FVector::FReal Distance,int32 & OutPointIndex,bool bComputeAlpha,FVector::FReal & OutAlpha) const
```

AST · строки 490–515

```
492 Объявляет — const FVector::FReal DistanceToSegment = GetDistanceAtSegmentStart(SegmentIndex);
493 Объявляет — const FVector::FReal DistanceToSample = DistanceToSegment + Distance;
495 Объявляет — const int32 ReparamIndex = ReparamTable.GetPointIndexForInputValue(DistanceToSegment + Distance);
496 Вызывает check(ReparamTable.Points.IsValidIndex(ReparamIndex))
500 Объявляет — const int32 SegmentReparamIndex = ReparamTable.GetPointIndexForInputValue(DistanceToSegment);
501 Записывает в OutPointIndex значение ReparamIndex - SegmentReparamIndex
503 Если (bComputeAlpha)
508   Объявляет — const FVector::FReal DistanceToPrevPoint = ReparamTable.Points[ReparamIndex].InVal;
509   Объявляет — const FVector::FReal DistanceToNextPoint = ReparamTable.Points[FMath::Min(ReparamIndex + 1, ReparamTable.Points.Num() - 1)].InVal;
510   Объявляет — const FVector::FReal InterpSegmentLength = DistanceToNextPoint - DistanceToPrevPoint;
511   Объявляет — const FVector::FReal InterpSegmentDistanceToSample = DistanceToSample - DistanceToPrevPoint;
513   Записывает в OutAlpha значение FMath::IsNearlyZero(InterpSegmentDistanceToSample) ? 0.0f : FMath::Clamp(InterpSegmentDistanceToSample / InterpSegmentLength, 0.0f, 1.0f)
```

<a id="sym-564432"></a>

## UPCGPointArrayData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 16 · function

```
void UPCGPointArrayData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 16–21

```
18 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
20 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PointArray.GetSizeBytes())
```

<a id="sym-564433"></a>

## UPCGPointArrayData::VisitDataNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 23 · function

```
void UPCGPointArrayData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

AST · строки 23–30

```
25 Вызывает Super::VisitDataNetwork(Action)
26 Если (ParentData)
28   Вызывает ParentData->VisitDataNetwork(Action)
```

<a id="sym-564434"></a>

## UPCGPointArrayData::ToPointData

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 32 · function

```
const UPCGPointData * UPCGPointArrayData::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 32–40

```
34 Объявляет — UPCGPointData* PointData = FPCGContext::NewObject_AnyThread<UPCGPointData>(Context);
35 Вызывает PointData->InitializeFromData(this)
37 Вызывает SetPoints(this, PointData, {}, /*bCopyAll=*/true)
39 Возвращает PointData
```

<a id="sym-564435"></a>

## UPCGPointArrayData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 42 · function

```
UPCGSpatialData * UPCGPointArrayData::CopyInternal(FPCGContext * Context) const
```

AST · строки 42–53

```
44 Объявляет — UPCGPointArrayData* NewPointData = FPCGContext::NewObject_AnyThread<UPCGPointArrayData>(Context);
47 Если (!SupportsSpatialDataInheritance())
49   Записывает в NewPointData->PointArray значение PointArray
52 Возвращает NewPointData
```

<a id="sym-564436"></a>

## UPCGPointArrayData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 55 · function

```
void UPCGPointArrayData::CopyPropertiesTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

AST · строки 55–110

```
57 Если (Count <= 0)
59   Завершает вызов без значения
62 Если (UPCGPointArrayData* PointArrayData = Cast<UPCGPointArrayData>(To))
64   Вызывает PointArrayData->AllocateProperties(GetAllocatedProperties())
66   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Transform))
68     Вызывает GetProperty<EPCGPointNativeProperties::Transform>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::Transform>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
71   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Density))
73     Вызывает GetProperty<EPCGPointNativeProperties::Density>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::Density>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
76   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::BoundsMin))
78     Вызывает GetProperty<EPCGPointNativeProperties::BoundsMin>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::BoundsMin>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
81   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::BoundsMax))
83     Вызывает GetProperty<EPCGPointNativeProperties::BoundsMax>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::BoundsMax>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
86   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Color))
88     Вызывает GetProperty<EPCGPointNativeProperties::Color>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::Color>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
91   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Steepness))
93     Вызывает GetProperty<EPCGPointNativeProperties::Steepness>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::Steepness>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
96   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Seed))
98     Вызывает GetProperty<EPCGPointNativeProperties::Seed>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::Seed>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
101   Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::MetadataEntry))
103     Вызывает GetProperty<EPCGPointNativeProperties::MetadataEntry>()->CopyTo(*PointArrayData->GetProperty<EPCGPointNativeProperties::MetadataEntry>(/*bWithInheritance=*/false), ReadStartIndex, WriteStartIndex, Count)
106 Иначе
108   Вызывает Super::CopyPropertiesTo(To, ReadStartIndex, WriteStartIndex, Count, Properties)
```

<a id="sym-564437"></a>

## UPCGPointArrayData::InitializeSpatialDataInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 112 · function

```
void UPCGPointArrayData::InitializeSpatialDataInternal(const FPCGInitializeFromDataParams & InParams)
```

AST · строки 112–128

```
114 Вызывает Super::InitializeSpatialDataInternal(InParams)
116 Если (const UPCGPointArrayData* SourceParentData = Cast<UPCGPointArrayData>(InParams.Source); InParams.bInheritSpatialData && SourceParentData && SupportsSpatialDataInheritance())
119   Вызывает check(ParentData == nullptr || ParentData == InParams.Source)
121   Если (ParentData != InParams.Source)
123     Вызывает SetNumPoints(SourceParentData->GetNumPoints())
124     Записывает в InheritedProperties значение static_cast<uint32>(EPCGPointNativeProperties::All)
125     Записывает в ParentData значение const_cast<UPCGPointArrayData*>(SourceParentData)
```

<a id="sym-564438"></a>

## UPCGPointArrayData::GetAllocatedProperties

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 130 · function

```
EPCGPointNativeProperties UPCGPointArrayData::GetAllocatedProperties(bool bWithInheritance) const
```

AST · строки 130–138

```
132 Объявляет — EPCGPointNativeProperties AllocatedProperties = PointArray.GetAllocatedProperties();
133 Если (bWithInheritance && ParentData)
135   Обновляет AllocatedProperties операцией |= с ParentData->GetAllocatedProperties(bWithInheritance)
137 Возвращает AllocatedProperties
```

<a id="sym-564439"></a>

## UPCGPointArrayData::SupportsSpatialDataInheritance

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 140 · function

```
bool UPCGPointArrayData::SupportsSpatialDataInheritance() const
```

Возвращает результат CVarPCGEnablePointArrayDataParenting.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает CVarPCGEnablePointArrayDataParenting.GetValueOnAnyThread()
```

<a id="sym-564440"></a>

## UPCGPointArrayData::Flatten

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 145 · function

```
void UPCGPointArrayData::Flatten()
```

AST · строки 145–152

```
147 Вызывает Super::Flatten()
149 Вызывает FlattenPropertiesIfNeeded()
151 Вызывает check(!ParentData)
```

<a id="sym-564441"></a>

## UPCGPointArrayData::FlattenPropertiesIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 154 · function

```
void UPCGPointArrayData::FlattenPropertiesIfNeeded(EPCGPointNativeProperties Properties)
```

AST · строки 154–195

```
156 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Transform))
158   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Transform>()
161 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Steepness))
163   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Steepness>()
166 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::BoundsMin))
168   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::BoundsMin>()
171 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::BoundsMax))
173   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::BoundsMax>()
176 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Color))
178   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Color>()
181 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Density))
183   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Density>()
186 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Seed))
188   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Seed>()
191 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::MetadataEntry))
193   Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::MetadataEntry>()
```

<a id="sym-564442"></a>

## UPCGPointArrayData::SetNumPoints

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 197 · function

```
void UPCGPointArrayData::SetNumPoints(int32 InNumPoints,bool bInitializeValues)
```

AST · строки 197–209

```
199 Если (ParentData && ParentData->GetNumPoints() != InNumPoints)
201   Вызывает FlattenPropertiesIfNeeded()
204 Если (InNumPoints != PointArray.GetNumPoints())
206   Вызывает PointArray.SetNumPoints(InNumPoints, bInitializeValues)
207   Вызывает DirtyCache()
```

<a id="sym-564443"></a>

## UPCGPointArrayData::RemoveAt

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 211 · function

```
void UPCGPointArrayData::RemoveAt(int32 Index)
```

AST · строки 211–219

```
213 Если (Index >= 0 && Index < PointArray.GetNumPoints())
215   Вызывает FlattenPropertiesIfNeeded()
216   Вызывает PointArray.RemoveAt(Index)
217   Вызывает DirtyCache()
```

<a id="sym-564444"></a>

## UPCGPointArrayData::AllocateProperties

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 221 · function

```
void UPCGPointArrayData::AllocateProperties(EPCGPointNativeProperties Properties)
```

AST · строки 221–225

```
223 Вызывает FlattenPropertiesIfNeeded(Properties)
224 Вызывает PointArray.Allocate(Properties)
```

<a id="sym-564445"></a>

## UPCGPointArrayData::FreeProperties

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 227 · function

```
void UPCGPointArrayData::FreeProperties(EPCGPointNativeProperties Properties)
```

AST · строки 227–231

```
229 Вызывает FlattenPropertiesIfNeeded(Properties)
230 Вызывает PointArray.Free(Properties)
```

<a id="sym-564446"></a>

## UPCGPointArrayData::MoveRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 233 · function

```
void UPCGPointArrayData::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

AST · строки 233–237

```
235 Вызывает FlattenPropertiesIfNeeded()
236 Вызывает PointArray.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-564447"></a>

## UPCGPointArrayData::CopyUnallocatedPropertiesFrom

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 239 · function

```
void UPCGPointArrayData::CopyUnallocatedPropertiesFrom(const UPCGBasePointData * InPointData)
```

AST · строки 239–257

```
241 Если (HasSpatialDataParent())
243   Завершает вызов без значения
246 Если (const UPCGPointArrayData* InPointArrayData = Cast<UPCGPointArrayData>(InPointData))
248   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::Transform>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::Transform>(/*bWithInheritance=*/false))
249   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::Density>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::Density>(/*bWithInheritance=*/false))
250   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::BoundsMin>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::BoundsMin>(/*bWithInheritance=*/false))
251   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::BoundsMax>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::BoundsMax>(/*bWithInheritance=*/false))
252   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::Color>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::Color>(/*bWithInheritance=*/false))
253   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::Steepness>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::Steepness>(/*bWithInheritance=*/false))
254   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::Seed>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::Seed>(/*bWithInheritance=*/false))
255   Вызывает InPointArrayData->GetProperty<EPCGPointNativeProperties::MetadataEntry>()->CopyUnallocatedProperty(*GetProperty<EPCGPointNativeProperties::MetadataEntry>(/*bWithInheritance=*/false))
```

<a id="sym-564448"></a>

## UPCGPointArrayData::GetTransformsCopy

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 259 · function

```
TArray<FTransform> UPCGPointArrayData::GetTransformsCopy() const
```

AST · строки 259–268

```
261 Объявляет — TArray<FTransform> TransformsCopy;
262 Объявляет — const TConstPCGValueRange<FTransform> ReadValueRange = GetConstTransformValueRange();
264 Вызывает TransformsCopy.Reserve(ReadValueRange.Num())
265 Вызывает Algo::Transform(ReadValueRange, TransformsCopy, [](const FTransform& Transform) { return Transform; })
267 Возвращает TransformsCopy
```

<a id="sym-564449"></a>

## UPCGPointArrayData::GetTransformsCopy::__anonff9536e90102

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 265 · function

```
UPCGPointArrayData::GetTransformsCopy::__anonff9536e90102(const FTransform& Transform)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Возвращает Transform
```

<a id="sym-564450"></a>

## UPCGPointArrayData::GetTransformValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 270 · function

```
FPCGPointTransform::ValueRange UPCGPointArrayData::GetTransformValueRange(bool bAllocate)
```

AST · строки 270–274

```
272 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Transform>()
273 Возвращает PointArray.GetTransformValueRange(bAllocate)
```

<a id="sym-564451"></a>

## UPCGPointArrayData::GetDensityValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 276 · function

```
FPCGPointDensity::ValueRange UPCGPointArrayData::GetDensityValueRange(bool bAllocate)
```

AST · строки 276–280

```
278 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Density>()
279 Возвращает PointArray.GetDensityValueRange(bAllocate)
```

<a id="sym-564452"></a>

## UPCGPointArrayData::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 282 · function

```
FPCGPointBoundsMin::ValueRange UPCGPointArrayData::GetBoundsMinValueRange(bool bAllocate)
```

AST · строки 282–286

```
284 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::BoundsMin>()
285 Возвращает PointArray.GetBoundsMinValueRange(bAllocate)
```

<a id="sym-564453"></a>

## UPCGPointArrayData::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 288 · function

```
FPCGPointBoundsMax::ValueRange UPCGPointArrayData::GetBoundsMaxValueRange(bool bAllocate)
```

AST · строки 288–292

```
290 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::BoundsMax>()
291 Возвращает PointArray.GetBoundsMaxValueRange(bAllocate)
```

<a id="sym-564454"></a>

## UPCGPointArrayData::GetColorValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 294 · function

```
FPCGPointColor::ValueRange UPCGPointArrayData::GetColorValueRange(bool bAllocate)
```

AST · строки 294–298

```
296 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Color>()
297 Возвращает PointArray.GetColorValueRange(bAllocate)
```

<a id="sym-564455"></a>

## UPCGPointArrayData::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 300 · function

```
FPCGPointSteepness::ValueRange UPCGPointArrayData::GetSteepnessValueRange(bool bAllocate)
```

AST · строки 300–304

```
302 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Steepness>()
303 Возвращает PointArray.GetSteepnessValueRange(bAllocate)
```

<a id="sym-564456"></a>

## UPCGPointArrayData::GetSeedValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 306 · function

```
FPCGPointSeed::ValueRange UPCGPointArrayData::GetSeedValueRange(bool bAllocate)
```

AST · строки 306–310

```
308 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::Seed>()
309 Возвращает PointArray.GetSeedValueRange(bAllocate)
```

<a id="sym-564457"></a>

## UPCGPointArrayData::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 312 · function

```
FPCGPointMetadataEntry::ValueRange UPCGPointArrayData::GetMetadataEntryValueRange(bool bAllocate)
```

AST · строки 312–316

```
314 Вызывает FlattenPropertyIfNeeded<EPCGPointNativeProperties::MetadataEntry>()
315 Возвращает PointArray.GetMetadataEntryValueRange(bAllocate)
```

<a id="sym-564458"></a>

## UPCGPointArrayData::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 318 · function

```
FPCGPointTransform::ConstValueRange UPCGPointArrayData::GetConstTransformValueRange() const
```

AST · строки 318–321

```
320 Возвращает GetProperty<EPCGPointNativeProperties::Transform>()->GetConstValueRange()
```

<a id="sym-564459"></a>

## UPCGPointArrayData::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 323 · function

```
FPCGPointDensity::ConstValueRange UPCGPointArrayData::GetConstDensityValueRange() const
```

AST · строки 323–326

```
325 Возвращает GetProperty<EPCGPointNativeProperties::Density>()->GetConstValueRange()
```

<a id="sym-564460"></a>

## UPCGPointArrayData::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 328 · function

```
FPCGPointBoundsMin::ConstValueRange UPCGPointArrayData::GetConstBoundsMinValueRange() const
```

AST · строки 328–331

```
330 Возвращает GetProperty<EPCGPointNativeProperties::BoundsMin>()->GetConstValueRange()
```

<a id="sym-564461"></a>

## UPCGPointArrayData::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 333 · function

```
FPCGPointBoundsMax::ConstValueRange UPCGPointArrayData::GetConstBoundsMaxValueRange() const
```

AST · строки 333–336

```
335 Возвращает GetProperty<EPCGPointNativeProperties::BoundsMax>()->GetConstValueRange()
```

<a id="sym-564462"></a>

## UPCGPointArrayData::GetConstColorValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 338 · function

```
FPCGPointColor::ConstValueRange UPCGPointArrayData::GetConstColorValueRange() const
```

AST · строки 338–341

```
340 Возвращает GetProperty<EPCGPointNativeProperties::Color>()->GetConstValueRange()
```

<a id="sym-564463"></a>

## UPCGPointArrayData::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 343 · function

```
FPCGPointSteepness::ConstValueRange UPCGPointArrayData::GetConstSteepnessValueRange() const
```

AST · строки 343–346

```
345 Возвращает GetProperty<EPCGPointNativeProperties::Steepness>()->GetConstValueRange()
```

<a id="sym-564464"></a>

## UPCGPointArrayData::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 348 · function

```
FPCGPointSeed::ConstValueRange UPCGPointArrayData::GetConstSeedValueRange() const
```

AST · строки 348–351

```
350 Возвращает GetProperty<EPCGPointNativeProperties::Seed>()->GetConstValueRange()
```

<a id="sym-564465"></a>

## UPCGPointArrayData::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointArrayData.cpp, строка 353 · function

```
FPCGPointMetadataEntry::ConstValueRange UPCGPointArrayData::GetConstMetadataEntryValueRange() const
```

AST · строки 353–356

```
355 Возвращает GetProperty<EPCGPointNativeProperties::MetadataEntry>()->GetConstValueRange()
```

<a id="sym-564466"></a>

## PCGPointHelpers::Lerp

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 26 · function

```
void PCGPointHelpers::Lerp(const FPCGPoint & A,const FPCGPoint & B,float Ratio,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata)
```

AST · строки 26–50

```
28 Вызывает check(Ratio >= 0 && Ratio <= 1.0f)
30 Записывает в OutPoint.Transform значение FTransform( FMath::Lerp(A.Transform.GetRotation(), B.Transform.GetRotation(), Ratio), FMath::Lerp(A.Transform.GetLocation(), B.Transform.GetLocation(), Ratio), FMath::Lerp(A.Transform.GetScale3D(), B.Transform.GetScale3D(), Ratio))
34 Записывает в OutPoint.Density значение FMath::Lerp(A.Density, B.Density, Ratio)
35 Записывает в OutPoint.BoundsMin значение FMath::Lerp(A.BoundsMin, B.BoundsMin, Ratio)
36 Записывает в OutPoint.BoundsMax значение FMath::Lerp(A.BoundsMax, B.BoundsMax, Ratio)
37 Записывает в OutPoint.Color значение FMath::Lerp(A.Color, B.Color, Ratio)
38 Записывает в OutPoint.Steepness значение FMath::Lerp(A.Steepness, B.Steepness, Ratio)
40 Если (OutMetadata && SourceMetadata && SourceMetadata->GetAttributeCount() > 0)
42   Вызывает UPCGMetadataAccessorHelpers::InitializeMetadataWithParent(OutPoint, OutMetadata, ((Ratio <= 0.5f) ? A : B), SourceMetadata)
44   Объявляет — TArray<TPair<const FPCGPoint*, float>, TInlineAllocator<2>> WeightedPoints;
45   Вызывает WeightedPoints.Emplace(&A, Ratio)
46   Вызывает WeightedPoints.Emplace(&B, 1.0f - Ratio)
48   Вызывает OutMetadata->ComputePointWeightedAttribute(OutPoint, MakeArrayView(WeightedPoints), SourceMetadata)
```

<a id="sym-564467"></a>

## PCGPointHelpers::BilerpWithSnapping

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 52 · function

```
void PCGPointHelpers::BilerpWithSnapping(const FPCGPoint & X0Y0,const FPCGPoint & X1Y0,const FPCGPoint & X0Y1,const FPCGPoint & X1Y1,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,float XFactor,float YFactor)
```

AST · строки 52–116

```
54 Объявляет — const bool bIsOnLeftEdge = (XFactor < KINDA_SMALL_NUMBER);
55 Объявляет — const bool bIsOnRightEdge = (XFactor > 1.0f - KINDA_SMALL_NUMBER);
56 Объявляет — const bool bIsOnTopEdge = (YFactor < KINDA_SMALL_NUMBER);
57 Объявляет — const bool bIsOnBottomEdge = (YFactor > 1.0f - KINDA_SMALL_NUMBER);
59 Объявляет — auto CopyPoint = [&OutPoint, &OutMetadata, &SourceMetadata](const FPCGPoint& PointToCopy) { PCGMetadataEntryKey OutPointEntryKey = OutPoint.MetadataEntry; OutPoint = PointToCopy; OutPoint.MetadataEntry = OutPointEntryKey; if (OutMetadata) { OutMetadata->SetPointAttributes(PointToCopy, SourceMetadata, OutPoint); } };
71 Если (bIsOnLeftEdge || bIsOnRightEdge || bIsOnTopEdge || bIsOnBottomEdge)
73   Если (bIsOnLeftEdge)
75     Если (bIsOnTopEdge)
77       Вызывает CopyPoint(X0Y0)
79     Иначе
79       Если (bIsOnBottomEdge)
81         Вызывает CopyPoint(X0Y1)
83       Иначе
85         Вызывает Lerp(X0Y0, X0Y1, YFactor, SourceMetadata, OutPoint, OutMetadata)
88   Иначе
88     Если (bIsOnRightEdge)
90       Если (bIsOnTopEdge)
92         Вызывает CopyPoint(X1Y0)
94       Иначе
94         Если (bIsOnBottomEdge)
96           Вызывает CopyPoint(X1Y1)
98         Иначе
100           Вызывает Lerp(X1Y0, X1Y1, YFactor, SourceMetadata, OutPoint, OutMetadata)
103     Иначе
103       Если (bIsOnTopEdge)
105         Вызывает Lerp(X0Y0, X1Y0, XFactor, SourceMetadata, OutPoint, OutMetadata)
107       Иначе
109         Вызывает Lerp(X0Y1, X1Y1, XFactor, SourceMetadata, OutPoint, OutMetadata)
112 Иначе
114   Вызывает Bilerp(X0Y0, X1Y0, X0Y1, X1Y1, SourceMetadata, OutPoint, OutMetadata, XFactor, YFactor)
```

<a id="sym-564468"></a>

## PCGPointHelpers::BilerpWithSnapping::__anon6c58b2aa0102

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 60 · function

```
PCGPointHelpers::BilerpWithSnapping::__anon6c58b2aa0102(const FPCGPoint& PointToCopy)
```

Лямбда AST · строки 60–69

```
59 Захват лямбды — [&OutPoint, &OutMetadata, &SourceMetadata]
61 Объявляет — PCGMetadataEntryKey OutPointEntryKey = OutPoint.MetadataEntry;
62 Записывает в OutPoint значение PointToCopy
63 Записывает в OutPoint.MetadataEntry значение OutPointEntryKey
65 Если (OutMetadata)
67   Вызывает OutMetadata->SetPointAttributes(PointToCopy, SourceMetadata, OutPoint)
```

<a id="sym-564469"></a>

## PCGPointHelpers::Bilerp

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 118 · function

```
void PCGPointHelpers::Bilerp(const FPCGPoint & X0Y0,const FPCGPoint & X1Y0,const FPCGPoint & X0Y1,const FPCGPoint & X1Y1,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,float XFactor,float YFactor)
```

AST · строки 118–128

```
121 Объявляет — FPCGPoint Y0Lerp;
122 Объявляет — FPCGPoint Y1Lerp;
124 Вызывает Lerp(X0Y0, X1Y0, XFactor, SourceMetadata, Y0Lerp, OutMetadata)
125 Вызывает Lerp(X0Y1, X1Y1, XFactor, SourceMetadata, Y1Lerp, OutMetadata)
127 Вызывает Lerp(Y0Lerp, Y1Lerp, YFactor, SourceMetadata, OutPoint, OutMetadata)
```

<a id="sym-564470"></a>

## FPCGPointRef::FPCGPointRef

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 131 · function

```
FPCGPointRef::FPCGPointRef(const FPCGPoint & InPoint)
```

AST · строки 131–135

```
133 Записывает в Point значение &InPoint
134 Записывает в Bounds значение InPoint.GetDensityBounds()
```

<a id="sym-564471"></a>

## FPCGPointRef::FPCGPointRef

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 137 · function

```
FPCGPointRef::FPCGPointRef(const FPCGPoint & InPoint,const FBox & InOverrideBounds)
```

AST · строки 137–141

```
139 Записывает в Point значение &InPoint
140 Записывает в Bounds значение FBoxSphereBounds(InOverrideBounds.TransformBy(InPoint.Transform))
```

<a id="sym-564472"></a>

## UPCGPointData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 143 · function

```
void UPCGPointData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 143–148

```
145 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
147 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Points.GetAllocatedSize() + Octree.GetSizeBytes())
```

<a id="sym-564473"></a>

## UPCGPointData::GetMutablePoints

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 150 · function

```
TArray<FPCGPoint> & UPCGPointData::GetMutablePoints()
```

Границы Ctags · строки 150–154

```
152 Вызывает DirtyCache()
153 Возвращает Points
```

<a id="sym-564474"></a>

## UPCGPointData::GetOctree

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 157 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const UPCGPointData::PointOctree & UPCGPointData::GetOctree() const
```

Границы Ctags · строки 157–165

```
159 Если (bOctreeOldIsDirty)
161   Вызывает RebuildOctreeOld()
164 Возвращает Octree
```

<a id="sym-564475"></a>

## UPCGPointData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 168 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TUniquePtr<IPCGAttributeAccessor> UPCGPointData::CreateStaticAccessor(const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 168–186

```
170 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor;
172 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property)
174   Объявляет — const FName PropertyName = InSelector.GetName();
175   Если (const FProperty* Property = FPCGPoint::StaticStruct()->FindPropertyByName(PropertyName))
177     Записывает в Accessor значение PCGAttributeAccessorHelpers::CreatePropertyAccessor(Property)
179   Иначе
179     Если (FPCGPoint::HasCustomPropertyGetterSetter(PropertyName))
181       Записывает в Accessor значение FPCGPoint::CreateCustomPropertyAccessor(PropertyName)
185 Возвращает Accessor
```

<a id="sym-564476"></a>

## UPCGPointData::GetPointAccessorMethods

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 188 · function

```
FPCGAttributeAccessorMethods UPCGPointData::GetPointAccessorMethods()
```

AST · строки 188–238

```
190 Объявляет — auto CreateAccessorFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) { return CreateStaticAccessor(InSelector, bQuiet); };
195 Объявляет — auto CreateConstAccessorFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessor> { return CreateStaticAccessor(InSelector, bQuiet); };
200 Объявляет — auto CreateAccessorKeysFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessorKeys> { const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector); if (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) { UPCGPointData* PointData = CastChecked<UPCGPointData>(InData); TArrayView<FPCGPoint> View(PointData->GetMutablePoints()); return MakeUnique<FPCGAttributeAccessorKeysPoints>(View); } else { return {}; } };
215 Объявляет — auto CreateConstAccessorKeysFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessorKeys> { const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector); if (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) { const UPCGPointData* PointData = CastChecked<UPCGPointData>(InData); return MakeUnique<const FPCGAttributeAccessorKeysPoints>(PointData->GetPoints()); } else { return {}; } };
229 Объявляет — FPCGAttributeAccessorMethods Methods { .CreateAccessorFunc = CreateAccessorFunc, .CreateConstAccessorFunc = CreateConstAccessorFunc, .CreateAccessorKeysFunc = CreateAccessorKeysFunc, .CreateConstAccessorKeysFunc = CreateConstAccessorKeysFunc };
237 Возвращает Methods
```

<a id="sym-564477"></a>

## UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0202

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 191 · function

```
UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0202(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает CreateStaticAccessor(InSelector, bQuiet)
```

<a id="sym-564478"></a>

## UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0302

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 196 · function

```
TUniquePtr<const IPCGAttributeAccessor> UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0302(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает CreateStaticAccessor(InSelector, bQuiet)
```

<a id="sym-564479"></a>

## UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0402

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 201 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0402(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 201–213

```
200 Захват лямбды — []
202 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
203 Если (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements)
205   Объявляет — UPCGPointData* PointData = CastChecked<UPCGPointData>(InData);
206   Объявляет — TArrayView<FPCGPoint> View(PointData->GetMutablePoints());
207   Возвращает MakeUnique<FPCGAttributeAccessorKeysPoints>(View)
209 Иначе
211   Возвращает {}
```

<a id="sym-564480"></a>

## UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0502

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 216 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGPointData::GetPointAccessorMethods::__anon6c58b2aa0502(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 216–227

```
215 Захват лямбды — []
217 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
218 Если (DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements)
220   Объявляет — const UPCGPointData* PointData = CastChecked<UPCGPointData>(InData);
221   Возвращает MakeUnique<const FPCGAttributeAccessorKeysPoints>(PointData->GetPoints())
223 Иначе
225   Возвращает {}
```

<a id="sym-564481"></a>

## UPCGPointData::GetTransformsCopy

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 240 · function

```
TArray<FTransform> UPCGPointData::GetTransformsCopy() const
```

AST · строки 240–246

```
242 Объявляет — TArray<FTransform> Transforms;
243 Вызывает Transforms.Reserve(Points.Num())
244 Вызывает Algo::Transform(Points, Transforms, [](const FPCGPoint& Point) { return Point.Transform; })
245 Возвращает Transforms
```

<a id="sym-564482"></a>

## UPCGPointData::GetTransformsCopy::__anon6c58b2aa0602

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 244 · function

```
UPCGPointData::GetTransformsCopy::__anon6c58b2aa0602(const FPCGPoint& Point)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Возвращает Point.Transform
```

<a id="sym-564483"></a>

## UPCGPointData::GetTransformValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 248 · function

```
FPCGPointTransform::ValueRange UPCGPointData::GetTransformValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::Transform, Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::Transform, Transform)
```

<a id="sym-564484"></a>

## UPCGPointData::GetDensityValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 253 · function

```
FPCGPointDensity::ValueRange UPCGPointData::GetDensityValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::Density, Density. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::Density, Density)
```

<a id="sym-564485"></a>

## UPCGPointData::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 258 · function

```
FPCGPointBoundsMin::ValueRange UPCGPointData::GetBoundsMinValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::BoundsMin, BoundsMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::BoundsMin, BoundsMin)
```

<a id="sym-564486"></a>

## UPCGPointData::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 263 · function

```
FPCGPointBoundsMax::ValueRange UPCGPointData::GetBoundsMaxValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::BoundsMax, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::BoundsMax, BoundsMax)
```

<a id="sym-564487"></a>

## UPCGPointData::GetColorValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 268 · function

```
FPCGPointColor::ValueRange UPCGPointData::GetColorValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::Color, Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::Color, Color)
```

<a id="sym-564488"></a>

## UPCGPointData::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 273 · function

```
FPCGPointSteepness::ValueRange UPCGPointData::GetSteepnessValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::Steepness, Steepness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::Steepness, Steepness)
```

<a id="sym-564489"></a>

## UPCGPointData::GetSeedValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 278 · function

```
FPCGPointSeed::ValueRange UPCGPointData::GetSeedValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::Seed, Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::Seed, Seed)
```

<a id="sym-564490"></a>

## UPCGPointData::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 283 · function

```
FPCGPointMetadataEntry::ValueRange UPCGPointData::GetMetadataEntryValueRange(bool bAllocate)
```

Возвращает результат PCG_POINTDATA_MAKERANGE с аргументами EPCGPointNativeProperties::MetadataEntry, MetadataEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает PCG_POINTDATA_MAKERANGE(EPCGPointNativeProperties::MetadataEntry, MetadataEntry)
```

<a id="sym-564491"></a>

## UPCGPointData::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 288 · function

```
FPCGPointTransform::ConstValueRange UPCGPointData::GetConstTransformValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::Transform, Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::Transform, Transform)
```

<a id="sym-564492"></a>

## UPCGPointData::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 293 · function

```
FPCGPointDensity::ConstValueRange UPCGPointData::GetConstDensityValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::Density, Density. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::Density, Density)
```

<a id="sym-564493"></a>

## UPCGPointData::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 298 · function

```
FPCGPointBoundsMin::ConstValueRange UPCGPointData::GetConstBoundsMinValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::BoundsMin, BoundsMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::BoundsMin, BoundsMin)
```

<a id="sym-564494"></a>

## UPCGPointData::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 303 · function

```
FPCGPointBoundsMax::ConstValueRange UPCGPointData::GetConstBoundsMaxValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::BoundsMax, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::BoundsMax, BoundsMax)
```

<a id="sym-564495"></a>

## UPCGPointData::GetConstColorValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 308 · function

```
FPCGPointColor::ConstValueRange UPCGPointData::GetConstColorValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::Color, Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::Color, Color)
```

<a id="sym-564496"></a>

## UPCGPointData::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 313 · function

```
FPCGPointSteepness::ConstValueRange UPCGPointData::GetConstSteepnessValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::Steepness, Steepness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::Steepness, Steepness)
```

<a id="sym-564497"></a>

## UPCGPointData::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 318 · function

```
FPCGPointSeed::ConstValueRange UPCGPointData::GetConstSeedValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::Seed, Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::Seed, Seed)
```

<a id="sym-564498"></a>

## UPCGPointData::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 323 · function

```
FPCGPointMetadataEntry::ConstValueRange UPCGPointData::GetConstMetadataEntryValueRange() const
```

Возвращает результат PCG_POINTDATA_MAKECONSTRANGE с аргументами EPCGPointNativeProperties::MetadataEntry, MetadataEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает PCG_POINTDATA_MAKECONSTRANGE(EPCGPointNativeProperties::MetadataEntry, MetadataEntry)
```

<a id="sym-564499"></a>

## UPCGPointData::SetPoints

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 328 · function

```
void UPCGPointData::SetPoints(const TArray<FPCGPoint> & InPoints)
```

AST · строки 328–331

```
330 Записывает в GetMutablePoints() значение InPoints
```

<a id="sym-564500"></a>

## UPCGPointData::SetNumPoints

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 333 · function

```
void UPCGPointData::SetNumPoints(int32 InNumPoints,bool bInitializeValues)
```

AST · строки 333–347

```
335 Если (Points.Num() != InNumPoints)
337   Если (bInitializeValues)
339     Вызывает Points.SetNum(InNumPoints)
341   Иначе
343     Вызывает Points.SetNumUninitialized(InNumPoints)
345   Вызывает DirtyCache()
```

<a id="sym-564501"></a>

## UPCGPointData::GetPoint

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 349 · function

```
FPCGPoint UPCGPointData::GetPoint(int32 Index) const
```

AST · строки 349–361

```
352 Если (Points.IsValidIndex(Index))
354   Возвращает Points[Index]
356 Иначе
358   Вызывает UE_LOGF(LogPCG, Error, "Invalid index in GetPoint call")
359   Возвращает FPCGPoint()
```

<a id="sym-564502"></a>

## UPCGPointData::RebuildOctreeOld

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 363 · function

```
void UPCGPointData::RebuildOctreeOld() const
```

AST с фрагментами · строки 363–398

```
365 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PCG::TScopeLock Lock(CachedDataLock);
368 Если (!bOctreeOldIsDirty)
370   Завершает вызов без значения
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPointData::RebuildOctreeOld)
374 Вызывает check(bOctreeOldIsDirty)
376 Объявляет — FBox PointBounds = GetBounds();
377 Объявляет — const bool bHasInvalidBounds = PointBounds.ContainsNaN();
379 Если (bHasInvalidBounds)
381   Вызывает UE_LOGF(LogPCG, Error, "Invalid bounds in the point data makes it impossible to create a valid Octree.")
382   Записывает в PointBounds значение FBox(EForceInit::ForceInit)
385 Объявляет — TOctree2<FPCGPointRef, FPCGPointRefSemantics> NewOctree(PointBounds.GetCenter(), PointBounds.GetExtent().Length());
387 Если (!bHasInvalidBounds)
389   Перебор — for (const FPCGPoint& Point : Points)
391     Вызывает NewOctree.AddElement(FPCGPointRef(Point))
395 Записывает в Octree значение MoveTemp(NewOctree)
396 Записывает в bOctreeOldIsDirty значение false
397 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-564503"></a>

## UPCGPointData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 400 · function

```
UPCGSpatialData * UPCGPointData::CopyInternal(FPCGContext * Context) const
```

AST · строки 400–406

```
402 Объявляет — UPCGPointData* NewPointData = FPCGContext::NewObject_AnyThread<UPCGPointData>(Context);
403 Записывает в NewPointData->GetMutablePoints() значение GetPoints()
405 Возвращает NewPointData
```

<a id="sym-564504"></a>

## UPCGPointData::CopyPointsTo

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 408 · function

```
void UPCGPointData::CopyPointsTo(UPCGBasePointData * OutData,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count) const
```

AST · строки 408–423

```
410 Если (Count <= 0)
412   Завершает вызов без значения
415 Если (UPCGPointData* OutPointData = Cast<UPCGPointData>(OutData))
417   Вызывает std::memcpy(&OutPointData->GetMutablePoints()[WriteStartIndex], &Points[ReadStartIndex], sizeof(FPCGPoint) * Count)
419 Иначе
421   Вызывает Super::CopyPointsTo(OutData, ReadStartIndex, WriteStartIndex, Count)
```

<a id="sym-564505"></a>

## UPCGPointData::MoveRange

Plugins/PCG/Source/PCG/Private/Data/PCGPointData.cpp, строка 425 · function

```
void UPCGPointData::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

AST · строки 425–432

```
427 Если (RangeStartIndex != MoveToIndex && NumElements > 0)
429   Вызывает check(Points.IsValidIndex(MoveToIndex) && Points.IsValidIndex(MoveToIndex + NumElements - 1) && Points.IsValidIndex(RangeStartIndex) && Points.IsValidIndex(RangeStartIndex + NumElements - 1))
430   Вызывает std::memmove(&Points[MoveToIndex], &Points[RangeStartIndex], sizeof(FPCGPoint) * NumElements)
```

<a id="sym-564506"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 8 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoPolyline,UPCGPolyLineData)
```

Границы Ctags · строки 8–23

```
12 Объявляет — FBox Bounds(EForceInit::ForceInit);
14 Объявляет — const int NumSegments = GetNumSegments();
16 Цикл — for (int SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
18   Обновляет Bounds операцией += с GetLocationAtDistance(SegmentIndex, 0)
19   Обновляет Bounds операцией += с GetLocationAtDistance(SegmentIndex, GetSegmentLength(SegmentIndex))
22 Возвращает Bounds
```

<a id="sym-564507"></a>

## UPCGPolyLineData::GetLength

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 25 · function

```
FVector::FReal UPCGPolyLineData::GetLength() const
```

AST · строки 25–35

```
27 Объявляет — FVector::FReal Length = 0.0;
29 Цикл — for (int SegmentIndex = 0; SegmentIndex < GetNumSegments(); ++SegmentIndex)
31   Обновляет Length операцией += с GetSegmentLength(SegmentIndex)
34 Возвращает Length
```

<a id="sym-564508"></a>

## UPCGPolyLineData::GetNumVertices

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 37 · function

```
int UPCGPolyLineData::GetNumVertices() const
```

AST · строки 37–46

```
39 Объявляет — int NumPoints = GetNumSegments();
40 Если (NumPoints > 0 && !IsClosed())
42   Операция — ++NumPoints
45 Возвращает NumPoints
```

<a id="sym-564509"></a>

## UPCGPolyLineData::K2_GetTransformAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 48 · function

```
FTransform UPCGPolyLineData::K2_GetTransformAtDistance(int SegmentIndex,double Distance,FBox & OutBounds,bool bWorldSpace) const
```

Возвращает результат GetTransformAtDistance с аргументами SegmentIndex, Distance, bWorldSpace, &OutBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetTransformAtDistance(SegmentIndex, Distance, bWorldSpace, &OutBounds)
```

<a id="sym-564510"></a>

## UPCGPolyLineData::GetInputKeyAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 53 · function

```
float UPCGPolyLineData::GetInputKeyAtAlpha(float Alpha) const
```

AST · строки 53–57

```
55 Записывает в Alpha значение FMath::Clamp(Alpha, 0, 1)
56 Возвращает static_cast<float>(GetNumSegments()) * Alpha
```

<a id="sym-564511"></a>

## UPCGPolyLineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 59 · function

```
void UPCGPolyLineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

AST · строки 59–63

```
61 Записывает в OutArriveTangent значение FVector::Zero()
62 Записывает в OutLeaveTangent значение FVector::Zero()
```

<a id="sym-564512"></a>

## UPCGPolyLineData::GetAlphaAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGPolyLineData.cpp, строка 65 · function

```
float UPCGPolyLineData::GetAlphaAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

AST · строки 65–90

```
67 Объявляет — const int32 NumSegments = GetNumSegments();
68 Если (NumSegments < 1 || SegmentIndex < 0 || (SegmentIndex == 0 && Distance <= UE_DOUBLE_SMALL_NUMBER))
70   Возвращает 0.f
72 Иначе
72   Если (SegmentIndex >= NumSegments)
74     Возвращает 1.f
78 Объявляет — const double SegmentStartAlpha = static_cast<double>(SegmentIndex) / NumSegments;
81 Объявляет — const double SegmentLength = GetSegmentLength(SegmentIndex);
84 Объявляет — const double LocalDistance = FMath::Clamp(Distance, 0.0, SegmentLength);
87 Объявляет — const double SegmentLocalAlpha = (SegmentLength > UE_DOUBLE_SMALL_NUMBER ? (LocalDistance / SegmentLength) : 0.f) / NumSegments;
89 Возвращает SegmentStartAlpha + SegmentLocalAlpha
```

<a id="sym-564513"></a>

## PCGPolygon2DData::SerializePolygon

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 34 · function

```
void PCGPolygon2DData::SerializePolygon(UE::Geometry::FGeneralPolygon2d & Polygon,FArchive & Archive)
```

AST · строки 34–70

```
36 Если (Archive.IsLoading())
38   Вызывает Polygon.ClearHoles()
40   Объявляет — TArray<FVector2d> OuterVertices;
41   Операция — Archive << OuterVertices
42   Вызывает Polygon.SetOuter(UE::Geometry::FPolygon2d(MoveTemp(OuterVertices)))
44   Объявляет — int32 NumHoles = 0;
45   Операция — Archive << NumHoles
47   Цикл — for (int HoleIndex = 0; HoleIndex < NumHoles; ++HoleIndex)
49     Объявляет — TArray<FVector2d> HoleVertices;
50     Операция — Archive << HoleVertices
51     Вызывает Polygon.AddHole(UE::Geometry::FPolygon2d(MoveTemp(HoleVertices)), /*bCheckContainment=*/false, /*bCheckOrientation=*/false)
54 Иначе
56   Объявляет — const UE::Geometry::FPolygon2d& Outer = Polygon.GetOuter();
57   Объявляет — const TArray<FVector2d>& OuterVertices = Outer.GetVertices();
58   Операция — Archive << const_cast<TArray<FVector2d>&>(OuterVertices)
60   Объявляет — const TArray<UE::Geometry::FPolygon2d>& Holes = Polygon.GetHoles();
61   Объявляет — int32 NumHoles = Holes.Num();
62   Операция — Archive << NumHoles
64   Перебор — for (const UE::Geometry::FPolygon2d& Hole : Holes)
66     Объявляет — const TArray<FVector2d>& HoleVertices = Hole.GetVertices();
67     Операция — Archive << const_cast<TArray<FVector2d>&>(HoleVertices)
```

<a id="sym-564514"></a>

## PCGPolygon2DData::ReversePolygon

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 72 · function

```
void PCGPolygon2DData::ReversePolygon(UE::Geometry::FGeneralPolygon2d & Polygon,TArray<int64> & PolygonEntryKeys)
```

AST · строки 72–89

```
74 Вызывает Polygon.Reverse()
75 Если (!PolygonEntryKeys.IsEmpty())
77   Объявляет — int VertexOffset = 0;
78   Объявляет — int VertexCount = Polygon.GetOuter().VertexCount();
79   Вызывает Algo::Reverse(&PolygonEntryKeys[VertexOffset], VertexCount)
80   Обновляет VertexOffset операцией += с VertexCount
82   Перебор — for (const UE::Geometry::FPolygon2d& Hole : Polygon.GetHoles())
84     Записывает в VertexCount значение Hole.VertexCount()
85     Вызывает Algo::Reverse(&PolygonEntryKeys[VertexOffset], VertexCount)
86     Обновляет VertexOffset операцией += с VertexCount
```

<a id="sym-564515"></a>

## PCGPolygon2DData::PolygonVertexCount

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 91 · function

```
int PCGPolygon2DData::PolygonVertexCount(const UE::Geometry::FGeneralPolygon2d & InPoly)
```

AST · строки 91–100

```
93 Объявляет — int Count = InPoly.GetOuter().VertexCount();
94 Перебор — for (const UE::Geometry::FPolygon2d& Hole : InPoly.GetHoles())
96   Обновляет Count операцией += с Hole.VertexCount()
99 Возвращает Count
```

<a id="sym-564516"></a>

## PCGPolygon2DData::GetVertexIndex

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 102 · function

```
int PCGPolygon2DData::GetVertexIndex(const UE::Geometry::FGeneralPolygon2d & InPoly,int InSegmentIndex,int InHoleIndex)
```

AST · строки 102–109

```
104 Объявляет — int StartVertexIndex = -1;
105 Объявляет — int EndVertexIndex = -1;
106 Вызывает GetStartEndVertexIndices(InPoly, InSegmentIndex, InHoleIndex, StartVertexIndex, EndVertexIndex)
108 Возвращает StartVertexIndex
```

<a id="sym-564517"></a>

## PCGPolygon2DData::GetStartEndVertexIndices

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 111 · function

```
void PCGPolygon2DData::GetStartEndVertexIndices(const UE::Geometry::FGeneralPolygon2d & InPoly,int InSegmentIndex,int InHoleIndex,int & OutStartVertexIndex,int & OutEndVertexIndex)
```

AST · строки 111–132

```
113 Объявляет — int Offset = 0;
114 Объявляет — int CurrentPolyVertexCount = InPoly.GetOuter().VertexCount();
116 Если (InHoleIndex >= 0)
118   Записывает в Offset значение CurrentPolyVertexCount
121 Цикл — for (int HoleIndex = 0; HoleIndex <= InHoleIndex; ++HoleIndex)
123   Записывает в CurrentPolyVertexCount значение InPoly.GetHoles()[HoleIndex].VertexCount()
124   Если (HoleIndex < InHoleIndex)
126     Обновляет Offset операцией += с CurrentPolyVertexCount
130 Записывает в OutStartVertexIndex значение Offset + InSegmentIndex
131 Записывает в OutEndVertexIndex значение Offset + ((InSegmentIndex + 1) % CurrentPolyVertexCount)
```

<a id="sym-564518"></a>

## PCGPolygon2DData::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 134 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGPolygon2DData::CreatePropertyAccessor(EPCGPolygon2DProperties Property,bool bQuiet,bool bConst)
```

AST · строки 134–188

```
136 Если (bConst)
138   Выбор ветви — switch (Property)
140     Ветка EPCGPolygon2DProperties::Position
141       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FVector, EPCGPolygon2DProperties::Position>>(bConst)
142     Ветка EPCGPolygon2DProperties::Rotation
143       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FQuat, EPCGPolygon2DProperties::Rotation>>(bConst)
144     Ветка EPCGPolygon2DProperties::SegmentIndex
145       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<int32, EPCGPolygon2DProperties::SegmentIndex>>(bConst)
146     Ветка EPCGPolygon2DProperties::HoleIndex
147       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<int32, EPCGPolygon2DProperties::HoleIndex>>(bConst)
148     Ветка EPCGPolygon2DProperties::SegmentLength
149       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<double, EPCGPolygon2DProperties::SegmentLength>>(bConst)
150     Ветка EPCGPolygon2DProperties::LocalPosition
151       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FVector2d, EPCGPolygon2DProperties::LocalPosition>>(bConst)
152     Ветка EPCGPolygon2DProperties::LocalRotation
153       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FQuat, EPCGPolygon2DProperties::LocalRotation>>(bConst)
154     Ветка default
155       Если (!bQuiet)
157         Вызывает UE_LOGF(LogPCG, Error, "EPCGPolygon2DProperties value '%d' does not exist.", EnumToUnderlyingType(Property))
159       Возвращает TUniquePtr<IPCGAttributeAccessor>()
162 Иначе
164   Выбор ветви — switch (Property)
166     Ветка EPCGPolygon2DProperties::Position
167       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FVector, EPCGPolygon2DProperties::Position>>(bConst)
168     Ветка EPCGPolygon2DProperties::LocalPosition
169       Возвращает MakeUnique<FPCGPolygon2DVerticesAccessor<FVector2d, EPCGPolygon2DProperties::LocalPosition>>(bConst)
170     Ветка EPCGPolygon2DProperties::Rotation
171     Ветка EPCGPolygon2DProperties::SegmentIndex
172     Ветка EPCGPolygon2DProperties::HoleIndex
173     Ветка EPCGPolygon2DProperties::SegmentLength
174     Ветка EPCGPolygon2DProperties::LocalRotation
175       Если (!bQuiet)
177         Вызывает UE_LOGF(LogPCG, Error, "EPCGPolygon2DProperties value '%d' is read-only.", EnumToUnderlyingType(Property))
179       Возвращает TUniquePtr<IPCGAttributeAccessor>()
180     Ветка default
181       Если (!bQuiet)
183         Вызывает UE_LOGF(LogPCG, Error, "EPCGPolygon2DProperties value '%d' does not exist.", EnumToUnderlyingType(Property))
185       Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564519"></a>

## PCGPolygon2DData::CreateDataPropertyAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 190 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGPolygon2DData::CreateDataPropertyAccessor(EPCGPolygon2DDataProperties DataProperty,bool bQuiet,bool bConst)
```

AST · строки 190–236

```
192 Если (bConst)
194   Выбор ветви — switch(DataProperty)
196     Ветка EPCGPolygon2DDataProperties::Transform
197       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<FTransform, EPCGPolygon2DDataProperties::Transform>>(bConst)
198     Ветка EPCGPolygon2DDataProperties::Area
199       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<double, EPCGPolygon2DDataProperties::Area>>(bConst)
200     Ветка EPCGPolygon2DDataProperties::Perimeter
201       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<double, EPCGPolygon2DDataProperties::Perimeter>>(bConst)
202     Ветка EPCGPolygon2DDataProperties::BoundsMin
203       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<FVector2d, EPCGPolygon2DDataProperties::BoundsMin>>(bConst)
204     Ветка EPCGPolygon2DDataProperties::BoundsMax
205       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<FVector2d, EPCGPolygon2DDataProperties::BoundsMax>>(bConst)
206     Ветка EPCGPolygon2DDataProperties::SegmentCount
207       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<int32, EPCGPolygon2DDataProperties::SegmentCount>>(bConst)
208     Ветка EPCGPolygon2DDataProperties::OuterSegmentCount
209       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<int32, EPCGPolygon2DDataProperties::OuterSegmentCount>>(bConst)
210     Ветка EPCGPolygon2DDataProperties::HoleCount
211       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<int32, EPCGPolygon2DDataProperties::HoleCount>>(bConst)
212     Ветка EPCGPolygon2DDataProperties::LongestOuterSegmentIndex
213       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<int32, EPCGPolygon2DDataProperties::LongestOuterSegmentIndex>>(bConst)
214     Ветка EPCGPolygon2DDataProperties::IsClockwise
215       Возвращает MakeUnique<FPCGPolygon2DDataAccessor<bool, EPCGPolygon2DDataProperties::IsClockwise>>(bConst)
216     Ветка default
217       Если (!bQuiet)
219         Вызывает UE_LOGF(LogPCG, Error, "EPCGPolygon2DDataProperties value '%d' does not exist.", EnumToUnderlyingType(DataProperty))
221       Возвращает TUniquePtr<IPCGAttributeAccessor>()
224 Иначе
227   Если (DataProperty == EPCGPolygon2DDataProperties::Transform)
229     Возвращает MakeUnique<FPCGPolygon2DDataAccessor<FTransform, EPCGPolygon2DDataProperties::Transform>>(bConst)
231   Иначе
233     Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-564520"></a>

## UPCGPolygon2DData::UPCGPolygon2DData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 239 · function

```
UPCGPolygon2DData::UPCGPolygon2DData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 239–244

```
240 Инициализирует — : Super(ObjectInitializer)
242 Вызывает check(Metadata)
243 Вызывает Metadata->SetupDomain(PCGMetadataDomainID::Elements, /*bIsDefault=*/true)
```

<a id="sym-564521"></a>

## FPCGDataTypeInfoPolygon2D::SupportsConversionTo

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 246 · function

```
bool FPCGDataTypeInfoPolygon2D::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

AST · строки 246–262

```
249 Если (OutputType.IsSameType(EPCGDataType::Surface))
251   Если (OptionalOutConversionSettings)
253     Записывает в *OptionalOutConversionSettings значение UPCGCreateSurfaceFromPolygon2DSettings::StaticClass()
256   Возвращает true
258 Иначе
260   Возвращает FPCGDataTypeInfoPolyline::SupportsConversionTo(ThisType, OutputType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-564522"></a>

## UPCGPolygon2DData::Serialize

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 264 · function

```
void UPCGPolygon2DData::Serialize(FArchive & InArchive)
```

AST · строки 264–279

```
266 Вызывает LLM_SCOPE_BYTAG(PCG)
267 Вызывает Super::Serialize(InArchive)
269 Вызывает InArchive.UsingCustomVersion(FPCGCustomVersion::GUID)
271 Вызывает PCGPolygon2DData::SerializePolygon(Polygon, InArchive)
272 Операция — InArchive << Transform
273 Операция — InArchive << VertexEntryKeys
275 Если (InArchive.IsLoading())
277   Вызывает UpdateMappings()
```

<a id="sym-564523"></a>

## UPCGPolygon2DData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 281 · function

```
void UPCGPolygon2DData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 281–293

```
283 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
285 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes( sizeof(UE::Geometry::FGeneralPolygon2d) + Polygon.GetAllocatedSize() + sizeof(Transform) + VertexEntryKeys.GetAllocatedSize() + SegmentIndexToSegmentAndHoleIndices.GetAllocatedSize() + SegmentAndHoleIndicesToSegmentIndex.GetAllocatedSize() + sizeof(int))
```

<a id="sym-564524"></a>

## UPCGPolygon2DData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 295 · function

```
void UPCGPolygon2DData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 295–318

```
297 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
300 Если (!bFullDataCrc)
303   Вызывает AddUIDToCrc(Ar)
304   Завершает вызов без значения
307 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPolygon2DData::AddToCrc)
309 Объявляет — FString ClassName = StaticClass()->GetPathName();
310 Операция — Ar << ClassName
311 Вызывает PCGPolygon2DData::SerializePolygon(const_cast<UE::Geometry::FGeneralPolygon2d&>(Polygon), Ar)
312 Операция — Ar << const_cast<FTransform&>(Transform)
314 Если (Metadata)
316   Вызывает Metadata->AddToCrc(Ar, bFullDataCrc)
```

<a id="sym-564525"></a>

## UPCGPolygon2DData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 320 · function

```
FPCGMetadataDomainID UPCGPolygon2DData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 320–332

```
322 Объявляет — const FName DomainName = InSelector.GetDomainName();
324 Если (DomainName == PCGPolygon2DData::VertexDomainName)
326   Возвращает PCGMetadataDomainID::Elements
328 Иначе
330   Возвращает Super::GetMetadataDomainIDFromSelector(InSelector)
```

<a id="sym-564526"></a>

## UPCGPolygon2DData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 334 · function

```
bool UPCGPolygon2DData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

AST · строки 334–345

```
336 Если (InDomainID == PCGMetadataDomainID::Elements)
338   Вызывает InOutSelector.SetDomainName(PCGPolygon2DData::VertexDomainName, /*bResetExtraNames=*/false)
339   Возвращает true
341 Иначе
343   Возвращает Super::SetDomainFromDomainID(InDomainID, InOutSelector)
```

<a id="sym-564527"></a>

## UPCGPolygon2DData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 347 · function

```
bool UPCGPolygon2DData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 347–390

```
350 Объявляет — const FTransform LocalSpaceTransform = InTransform.GetRelativeTransform(Transform);
351 Объявляет — const FBox BoundsInLocalSpace = InBounds.TransformBy(LocalSpaceTransform);
353 Если (BoundsInLocalSpace.Min.Z > 0 || BoundsInLocalSpace.Max.Z < 0)
355   Возвращает false
358 Объявляет — const FVector2D Center = FVector2D(BoundsInLocalSpace.GetCenter());
363 Если (!Polygon.Contains(Center))
365   Возвращает false
368 Операция — new(&OutPoint) FPCGPoint(InTransform, /*Density=*/1.0f, /*Seed=*/0)
369 Вызывает OutPoint.SetLocalBounds(InBounds)
374 Если (OutMetadata)
376   Объявляет — int HoleIndex = INDEX_NONE;
377   Объявляет — int SegmentIndex = INDEX_NONE;
378   Объявляет — double DistanceParameter = 0.0;
380   Объявляет — double NearestSegmentSquaredDistance = Polygon.DistanceSquared(Center, HoleIndex, SegmentIndex, DistanceParameter);
381   Объявляет — const double SegmentRatio = Polygon.Segment(SegmentIndex, HoleIndex).ConvertToUnitRange(DistanceParameter);
383   Объявляет — const int GlobalSegmentIndex = SegmentAndHoleIndicesToSegmentIndex[TPair<int, int>(SegmentIndex, HoleIndex)];
384   Объявляет — const float NearestKey = GlobalSegmentIndex + FMath::Min(SegmentRatio, 1.0f - PCGPolygon2DData::Constants::KeyEpsilon);
386   Вызывает WriteMetadataToPoint(NearestKey, OutPoint, OutMetadata)
389 Возвращает true
```

<a id="sym-564528"></a>

## UPCGPolygon2DData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 392 · function

```
bool UPCGPolygon2DData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 392–441

```
395 Объявляет — const FTransform LocalSpaceTransform = InTransform.GetRelativeTransform(Transform);
396 Объявляет — const FBox BoundsInLocalSpace = InBounds.TransformBy(LocalSpaceTransform);
401 Объявляет — const FVector2D Center = FVector2D(BoundsInLocalSpace.GetCenter());
402 Если (!Polygon.Contains(Center))
404   Возвращает false
407 Операция — new(&OutPoint) FPCGPoint(InTransform, /*Density=*/1.0f, /*Seed=*/0)
409 Если (InParams.bProjectPositions)
411   Вызывает OutPoint.Transform.SetLocation(Transform.TransformPosition(FVector(Center.X, Center.Y, 0.0)))
414 Если (InParams.bProjectRotations)
417   Объявляет — FQuat UpVectorRotation = FQuat::FindBetweenNormals(InTransform.GetRotation().GetUpVector(), Transform.GetRotation().GetUpVector());
418   Вызывает OutPoint.Transform.SetRotation(UpVectorRotation * InTransform.GetRotation())
424 Если (OutMetadata)
426   Объявляет — int HoleIndex = INDEX_NONE;
427   Объявляет — int SegmentIndex = INDEX_NONE;
428   Объявляет — double DistanceParameter = 0.0;
430   Объявляет — double NearestSegmentSquaredDistance = Polygon.DistanceSquared(Center, HoleIndex, SegmentIndex, DistanceParameter);
431   Объявляет — const double SegmentRatio = Polygon.Segment(SegmentIndex, HoleIndex).ConvertToUnitRange(DistanceParameter);
433   Объявляет — const int GlobalSegmentIndex = SegmentAndHoleIndicesToSegmentIndex[TPair<int, int>(SegmentIndex, HoleIndex)];
434   Объявляет — const float NearestKey = GlobalSegmentIndex + FMath::Min(SegmentRatio, 1.0f - PCGPolygon2DData::Constants::KeyEpsilon);
436   Вызывает WriteMetadataToPoint(NearestKey, OutPoint, OutMetadata)
440 Возвращает true
```

<a id="sym-564529"></a>

## UPCGPolygon2DData::WriteMetadataToPoint

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 443 · function

```
void UPCGPolygon2DData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Возвращает результат WriteMetadataToEntry с аргументами InputKey, OutPoint.MetadataEntry, OutMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает WriteMetadataToEntry(InputKey, OutPoint.MetadataEntry, OutMetadata)
```

<a id="sym-564530"></a>

## UPCGPolygon2DData::WriteMetadataToEntry

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 448 · function

```
void UPCGPolygon2DData::WriteMetadataToEntry(float InputKey,PCGMetadataEntryKey & OutEntryKey,UPCGMetadata * OutMetadata) const
```

AST · строки 448–529

```
450 Если (!OutMetadata || !ensure(Metadata) || VertexEntryKeys.IsEmpty())
452   Завершает вызов без значения
455 Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(PCGMetadataDomainID::Elements);
456 Объявляет — FPCGMetadataDomain* OutMetadataDomain = OutMetadata->GetMetadataDomain(PCGMetadataDomainID::Elements);
458 Если (!MetadataDomain || !OutMetadataDomain)
460   Завершает вызов без значения
463 Объявляет — const float InterpolationRatio = FMath::Frac(InputKey);
464 Объявляет — const int CurrentVertexIndex = FMath::FloorToInt32(InputKey);
466 Объявляет — int NextVertexIndex = INDEX_NONE;
467 Объявляет — int CurrentSegmentIndex = INDEX_NONE;
468 Объявляет — int CurrentHoleIndex = INDEX_NONE;
470 Если (const TPair<int, int>* CurrentPair = SegmentIndexToSegmentAndHoleIndices.Find(CurrentVertexIndex))
472   Записывает в CurrentSegmentIndex значение CurrentPair->Key
473   Записывает в CurrentHoleIndex значение CurrentPair->Value
475 Иначе
478   Записывает в OutEntryKey значение PCGInvalidEntryKey
479   Завершает вызов без значения
483 Вызывает check(VertexEntryKeys.IsValidIndex(CurrentVertexIndex))
484 Объявляет — PCGMetadataEntryKey CurrentVertexEntryKey = VertexEntryKeys[CurrentVertexIndex];
487 Если (InterpolationRatio <= PCGPolygon2DData::Constants::KeyEpsilon)
489   Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey, CurrentVertexEntryKey, MetadataDomain)
490   Завершает вызов без значения
493 Если (const int* TentativeNextVertex = SegmentAndHoleIndicesToSegmentIndex.Find(TPair<int, int>(CurrentSegmentIndex + 1, CurrentHoleIndex)))
495   Записывает в NextVertexIndex значение *TentativeNextVertex
497 Иначе
497   Если (const int* TentativeFirstVertex = SegmentAndHoleIndicesToSegmentIndex.Find(TPair<int, int>(0, CurrentHoleIndex)))
499     Записывает в NextVertexIndex значение *TentativeFirstVertex
501   Иначе
504     Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey, CurrentVertexEntryKey, MetadataDomain)
505     Завершает вызов без значения
509 Вызывает check(VertexEntryKeys.IsValidIndex(NextVertexIndex))
510 Объявляет — PCGMetadataEntryKey NextVertexEntryKey = VertexEntryKeys[NextVertexIndex];
513 Если (InterpolationRatio >= 1.0f - PCGPolygon2DData::Constants::KeyEpsilon || CurrentVertexEntryKey == PCGInvalidEntryKey)
515   Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey, NextVertexEntryKey, MetadataDomain)
516   Завершает вызов без значения
520 Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey, CurrentVertexEntryKey, MetadataDomain)
522 Если (CurrentVertexEntryKey != PCGInvalidEntryKey && NextVertexEntryKey != PCGInvalidEntryKey)
524   Объявляет — TStaticArray<TPair<PCGMetadataEntryKey, float>, 2> Coefficients;
525   Записывает в Coefficients[0] значение { CurrentVertexEntryKey, 1.0f - InterpolationRatio }
526   Записывает в Coefficients[1] значение { NextVertexEntryKey, InterpolationRatio }
527   Вызывает OutMetadataDomain->ComputeWeightedAttribute(OutEntryKey, Coefficients, MetadataDomain)
```

<a id="sym-564531"></a>

## UPCGPolygon2DData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 531 · function

```
UPCGSpatialData * UPCGPolygon2DData::CopyInternal(FPCGContext * Context) const
```

AST · строки 531–541

```
533 Объявляет — UPCGPolygon2DData* NewPolygonData = FPCGContext::NewObject_AnyThread<UPCGPolygon2DData>(Context);
534 Записывает в NewPolygonData->Polygon значение Polygon
535 Записывает в NewPolygonData->VertexEntryKeys значение VertexEntryKeys
536 Записывает в NewPolygonData->Transform значение Transform
537 Записывает в NewPolygonData->SegmentIndexToSegmentAndHoleIndices значение SegmentIndexToSegmentAndHoleIndices
538 Записывает в NewPolygonData->SegmentAndHoleIndicesToSegmentIndex значение SegmentAndHoleIndicesToSegmentIndex
539 Записывает в NewPolygonData->SegmentCount значение SegmentCount
540 Возвращает NewPolygonData
```

<a id="sym-564532"></a>

## UPCGPolygon2DData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 543 · function

```
FBox UPCGPolygon2DData::GetBounds() const
```

AST · строки 543–550

```
545 Объявляет — const UE::Geometry::TAxisAlignedBox2<double> Bounds2D = Polygon.Bounds();
547 Объявляет — constexpr double FixedHalfHeight = 50.0;
548 Объявляет — const FBox Bounds(FVector(Bounds2D.Min, -FixedHalfHeight), FVector(Bounds2D.Max, +FixedHalfHeight));
549 Возвращает Bounds.TransformBy(Transform)
```

<a id="sym-564533"></a>

## UPCGPolygon2DData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 552 · function

```
const UPCGPointData * UPCGPolygon2DData::CreatePointData(FPCGContext * Context) const
```

AST · строки 552–555

```
554 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564534"></a>

## UPCGPolygon2DData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 557 · function

```
const UPCGPointArrayData * UPCGPolygon2DData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 557–560

```
559 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564535"></a>

## UPCGPolygon2DData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 562 · function

```
const UPCGBasePointData * UPCGPolygon2DData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 562–614

```
564 Объявляет — UPCGBasePointData* PointData = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
566 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
567 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
569 Вызывает PointData->InitializeFromDataWithParams(InitializeFromDataParams)
572 Объявляет — FName HoleIndexAttributeName = FName(StaticEnum<EPCGPolygon2DProperties>()->GetNameStringByValue(static_cast<int64>(EPCGPolygon2DProperties::HoleIndex)));
573 Вызывает PointData->Metadata->FindOrCreateAttribute<int>(HoleIndexAttributeName, -1, /*bAllowsInterpolation=*/false)
576 Объявляет — const EPCGPointNativeProperties PropertiesToAllocate = EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::MetadataEntry;
578 Объявляет — const int NumPoints = GetNumVertices();
579 Вызывает PointData->SetNumPoints(NumPoints)
580 Вызывает PointData->AllocateProperties(PropertiesToAllocate)
582 Объявляет — const bool bHasVertexMetadata = !VertexEntryKeys.IsEmpty();
583 Вызывает check(VertexEntryKeys.IsEmpty() || VertexEntryKeys.Num() == NumPoints)
585 Объявляет — FPCGPointValueRanges OutRanges(PointData, /*bAllocate=*/false);
587 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
589   Записывает в OutRanges.TransformRange[PointIndex] значение GetTransformAtDistance(PointIndex, 0.0, /*bWorldSpace=*/true)
591   Если (bHasVertexMetadata)
593     Записывает в OutRanges.MetadataEntryRange[PointIndex] значение VertexEntryKeys[PointIndex]
596   Вызывает PointData->Metadata->InitializeOnSet(OutRanges.MetadataEntryRange[PointIndex])
600 Если (ensure(!SegmentIndexToSegmentAndHoleIndices.IsEmpty()))
602   Объявляет — TArray<int> HoleIndices;
603   Вызывает HoleIndices.Reserve(SegmentIndexToSegmentAndHoleIndices.Num())
604   Цикл — for (int VertexIndex = 0; VertexIndex < NumPoints; ++VertexIndex)
606     Вызывает HoleIndices.Add(SegmentIndexToSegmentAndHoleIndices[VertexIndex].Value)
609   Объявляет — FPCGAttributePropertyOutputSelector HoleIndexSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyOutputSelector>(HoleIndexAttributeName);
610   Вызывает PCGAttributeAccessorHelpers::WriteAllValues<int>(PointData, HoleIndexSelector, HoleIndices, /*SourceSelector=*/nullptr, Context)
613 Возвращает PointData
```

<a id="sym-564536"></a>

## UPCGPolygon2DData::GetNumSegments

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 616 · function

```
int UPCGPolygon2DData::GetNumSegments() const
```

AST · строки 616–619

```
618 Возвращает SegmentCount
```

<a id="sym-564537"></a>

## UPCGPolygon2DData::GetSegmentLength

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 621 · function

```
double UPCGPolygon2DData::GetSegmentLength(int SegmentIndex) const
```

AST · строки 621–631

```
623 Если (SegmentIndex < 0 || SegmentIndex >= SegmentCount)
625   Возвращает 0.0
629 Объявляет — const TPair<int, int> SegmentMapping = SegmentIndexToSegmentAndHoleIndices[SegmentIndex];
630 Возвращает Polygon.Segment(SegmentMapping.Key, SegmentMapping.Value).Length()
```

<a id="sym-564538"></a>

## UPCGPolygon2DData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 633 · function

```
FVector UPCGPolygon2DData::GetLocationAtAlpha(float Alpha) const
```

AST · строки 633–636

```
635 Возвращает GetTransformAtAlpha(Alpha).GetLocation()
```

<a id="sym-564539"></a>

## UPCGPolygon2DData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 638 · function

```
FTransform UPCGPolygon2DData::GetTransformAtAlpha(float InAlpha) const
```

AST · строки 638–666

```
640 Если (SegmentCount == 0)
642   Возвращает FTransform::Identity
645 Объявляет — const double Alpha = FMath::Clamp(InAlpha, 0.0, 1.0 - UE_SMALL_NUMBER);
648 Объявляет — const double SegmentKey = Alpha * SegmentCount;
649 Объявляет — const int SegmentIndex = FMath::FloorToInt(SegmentKey);
650 Объявляет — const double Ratio = FMath::Frac(SegmentKey);
651 Объявляет — const TPair<int, int> SegmentMapping = SegmentIndexToSegmentAndHoleIndices[SegmentIndex];
653 Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentMapping.Key, SegmentMapping.Value);
654 Объявляет — const FVector2D PointOnSegment = Segment.PointBetween(Ratio);
656 Объявляет — FTransform OutTransform;
657 Вызывает OutTransform.SetLocation(FVector(PointOnSegment, 0.0))
660 Объявляет — const FQuat Rotation = Segment.Direction.IsNearlyZero() ? FQuat::Identity : FRotationMatrix::MakeFromXZ(FVector(Segment.Direction, 0.0), FVector::UpVector).ToQuat();
661 Вызывает OutTransform.SetRotation(Rotation)
663 Вызывает OutTransform.SetScale3D(FVector::OneVector)
665 Возвращает OutTransform * Transform
```

<a id="sym-564540"></a>

## UPCGPolygon2DData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 668 · function

```
FTransform UPCGPolygon2DData::GetTransformAtDistance(int SegmentIndex,double Distance,bool bWorldSpace,FBox * OutBounds) const
```

AST · строки 668–702

```
670 Если (OutBounds)
672   Записывает в *OutBounds значение FBox::BuildAABB(FVector::ZeroVector, FVector::OneVector)
675 Объявляет — FTransform OutTransform;
677 Если (SegmentIndex < 0 || SegmentIndex >= SegmentCount)
679   Возвращает FTransform::Identity
682 Объявляет — const TPair<int, int> SegmentMapping = SegmentIndexToSegmentAndHoleIndices[SegmentIndex];
683 Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentMapping.Key, SegmentMapping.Value);
686 Объявляет — const FVector2D PointOnSegment = Segment.PointAt(Distance - Segment.Extent);
688 Вызывает OutTransform.SetLocation(FVector(PointOnSegment, 0.0))
691 Объявляет — const FQuat Rotation = Segment.Direction.IsNearlyZero() ? FQuat::Identity : FRotationMatrix::MakeFromXZ(FVector(Segment.Direction, 0.0), FVector::UpVector).ToQuat();
692 Вызывает OutTransform.SetRotation(Rotation)
694 Вызывает OutTransform.SetScale3D(FVector::OneVector)
696 Если (bWorldSpace)
698   Записывает в OutTransform значение OutTransform * Transform
701 Возвращает OutTransform
```

<a id="sym-564541"></a>

## UPCGPolygon2DData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 704 · function

```
float UPCGPolygon2DData::GetInputKeyAtDistance(int SegmentIndex,double Distance) const
```

AST · строки 704–721

```
706 Если (SegmentIndex < 0)
708   Возвращает 0
710 Иначе
710   Если (SegmentIndex >= SegmentCount)
712     Возвращает SegmentCount
714   Иначе
716     Объявляет — const TPair<int, int> SegmentMapping = SegmentIndexToSegmentAndHoleIndices[SegmentIndex];
717     Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentMapping.Key, SegmentMapping.Value);
719     Возвращает SegmentIndex + (Distance / Segment.Length())
```

<a id="sym-564542"></a>

## UPCGPolygon2DData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 723 · function

```
double UPCGPolygon2DData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

AST · строки 723–738

```
725 Записывает в SegmentIndex значение FMath::Clamp(SegmentIndex, 0, SegmentCount)
727 Объявляет — double Distance = 0;
728 Объявляет — int CurrentSegmentIndex = 0;
729 Цикл с условием — while (CurrentSegmentIndex < SegmentIndex && CurrentSegmentIndex < SegmentCount)
731   Объявляет — TPair<int, int> SegmentMapping = SegmentIndexToSegmentAndHoleIndices[CurrentSegmentIndex];
732   Объявляет — UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentMapping.Key, SegmentMapping.Value);
733   Обновляет Distance операцией += с Segment.Length()
734   Операция — ++CurrentSegmentIndex
737 Возвращает Distance
```

<a id="sym-564543"></a>

## UPCGPolygon2DData::SetPolygon

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 740 · function

```
void UPCGPolygon2DData::SetPolygon(const UE::Geometry::FGeneralPolygon2d & InPolygon,TConstArrayView<PCGMetadataEntryKey> * InOptionalEntryKeys)
```

AST · строки 740–749

```
742 Записывает в Polygon значение InPolygon
743 Вызывает UpdateMappings()
745 Если (InOptionalEntryKeys && InOptionalEntryKeys->Num() == SegmentIndexToSegmentAndHoleIndices.Num())
747   Записывает в VertexEntryKeys значение *InOptionalEntryKeys
```

<a id="sym-564544"></a>

## UPCGPolygon2DData::SetPolygon

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 751 · function

```
void UPCGPolygon2DData::SetPolygon(UE::Geometry::FGeneralPolygon2d && InPolygon,TConstArrayView<PCGMetadataEntryKey> * InOptionalEntryKeys)
```

AST · строки 751–760

```
753 Записывает в Polygon значение MoveTemp(InPolygon)
754 Вызывает UpdateMappings()
756 Если (InOptionalEntryKeys && InOptionalEntryKeys->Num() == SegmentIndexToSegmentAndHoleIndices.Num())
758   Записывает в VertexEntryKeys значение *InOptionalEntryKeys
```

<a id="sym-564545"></a>

## UPCGPolygon2DData::SetTransform

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 762 · function

```
void UPCGPolygon2DData::SetTransform(const FTransform & InTransform,bool bCheckWinding)
```

AST · строки 762–777

```
764 Объявляет — bool bNeedsToReversePolygon = false;
766 Если (bCheckWinding)
768   Записывает в bNeedsToReversePolygon значение (FMath::Sign(InTransform.GetRotation().GetUpVector() | Transform.GetRotation().GetUpVector()) < 0)
771 Записывает в Transform значение InTransform
773 Если (bNeedsToReversePolygon)
775   Вызывает PCGPolygon2DData::ReversePolygon(Polygon, VertexEntryKeys)
```

<a id="sym-564546"></a>

## UPCGPolygon2DData::UpdateMappings

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 779 · function

```
void UPCGPolygon2DData::UpdateMappings()
```

AST · строки 779–804

```
781 Вызывает SegmentIndexToSegmentAndHoleIndices.Reset()
782 Вызывает SegmentAndHoleIndicesToSegmentIndex.Reset()
783 Записывает в SegmentCount значение 0
785 Объявляет — const UE::Geometry::FPolygon2d& Outer = Polygon.GetOuter();
786 Цикл — for (int VertexIndex = 0; VertexIndex < Outer.VertexCount(); ++VertexIndex)
788   Вызывает SegmentIndexToSegmentAndHoleIndices.Add(SegmentCount, TPair<int, int>(VertexIndex, -1))
789   Вызывает SegmentAndHoleIndicesToSegmentIndex.Add(TPair<int, int>(VertexIndex, -1), SegmentCount)
790   Операция — ++SegmentCount
793 Объявляет — const TArray<UE::Geometry::FPolygon2d>& Holes = Polygon.GetHoles();
794 Цикл — for (int HoleIndex = 0; HoleIndex < Holes.Num(); ++HoleIndex)
796   Объявляет — const UE::Geometry::FPolygon2d& Hole = Holes[HoleIndex];
797   Цикл — for (int VertexIndex = 0; VertexIndex < Hole.VertexCount(); ++VertexIndex)
799     Вызывает SegmentIndexToSegmentAndHoleIndices.Add(SegmentCount, TPair<int, int>(VertexIndex, HoleIndex))
800     Вызывает SegmentAndHoleIndicesToSegmentIndex.Add(TPair<int, int>(VertexIndex, HoleIndex), SegmentCount)
801     Операция — ++SegmentCount
```

<a id="sym-564547"></a>

## UPCGPolygon2DData::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 806 · function

```
void UPCGPolygon2DData::AllocateMetadataEntries()
```

AST · строки 806–823

```
808 Объявляет — const int32 NumVertices = GetNumVertices();
810 Если (VertexEntryKeys.Num() != NumVertices)
812   Вызывает VertexEntryKeys.Empty(NumVertices)
815 Если (VertexEntryKeys.IsEmpty())
817   Вызывает VertexEntryKeys.Reserve(NumVertices)
818   Цикл — for (int32 i = 0; i < NumVertices; ++i)
820     Вызывает VertexEntryKeys.Add(PCGInvalidEntryKey)
```

<a id="sym-564548"></a>

## UPCGPolygon2DData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 825 · function

```
TUniquePtr<IPCGAttributeAccessor> UPCGPolygon2DData::CreateStaticAccessor(const UPCGPolygon2DData * Data,const FPCGAttributePropertySelector & InSelector,bool bQuiet,bool bConst)
```

AST · строки 825–855

```
827 Объявляет — const FName DomainName = InSelector.GetDomainName();
828 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property && (DomainName.IsNone() || DomainName == PCGPolygon2DData::VertexDomainName))
830   Объявляет — const FName PropertyName = InSelector.GetName();
832   Если (const int64 EnumValue = StaticEnum<EPCGPolygon2DProperties>()->GetValueByName(PropertyName); EnumValue != INDEX_NONE)
834     Объявляет — const EPCGPolygon2DProperties NativeProperty = static_cast<EPCGPolygon2DProperties>(EnumValue);
835     Возвращает PCGPolygon2DData::CreatePropertyAccessor(NativeProperty, bQuiet, bConst)
838   Если (!bQuiet)
840     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FailCreateAccessor", "Property {0} is not valid for a polygon vertex."), FText::FromName(PropertyName)))
843 Иначе
843   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property && DomainName == PCGDataConstants::DataDomainName)
845     Объявляет — const FName PropertyName = InSelector.GetName();
847     Если (const int64 EnumValue = StaticEnum<EPCGPolygon2DDataProperties>()->GetValueByName(PropertyName); EnumValue != INDEX_NONE)
849       Объявляет — const EPCGPolygon2DDataProperties NativeDataProperty = static_cast<EPCGPolygon2DDataProperties>(EnumValue);
850       Возвращает PCGPolygon2DData::CreateDataPropertyAccessor(NativeDataProperty, bQuiet, bConst)
854 Возвращает {}
```

<a id="sym-564549"></a>

## UPCGPolygon2DData::CreateAccessorKeys

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 857 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGPolygon2DData::CreateAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 857–881

```
859 Объявляет — const EPCGAttributePropertySelection Selection = InSelector.GetSelection();
860 Объявляет — const FPCGMetadataDomainID DomainID = GetMetadataDomainIDFromSelector(InSelector);
863 Если (DomainID == PCGMetadataDomainID::Data && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
865   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DData>(this, /*bInGlobalData=*/true)
869 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
871   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DData>(this, /*bInGlobalData=*/false)
875 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && Selection == EPCGAttributePropertySelection::Attribute)
877   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DDataEntries>(this)
880 Возвращает nullptr
```

<a id="sym-564550"></a>

## UPCGPolygon2DData::CreateConstAccessorKeys

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 883 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGPolygon2DData::CreateConstAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet) const
```

AST · строки 883–907

```
885 Объявляет — const EPCGAttributePropertySelection Selection = InSelector.GetSelection();
886 Объявляет — const FPCGMetadataDomainID DomainID = GetMetadataDomainIDFromSelector(InSelector);
889 Если (DomainID == PCGMetadataDomainID::Data && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
891   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DData>(this, /*bInGlobalData=*/true)
895 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
897   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DData>(this, /*bInGlobalData=*/false)
901 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && Selection == EPCGAttributePropertySelection::Attribute)
903   Возвращает MakeUnique<FPCGAttributeAccessorKeysPolygon2DDataEntries>(this)
906 Возвращает nullptr
```

<a id="sym-564551"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 909 · function

```
FPCGAttributeAccessorMethods UPCGPolygon2DData::GetPolygon2DAccessorMethods()
```

AST · строки 909–951

```
911 Объявляет — auto CreateAccessorFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessor> { return CreateStaticAccessor(CastChecked<UPCGPolygon2DData>(InData), InSelector, bQuiet, /*bConst=*/false); };
916 Объявляет — auto CreateConstAccessorFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessor> { return CreateStaticAccessor(CastChecked<UPCGPolygon2DData>(InData), InSelector, bQuiet, /*bConst=*/true); };
921 Объявляет — auto CreateAccessorKeysFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessorKeys> { return CastChecked<UPCGPolygon2DData>(InData)->CreateAccessorKeys(InSelector, bQuiet); };
926 Объявляет — auto CreateConstAccessorKeysFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessorKeys> { return CastChecked<UPCGPolygon2DData>(InData)->CreateConstAccessorKeys(InSelector, bQuiet); };
931 Объявляет — FPCGAttributeAccessorMethods Methods { .CreateAccessorFunc = CreateAccessorFunc, .CreateConstAccessorFunc = CreateConstAccessorFunc, .CreateAccessorKeysFunc = CreateAccessorKeysFunc, .CreateConstAccessorKeysFunc = CreateConstAccessorKeysFunc };
939 Ветка препроцессора — #if WITH_EDITOR
940   Объявляет — TArray<FText, TInlineAllocator<2>> Menus = { LOCTEXT("Polygon2VerticesSelectorMenuEntry", "Polygon 2d") };
941   Объявляет — FText& SubMenu = Menus.Emplace_GetRef();
943   Записывает в SubMenu значение LOCTEXT("PolygonVerticesSelectorMenuEntryPoints", "Vertices")
944   Вызывает Methods.FillSelectorMenuEntryFromEnum<EPCGPolygon2DProperties>(Menus)
946   Записывает в SubMenu значение LOCTEXT("PolygonSelectorMenuEntryGlobal", "Global")
947   Вызывает Methods.FillSelectorMenuEntryFromEnum<EPCGPolygon2DDataProperties>(Menus)
950 Возвращает Methods
```

<a id="sym-564552"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0102

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 912 · function

```
TUniquePtr<IPCGAttributeAccessor> UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0102(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 912–914

```
911 Захват лямбды — []
913 Возвращает CreateStaticAccessor(CastChecked<UPCGPolygon2DData>(InData), InSelector, bQuiet, /*bConst=*/false)
```

<a id="sym-564553"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0202

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 917 · function

```
TUniquePtr<const IPCGAttributeAccessor> UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0202(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 917–919

```
916 Захват лямбды — []
918 Возвращает CreateStaticAccessor(CastChecked<UPCGPolygon2DData>(InData), InSelector, bQuiet, /*bConst=*/true)
```

<a id="sym-564554"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0302

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 922 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0302(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 922–924

```
921 Захват лямбды — []
923 Возвращает CastChecked<UPCGPolygon2DData>(InData)->CreateAccessorKeys(InSelector, bQuiet)
```

<a id="sym-564555"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0402

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DData.cpp, строка 927 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGPolygon2DData::GetPolygon2DAccessorMethods::__anon6502dd7e0402(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — []
928 Возвращает CastChecked<UPCGPolygon2DData>(InData)->CreateConstAccessorKeys(InSelector, bQuiet)
```

<a id="sym-564556"></a>

## UPCGPolygon2DInteriorSurfaceData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 14 · function

```
void UPCGPolygon2DInteriorSurfaceData::Initialize(FPCGContext * Context,const UPCGPolygon2DData * InPolygonData)
```

AST · строки 14–18

```
16 Вызывает check(InPolygonData)
17 Записывает в Polygon значение InPolygonData
```

<a id="sym-564557"></a>

## UPCGPolygon2DInteriorSurfaceData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 20 · function

```
void UPCGPolygon2DInteriorSurfaceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 20–37

```
22 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
24 Если (Metadata)
26   Вызывает Metadata->AddToCrc(Ar, bFullDataCrc)
29 Объявляет — FString ClassName = StaticClass()->GetPathName();
30 Операция — Ar << ClassName
33 Если (Polygon)
35   Вызывает Polygon->AddToCrc(Ar, bFullDataCrc)
```

<a id="sym-564558"></a>

## UPCGPolygon2DInteriorSurfaceData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 39 · function

```
FBox UPCGPolygon2DInteriorSurfaceData::GetBounds() const
```

AST · строки 39–43

```
41 Вызывает check(Polygon)
42 Возвращает Polygon->GetBounds()
```

<a id="sym-564559"></a>

## UPCGPolygon2DInteriorSurfaceData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 45 · function

```
bool UPCGPolygon2DInteriorSurfaceData::SamplePoint(const FTransform & InTransform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 45–49

```
47 Вызывает check(Polygon)
48 Возвращает Polygon->SamplePoint(InTransform, Bounds, OutPoint, OutMetadata)
```

<a id="sym-564560"></a>

## UPCGPolygon2DInteriorSurfaceData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 51 · function

```
bool UPCGPolygon2DInteriorSurfaceData::ProjectPoint(const FTransform & InTransform,const FBox & Bounds,const FPCGProjectionParams & Params,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 51–55

```
53 Вызывает check(Polygon)
54 Возвращает Polygon->ProjectPoint(InTransform, Bounds, Params, OutPoint, OutMetadata)
```

<a id="sym-564561"></a>

## UPCGPolygon2DInteriorSurfaceData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 57 · function

```
UPCGSpatialData * UPCGPolygon2DInteriorSurfaceData::CopyInternal(FPCGContext * Context) const
```

AST · строки 57–65

```
59 Объявляет — UPCGPolygon2DInteriorSurfaceData* NewData = FPCGContext::NewObject_AnyThread<UPCGPolygon2DInteriorSurfaceData>(Context);
61 Вызывает CopyBaseSurfaceData(NewData)
62 Записывает в NewData->Polygon значение Polygon
64 Возвращает NewData
```

<a id="sym-564562"></a>

## UPCGPolygon2DInteriorSurfaceData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 67 · function

```
const UPCGPointData * UPCGPolygon2DInteriorSurfaceData::CreatePointData(FPCGContext * Context) const
```

AST · строки 67–70

```
69 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()))
```

<a id="sym-564563"></a>

## UPCGPolygon2DInteriorSurfaceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 72 · function

```
const UPCGPointArrayData * UPCGPolygon2DInteriorSurfaceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 72–75

```
74 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()))
```

<a id="sym-564564"></a>

## UPCGPolygon2DInteriorSurfaceData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPolygon2DInteriorData.cpp, строка 77 · function

```
const UPCGBasePointData * UPCGPolygon2DInteriorSurfaceData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 77–86

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPolygon2DInteriorSurfaceData::CreatePointData)
82 Объявляет — const PCGSurfaceSampler::FSurfaceSamplerParams SamplerParams;
83 Объявляет — UPCGBasePointData* Data = PCGSurfaceSampler::SampleSurface(Context, SamplerParams, this, /*InBoundingShape=*/nullptr, GetBounds(), PointDataClass);
85 Возвращает Data
```

<a id="sym-564565"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 14 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoPrimitive,UPCGPrimitiveData)
```

Границы Ctags · строки 14–22

```
18 Вызывает check(InPrimitive)
19 Записывает в Primitive значение InPrimitive
20 Записывает в CachedBounds значение Primitive->Bounds.GetBox()
```

<a id="sym-564566"></a>

## UPCGPrimitiveData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 24 · function

```
void UPCGPrimitiveData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 24–30

```
26 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
29 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564567"></a>

## UPCGPrimitiveData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 32 · function

```
bool UPCGPrimitiveData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 32–52

```
36 Объявляет — FCollisionShape CollisionShape;
37 Вызывает CollisionShape.SetBox(FVector3f(InBounds.GetExtent() * InTransform.GetScale3D()))
39 Объявляет — const FVector BoxCenter = InTransform.TransformPosition(InBounds.GetCenter());
41 Если (ensure(IsValid(Primitive.Get())) && Primitive->OverlapComponent(BoxCenter, InTransform.GetRotation(), CollisionShape))
43   Записывает в OutPoint.Transform значение InTransform
44   Вызывает OutPoint.SetLocalBounds(InBounds)
45   Записывает в OutPoint.Density значение 1.0f
46   Возвращает true
48 Иначе
50   Возвращает false
```

<a id="sym-564568"></a>

## UPCGPrimitiveData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 54 · function

```
const UPCGPointData * UPCGPrimitiveData::CreatePointData(FPCGContext * Context) const
```

AST · строки 54–59

```
56 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPrimitiveData::CreatePointData)
58 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564569"></a>

## UPCGPrimitiveData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 61 · function

```
const UPCGPointArrayData * UPCGPrimitiveData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 61–66

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPrimitiveData::CreatePointArrayData)
65 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564570"></a>

## UPCGPrimitiveData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 68 · function

```
const UPCGBasePointData * UPCGPrimitiveData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 68–82

```
70 Объявляет — PCGVolumeSampler::FVolumeSamplerParams SamplerParams;
71 Записывает в SamplerParams.VoxelSize значение VoxelSize
72 Записывает в SamplerParams.Bounds значение GetBounds()
74 Объявляет — const UPCGBasePointData* Data = PCGVolumeSampler::SampleVolume(Context, PointDataClass, SamplerParams, this);
76 Если (Data && ensure(Primitive.Get()))
78   Вызывает UE_LOGF(LogPCG, Verbose, "Primitive %ls extracted %d points", *Primitive->GetFName().ToString(), Data->GetNumPoints())
81 Возвращает Data
```

<a id="sym-564571"></a>

## UPCGPrimitiveData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGPrimitiveData.cpp, строка 84 · function

```
UPCGSpatialData * UPCGPrimitiveData::CopyInternal(FPCGContext * Context) const
```

AST · строки 84–94

```
86 Объявляет — UPCGPrimitiveData* NewPrimitiveData = FPCGContext::NewObject_AnyThread<UPCGPrimitiveData>(Context);
88 Записывает в NewPrimitiveData->VoxelSize значение VoxelSize
89 Записывает в NewPrimitiveData->Primitive значение Primitive
90 Записывает в NewPrimitiveData->CachedBounds значение CachedBounds
91 Записывает в NewPrimitiveData->CachedStrictBounds значение CachedStrictBounds
93 Возвращает NewPrimitiveData
```

<a id="sym-564572"></a>

## PCGProjectionPrivate::ApplyProjectionColorBlend

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 21 · function

```
FVector4 PCGProjectionPrivate::ApplyProjectionColorBlend(const FVector4 & SourceColor,const FVector4 & TargetColor,const EPCGProjectionColorBlendMode BlendMode)
```

AST · строки 21–48

```
23 Объявляет — auto ClampVector = [](FVector4 Vector) -> FVector4 { Vector[0] = FMath::Clamp(Vector[0], 0.0, 1.0); Vector[1] = FMath::Clamp(Vector[1], 0.0, 1.0); Vector[2] = FMath::Clamp(Vector[2], 0.0, 1.0); Vector[3] = FMath::Clamp(Vector[3], 0.0, 1.0); return Vector; };
32 Выбор ветви — switch (BlendMode)
34   Ветка EPCGProjectionColorBlendMode::SourceValue
35     Возвращает SourceColor
36   Ветка EPCGProjectionColorBlendMode::TargetValue
37     Возвращает TargetColor
38   Ветка EPCGProjectionColorBlendMode::Add
39     Возвращает ClampVector(SourceColor + TargetColor)
40   Ветка EPCGProjectionColorBlendMode::Subtract
41     Возвращает ClampVector(SourceColor - TargetColor)
42   Ветка EPCGProjectionColorBlendMode::Multiply
43     Возвращает SourceColor * TargetColor
44   Ветка default
45     Вызывает checkNoEntry()
46     Возвращает FVector4::Zero()
```

<a id="sym-564573"></a>

## PCGProjectionPrivate::ApplyProjectionColorBlend::__anon6eff5c1d0102

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 24 · function

```
FVector4 PCGProjectionPrivate::ApplyProjectionColorBlend::__anon6eff5c1d0102(FVector4 Vector)
```

Лямбда AST · строки 24–30

```
23 Захват лямбды — []
25 Записывает в Vector[0] значение FMath::Clamp(Vector[0], 0.0, 1.0)
26 Записывает в Vector[1] значение FMath::Clamp(Vector[1], 0.0, 1.0)
27 Записывает в Vector[2] значение FMath::Clamp(Vector[2], 0.0, 1.0)
28 Записывает в Vector[3] значение FMath::Clamp(Vector[3], 0.0, 1.0)
29 Возвращает Vector
```

<a id="sym-564574"></a>

## UPCGProjectionData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 51 · function

```
void UPCGProjectionData::Initialize(const UPCGSpatialData * InSource,const UPCGSpatialData * InTarget,const FPCGProjectionParams & InProjectionParams)
```

AST · строки 51–65

```
53 Вызывает check(InSource && InTarget)
56 Вызывает check(InSource->GetDimension() <= InTarget->GetDimension())
57 Записывает в Source значение InSource
58 Записывает в Target значение InTarget
59 Записывает в TargetActor значение InSource->TargetActor
61 Записывает в ProjectionParams значение InProjectionParams
63 Записывает в CachedBounds значение ProjectBounds(Source->GetBounds())
64 Записывает в CachedStrictBounds значение ProjectBounds(Source->GetStrictBounds())
```

<a id="sym-564575"></a>

## UPCGProjectionData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 67 · function

```
void UPCGProjectionData::PostLoad()
```

AST · строки 67–72

```
69 Вызывает Super::PostLoad()
71 Вызывает ProjectionParams.ApplyDeprecation()
```

<a id="sym-564576"></a>

## UPCGProjectionData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 74 · function

```
FPCGCrc UPCGProjectionData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 74–89

```
76 Объявляет — FArchiveCrc32 Ar;
78 Вызывает AddToCrc(Ar, bFullDataCrc)
81 Вызывает check(Source && Target)
82 Объявляет — uint32 CrcSource = Source->GetOrComputeCrc(bFullDataCrc).GetValue();
83 Объявляет — uint32 CrcTarget = Target->GetOrComputeCrc(bFullDataCrc).GetValue();
85 Операция — Ar << CrcSource
86 Операция — Ar << CrcTarget
88 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564577"></a>

## UPCGProjectionData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 91 · function

```
void UPCGProjectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 91–102

```
93 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
98 Объявляет — FString ClassName = StaticClass()->GetPathName();
99 Операция — Ar << ClassName
101 Операция — Ar << ProjectionParams
```

<a id="sym-564578"></a>

## UPCGProjectionData::GetDimension

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 104 · function

```
int UPCGProjectionData::GetDimension() const
```

AST · строки 104–108

```
106 Вызывает check(Source && Target)
107 Возвращает FMath::Min(Source->GetDimension(), Target->GetDimension())
```

<a id="sym-564579"></a>

## UPCGProjectionData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 110 · function

```
FBox UPCGProjectionData::GetBounds() const
```

AST · строки 110–114

```
112 Вызывает check(Source && Target)
113 Возвращает CachedBounds
```

<a id="sym-564580"></a>

## UPCGProjectionData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 116 · function

```
FBox UPCGProjectionData::GetStrictBounds() const
```

AST · строки 116–120

```
118 Вызывает check(Source && Target)
119 Возвращает CachedStrictBounds
```

<a id="sym-564581"></a>

## UPCGProjectionData::GetNormal

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 122 · function

```
FVector UPCGProjectionData::GetNormal() const
```

AST · строки 122–133

```
124 Вызывает check(Source && Target)
125 Если (Source->GetDimension() > Target->GetDimension())
127   Возвращает Source->GetNormal()
129 Иначе
131   Возвращает Target->GetNormal()
```

<a id="sym-564582"></a>

## UPCGProjectionData::ProjectBounds

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 135 · function

```
FBox UPCGProjectionData::ProjectBounds(const FBox & InBounds) const
```

AST · строки 135–166

```
137 Объявляет — FBox Bounds(EForceInit::ForceInit);
139 Объявляет — const FBox PointAABB = FBox::BuildAABB(FVector::ZeroVector, FVector::ZeroVector);
141 Цикл — for (int Corner = 0; Corner < 8; ++Corner)
143   Объявляет — const FVector CornerPoint = FVector( (Corner / 4) ? InBounds.Max.X : InBounds.Min.X, ((Corner / 2) % 2) ? InBounds.Max.Y : InBounds.Min.Y, (Corner % 2) ? InBounds.Max.Z : InBounds.Min.Z);
148   Объявляет — FPCGPoint ProjectedPoint;
149   Если (Target->ProjectPoint(FTransform(CornerPoint), PointAABB, ProjectionParams, ProjectedPoint, nullptr))
151     Обновляет Bounds операцией += с ProjectedPoint.Transform.GetLocation()
153   Иначе
155     Обновляет Bounds операцией += с CornerPoint
160 Объявляет — const FVector::FReal HalfHeight = 0.5 * (InBounds.Max.Z - InBounds.Min.Z);
161 Объявляет — FVector BoundsCenter = InBounds.GetCenter();
162 Обновляет Bounds операцией += с BoundsCenter + Target->GetNormal() * HalfHeight
163 Обновляет Bounds операцией += с BoundsCenter - Target->GetNormal() * HalfHeight
165 Возвращает Bounds
```

<a id="sym-564583"></a>

## UPCGProjectionData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 168 · function

```
bool UPCGProjectionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 168–206

```
175 Если (RequiresCollapseToSample())
179   Возвращает ToBasePointData(nullptr)->SamplePoint(InTransform, InBounds, OutPoint, OutMetadata)
182 Объявляет — FPCGPoint PointFromSource;
183 Если (!Source->SamplePoint(InTransform, InBounds, PointFromSource, OutMetadata))
185   Возвращает false
189 Объявляет — FPCGPoint PointFromTarget;
190 Если (!Target->SamplePoint(PointFromSource.Transform, PointFromSource.GetLocalBounds(), PointFromTarget, OutMetadata))
192   Возвращает false
196 Записывает в OutPoint значение PointFromSource
198 Вызывает ApplyProjectionResult(PointFromTarget, OutPoint)
200 Если (OutMetadata && PointFromTarget.MetadataEntry != PCGInvalidEntryKey)
202   Вызывает OutMetadata->MergePointAttributesSubset(PointFromSource, OutMetadata, Source->Metadata, PointFromTarget, OutMetadata, Target->Metadata, OutPoint, ProjectionParams.AttributeMergeOperation)
205 Возвращает true
```

<a id="sym-564584"></a>

## UPCGProjectionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 208 · function

```
bool UPCGProjectionData::HasNonTrivialTransform() const
```

Возвращает результат Target->HasNonTrivialTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Target->HasNonTrivialTransform()
```

<a id="sym-564585"></a>

## UPCGProjectionData::RequiresCollapseToSample

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 213 · function

```
bool UPCGProjectionData::RequiresCollapseToSample() const
```

AST · строки 213–253

```
238 Объявляет — bool bRequiresCollapse = ProjectionParams.bProjectPositions;
241 Если (Cast<UPCGSplineData>(Source) != nullptr && Target->GetDimension() == 2)
243   Записывает в bRequiresCollapse значение false
247 Если (Cast<UPCGLandscapeSplineData>(Source) != nullptr && Target->GetDimension() == 2)
249   Записывает в bRequiresCollapse значение false
252 Возвращает bRequiresCollapse
```

<a id="sym-564586"></a>

## UPCGProjectionData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 255 · function

```
const UPCGPointData * UPCGProjectionData::CreatePointData(FPCGContext * Context) const
```

AST · строки 255–260

```
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGProjectionData::CreatePointData)
259 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564587"></a>

## UPCGProjectionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 262 · function

```
const UPCGPointArrayData * UPCGProjectionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 262–267

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGProjectionData::CreatePointArrayData)
266 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564588"></a>

## UPCGProjectionData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 269 · function

```
const UPCGBasePointData * UPCGProjectionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 269–394

```
273 Объявляет — const UPCGBasePointData* SourcePointData = Source->ToBasePointData(Context);
274 Объявляет — const UPCGMetadata* SourceMetadata = SourcePointData->Metadata;
276 Объявляет — UPCGBasePointData* PointData = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
279 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
280 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
282 Записывает в InitializeFromDataParams.SourceOverride значение SourcePointData
283 Вызывает PointData->InitializeFromDataWithParams(InitializeFromDataParams)
284 Объявляет — UPCGMetadata* OutMetadata = PointData->Metadata;
285 Вызывает check(OutMetadata)
288 Объявляет — UPCGMetadata* TempTargetMetadata = nullptr;
289 Если (Target->Metadata)
291   Записывает в TempTargetMetadata значение FPCGContext::NewObject_AnyThread<UPCGMetadata>(Context)
292   Вызывает TempTargetMetadata->SetupDomainsFromPCGDataType<UPCGBasePointData>()
302   Вызывает SetupTargetMetadata(TempTargetMetadata)
305 Объявляет — auto InitializeFunc = [PointData, SourcePointData]() { PointData->SetNumPoints(SourcePointData->GetNumPoints(), /*bInitializeValues=*/false); // @todo_pcg: try to optimize allocations here PointData->AllocateProperties(SourcePointData->GetAllocatedProperties() | EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Color | EPCGPointNativeProperties::Density | EPCGPointNativeProperties::MetadataEntry); PointData->CopyUnallocatedPropertiesFrom(SourcePointData); };
314 Объявляет — auto MoveDataRangeFunc = [PointData](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { PointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
319 Объявляет — auto FinishedFunc = [PointData](int32 NumPoints) { PointData->SetNumPoints(NumPoints); };
324 Объявляет — auto ProcessRangeFunc = [this, PointData, SourcePointData, SourceMetadata, OutMetadata, TempTargetMetadata](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; const FConstPCGPointValueRanges InRanges(SourcePointData); FPCGPointValueRanges OutRanges(PointData, /*bAllocate=*/false); for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { const int32 WriteIndex = StartWriteIndex + NumWritten; FPCGPoint PointFromTarget; bool bValidProjection = true; const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(InRanges.BoundsMinRange[ReadIndex], InRanges.BoundsMaxRange[ReadIndex]); if (!Target->ProjectPoint(InRanges.TransformRange[ReadIndex], LocalBounds, ProjectionParams, PointFromTarget, TempTargetMetadata)) { if (!bKeepZeroDensityPoints) { continue; } else { // Point is rejected, mark its density to zero, put it in a state where we won't affect the output point bValidProjection = false; PointFromTarget.Transform = InRanges.TransformRange[ReadIndex]; PointFromTarget.Color = InRanges.ColorRange[ReadIndex]; PointFromTarget.Density = 0; PointFromTarget.MetadataEntry = PCGInvalidEntryKey; } } // Merge points into a single point OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex); // Apply projection result. Some of the params are already used inside ProjectPoint, so we are just applying the remaining bits that ProjectPoint() did not have access to. // TODO this would be cleaner if there was a ProjectPoint that took an FPCGPoint OutRanges.TransformRange[WriteIndex] = PointFromTarget.Transform; if (bValidProjection) { OutRanges.ColorRange[WriteIndex] = PCGProjectionPrivate::ApplyProjectionColorBlend(InRanges.ColorRange[ReadIndex], PointFromTarget.Color, ProjectionParams.ColorBlendMode); } OutRanges.DensityRange[WriteIndex] *= PointFromTarget.Density; if (OutMetadata && TempTargetMetadata && PointFromTarget.MetadataEntry != PCGInvalidEntryKey) { // Merge metadata to produce final attribute values OutMetadata->MergeAttributesSubset(InRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromTarget.MetadataEntry, TempTargetMetadata, TempTargetMetadata, OutRanges.MetadataEntryRange[WriteIndex], ProjectionParams.AttributeMergeOperation); } ++NumWritten; } return NumWritten; };
381 Вызывает FPCGAsync::AsyncProcessingRangeEx( Context ? &Context->AsyncState : nullptr, SourcePointData->GetNumPoints(), InitializeFunc, ProcessRangeFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false)
391 Вызывает UE_LOGF(LogPCG, Verbose, "Projection generated %d points from %d source points", PointData->GetNumPoints(), SourcePointData->GetNumPoints())
393 Возвращает PointData
```

<a id="sym-564589"></a>

## UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0202

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 306 · function

```
UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0202()
```

Лямбда AST · строки 306–312

```
305 Захват лямбды — [PointData, SourcePointData]
307 Вызывает PointData->SetNumPoints(SourcePointData->GetNumPoints(), /*bInitializeValues=*/false)
310 Вызывает PointData->AllocateProperties(SourcePointData->GetAllocatedProperties() | EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Color | EPCGPointNativeProperties::Density | EPCGPointNativeProperties::MetadataEntry)
311 Вызывает PointData->CopyUnallocatedPropertiesFrom(SourcePointData)
```

<a id="sym-564590"></a>

## UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0302

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 315 · function

```
UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0302(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [PointData]
316 Вызывает PointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-564591"></a>

## UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0402

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 320 · function

```
UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0402(int32 NumPoints)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [PointData]
321 Вызывает PointData->SetNumPoints(NumPoints)
```

<a id="sym-564592"></a>

## UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0502

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 325 · function

```
UPCGProjectionData::CreateBasePointData::__anon6eff5c1d0502(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 325–379

```
324 Захват лямбды — [this, PointData, SourcePointData, SourceMetadata, OutMetadata, TempTargetMetadata]
326 Объявляет — int32 NumWritten = 0;
328 Объявляет — const FConstPCGPointValueRanges InRanges(SourcePointData);
329 Объявляет — FPCGPointValueRanges OutRanges(PointData, /*bAllocate=*/false);
331 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
333   Объявляет — const int32 WriteIndex = StartWriteIndex + NumWritten;
334   Объявляет — FPCGPoint PointFromTarget;
335   Объявляет — bool bValidProjection = true;
337   Объявляет — const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(InRanges.BoundsMinRange[ReadIndex], InRanges.BoundsMaxRange[ReadIndex]);
338   Если (!Target->ProjectPoint(InRanges.TransformRange[ReadIndex], LocalBounds, ProjectionParams, PointFromTarget, TempTargetMetadata))
340     Если (!bKeepZeroDensityPoints)
342       Переходит к следующей итерации — continue;
344     Иначе
347       Записывает в bValidProjection значение false
348       Записывает в PointFromTarget.Transform значение InRanges.TransformRange[ReadIndex]
349       Записывает в PointFromTarget.Color значение InRanges.ColorRange[ReadIndex]
350       Записывает в PointFromTarget.Density значение 0
351       Записывает в PointFromTarget.MetadataEntry значение PCGInvalidEntryKey
356   Вызывает OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex)
360   Записывает в OutRanges.TransformRange[WriteIndex] значение PointFromTarget.Transform
362   Если (bValidProjection)
364     Записывает в OutRanges.ColorRange[WriteIndex] значение PCGProjectionPrivate::ApplyProjectionColorBlend(InRanges.ColorRange[ReadIndex], PointFromTarget.Color, ProjectionParams.ColorBlendMode)
367   Обновляет OutRanges.DensityRange[WriteIndex] операцией *= с PointFromTarget.Density
369   Если (OutMetadata && TempTargetMetadata && PointFromTarget.MetadataEntry != PCGInvalidEntryKey)
372     Вызывает OutMetadata->MergeAttributesSubset(InRanges.MetadataEntryRange[ReadIndex], SourceMetadata, SourceMetadata, PointFromTarget.MetadataEntry, TempTargetMetadata, TempTargetMetadata, OutRanges.MetadataEntryRange[WriteIndex], ProjectionParams.AttributeMergeOperation)
375   Операция — ++NumWritten
378 Возвращает NumWritten
```

<a id="sym-564593"></a>

## UPCGProjectionData::ApplyProjectionResult

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 396 · function

```
void UPCGProjectionData::ApplyProjectionResult(const FPCGPoint & InTargetPoint,FPCGPoint & InOutProjected) const
```

AST · строки 396–416

```
398 Если (ProjectionParams.bProjectPositions)
400   Вызывает InOutProjected.Transform.SetLocation(InTargetPoint.Transform.GetLocation())
403 Если (ProjectionParams.bProjectRotations)
405   Вызывает InOutProjected.Transform.SetRotation(InTargetPoint.Transform.GetRotation())
408 Если (ProjectionParams.bProjectScales)
410   Вызывает InOutProjected.Transform.SetScale3D(InTargetPoint.Transform.GetScale3D())
413 Записывает в InOutProjected.Color значение PCGProjectionPrivate::ApplyProjectionColorBlend(InOutProjected.Color, InTargetPoint.Color, ProjectionParams.ColorBlendMode)
415 Обновляет InOutProjected.Density операцией *= с InTargetPoint.Density
```

<a id="sym-564594"></a>

## UPCGProjectionData::GetIncludeExcludeAttributeNames

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 418 · function

```
void UPCGProjectionData::GetIncludeExcludeAttributeNames(TSet<FName> & OutAttributeNames) const
```

AST · строки 418–432

```
420 Если (ProjectionParams.AttributeList.IsEmpty())
422   Завершает вызов без значения
425 Объявляет — TArray<FString> AttributeNameStrings;
426 Вызывает ProjectionParams.AttributeList.ParseIntoArray(AttributeNameStrings, TEXT(","), true)
428 Перебор — for (const FString& Attribute : AttributeNameStrings)
430   Вызывает OutAttributeNames.Add(FName(*Attribute))
```

<a id="sym-564595"></a>

## UPCGProjectionData::CopyBaseProjectionClass

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 434 · function

```
void UPCGProjectionData::CopyBaseProjectionClass(UPCGProjectionData * NewProjectionData) const
```

AST · строки 434–441

```
436 Записывает в NewProjectionData->Source значение Source
437 Записывает в NewProjectionData->Target значение Target
438 Записывает в NewProjectionData->CachedBounds значение CachedBounds
439 Записывает в NewProjectionData->CachedStrictBounds значение CachedStrictBounds
440 Записывает в NewProjectionData->ProjectionParams значение ProjectionParams
```

<a id="sym-564596"></a>

## UPCGProjectionData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 443 · function

```
UPCGSpatialData * UPCGProjectionData::CopyInternal(FPCGContext * Context) const
```

AST · строки 443–450

```
445 Объявляет — UPCGProjectionData* NewProjectionData = FPCGContext::NewObject_AnyThread<UPCGProjectionData>(Context);
447 Вызывает CopyBaseProjectionClass(NewProjectionData)
449 Возвращает NewProjectionData
```

<a id="sym-564597"></a>

## UPCGProjectionData::SetupTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 452 · function

```
void UPCGProjectionData::SetupTargetMetadata(UPCGMetadata * MetadataToInitialize) const
```

AST · строки 452–469

```
454 Если (!Target || !Target->ConstMetadata())
456   Завершает вызов без значения
459 Объявляет — FPCGInitializeFromDataParams TargetInitializeFromDataParams(Target);
461 Объявляет — TSet<FName> AttributesFilter;
462 Вызывает GetIncludeExcludeAttributeNames(AttributesFilter)
464 Объявляет — FPCGMetadataDomainInitializeParams MetadataParams(nullptr, &AttributesFilter);
465 Записывает в MetadataParams.FilterMode значение ProjectionParams.AttributeMode
466 Вызывает TargetInitializeFromDataParams.MetadataInitializeParams.DomainInitializeParams.Emplace(PCGMetadataDomainID::Elements, std::move(MetadataParams))
468 Вызывает Target->InitializeTargetMetadata(TargetInitializeFromDataParams, MetadataToInitialize)
```

<a id="sym-564598"></a>

## UPCGProjectionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGProjectionData.cpp, строка 471 · function

```
void UPCGProjectionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 471–493

```
473 Вызывает check(InParams.bInheritMetadata)
474 Вызывает check(MetadataToInitialize)
477 Если (InParams.bIsDuplicatingData)
479   Вызывает UPCGSpatialData::InitializeTargetMetadata(InParams, MetadataToInitialize)
480   Завершает вызов без значения
483 Если (Source)
485   Объявляет — FPCGInitializeFromDataParams ParamsCopy = InParams;
486   Записывает в ParamsCopy.Source значение InParams.SourceOverride ? InParams.SourceOverride : Source
487   Вызывает ParamsCopy.Source->InitializeTargetMetadata(ParamsCopy, MetadataToInitialize)
490 Вызывает SetupTargetMetadata(MetadataToInitialize)
492 Вызывает MetadataToInitialize->AddAttributes(Metadata)
```

<a id="sym-564599"></a>

## PCGRenderTargetDataHelpers::IsReadbackSupported

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 15 · function

```
bool PCGRenderTargetDataHelpers::IsReadbackSupported(ETextureRenderTargetFormat InFormat)
```

AST · строки 15–18

```
17 Возвращает InFormat == RTF_RGBA16f || InFormat == RTF_RGBA32f || InFormat == RTF_RGBA8 || InFormat == RTF_RGB10A2
```

<a id="sym-564600"></a>

## UPCGRenderTargetData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 21 · function

```
void UPCGRenderTargetData::Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInTakeOwnershipOfRenderTarget)
```

Передаёт управление InitializeInternal с аргументами InRenderTarget, InTransform, /*bInReadbackToCPU=*/false, bInTakeOwnershipOfRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает InitializeInternal(InRenderTarget, InTransform, /*bInReadbackToCPU=*/false, bInTakeOwnershipOfRenderTarget)
```

<a id="sym-564601"></a>

## UPCGRenderTargetData::K2_Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 26 · function

```
void UPCGRenderTargetData::K2_Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInReadbackToCPU,bool bInTakeOwnershipOfRenderTarget)
```

Передаёт управление InitializeInternal с аргументами InRenderTarget, InTransform, bInReadbackToCPU, bInTakeOwnershipOfRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает InitializeInternal(InRenderTarget, InTransform, bInReadbackToCPU, bInTakeOwnershipOfRenderTarget)
```

<a id="sym-564602"></a>

## UPCGRenderTargetData::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 31 · function

```
void UPCGRenderTargetData::InitializeInternal(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInReadbackToCPU,bool bInTakeOwnershipOfRenderTarget)
```

AST · строки 31–72

```
33 Записывает в RenderTarget значение InRenderTarget
34 Записывает в Transform значение InTransform
35 Записывает в bOwnsRenderTarget значение bInTakeOwnershipOfRenderTarget
37 Вызывает ColorData.Reset()
39 Если (RenderTarget)
41   Записывает в Width значение RenderTarget->SizeX
42   Записывает в Height значение RenderTarget->SizeY
43   Записывает в Format значение RenderTarget->GetFormat()
45   Объявляет — const FTextureRHIRef InitRHI = GetTextureRHI();
46   Записывает в NumMips значение InitRHI ? InitRHI->GetDesc().NumMips : 0
48   Если (!PCGRenderTargetDataHelpers::IsReadbackSupported(RenderTarget->RenderTargetFormat))
50     Вызывает UE_LOGF(LogPCG, Verbose, "UPCGRenderTargetData initialized with render target format '%ls' which does not support CPU readback. Sampling from CPU will return empty data.", *UEnum::GetValueAsString(RenderTarget->RenderTargetFormat))
53     Записывает в bIsReadbackComplete значение true
57   Если (RenderTarget->IsAsset())
59     Записывает в bOwnsRenderTarget значение false
63 Записывает в Bounds значение FBox(EForceInit::ForceInit)
64 Обновляет Bounds операцией += с FVector(-1.0f, -1.0f, 0.0f)
65 Обновляет Bounds операцией += с FVector(1.0f, 1.0f, 0.0f)
66 Записывает в Bounds значение Bounds.TransformBy(Transform)
68 Если (bInReadbackToCPU)
70   Вызывает RequestCPUReadback()
```

<a id="sym-564603"></a>

## UPCGRenderTargetData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 75 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UPCGRenderTargetData::Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInSkipReadbackToCPU,bool bInTakeOwnershipOfRenderTarget)
```

Передаёт управление InitializeInternal с аргументами InRenderTarget, InTransform, /*bInReadbackToCPU=*/!bInSkipReadbackToCPU, bInTakeOwnershipOfRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает InitializeInternal(InRenderTarget, InTransform, /*bInReadbackToCPU=*/!bInSkipReadbackToCPU, bInTakeOwnershipOfRenderTarget)
```

<a id="sym-564604"></a>

## UPCGRenderTargetData::RequestCPUReadback

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 81 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPCGRenderTargetData::RequestCPUReadback()
```

AST · строки 81–113

```
83 Вызывает check(IsInGameThread())
85 Если (IsReadbackComplete())
87   Возвращает true
90 Если (!RenderTarget)
92   Записывает в bIsReadbackComplete значение true
93   Возвращает true
96 Если (!PCGRenderTargetDataHelpers::IsReadbackSupported(RenderTarget->RenderTargetFormat))
98   Вызывает UE_LOGF(LogPCG, Error, "UPCGRenderTargetData::RequestCPUReadback called on a render target with unsupported format '%ls'.", *UEnum::GetValueAsString(RenderTarget->RenderTargetFormat))
99   Записывает в bIsReadbackComplete значение true
100   Возвращает true
103 Если (FTextureRenderTargetResource* RTResource = RenderTarget->GameThread_GetRenderTargetResource())
105   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGRenderTargetData::RequestCPUReadback)
106   Объявляет — const FIntRect Rect = FIntRect(0, 0, RenderTarget->SizeX, RenderTarget->SizeY);
107   Объявляет — const FReadSurfaceDataFlags ReadPixelFlags(RCM_MinMax);
108   Вызывает RTResource->ReadLinearColorPixels(ColorData, ReadPixelFlags, Rect)
111 Записывает в bIsReadbackComplete значение true
112 Возвращает true
```

<a id="sym-564605"></a>

## UPCGRenderTargetData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 115 · function

```
void UPCGRenderTargetData::ReleaseTransientResources(const TCHAR * InReason)
```

AST · строки 115–123

```
117 Если (bOwnsRenderTarget && RenderTarget)
119   Вызывает RenderTarget->ReleaseResource()
120   Записывает в RenderTarget значение nullptr
121   Записывает в bOwnsRenderTarget значение false
```

<a id="sym-564606"></a>

## UPCGRenderTargetData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 125 · function

```
void UPCGRenderTargetData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 125–131

```
127 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
130 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564607"></a>

## UPCGRenderTargetData::GetTexture

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 133 · function

```
UTexture * UPCGRenderTargetData::GetTexture() const
```

AST · строки 133–136

```
135 Возвращает RenderTarget
```

<a id="sym-564608"></a>

## UPCGRenderTargetData::GetTextureRHI

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 138 · function

```
FTextureRHIRef UPCGRenderTargetData::GetTextureRHI() const
```

AST · строки 138–144

```
142 Объявляет — FTextureResource* Resource = RenderTarget ? RenderTarget->GetResource() : nullptr;
143 Возвращает Resource ? Resource->GetTextureRHI() : nullptr
```

<a id="sym-564609"></a>

## UPCGRenderTargetData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGRenderTargetData.cpp, строка 146 · function

```
UPCGSpatialData * UPCGRenderTargetData::CopyInternal(FPCGContext * Context) const
```

AST · строки 146–162

```
148 Объявляет — UPCGRenderTargetData* NewRenderTargetData = FPCGContext::NewObject_AnyThread<UPCGRenderTargetData>(Context);
150 Вызывает CopyBaseTextureData(NewRenderTargetData)
153 Если (!ensure(!bOwnsRenderTarget))
155   Записывает в const_cast<UPCGRenderTargetData*>(this)->bOwnsRenderTarget значение false
158 Записывает в NewRenderTargetData->RenderTarget значение RenderTarget
159 Записывает в NewRenderTargetData->bOwnsRenderTarget значение false
161 Возвращает NewRenderTargetData
```

<a id="sym-564610"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGResourceData.cpp, строка 9 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoResource,UPCGResourceData)
```

Границы Ctags · строки 9–22

```
14 Если (!bAsynchronous)
16   Возвращает UAssetManager::GetStreamableManager().RequestSyncLoad(GetResourcePath())
18 Иначе
20   Возвращает UAssetManager::GetStreamableManager().RequestAsyncLoad(GetResourcePath(), nullptr)
```

<a id="sym-564611"></a>

## FPCGInitializeFromDataParams::FPCGInitializeFromDataParams

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 28 · function

```
FPCGInitializeFromDataParams::FPCGInitializeFromDataParams()
```

AST · строки 28–31

```
29 Инициализирует — : FPCGInitializeFromDataParams(nullptr)
30 Пустое тело функции.
```

<a id="sym-564612"></a>

## FPCGInitializeFromDataParams::FPCGInitializeFromDataParams

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 33 · function

```
FPCGInitializeFromDataParams::FPCGInitializeFromDataParams(const UPCGSpatialData * InSource)
```

AST · строки 33–37

```
34 Инициализирует — : Source(InSource) , MetadataInitializeParams(InSource ? InSource->ConstMetadata() : nullptr)
36 Пустое тело функции.
```

<a id="sym-564613"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 39 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoSpatial,UPCGSpatialData)
```

Границы Ctags · строки 39–57

```
44 Если (OutputType.IsSameType(EPCGDataType::Point))
46   Если (OptionalOutConversionSettings)
48     Записывает в *OptionalOutConversionSettings значение UPCGCollapseSettings::StaticClass()
51   Возвращает true
53 Иначе
55   Возвращает FPCGDataTypeInfo::SupportsConversionTo(ThisType, OutputType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-564614"></a>

## PCG_DEFINE_TYPE_INFO_WITHOUT_CLASS

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 59 · function

```
PCG_DEFINE_TYPE_INFO_WITHOUT_CLASS(FPCGDataTypeInfoConcrete)
```

Границы Ctags · строки 59–76

```
63 Если (ThisType.IsSameType(EPCGDataType::Concrete) && (InputType.IsSameType(FPCGDataTypeInfo::AsId()) || InputType.IsSameType(FPCGDataTypeInfoSpatial::AsId()) || InputType.IsSameType(FPCGDataTypeInfoComposite::AsId())))
65   Если (OptionalOutConversionSettings)
67     Записывает в *OptionalOutConversionSettings значение UPCGMakeConcreteSettings::StaticClass()
70   Возвращает true
72 Иначе
74   Возвращает FPCGDataTypeInfoSpatial::SupportsConversionFrom(InputType, ThisType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-564615"></a>

## PCG_DEFINE_TYPE_INFO_WITHOUT_CLASS

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 79 · function

```
PCG_DEFINE_TYPE_INFO_WITHOUT_CLASS(FPCGDataTypeInfoComposite)
```

Границы Ctags · строки 79–86

```
84 Записывает в Metadata значение ObjectInitializer.CreateDefaultSubobject<UPCGMetadata>(this, TEXT("Metadata"))
85 Вызывает Metadata->SetupDomain(PCGMetadataDomainID::Data, /*bIsDefault=*/true)
```

<a id="sym-564616"></a>

## UPCGSpatialData::ToBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 88 · function

```
const UPCGBasePointData * UPCGSpatialData::ToBasePointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 88–98

```
90 Если (CVarPCGEnablePointArrayData.GetValueOnAnyThread())
92   Возвращает ToPointArrayData(Context, InBounds)
94 Иначе
96   Возвращает ToPointData(Context, InBounds)
```

<a id="sym-564617"></a>

## UPCGSpatialData::ToBasePointDataWithContext

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 100 · function

```
const UPCGBasePointData * UPCGSpatialData::ToBasePointDataWithContext(const FPCGBlueprintContextHandle & ContextHandle) const
```

AST · строки 100–112

```
102 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
104   Если (FPCGContext* Context = NativeContextHandle->GetContext())
106     Возвращает ToBasePointData(Context)
110 Вызывает UE_LOGF(LogPCG, Error, "UPCGSpatialData::ToBasePointDataWithContext:: Invalid context handle")
111 Возвращает nullptr
```

<a id="sym-564618"></a>

## UPCGSpatialData::ToPointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 114 · function

```
const UPCGPointArrayData * UPCGSpatialData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 114–133

```
117 Если (const UPCGPointData* PointData = ToPointData(Context))
119   Объявляет — UPCGPointArrayData* PointArrayData = FPCGContext::NewObject_AnyThread<UPCGPointArrayData>(Context);
121   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(PointData);
122   Записывает в InitializeFromDataParams.bInheritSpatialData значение false
123   Вызывает PointArrayData->InitializeFromDataWithParams(InitializeFromDataParams)
125   Вызывает UPCGBasePointData::SetPoints(PointData, PointArrayData, {}, /*bCopyAll=*/true)
127   Возвращает PointArrayData
129 Иначе
131   Возвращает nullptr
```

<a id="sym-564619"></a>

## FPCGPointDataCache::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 135 · function

```
void FPCGPointDataCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 135–151

```
137 Если (CachedPointData)
139   Вызывает const_cast<UPCGBasePointData*>(CachedPointData.Get())->GetResourceSizeEx(CumulativeResourceSize)
142 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CachedBoundedPointDataBoxes.GetAllocatedSize() + CachedBoundedPointData.GetAllocatedSize())
144 Перебор — for (const UPCGBasePointData* Data : CachedBoundedPointData)
146   Если (Data)
148     Вызывает const_cast<UPCGBasePointData*>(Data)->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-564620"></a>

## UPCGSpatialDataWithPointCache::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 153 · function

```
void UPCGSpatialDataWithPointCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 153–159

```
155 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
157 Вызывает PointDataCache.GetResourceSizeEx(CumulativeResourceSize)
158 Вызывает PointArrayDataCache.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-564621"></a>

## FPCGPointDataCache::ToBasePointDataInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 161 · function

```
const UPCGBasePointData * FPCGPointDataCache::ToBasePointDataInternal(FPCGContext * Context,const FBox & InBounds,bool bSupportsBoundedPointData,PCG::FLock & InCacheLock,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const FBox &)> CreatePointDataFunc)
```

AST · строки 161–201

```
163 Если (InBounds.IsValid && bSupportsBoundedPointData)
165   Объявляет — const UPCGBasePointData* BoundedPointData = nullptr;
167   Объявляет — PCG::TScopeLock ScopeLock(InCacheLock);
168   Вызывает check(CachedBoundedPointDataBoxes.Num() == CachedBoundedPointData.Num())
169   Цикл — for (int CachedDataIndex = 0; CachedDataIndex < CachedBoundedPointDataBoxes.Num(); ++CachedDataIndex)
171     Если (InBounds.Equals(CachedBoundedPointDataBoxes[CachedDataIndex]))
173       Записывает в BoundedPointData значение CachedBoundedPointData[CachedDataIndex]
174       Выходит из ближайшего цикла или switch — break;
178   Если (!BoundedPointData)
180     Записывает в BoundedPointData значение CreatePointDataFunc(Context, InBounds)
181     Вызывает CachedBoundedPointDataBoxes.Add(InBounds)
182     Вызывает CachedBoundedPointData.Add(BoundedPointData)
186   Возвращает BoundedPointData
188 Иначе
190   Если (!CachedPointData)
192     Объявляет — PCG::TScopeLock ScopeLock(InCacheLock);
193     Если (!CachedPointData)
195       Записывает в CachedPointData значение CreatePointDataFunc(Context, InBounds)
199   Возвращает CachedPointData
```

<a id="sym-564622"></a>

## UPCGSpatialDataWithPointCache::ToPointData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 203 · function

```
const UPCGPointData * UPCGSpatialDataWithPointCache::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 203–206

```
205 Возвращает CastChecked<UPCGPointData>(PointDataCache.ToBasePointDataInternal(Context, InBounds, SupportsBoundedPointData(), CacheLock, [this](FPCGContext* InContext, const FBox& InBounds) { return CreatePointData(InContext, InBounds); }), ECastCheckedType::NullAllowed)
```

<a id="sym-564623"></a>

## UPCGSpatialDataWithPointCache::ToPointData::__anonc75a95ae0102

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 205 · function

```
UPCGSpatialDataWithPointCache::ToPointData::__anonc75a95ae0102(FPCGContext* InContext, const FBox& InBounds)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает CreatePointData(InContext, InBounds)
```

<a id="sym-564624"></a>

## UPCGSpatialDataWithPointCache::ToPointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 208 · function

```
const UPCGPointArrayData * UPCGSpatialDataWithPointCache::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 208–211

```
210 Возвращает CastChecked<UPCGPointArrayData>(PointArrayDataCache.ToBasePointDataInternal(Context, InBounds, SupportsBoundedPointData(), CacheLock, [this](FPCGContext* InContext, const FBox& InBounds) { return CreatePointArrayData(InContext, InBounds); }), ECastCheckedType::NullAllowed)
```

<a id="sym-564625"></a>

## UPCGSpatialDataWithPointCache::ToPointArrayData::__anonc75a95ae0202

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 210 · function

```
UPCGSpatialDataWithPointCache::ToPointArrayData::__anonc75a95ae0202(FPCGContext* InContext, const FBox& InBounds)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает CreatePointArrayData(InContext, InBounds)
```

<a id="sym-564626"></a>

## UPCGSpatialDataWithPointCache::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 213 · function

```
const UPCGPointArrayData * UPCGSpatialDataWithPointCache::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 213–217

```
216 Возвращает CreatePointData(Context, InBounds)->ToPointArrayData(Context)
```

<a id="sym-564627"></a>

## UPCGSpatialData::GetDensityAtPosition

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 219 · function

```
float UPCGSpatialData::GetDensityAtPosition(const FVector & InPosition) const
```

AST · строки 219–230

```
221 Объявляет — FPCGPoint TemporaryPoint;
222 Если (SamplePoint(FTransform(InPosition), FBox::BuildAABB(FVector::ZeroVector, FVector::ZeroVector), TemporaryPoint, nullptr))
224   Возвращает TemporaryPoint.Density
226 Иначе
228   Возвращает 0
```

<a id="sym-564628"></a>

## UPCGSpatialData::K2_SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 232 · function

```
bool UPCGSpatialData::K2_SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Возвращает результат SamplePoint с аргументами InTransform, InBounds, OutPoint, OutMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает SamplePoint(InTransform, InBounds, OutPoint, OutMetadata)
```

<a id="sym-564629"></a>

## UPCGSpatialData::K2_ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 237 · function

```
bool UPCGSpatialData::K2_ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Возвращает результат ProjectPoint с аргументами InTransform, InBounds, InParams, OutPoint, OutMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ProjectPoint(InTransform, InBounds, InParams, OutPoint, OutMetadata)
```

<a id="sym-564630"></a>

## UPCGSpatialData::SamplePoints

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 242 · function

```
void UPCGSpatialData::SamplePoints(const TArrayView<const TPair<FTransform,FBox>> & InSamples,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

AST · строки 242–256

```
244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSpatialData::SamplePoints)
245 Вызывает check(InSamples.Num() == OutPoints.Num())
246 Цикл — for(int Index = 0; Index < InSamples.Num(); ++Index)
248   Объявляет — const TPair<FTransform, FBox>& Sample = InSamples[Index];
249   Объявляет — FPCGPoint& OutPoint = OutPoints[Index];
251   Если (!SamplePoint(Sample.Key, Sample.Value, OutPoint, OutMetadata))
253     Записывает в OutPoint.Density значение 0
```

<a id="sym-564631"></a>

## UPCGSpatialData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 258 · function

```
bool UPCGSpatialData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 258–284

```
264 Объявляет — const bool bResult = SamplePoint(InTransform, InBounds, OutPoint, OutMetadata);
268 Если (!InParams.bProjectPositions)
270   Вызывает OutPoint.Transform.SetLocation(InTransform.GetLocation())
273 Если (!InParams.bProjectRotations)
275   Вызывает OutPoint.Transform.SetRotation(InTransform.GetRotation())
278 Если (!InParams.bProjectScales)
280   Вызывает OutPoint.Transform.SetScale3D(InTransform.GetScale3D())
283 Возвращает bResult
```

<a id="sym-564632"></a>

## UPCGSpatialData::ProjectPoints

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 286 · function

```
void UPCGSpatialData::ProjectPoints(const TArrayView<const TPair<FTransform,FBox>> & InSamples,const FPCGProjectionParams & InParams,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

AST · строки 286–300

```
288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSpatialData::ProjectPoints)
289 Вызывает check(InSamples.Num() == OutPoints.Num())
290 Цикл — for (int Index = 0; Index < InSamples.Num(); ++Index)
292   Объявляет — const TPair<FTransform, FBox>& Sample = InSamples[Index];
293   Объявляет — FPCGPoint& OutPoint = OutPoints[Index];
295   Если (!ProjectPoint(Sample.Key, Sample.Value, InParams, OutPoint, OutMetadata))
297     Записывает в OutPoint.Density значение 0
```

<a id="sym-564633"></a>

## UPCGSpatialData::K2_IntersectWith

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 302 · function

```
UPCGIntersectionData * UPCGSpatialData::K2_IntersectWith(const UPCGSpatialData * InOther) const
```

AST · строки 302–305

```
304 Возвращает IntersectWith(UPCGBlueprintBaseElement::ResolveContext(), InOther)
```

<a id="sym-564634"></a>

## UPCGSpatialData::IntersectWith

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 307 · function

```
UPCGIntersectionData * UPCGSpatialData::IntersectWith(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

AST · строки 307–313

```
309 Объявляет — UPCGIntersectionData* IntersectionData = FPCGContext::NewObject_AnyThread<UPCGIntersectionData>(InContext);
310 Вызывает IntersectionData->Initialize(this, InOther)
312 Возвращает IntersectionData
```

<a id="sym-564635"></a>

## UPCGSpatialData::K2_ProjectOn

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 315 · function

```
UPCGSpatialData * UPCGSpatialData::K2_ProjectOn(const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams) const
```

AST · строки 315–318

```
317 Возвращает ProjectOn(UPCGBlueprintBaseElement::ResolveContext(), InOther, InParams)
```

<a id="sym-564636"></a>

## UPCGSpatialData::ProjectOn

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 320 · function

```
UPCGSpatialData * UPCGSpatialData::ProjectOn(FPCGContext * InContext,const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams) const
```

AST · строки 320–346

```
323 Если (!InOther)
325   Вызывает UE_LOGF(LogPCG, Warning, "No projection target specified, no projection will occur")
326   Возвращает DuplicateData(InContext)
329 Если (GetDimension() > InOther->GetDimension())
331   Вызывает UE_LOGF(LogPCG, Error, "Dimension of projection source (%d) must be less than or equal to that of the projection target (%d)", GetDimension(), InOther->GetDimension())
332   Возвращает DuplicateData(InContext)
335 Объявляет — const UPCGSpatialData* ConcreteTarget = InOther->FindFirstConcreteShapeFromNetwork();
336 Если (!ConcreteTarget)
338   Вызывает UE_LOGF(LogPCG, Error, "Could not find a concrete shape in the target data to project onto.")
339   Возвращает DuplicateData(InContext)
342 Объявляет — UPCGProjectionData* ProjectionData = FPCGContext::NewObject_AnyThread<UPCGProjectionData>(InContext);
343 Вызывает ProjectionData->Initialize(this, ConcreteTarget, InParams)
345 Возвращает ProjectionData
```

<a id="sym-564637"></a>

## UPCGSpatialData::K2_UnionWith

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 348 · function

```
UPCGUnionData * UPCGSpatialData::K2_UnionWith(const UPCGSpatialData * InOther) const
```

AST · строки 348–351

```
350 Возвращает UnionWith(UPCGBlueprintBaseElement::ResolveContext(), InOther)
```

<a id="sym-564638"></a>

## UPCGSpatialData::UnionWith

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 353 · function

```
UPCGUnionData * UPCGSpatialData::UnionWith(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

AST · строки 353–359

```
355 Объявляет — UPCGUnionData* UnionData = FPCGContext::NewObject_AnyThread<UPCGUnionData>(InContext);
356 Вызывает UnionData->Initialize(this, InOther)
358 Возвращает UnionData
```

<a id="sym-564639"></a>

## UPCGSpatialData::K2_Subtract

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 361 · function

```
UPCGDifferenceData * UPCGSpatialData::K2_Subtract(const UPCGSpatialData * InOther) const
```

AST · строки 361–364

```
363 Возвращает Subtract(UPCGBlueprintBaseElement::ResolveContext(), InOther)
```

<a id="sym-564640"></a>

## UPCGSpatialData::Subtract

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 366 · function

```
UPCGDifferenceData * UPCGSpatialData::Subtract(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

AST · строки 366–373

```
368 Объявляет — UPCGDifferenceData* DifferenceData = FPCGContext::NewObject_AnyThread<UPCGDifferenceData>(InContext);
369 Вызывает DifferenceData->Initialize(this)
370 Вызывает DifferenceData->AddDifference(InContext, InOther)
372 Возвращает DifferenceData
```

<a id="sym-564641"></a>

## UPCGSpatialData::CreateEmptyMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 375 · function

```
UPCGMetadata * UPCGSpatialData::CreateEmptyMetadata()
```

AST · строки 375–384

```
377 Если (Metadata)
379   Вызывает UE_LOGF(LogPCG, Warning, "Spatial data already had metadata")
382 Записывает в Metadata значение NewObject<UPCGMetadata>(this)
383 Возвращает Metadata
```

<a id="sym-564642"></a>

## UPCGSpatialData::InitializeMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 386 · function

```
void UPCGSpatialData::InitializeMetadata(const FPCGInitializeFromDataParams & InParams)
```

AST · строки 386–392

```
388 Если (InParams.bInheritMetadata)
390   Вызывает InitializeMetadataInternal(InParams)
```

<a id="sym-564643"></a>

## UPCGSpatialData::InitializeMetadataInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 394 · function

```
void UPCGSpatialData::InitializeMetadataInternal(const FPCGInitializeFromDataParams & InParams)
```

AST · строки 394–398

```
396 Вызывает check(InParams.Source)
397 Вызывает InParams.Source->InitializeTargetMetadata(InParams, Metadata)
```

<a id="sym-564644"></a>

## UPCGSpatialData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 400 · function

```
void UPCGSpatialData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 400–424

```
402 Вызывает check(InParams.bInheritMetadata)
403 Вызывает check(MetadataToInitialize)
406 Объявляет — const FPCGMetadataInitializeParams* ParamsToUse = &InParams.MetadataInitializeParams;
407 Объявляет — FPCGMetadataInitializeParams TemporaryParams{nullptr};
408 Если (InParams.MetadataInitializeParams.Parent != InParams.Source->ConstMetadata())
410   Записывает в TemporaryParams значение InParams.MetadataInitializeParams
411   Записывает в TemporaryParams.Parent значение InParams.Source->ConstMetadata()
412   Записывает в ParamsToUse значение &TemporaryParams
416 Если (MetadataToInitialize->GetParent())
418   Вызывает MetadataToInitialize->AddAttributes(*ParamsToUse)
420 Иначе
422   Вызывает MetadataToInitialize->Initialize(*ParamsToUse)
```

<a id="sym-564645"></a>

## UPCGSpatialData::InitializeSpatialDataInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 426 · function

```
void UPCGSpatialData::InitializeSpatialDataInternal(const FPCGInitializeFromDataParams & InParams)
```

AST · строки 426–432

```
428 Если (InParams.Source && TargetActor.IsExplicitlyNull())
430   Записывает в TargetActor значение InParams.Source->TargetActor
```

<a id="sym-564646"></a>

## UPCGSpatialData::InitializeFromData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 434 · function

```
void UPCGSpatialData::InitializeFromData(const UPCGSpatialData * InSource,const UPCGMetadata * InMetadataParentOverride,bool bInheritMetadata,bool bInheritAttributes)
```

AST · строки 434–456

```
436 Объявляет — FPCGInitializeFromDataParams Params(InSource);
437 Записывает в Params.bInheritMetadata значение bInheritMetadata
438 Записывает в Params.bInheritAttributes значение bInheritAttributes
439 Записывает в Params.bInheritSpatialData значение true
441 Вызывает InitializeSpatialDataInternal(Params)
442 Если (InSource)
444   Если (InMetadataParentOverride)
448     Вызывает UE_LOGF(LogPCG, Warning, "MetadataParentOverride is deprecated and should not be used anymore. The source data is now responsible to initialize it.")
449     Вызывает Metadata->Initialize(InMetadataParentOverride, bInheritAttributes)
451   Иначе
453     Вызывает InitializeMetadata(Params)
```

<a id="sym-564647"></a>

## UPCGSpatialData::InitializeFromDataWithParams

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 458 · function

```
void UPCGSpatialData::InitializeFromDataWithParams(const FPCGInitializeFromDataParams & InParams)
```

AST · строки 458–468

```
463 Вызывает InitializeSpatialDataInternal(InParams)
464 Если (InParams.Source)
466   Вызывает InitializeMetadata(InParams)
```

<a id="sym-564648"></a>

## UPCGSpatialData::DuplicateData

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 470 · function

```
UPCGSpatialData * UPCGSpatialData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata) const
```

AST · строки 470–487

```
472 Объявляет — UPCGSpatialData* NewSpatialData = CopyInternal(Context);
473 Вызывает check(NewSpatialData)
474 Вызывает check(NewSpatialData->Metadata)
476 Объявляет — FPCGInitializeFromDataParams Params(this);
477 Записывает в Params.bInheritMetadata значение bInitializeMetadata
478 Записывает в Params.bIsDuplicatingData значение true
479 Вызывает NewSpatialData->InitializeFromDataWithParams(Params)
481 Если (bHasCachedLastSelector)
483   Вызывает NewSpatialData->SetLastSelector(CachedLastSelector)
486 Возвращает NewSpatialData
```

<a id="sym-564649"></a>

## UPCGSpatialData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 489 · function

```
void UPCGSpatialData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 489–499

```
491 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
493 Если (Metadata)
496   Объявляет — FName LatestAttribute = Metadata->GetLatestAttributeNameOrNone();
497   Операция — Ar << LatestAttribute
```

<a id="sym-564650"></a>

## UPCGSpatialData::HasCachedLastSelector

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 501 · function

```
bool UPCGSpatialData::HasCachedLastSelector() const
```

AST · строки 501–504

```
503 Возвращает bHasCachedLastSelector || (Metadata && Metadata->GetAttributeCount() > 0)
```

<a id="sym-564651"></a>

## UPCGSpatialData::GetCachedLastSelector

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 506 · function

```
FPCGAttributePropertyInputSelector UPCGSpatialData::GetCachedLastSelector() const
```

AST · строки 506–522

```
508 Если (bHasCachedLastSelector)
510   Возвращает CachedLastSelector
513 Объявляет — FPCGAttributePropertyInputSelector TempSelector{};
516 Если (Metadata && Metadata->GetAttributeCount() > 0)
518   Вызывает TempSelector.SetAttributeName(Metadata->GetLatestAttributeNameOrNone())
521 Возвращает TempSelector
```

<a id="sym-564652"></a>

## UPCGSpatialData::SetLastSelector

Plugins/PCG/Source/PCG/Private/Data/PCGSpatialData.cpp, строка 524 · function

```
void UPCGSpatialData::SetLastSelector(const FPCGAttributePropertySelector & InSelector)
```

AST · строки 524–538

```
527 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute && (InSelector.GetAttributeName() == PCGMetadataAttributeConstants::LastAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::LastCreatedAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::SourceAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::SourceNameAttributeName))
533   Завершает вызов без значения
536 Записывает в bHasCachedLastSelector значение true
537 Вызывает CachedLastSelector.ImportFromOtherSelector(InSelector)
```

<a id="sym-564653"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 25 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoSpline,UPCGSplineData)
```

Границы Ctags · строки 25–43

```
30 Если (OutputType.IsSameType(EPCGDataType::Surface))
32   Если (OptionalOutConversionSettings)
34     Записывает в *OptionalOutConversionSettings значение UPCGCreateSurfaceFromSplineSettings::StaticClass()
37   Возвращает true
39 Иначе
41   Возвращает FPCGDataTypeInfoPolyline::SupportsConversionTo(ThisType, OutputType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-564654"></a>

## UPCGSplineData::UPCGSplineData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 45 · function

```
UPCGSplineData::UPCGSplineData()
```

AST · строки 45–49

```
47 Вызывает check(Metadata)
48 Вызывает Metadata->SetupDomain(PCGMetadataDomainID::Elements, /*bIsDefault=*/true)
```

<a id="sym-564655"></a>

## UPCGSplineData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 51 · function

```
void UPCGSplineData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 51–64

```
53 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
56 Если (FPCGGraphCache::CacheSizeDetailLevel() == 2)
58   Завершает вызов без значения
61 Объявляет — FArchiveCountMem Archive(this);
62 Вызывает FPCGSplineStruct::StaticStruct()->SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), &SplineStruct, /*Defaults*/nullptr)
63 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Archive.GetNum() + sizeof(FBox))
```

<a id="sym-564656"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 66 · function

```
void UPCGSplineData::Initialize(const USplineComponent * InSpline)
```

AST · строки 66–84

```
68 Вызывает check(InSpline)
70 Вызывает SplineStruct.Initialize(InSpline)
72 Записывает в CachedBounds значение PCGHelpers::GetActorBounds(InSpline->GetOwner())
76 Объявляет — FVector SplinePointsRadius = FVector::ZeroVector;
77 Объявляет — const FInterpCurveVector& SplineScales = SplineStruct.GetSplinePointsScale();
78 Перебор — for (const FInterpCurvePoint<FVector>& SplineScale : SplineScales.Points)
80   Записывает в SplinePointsRadius значение FVector::Max(SplinePointsRadius, SplineScale.OutVal.GetAbs())
83 Записывает в CachedBounds значение CachedBounds.ExpandBy(SplinePointsRadius, SplinePointsRadius)
```

<a id="sym-564657"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 86 · function

```
void UPCGSplineData::Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bIsClosedLoop,const FTransform & InTransform,TArray<PCGMetadataEntryKey> InOptionalEntryKeys)
```

AST · строки 86–103

```
88 Вызывает SplineStruct.Initialize(InSplinePoints, bIsClosedLoop, InTransform, std::move(InOptionalEntryKeys))
90 Записывает в CachedBounds значение SplineStruct.GetBounds()
94 Объявляет — FVector SplinePointsRadius = FVector::ZeroVector;
95 Объявляет — const FInterpCurveVector& SplineScales = SplineStruct.GetSplinePointsScale();
96 Перебор — for (const FInterpCurvePoint<FVector>& SplineScale : SplineScales.Points)
98   Записывает в SplinePointsRadius значение FVector::Max(SplinePointsRadius, SplineScale.OutVal.GetAbs())
101 Записывает в CachedBounds значение CachedBounds.ExpandBy(SplinePointsRadius, SplinePointsRadius)
102 Записывает в CachedBounds значение CachedBounds.TransformBy(InTransform)
```

<a id="sym-564658"></a>

## UPCGSplineData::K2_Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 105 · function

```
void UPCGSplineData::K2_Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bInClosedLoop,const FTransform & InTransform,TArray<int64> InOptionalEntryKeys)
```

AST · строки 105–109

```
108 Вызывает Initialize(InSplinePoints, bInClosedLoop, InTransform, std::move(InOptionalEntryKeys))
```

<a id="sym-564659"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 111 · function

```
void UPCGSplineData::Initialize(const FPCGSplineStruct & InSplineStruct)
```

AST · строки 111–127

```
113 Записывает в SplineStruct значение InSplineStruct
114 Записывает в CachedBounds значение SplineStruct.GetBounds()
118 Объявляет — FVector SplinePointsRadius = FVector::ZeroVector;
119 Объявляет — const FInterpCurveVector& SplineScales = SplineStruct.GetSplinePointsScale();
120 Перебор — for (const FInterpCurvePoint<FVector>& SplineScale : SplineScales.Points)
122   Записывает в SplinePointsRadius значение FVector::Max(SplinePointsRadius, SplineScale.OutVal.GetAbs())
125 Записывает в CachedBounds значение CachedBounds.ExpandBy(SplinePointsRadius, SplinePointsRadius)
126 Записывает в CachedBounds значение CachedBounds.TransformBy(SplineStruct.Transform)
```

<a id="sym-564660"></a>

## UPCGSplineData::ApplyTo

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 129 · function

```
void UPCGSplineData::ApplyTo(USplineComponent * InSplineComponent) const
```

Передаёт управление SplineStruct.ApplyTo с аргументами InSplineComponent. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает SplineStruct.ApplyTo(InSplineComponent)
```

<a id="sym-564661"></a>

## UPCGSplineData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 134 · function

```
void UPCGSplineData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 134–154

```
136 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
138 Если (!bFullDataCrc)
141   Вызывает AddUIDToCrc(Ar)
142   Завершает вызов без значения
145 Если (Metadata)
147   Вызывает Metadata->AddToCrc(Ar, bFullDataCrc)
150 Объявляет — FString ClassName = StaticClass()->GetPathName();
151 Операция — Ar << ClassName
153 Операция — Ar << SplineStruct
```

<a id="sym-564662"></a>

## UPCGSplineData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 156 · function

```
FPCGMetadataDomainID UPCGSplineData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 156–168

```
158 Объявляет — const FName DomainName = InSelector.GetDomainName();
160 Если (DomainName == PCGSplineData::ControlPointDomainName)
162   Возвращает PCGMetadataDomainID::Elements
164 Иначе
166   Возвращает Super::GetMetadataDomainIDFromSelector(InSelector)
```

<a id="sym-564663"></a>

## UPCGSplineData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 170 · function

```
bool UPCGSplineData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

AST · строки 170–181

```
172 Если (InDomainID == PCGMetadataDomainID::Elements)
174   Вызывает InOutSelector.SetDomainName(PCGSplineData::ControlPointDomainName, /*bResetExtraNames=*/false)
175   Возвращает true
177 Иначе
179   Возвращает Super::SetDomainFromDomainID(InDomainID, InOutSelector)
```

<a id="sym-564664"></a>

## UPCGSplineData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 183 · function

```
void UPCGSplineData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 183–199

```
185 Вызывает check(MetadataToInitialize)
187 Вызывает Super::InitializeTargetMetadata(InParams, MetadataToInitialize)
189 Объявляет — FPCGMetadataDomain* MetadataDomain = MetadataToInitialize->GetMetadataDomain(PCGMetadataDomainID::Elements);
190 Если (!MetadataDomain)
192   Завершает вызов без значения
195 Перебор — for (const FName& ChannelName : SplineStruct.GetAttributeChannelNames())
197   Вызывает MetadataDomain->FindOrCreateAttribute<float>(ChannelName, /*DefaultValue=*/0.f)
```

<a id="sym-564665"></a>

## UPCGSplineData::GetTransform

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 201 · function

```
FTransform UPCGSplineData::GetTransform() const
```

Возвращает результат SplineStruct.GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает SplineStruct.GetTransform()
```

<a id="sym-564666"></a>

## UPCGSplineData::GetNumSegments

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 206 · function

```
int UPCGSplineData::GetNumSegments() const
```

Возвращает результат SplineStruct.GetNumberOfSplineSegments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает SplineStruct.GetNumberOfSplineSegments()
```

<a id="sym-564667"></a>

## UPCGSplineData::GetSegmentLength

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 211 · function

```
FVector::FReal UPCGSplineData::GetSegmentLength(int SegmentIndex) const
```

AST · строки 211–219

```
213 Если (SegmentIndex >= SplineStruct.GetNumberOfSplineSegments() || SegmentIndex < 0)
215   Возвращает 0.0
218 Возвращает SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex + 1) - SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex)
```

<a id="sym-564668"></a>

## UPCGSplineData::GetLocationAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 221 · function

```
FVector UPCGSplineData::GetLocationAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace) const
```

AST · строки 221–224

```
223 Возвращает SplineStruct.GetLocationAtDistanceAlongSpline(SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex) + Distance, bWorldSpace ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local)
```

<a id="sym-564669"></a>

## UPCGSplineData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 226 · function

```
FTransform UPCGSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace,FBox * OutBounds) const
```

AST · строки 226–234

```
228 Если (OutBounds)
230   Записывает в *OutBounds значение FBox::BuildAABB(FVector::ZeroVector, FVector::OneVector)
233 Возвращает SplineStruct.GetTransformAtDistanceAlongSpline(SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex) + Distance, bWorldSpace ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local, /*bUseScale=*/true)
```

<a id="sym-564670"></a>

## UPCGSplineData::GetCurvatureAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 236 · function

```
FVector::FReal UPCGSplineData::GetCurvatureAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

AST · строки 236–255

```
238 Объявляет — const float FullDistance = SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex) + Distance;
239 Объявляет — const float Param = SplineStruct.GetInputKeyAtDistanceAlongSpline(FullDistance);
242 Объявляет — const FVector FirstDerivative = SplineStruct.GetSplinePointsPosition().EvalDerivative(Param, FVector::ZeroVector);
243 Объявляет — const FVector::FReal FirstDerivativeLength = FMath::Max(FirstDerivative.Length(), UE_DOUBLE_SMALL_NUMBER);
244 Объявляет — const FVector ForwardVector = FirstDerivative / FirstDerivativeLength;
245 Объявляет — const FVector SecondDerivative = SplineStruct.GetSplinePointsPosition().EvalSecondDerivative(Param, FVector::ZeroVector);
247 Объявляет — const FVector CurvatureVector = SecondDerivative - (SecondDerivative | ForwardVector) * ForwardVector;
250 Объявляет — const FVector::FReal Curvature = CurvatureVector.Length() / FirstDerivativeLength;
253 Объявляет — const FVector RightVector = SplineStruct.GetRightVectorAtSplineInputKey(Param, ESplineCoordinateSpace::Local);
254 Возвращает FMath::Sign(RightVector | CurvatureVector) * Curvature
```

<a id="sym-564671"></a>

## UPCGSplineData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 257 · function

```
float UPCGSplineData::GetInputKeyAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

AST · строки 257–261

```
259 Объявляет — const float FullDistance = GetDistanceAtSegmentStart(SegmentIndex) + Distance;
260 Возвращает SplineStruct.GetInputKeyAtDistanceAlongSpline(FullDistance)
```

<a id="sym-564672"></a>

## UPCGSplineData::GetInputKeyAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 263 · function

```
float UPCGSplineData::GetInputKeyAtAlpha(float InAlpha) const
```

AST · строки 263–274

```
266 Объявляет — const float Alpha = FMath::Clamp(InAlpha, 0.0f, 1.0f);
267 Объявляет — const int NumSegments = GetNumSegments();
269 Объявляет — const float UnnormalizedAlpha = Alpha * NumSegments;
270 Объявляет — const int SegmentIndex = static_cast<int>(UnnormalizedAlpha);
271 Объявляет — const float Remainder = UnnormalizedAlpha - static_cast<float>(SegmentIndex);
273 Возвращает GetInputKeyAtDistance(SegmentIndex, Remainder * GetSegmentLength(SegmentIndex))
```

<a id="sym-564673"></a>

## UPCGSplineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 276 · function

```
void UPCGSplineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

AST · строки 276–281

```
278 Вызывает check(SplineStruct.GetSplinePointsPosition().Points.IsValidIndex(SegmentIndex))
279 Записывает в OutArriveTangent значение SplineStruct.GetSplinePointsPosition().Points[SegmentIndex].ArriveTangent
280 Записывает в OutLeaveTangent значение SplineStruct.GetSplinePointsPosition().Points[SegmentIndex].LeaveTangent
```

<a id="sym-564674"></a>

## UPCGSplineData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 283 · function

```
FVector::FReal UPCGSplineData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

Возвращает результат SplineStruct.GetDistanceAlongSplineAtSplinePoint с аргументами SegmentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает SplineStruct.GetDistanceAlongSplineAtSplinePoint(SegmentIndex)
```

<a id="sym-564675"></a>

## UPCGSplineData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 288 · function

```
FVector UPCGSplineData::GetLocationAtAlpha(float Alpha) const
```

AST · строки 288–291

```
290 Возвращает SplineStruct.GetLocationAtSplineInputKey(GetInputKeyAtAlpha(Alpha), ESplineCoordinateSpace::World)
```

<a id="sym-564676"></a>

## UPCGSplineData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 293 · function

```
FTransform UPCGSplineData::GetTransformAtAlpha(float Alpha) const
```

AST · строки 293–296

```
295 Возвращает SplineStruct.GetTransformAtSplineInputKey(GetInputKeyAtAlpha(Alpha), ESplineCoordinateSpace::World)
```

<a id="sym-564677"></a>

## UPCGSplineData::GetLoopKeyOffset

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 298 · function

```
float UPCGSplineData::GetLoopKeyOffset() const
```

Возвращает результат SplineStruct.GetLoopKeyOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает SplineStruct.GetLoopKeyOffset()
```

<a id="sym-564678"></a>

## UPCGSplineData::WriteMetadataToPoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 303 · function

```
void UPCGSplineData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Возвращает результат WriteMetadataToEntry с аргументами InputKey, OutPoint.MetadataEntry, OutMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает WriteMetadataToEntry(InputKey, OutPoint.MetadataEntry, OutMetadata)
```

<a id="sym-564679"></a>

## UPCGSplineData::WriteMetadataToEntry

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 308 · function

```
void UPCGSplineData::WriteMetadataToEntry(float InputKey,PCGMetadataEntryKey & OutEntryKey,UPCGMetadata * OutMetadata) const
```

AST · строки 308–379

```
310 Если (!OutMetadata || !ensure(Metadata))
312   Завершает вызов без значения
315 Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(PCGMetadataDomainID::Elements);
316 Объявляет — FPCGMetadataDomain* OutMetadataDomain = OutMetadata->GetMetadataDomain(PCGMetadataDomainID::Elements);
318 Если (!MetadataDomain || !OutMetadataDomain)
320   Завершает вызов без значения
324 Объявляет — TConstArrayView<PCGMetadataEntryKey> EntryKeys = SplineStruct.GetConstControlPointsEntryKeys();
325 Если (!EntryKeys.IsEmpty())
327   Объявляет — const TTuple<int, float> PreviousIndexAndKey = SplineStruct.GetSegmentStartIndexAndKeyAtInputKey(InputKey);
328   Объявляет — const int PreviousIndex = PreviousIndexAndKey.Get<0>();
329   Объявляет — const float PreviousInputKey = PreviousIndexAndKey.Get<1>();
331   Если (PreviousIndex == INDEX_NONE)
333     Завершает вызов без значения
336   Объявляет — int32 NextIndex = PreviousIndex + 1;
337   Объявляет — float NextInputKey = 0;
341   Если (!IsClosed())
343     Записывает в NextIndex значение FMath::Min(NextIndex, SplineStruct.GetNumberOfPoints() - 1)
344     Записывает в NextInputKey значение SplineStruct.GetInputKeyAtSegmentStart(NextIndex)
346   Иначе
348     Записывает в NextInputKey значение SplineStruct.GetInputKeyAtSegmentStart(NextIndex)
349     Обновляет NextIndex операцией %= с SplineStruct.GetNumberOfPoints()
352   Вызывает check(EntryKeys.IsValidIndex(PreviousIndex) && EntryKeys.IsValidIndex(NextIndex))
354   Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey, EntryKeys[PreviousIndex], MetadataDomain)
356   Если (PreviousIndex != NextIndex && !FMath::IsNearlyEqual(PreviousInputKey, NextInputKey))
358     Объявляет — const float Alpha = (InputKey - PreviousInputKey) / (NextInputKey - PreviousInputKey);
359     Объявляет — TStaticArray<TPair<PCGMetadataEntryKey, float>, 2> Coefficients;
360     Записывает в Coefficients[0] значение {EntryKeys[PreviousIndex], 1.0f - Alpha}
361     Записывает в Coefficients[1] значение {EntryKeys[NextIndex], Alpha}
362     Вызывает OutMetadataDomain->ComputeWeightedAttribute(OutEntryKey, Coefficients, MetadataDomain)
366 Если (const TArray<FName>& ChannelNames = SplineStruct.GetAttributeChannelNames(); ChannelNames.Num() > 0)
368   Вызывает OutMetadataDomain->InitializeOnSet(OutEntryKey)
371   Перебор — for (const FName& ChannelName : ChannelNames)
373     Если (FPCGMetadataAttribute<float>* UserAttribute = OutMetadataDomain->FindOrCreateAttribute<float>(ChannelName, /*DefaultValue=*/0.f))
375       Вызывает UserAttribute->SetValue(OutEntryKey, SplineStruct.GetAttributeValue(InputKey, ChannelName))
```

<a id="sym-564680"></a>

## UPCGSplineData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 381 · function

```
TUniquePtr<IPCGAttributeAccessor> UPCGSplineData::CreateStaticAccessor(const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 381–460

```
383 Объявляет — static const FStructProperty* PCGSplineStructProperty = CastFieldChecked<FStructProperty>(UPCGSplineData::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPCGSplineData, SplineStruct)));
385 Объявляет — const FName DomainName = InSelector.GetDomainName();
387 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property && (DomainName.IsNone() || DomainName == PCGSplineData::ControlPointDomainName))
389   Объявляет — const FName PropertyName = InSelector.GetName();
391   Если (PropertyName == TEXT("Position"))
393     Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::Location, /*bWorldCoordinates=*/true>>(PCGSplineStructProperty)
395   Иначе
395     Если (PropertyName == TEXT("LocalPosition"))
397       Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::Location, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
399     Иначе
399       Если (PropertyName == TEXT("Rotation"))
401         Возвращает MakeUnique<FPCGControlPointsAccessor<FQuat, EPCGControlPointsAccessorTarget::Rotation, /*bWorldCoordinates=*/true>>(PCGSplineStructProperty)
403       Иначе
403         Если (PropertyName == TEXT("LocalRotation"))
405           Возвращает MakeUnique<FPCGControlPointsAccessor<FQuat, EPCGControlPointsAccessorTarget::Rotation, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
407         Иначе
407           Если (PropertyName == TEXT("Scale"))
409             Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::Scale, /*bWorldCoordinates=*/true>>(PCGSplineStructProperty)
411           Иначе
411             Если (PropertyName == TEXT("LocalScale"))
413               Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::Scale, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
415             Иначе
415               Если (PropertyName == TEXT("Transform"))
417                 Возвращает MakeUnique<FPCGControlPointsAccessor<FTransform, EPCGControlPointsAccessorTarget::Transform, /*bWorldCoordinates=*/true>>(PCGSplineStructProperty)
419               Иначе
419                 Если (PropertyName == TEXT("LocalTransform"))
421                   Возвращает MakeUnique<FPCGControlPointsAccessor<FTransform, EPCGControlPointsAccessorTarget::Transform, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
423                 Иначе
423                   Если (PropertyName == TEXT("ArriveTangent"))
425                     Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::ArriveTangent, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
427                   Иначе
427                     Если (PropertyName == TEXT("LeaveTangent"))
429                       Возвращает MakeUnique<FPCGControlPointsAccessor<FVector, EPCGControlPointsAccessorTarget::LeaveTangent, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
431                     Иначе
431                       Если (PropertyName == TEXT("InterpType"))
433                         Возвращает MakeUnique<FPCGControlPointsAccessor<FPCGEnumPropertyAccessor::Type, EPCGControlPointsAccessorTarget::InterpMode, /*bWorldCoordinates=*/false>>(PCGSplineStructProperty)
436   Если (!bQuiet)
438     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FailCreateAccessor", "Property {0} is not valid for a control point."), FText::FromName(PropertyName)))
441 Иначе
441   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Property && DomainName == PCGDataConstants::DataDomainName)
443     Объявляет — const FName PropertyName = InSelector.GetName();
445     Если (PropertyName == TEXT("SplineTransform"))
447       Возвращает MakeUnique<FPCGSplineAccessorV2<FTransform, EPCGSplineDataProperties::SplineTransform>>(PCGSplineStructProperty)
449     Иначе
449       Если (PropertyName == TEXT("IsClosed"))
451         Возвращает MakeUnique<FPCGSplineAccessorV2<bool, EPCGSplineDataProperties::IsClosed>>(PCGSplineStructProperty)
453       Иначе
453         Если (PropertyName == TEXT("Length"))
455           Возвращает MakeUnique<FPCGSplineAccessorV2<double, EPCGSplineDataProperties::Length>>(PCGSplineStructProperty)
459 Возвращает {}
```

<a id="sym-564681"></a>

## UPCGSplineData::CreateAccessorKeys

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 462 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGSplineData::CreateAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 462–486

```
464 Объявляет — const EPCGAttributePropertySelection Selection = InSelector.GetSelection();
465 Объявляет — const FPCGMetadataDomainID DomainID = GetMetadataDomainIDFromSelector(InSelector);
468 Если (DomainID == PCGMetadataDomainID::Data && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
470   Возвращает MakeUnique<FPCGAttributeAccessorKeysSplineData>(this, /*bInGlobalData=*/true)
474 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
476   Возвращает MakeUnique<FPCGAttributeAccessorKeysSplineData>(this, /*bInGlobalData=*/false)
480 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && Selection == EPCGAttributePropertySelection::Attribute)
482   Возвращает MakeUnique<FPCGAttributeAccessorKeysSplineDataEntries>(this)
485 Возвращает {}
```

<a id="sym-564682"></a>

## UPCGSplineData::CreateConstAccessorKeys

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 488 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGSplineData::CreateConstAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet) const
```

AST · строки 488–512

```
490 Объявляет — const EPCGAttributePropertySelection Selection = InSelector.GetSelection();
491 Объявляет — const FPCGMetadataDomainID DomainID = GetMetadataDomainIDFromSelector(InSelector);
494 Если (DomainID == PCGMetadataDomainID::Data && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
496   Возвращает MakeUnique<const FPCGAttributeAccessorKeysSplineData>(this, /*bInGlobalData=*/true)
500 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && (Selection == EPCGAttributePropertySelection::Property || Selection == EPCGAttributePropertySelection::ExtraProperty))
502   Возвращает MakeUnique<const FPCGAttributeAccessorKeysSplineData>(this, /*bInGlobalData=*/false)
506 Если ((DomainID.IsDefault() || DomainID == PCGMetadataDomainID::Elements) && Selection == EPCGAttributePropertySelection::Attribute)
508   Возвращает MakeUnique<const FPCGAttributeAccessorKeysSplineDataEntries>(this)
511 Возвращает {}
```

<a id="sym-564683"></a>

## UPCGSplineData::GetSplineAccessorMethods

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 514 · function

```
FPCGAttributeAccessorMethods UPCGSplineData::GetSplineAccessorMethods()
```

AST · строки 514–556

```
516 Объявляет — auto CreateAccessorFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessor> { return CreateStaticAccessor(InSelector, bQuiet); };
521 Объявляет — auto CreateConstAccessorFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessor> { return CreateStaticAccessor(InSelector, bQuiet); };
526 Объявляет — auto CreateAccessorKeysFunc = [](UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<IPCGAttributeAccessorKeys> { return CastChecked<UPCGSplineData>(InData)->CreateAccessorKeys(InSelector, bQuiet); };
531 Объявляет — auto CreateConstAccessorKeysFunc = [](const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet) -> TUniquePtr<const IPCGAttributeAccessorKeys> { return CastChecked<UPCGSplineData>(InData)->CreateConstAccessorKeys(InSelector, bQuiet); };
536 Объявляет — FPCGAttributeAccessorMethods Methods { .CreateAccessorFunc = CreateAccessorFunc, .CreateConstAccessorFunc = CreateConstAccessorFunc, .CreateAccessorKeysFunc = CreateAccessorKeysFunc, .CreateConstAccessorKeysFunc = CreateConstAccessorKeysFunc };
544 Ветка препроцессора — #if WITH_EDITOR
545   Объявляет — TArray<FText, TInlineAllocator<2>> Menus = {LOCTEXT("ControlPointSelectorMenuEntry", "Spline")};
546   Объявляет — FText& SubMenu = Menus.Emplace_GetRef();
548   Записывает в SubMenu значение LOCTEXT("ControlPointSelectorMenuEntryPoints", "Control Points")
549   Вызывает Methods.FillSelectorMenuEntryFromEnum<EPCGSplineStructProperties>(Menus)
551   Записывает в SubMenu значение LOCTEXT("ControlPointSelectorMenuEntryGlobal", "Global")
552   Вызывает Methods.FillSelectorMenuEntryFromEnum<EPCGSplineDataProperties>(Menus)
555 Возвращает Methods
```

<a id="sym-564684"></a>

## UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0102

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 517 · function

```
TUniquePtr<IPCGAttributeAccessor> UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0102(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — []
518 Возвращает CreateStaticAccessor(InSelector, bQuiet)
```

<a id="sym-564685"></a>

## UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0202

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 522 · function

```
TUniquePtr<const IPCGAttributeAccessor> UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0202(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — []
523 Возвращает CreateStaticAccessor(InSelector, bQuiet)
```

<a id="sym-564686"></a>

## UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0302

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 527 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0302(UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — []
528 Возвращает CastChecked<UPCGSplineData>(InData)->CreateAccessorKeys(InSelector, bQuiet)
```

<a id="sym-564687"></a>

## UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0402

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 532 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGSplineData::GetSplineAccessorMethods::__anon922c756b0402(const UPCGData* InData, const FPCGAttributePropertySelector& InSelector, bool bQuiet)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — []
533 Возвращает CastChecked<UPCGSplineData>(InData)->CreateConstAccessorKeys(InSelector, bQuiet)
```

<a id="sym-564688"></a>

## UPCGSplineData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 558 · function

```
const UPCGPointData * UPCGSplineData::CreatePointData(FPCGContext * Context) const
```

AST · строки 558–563

```
560 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSplineData::CreatePointData)
562 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564689"></a>

## UPCGSplineData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 565 · function

```
const UPCGPointArrayData * UPCGSplineData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 565–570

```
567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSplineData::CreatePointArrayData)
569 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564690"></a>

## UPCGSplineData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 572 · function

```
const UPCGBasePointData * UPCGSplineData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 572–587

```
574 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
576 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
577 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
578 Вызывает Data->InitializeFromDataWithParams(InitializeFromDataParams)
580 Объявляет — FPCGSplineSamplerParams SamplerParams;
581 Записывает в SamplerParams.Mode значение EPCGSplineSamplingMode::Distance
583 Вызывает PCGSplineSamplerHelpers::SampleLineData(Context, this, /*InBoundingShape=*/nullptr, /*InProjectionTarget=*/nullptr, /*InProjectionParams=*/{}, SamplerParams, Data)
584 Вызывает UE_LOGF(LogPCG, Verbose, "Spline generated %d points", Data->GetNumPoints())
586 Возвращает Data
```

<a id="sym-564691"></a>

## UPCGSplineData::GetSplinePoints

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 589 · function

```
TArray<FSplinePoint> UPCGSplineData::GetSplinePoints() const
```

AST · строки 589–610

```
591 Объявляет — const FInterpCurveVector& ControlPointsPosition = SplineStruct.GetSplinePointsPosition();
592 Объявляет — const FInterpCurveQuat& ControlPointsRotation = SplineStruct.GetSplinePointsRotation();
593 Объявляет — const FInterpCurveVector& ControlPointsScale = SplineStruct.GetSplinePointsScale();
595 Объявляет — TArray<FSplinePoint> ControlPoints;
596 Вызывает ControlPoints.Reserve(ControlPointsPosition.Points.Num())
598 Цикл — for (int i = 0; i < ControlPointsPosition.Points.Num(); ++i)
600   Вызывает ControlPoints.Emplace(ControlPointsPosition.Points[i].InVal, ControlPointsPosition.Points[i].OutVal, ControlPointsPosition.Points[i].ArriveTangent, ControlPointsPosition.Points[i].LeaveTangent, ControlPointsRotation.Points[i].OutVal.Rotator(), ControlPointsScale.Points[i].OutVal, ConvertInterpCurveModeToSplinePointType(ControlPointsPosition.Points[i].InterpMode))
609 Возвращает ControlPoints
```

<a id="sym-564692"></a>

## UPCGSplineData::GetMetadataEntryKeysForSplinePoints

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 612 · function

```
TArray<int64> UPCGSplineData::GetMetadataEntryKeysForSplinePoints() const
```

AST · строки 612–615

```
614 Возвращает TArray<int64>(SplineStruct.GetConstControlPointsEntryKeys())
```

<a id="sym-564693"></a>

## UPCGSplineData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 617 · function

```
FBox UPCGSplineData::GetBounds() const
```

AST · строки 617–620

```
619 Возвращает CachedBounds
```

<a id="sym-564694"></a>

## UPCGSplineData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 622 · function

```
bool UPCGSplineData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 622–651

```
629 Объявляет — const FVector InPosition = InTransform.GetLocation();
630 Объявляет — float NearestPointKey = SplineStruct.FindInputKeyClosestToWorldLocation(InPosition);
631 Объявляет — FTransform NearestTransform = SplineStruct.GetTransformAtSplineInputKey(NearestPointKey, ESplineCoordinateSpace::World, true);
632 Объявляет — FVector LocalPoint = NearestTransform.InverseTransformPosition(InPosition);
636 Объявляет — float Distance = LocalPoint.Length();
637 Если (Distance > 1.0f)
639   Возвращает false
641 Иначе
643   Записывает в OutPoint.Transform значение InTransform
644   Вызывает OutPoint.SetLocalBounds(InBounds)
645   Записывает в OutPoint.Density значение 1.0f - Distance
647   Вызывает WriteMetadataToPoint(NearestPointKey, OutPoint, OutMetadata)
649   Возвращает true
```

<a id="sym-564695"></a>

## UPCGSplineData::ProjectOn

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 653 · function

```
UPCGSpatialData * UPCGSplineData::ProjectOn(FPCGContext * InContext,const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams) const
```

AST · строки 653–665

```
655 Если (InOther->GetDimension() == 2)
657   Объявляет — UPCGSplineProjectionData* SplineProjectionData = FPCGContext::NewObject_AnyThread<UPCGSplineProjectionData>(InContext);
658   Вызывает SplineProjectionData->Initialize(this, InOther, InParams)
659   Возвращает SplineProjectionData
661 Иначе
663   Возвращает Super::ProjectOn(InContext, InOther, InParams)
```

<a id="sym-564696"></a>

## UPCGSplineData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 667 · function

```
UPCGSpatialData * UPCGSplineData::CopyInternal(FPCGContext * Context) const
```

AST · строки 667–674

```
669 Объявляет — UPCGSplineData* NewSplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(Context);
671 Вызывает CopySplineData(NewSplineData)
673 Возвращает NewSplineData
```

<a id="sym-564697"></a>

## UPCGSplineData::CopySplineData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 676 · function

```
void UPCGSplineData::CopySplineData(UPCGSplineData * InCopy) const
```

AST · строки 676–680

```
678 Записывает в InCopy->SplineStruct значение SplineStruct
679 Записывает в InCopy->CachedBounds значение CachedBounds
```

<a id="sym-564698"></a>

## UPCGSplineProjectionData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 682 · function

```
bool UPCGSplineProjectionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 682–749

```
687 Если (!ProjectionParams.bProjectPositions)
691   Возвращает Super::SamplePoint(InTransform, InBounds, OutPoint, OutMetadata)
697 Объявляет — const FVector InPosition = InTransform.GetLocation();
698 Вызывает check(GetSpline())
699 Объявляет — const FPCGSplineStruct& Spline = GetSpline()->SplineStruct;
700 Вызывает check(GetSurface())
701 Объявляет — const FVector& SurfaceNormal = GetSurface()->GetNormal();
704 Объявляет — const FTransform LocalTransform = InTransform * Spline.GetTransform().Inverse();
705 Объявляет — FVector2D LocalPosition2D = Project(LocalTransform.GetLocation());
706 Объявляет — float Dummy;
708 Объявляет — float NearestInputKey = ProjectedPosition.InaccurateFindNearest(LocalPosition2D, Dummy);
714 Объявляет — const FVector NearestPointOnSpline = Spline.GetLocationAtSplineInputKey(NearestInputKey, ESplineCoordinateSpace::World);
715 Объявляет — const FVector PointOnLine = FMath::ClosestPointOnInfiniteLine(InPosition, InPosition + SurfaceNormal, NearestPointOnSpline);
722 Объявляет — FPCGPoint SplinePoint;
723 Если (GetSpline()->SamplePoint(FTransform(PointOnLine), InBounds, SplinePoint, OutMetadata))
725   Объявляет — FPCGPoint SurfacePoint;
726   Если (GetSurface()->SamplePoint(InTransform, InBounds, SurfacePoint, OutMetadata))
728     Записывает в OutPoint значение SplinePoint
730     Вызывает ApplyProjectionResult(SurfacePoint, OutPoint)
732     Если (OutMetadata)
734       Если (SplinePoint.MetadataEntry != PCGInvalidEntryKey && SurfacePoint.MetadataEntry != PCGInvalidEntryKey)
736         Вызывает OutMetadata->MergePointAttributesSubset(SplinePoint, OutMetadata, GetSpline()->Metadata, SurfacePoint, OutMetadata, GetSurface()->Metadata, OutPoint, ProjectionParams.AttributeMergeOperation)
738       Иначе
738         Если (SurfacePoint.MetadataEntry != PCGInvalidEntryKey)
740           Записывает в OutPoint.MetadataEntry значение SurfacePoint.MetadataEntry
744     Возвращает true
748 Возвращает false
```

<a id="sym-564699"></a>

## UPCGSplineProjectionData::Project

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 751 · function

```
FVector2D UPCGSplineProjectionData::Project(const FVector & InVector) const
```

AST · строки 751–782

```
753 Вызывает check(GetSurface())
754 Объявляет — const FVector& SurfaceNormal = GetSurface()->GetNormal();
755 Объявляет — FVector Projection = InVector - InVector.ProjectOnToNormal(SurfaceNormal);
758 Объявляет — int BiggestCoordinateAxis = 0;
759 Объявляет — FVector::FReal BiggestCoordinate = FMath::Abs(SurfaceNormal[BiggestCoordinateAxis]);
760 Цикл — for (int Axis = 1; Axis < 3; ++Axis)
762   Объявляет — FVector::FReal AbsoluteCoordinateValue = FMath::Abs(SurfaceNormal[Axis]);
763   Если (AbsoluteCoordinateValue > BiggestCoordinate)
765     Записывает в BiggestCoordinate значение AbsoluteCoordinateValue
766     Записывает в BiggestCoordinateAxis значение Axis
771 Объявляет — FVector2D Projection2D;
772 Объявляет — int AxisIndex = 0;
773 Цикл — for (int Axis = 0; Axis < 3; ++Axis)
775   Если (Axis != BiggestCoordinateAxis)
777     Записывает в Projection2D[AxisIndex++] значение Projection[Axis]
781 Возвращает Projection2D
```

<a id="sym-564700"></a>

## UPCGSplineProjectionData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 784 · function

```
void UPCGSplineProjectionData::Initialize(const UPCGSplineData * InSourceSpline,const UPCGSpatialData * InTargetSurface,const FPCGProjectionParams & InParams)
```

AST · строки 784–813

```
786 Вызывает Super::Initialize(InSourceSpline, InTargetSurface, InParams)
788 Вызывает check(GetSurface())
789 Объявляет — const FVector& SurfaceNormal = GetSurface()->GetNormal();
791 Если (GetSpline())
793   Объявляет — const FInterpCurveVector& SplinePosition = GetSpline()->SplineStruct.GetSplinePointsPosition();
796   Записывает в ProjectedPosition.bIsLooped значение SplinePosition.bIsLooped
797   Записывает в ProjectedPosition.LoopKeyOffset значение SplinePosition.LoopKeyOffset
799   Вызывает ProjectedPosition.Points.Reserve(SplinePosition.Points.Num())
801   Перебор — for (const FInterpCurvePoint<FVector>& SplinePoint : SplinePosition.Points)
803     Объявляет — FInterpCurvePoint<FVector2D>& ProjectedPoint = ProjectedPosition.Points.Emplace_GetRef();
805     Записывает в ProjectedPoint.InVal значение SplinePoint.InVal
806     Записывает в ProjectedPoint.OutVal значение Project(SplinePoint.OutVal)
808     Записывает в ProjectedPoint.ArriveTangent значение Project(SplinePoint.ArriveTangent).GetSafeNormal()
809     Записывает в ProjectedPoint.LeaveTangent значение Project(SplinePoint.LeaveTangent).GetSafeNormal()
810     Записывает в ProjectedPoint.InterpMode значение SplinePoint.InterpMode
```

<a id="sym-564701"></a>

## UPCGSplineProjectionData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 815 · function

```
void UPCGSplineProjectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

Передаёт управление AddUIDToCrc с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 815–819

```
818 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564702"></a>

## UPCGSplineProjectionData::GetSpline

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 821 · function

```
const UPCGSplineData * UPCGSplineProjectionData::GetSpline() const
```

AST · строки 821–824

```
823 Возвращает Cast<const UPCGSplineData>(Source)
```

<a id="sym-564703"></a>

## UPCGSplineProjectionData::GetSurface

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 826 · function

```
const UPCGSpatialData * UPCGSplineProjectionData::GetSurface() const
```

AST · строки 826–829

```
828 Возвращает Target
```

<a id="sym-564704"></a>

## UPCGSplineProjectionData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSplineData.cpp, строка 831 · function

```
UPCGSpatialData * UPCGSplineProjectionData::CopyInternal(FPCGContext * Context) const
```

AST · строки 831–840

```
833 Объявляет — UPCGSplineProjectionData* NewProjectionData = FPCGContext::NewObject_AnyThread<UPCGSplineProjectionData>(Context);
835 Вызывает CopyBaseProjectionClass(NewProjectionData)
837 Записывает в NewProjectionData->ProjectedPosition значение ProjectedPosition
839 Возвращает NewProjectionData
```

<a id="sym-564705"></a>

## UPCGSplineInteriorSurfaceData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 15 · function

```
void UPCGSplineInteriorSurfaceData::Initialize(FPCGContext * Context,const UPCGSplineData * InSplineData)
```

AST · строки 15–23

```
17 Вызывает check(InSplineData)
19 Вызывает InitializeFromData(InSplineData)
20 Записывает в SplineStruct значение InSplineData->SplineStruct
22 Вызывает CacheData(Context)
```

<a id="sym-564706"></a>

## UPCGSplineInteriorSurfaceData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 25 · function

```
void UPCGSplineInteriorSurfaceData::PostLoad()
```

AST · строки 25–29

```
27 Вызывает Super::PostLoad()
28 Вызывает CacheData(nullptr)
```

<a id="sym-564707"></a>

## UPCGSplineInteriorSurfaceData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 31 · function

```
void UPCGSplineInteriorSurfaceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 31–44

```
33 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
35 Если (Metadata)
37   Вызывает Metadata->AddToCrc(Ar, bFullDataCrc)
40 Объявляет — FString ClassName = StaticClass()->GetPathName();
41 Операция — Ar << ClassName
43 Операция — Ar << SplineStruct
```

<a id="sym-564708"></a>

## UPCGSplineInteriorSurfaceData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 46 · function

```
bool UPCGSplineInteriorSurfaceData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 46–70

```
48 Если (!PointInsidePolygon(InTransform, InBounds))
50   Возвращает false
53 Объявляет — const FVector InLocation = InTransform.GetLocation();
56 Объявляет — const FVector::FReal ProjectionHeight = PCGSplineSamplerHelpers::ProjectOntoSplineInteriorSurface(CachedSplinePoints, InLocation);
57 Объявляет — const FVector::FReal SampleMinHeight = InLocation.Z + InBounds.Min.Z;
58 Объявляет — const FVector::FReal SampleMaxHeight = InLocation.Z + InBounds.Max.Z;
61 Если (SampleMinHeight > ProjectionHeight || SampleMaxHeight < ProjectionHeight)
63   Возвращает false
66 Операция — new(&OutPoint) FPCGPoint(InTransform, /*Density=*/1.0f, /*Seed=*/0)
67 Вызывает OutPoint.SetLocalBounds(InBounds)
69 Возвращает true
```

<a id="sym-564709"></a>

## UPCGSplineInteriorSurfaceData::ProjectPoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 72 · function

```
bool UPCGSplineInteriorSurfaceData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 72–101

```
74 Если (!PointInsidePolygon(InTransform, InBounds))
76   Возвращает false
79 Объявляет — FTransform ProjectedTransform = InTransform;
80 Объявляет — const FVector InLocation = InTransform.GetLocation();
81 Объявляет — const FVector::FReal ProjectionHeight = (InParams.bProjectPositions || InParams.bProjectRotations) ? PCGSplineSamplerHelpers::ProjectOntoSplineInteriorSurface(CachedSplinePoints, InLocation) : 0.0f;
83 Если (InParams.bProjectPositions)
86   Вызывает ProjectedTransform.SetLocation(FVector(InLocation.X, InLocation.Y, ProjectionHeight))
89 Если (InParams.bProjectRotations)
92   Объявляет — float OutDistanceSquared, OutSegment;
93   Объявляет — const float NearestSplineKey = SplineStruct.GetSplinePointsPosition().FindNearest(FVector(InLocation.X, InLocation.Y, ProjectionHeight), OutDistanceSquared, OutSegment);
94   Вызывает ProjectedTransform.SetRotation(SplineStruct.GetQuaternionAtSplineInputKey(NearestSplineKey, ESplineCoordinateSpace::Local))
97 Операция — new(&OutPoint) FPCGPoint(ProjectedTransform, /*Density=*/1.0f, /*Seed=*/0)
98 Вызывает OutPoint.SetLocalBounds(InBounds)
100 Возвращает true
```

<a id="sym-564710"></a>

## UPCGSplineInteriorSurfaceData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 103 · function

```
const UPCGPointData * UPCGSplineInteriorSurfaceData::CreatePointData(FPCGContext * Context) const
```

AST · строки 103–106

```
105 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()))
```

<a id="sym-564711"></a>

## UPCGSplineInteriorSurfaceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 108 · function

```
const UPCGPointArrayData * UPCGSplineInteriorSurfaceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 108–111

```
110 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()))
```

<a id="sym-564712"></a>

## UPCGSplineInteriorSurfaceData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 113 · function

```
const UPCGBasePointData * UPCGSplineInteriorSurfaceData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 113–132

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSplineData::CreatePointData)
117 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
118 Вызывает Data->InitializeFromData(this)
120 Объявляет — FPCGSplineSamplerParams SamplerParams;
121 Записывает в SamplerParams.Dimension значение EPCGSplineSamplingDimension::OnInterior
122 Записывает в SamplerParams.bProjectOntoSurface значение true
124 Объявляет — UPCGSplineData* SplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(Context);
125 Вызывает SplineData->Initialize(SplineStruct)
128 Вызывает PCGSplineSamplerHelpers::SampleInteriorData(Context, SplineData, /*InBoundingShape=*/nullptr, /*InProjectionTarget=*/nullptr, /*InProjectionParams=*/{}, SamplerParams, Data)
129 Вызывает UE_LOGF(LogPCG, Verbose, "SplineInteriorSurface generated %d points.", Data->GetNumPoints())
131 Возвращает Data
```

<a id="sym-564713"></a>

## UPCGSplineInteriorSurfaceData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 134 · function

```
UPCGSpatialData * UPCGSplineInteriorSurfaceData::CopyInternal(FPCGContext * Context) const
```

AST · строки 134–148

```
136 Объявляет — UPCGSplineInteriorSurfaceData* NewData = FPCGContext::NewObject_AnyThread<UPCGSplineInteriorSurfaceData>(Context);
138 Вызывает CopyBaseSurfaceData(NewData)
139 Записывает в NewData->SplineStruct значение SplineStruct
140 Записывает в NewData->CachedBounds значение CachedBounds
141 Записывает в NewData->CachedSplinePoints значение CachedSplinePoints
142 Записывает в NewData->CachedPolygon2D значение CachedPolygon2D
143 Ветка препроцессора — #if WITH_EDITOR
144   Записывает в NewData->bNeedsToCache значение false
147 Возвращает NewData
```

<a id="sym-564714"></a>

## UPCGSplineInteriorSurfaceData::CacheData

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 150 · function

```
void UPCGSplineInteriorSurfaceData::CacheData(FPCGContext * Context)
```

AST · строки 150–200

```
152 Ветка препроцессора — #if WITH_EDITOR
153   Записывает в bNeedsToCache значение false
156 Записывает в CachedBounds значение SplineStruct.GetBounds()
160 Объявляет — FVector SplinePointsRadius = FVector::ZeroVector;
161 Объявляет — const FInterpCurveVector& SplineScales = SplineStruct.GetSplinePointsScale();
162 Перебор — for (const FInterpCurvePoint<FVector>& SplineScale : SplineScales.Points)
164   Записывает в SplinePointsRadius значение FVector::Max(SplinePointsRadius, SplineScale.OutVal.GetAbs())
167 Записывает в CachedBounds значение CachedBounds.ExpandBy(SplinePointsRadius, SplinePointsRadius)
168 Записывает в CachedBounds значение CachedBounds.TransformBy(SplineStruct.Transform)
170 Объявляет — FPCGSplineSamplerParams SamplerParams;
171 Записывает в SamplerParams.Mode значение EPCGSplineSamplingMode::Subdivision
172 Записывает в SamplerParams.SubdivisionsPerSegment значение 5
174 Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(Context);
175 Объявляет — UPCGSplineData* SplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(Context);
176 Вызывает SplineData->Initialize(SplineStruct)
180 Вызывает PCGSplineSamplerHelpers::SampleLineData(Context, SplineData, /*InBoundingShape=*/nullptr, /*InProjectionTarget=*/nullptr, /*InProjectionParams=*/{}, SamplerParams, PointData)
183 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = PointData->GetConstTransformValueRange();
185 Объявляет — TArray<FVector2D> SplinePoints2D;
186 Вызывает SplinePoints2D.Reserve(TransformRange.Num())
187 Вызывает CachedSplinePoints.Reserve(TransformRange.Num())
189 Перебор — for (const FTransform& PointTransform : TransformRange)
191   Вызывает CachedSplinePoints.Add(PointTransform.GetLocation())
192   Вызывает SplinePoints2D.Add(FVector2D(PointTransform.GetLocation()))
195 Записывает в CachedPolygon2D значение UE::Geometry::FPolygon2d(MoveTemp(SplinePoints2D))
196 Если (CachedPolygon2D.IsClockwise())
198   Вызывает CachedPolygon2D.Reverse()
```

<a id="sym-564715"></a>

## UPCGSplineInteriorSurfaceData::PointInsidePolygon

Plugins/PCG/Source/PCG/Private/Data/PCGSplineInteriorSurfaceData.cpp, строка 202 · function

```
bool UPCGSplineInteriorSurfaceData::PointInsidePolygon(const FTransform & InTransform,const FBox & InBounds) const
```

AST · строки 202–231

```
204 Ветка препроцессора — #if WITH_EDITOR
205   Вызывает check(!bNeedsToCache)
208 Объявляет — FBox TransformedBounds;
209 Если (InTransform.IsRotationNormalized())
211   Записывает в TransformedBounds значение InBounds.TransformBy(InTransform)
213 Иначе
215   Объявляет — FTransform TranslationAndScale = InTransform;
216   Вызывает TranslationAndScale.SetRotation(FQuat::Identity)
217   Записывает в TransformedBounds значение InBounds.TransformBy(TranslationAndScale)
221 Если (CachedBounds.ComputeSquaredDistanceToBox(TransformedBounds) > 0.0)
223   Возвращает false
226 Объявляет — const FVector PointLocation = InTransform.GetLocation();
230 Возвращает PCGSplineSamplerHelpers::PointInsidePolygon2D(CachedPolygon2D, FVector2D(PointLocation))
```

<a id="sym-564716"></a>

## PCGSplineStruct::UpperBound

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 19 · function

```
int32 PCGSplineStruct::UpperBound(const TArray<FInterpCurvePoint<FVector>> & SplinePoints,float Value)
```

AST · строки 19–39

```
21 Объявляет — int32 Count = SplinePoints.Num();
22 Объявляет — int32 First = 0;
24 Цикл с условием — while (Count > 0)
26   Объявляет — const int32 Middle = Count / 2;
27   Если (Value >= SplinePoints[First + Middle].InVal)
29     Обновляет First операцией += с Middle + 1
30     Обновляет Count операцией -= с Middle + 1
32   Иначе
34     Записывает в Count значение Middle
38 Возвращает First
```

<a id="sym-564717"></a>

## PCGSplineStruct::CalcBounds

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 42 · function

```
FBoxSphereBounds PCGSplineStruct::CalcBounds(const FSplineCurves & SplineCurves,bool bClosedLoop,const FTransform & LocalToWorld)
```

AST · строки 42–86

```
53 Объявляет — const int32 NumPoints = SplineCurves.Position.Points.Num();
54 Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
56 Объявляет — FVector Min(WORLD_MAX);
57 Объявляет — FVector Max(-WORLD_MAX);
58 Если (NumSegments > 0)
60   Цикл — for (int32 Index = 0; Index < NumSegments; Index++)
62     Объявляет — const bool bLoopSegment = (Index == NumPoints - 1);
63     Объявляет — const int32 NextIndex = bLoopSegment ? 0 : Index + 1;
64     Объявляет — const FInterpCurvePoint<FVector>& ThisInterpPoint = SplineCurves.Position.Points[Index];
65     Объявляет — FInterpCurvePoint<FVector> NextInterpPoint = SplineCurves.Position.Points[NextIndex];
66     Если (bLoopSegment)
68       Записывает в NextInterpPoint.InVal значение ThisInterpPoint.InVal + SplineCurves.Position.LoopKeyOffset
71     Вызывает CurveVectorFindIntervalBounds(ThisInterpPoint, NextInterpPoint, Min, Max)
74 Иначе
74   Если (NumPoints == 1)
76     Записывает в Min значение Max = SplineCurves.Position.Points[0].OutVal
78   Иначе
80     Записывает в Min значение FVector::ZeroVector
81     Записывает в Max значение FVector::ZeroVector
84 Возвращает FBoxSphereBounds(FBox(Min, Max).TransformBy(LocalToWorld))
```

<a id="sym-564718"></a>

## PCGSplineStruct::CalcBounds

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 89 · function

```
FBoxSphereBounds PCGSplineStruct::CalcBounds(const FSpline & Spline,bool bClosedLoop,const FTransform & LocalToWorld)
```

AST · строки 89–142

```
100 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
102 Если (!TangentSpline)
104   Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
105   Возвращает FBoxSphereBounds()
108 Объявляет — const int32 NumPoints = TangentSpline->GetSpline().GetNumPoints();
109 Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
110 Объявляет — const FInterpCurveVector& SplinePoints = TangentSpline->GetSplinePointsPosition();
112 Объявляет — FVector Min(WORLD_MAX);
113 Объявляет — FVector Max(-WORLD_MAX);
114 Если (NumSegments > 0)
116   Цикл — for (int32 Index = 0; Index < NumSegments; Index++)
118     Объявляет — const bool bLoopSegment = (Index == NumPoints - 1);
119     Объявляет — const int32 NextIndex = bLoopSegment ? 0 : Index + 1;
120     Объявляет — const FInterpCurvePoint<FVector>& ThisInterpPoint = SplinePoints.Points[Index];
121     Объявляет — FInterpCurvePoint<FVector> NextInterpPoint = SplinePoints.Points[NextIndex];
122     Если (bLoopSegment)
124       Записывает в NextInterpPoint.InVal значение ThisInterpPoint.InVal + SplinePoints.LoopKeyOffset
127     Вызывает CurveVectorFindIntervalBounds(ThisInterpPoint, NextInterpPoint, Min, Max)
130 Иначе
130   Если (NumPoints == 1)
132     Записывает в Min значение Max = SplinePoints.Points[0].OutVal
134   Иначе
136     Записывает в Min значение FVector::ZeroVector
137     Записывает в Max значение FVector::ZeroVector
140 Возвращает FBoxSphereBounds(FBox(Min, Max).TransformBy(LocalToWorld))
```

<a id="sym-564719"></a>

## FPCGSplineStruct::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 145 · function

```
void FPCGSplineStruct::Initialize(const USplineComponent * InSplineComponent)
```

AST · строки 145–161

```
147 Вызывает check(InSplineComponent)
149 Записывает в WarninglessSplineCurves() значение InSplineComponent->GetSplineCurves()
150 Записывает в Spline значение InSplineComponent->GetSpline()
152 Записывает в Transform значение InSplineComponent->GetComponentTransform()
153 Записывает в DefaultUpVector значение InSplineComponent->DefaultUpVector
154 Записывает в ReparamStepsPerSegment значение InSplineComponent->ReparamStepsPerSegment
155 Записывает в bClosedLoop значение InSplineComponent->IsClosedLoop()
157 Записывает в Bounds значение InSplineComponent->Bounds
158 Записывает в LocalBounds значение InSplineComponent->CalcLocalBounds()
160 Вызывает ControlPointsEntryKeys.Empty()
```

<a id="sym-564720"></a>

## FPCGSplineStruct::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 163 · function

```
void FPCGSplineStruct::Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bIsClosedLoop,const FTransform & InTransform,TArray<PCGMetadataEntryKey> InOptionalEntryKeys)
```

AST · строки 163–198

```
165 Если (PCGSplineStruct::GUseSplineCurves)
167   Записывает в Spline значение FSpline(UE::Spline::ESplineType::Unimplemented)
169 Иначе
171   Записывает в Spline значение FSpline(UE::Spline::ESplineType::Tangent)
174 Записывает в Transform значение InTransform
175 Записывает в DefaultUpVector значение FVector::ZAxisVector
176 Записывает в ReparamStepsPerSegment значение 10
178 Записывает в bClosedLoop значение bIsClosedLoop
179 Объявляет — const bool bShouldUseOptionalEntryKeys = !InOptionalEntryKeys.IsEmpty() && InSplinePoints.Num() == InOptionalEntryKeys.Num();
180 Вызывает AddPoints(InSplinePoints, true, bShouldUseOptionalEntryKeys ? &InOptionalEntryKeys : nullptr)
182 Если (ShouldUseSplineCurves())
184   Записывает в Bounds значение PCGSplineStruct::CalcBounds(WarninglessSplineCurves(), bClosedLoop, InTransform)
185   Записывает в LocalBounds значение PCGSplineStruct::CalcBounds(WarninglessSplineCurves(), bClosedLoop, FTransform::Identity)
187 Иначе
189   Записывает в Bounds значение PCGSplineStruct::CalcBounds(Spline, bClosedLoop, InTransform)
190   Записывает в LocalBounds значение PCGSplineStruct::CalcBounds(Spline, bClosedLoop, FTransform::Identity)
193 Если (!bShouldUseOptionalEntryKeys)
196   Вызывает ControlPointsEntryKeys.Empty()
```

<a id="sym-564721"></a>

## FPCGSplineStruct::ApplyTo

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 200 · function

```
void FPCGSplineStruct::ApplyTo(USplineComponent * InSplineComponent) const
```

AST · строки 200–223

```
202 Вызывает check(InSplineComponent)
204 Вызывает InSplineComponent->ClearSplinePoints(false)
205 Вызывает InSplineComponent->SetWorldTransform(Transform)
206 Записывает в InSplineComponent->DefaultUpVector значение DefaultUpVector
207 Записывает в InSplineComponent->ReparamStepsPerSegment значение ReparamStepsPerSegment
209 Если (ShouldUseSplineCurves())
211   Вызывает InSplineComponent->SetSpline(WarninglessSplineCurves())
213 Иначе
215   Вызывает InSplineComponent->SetSpline(Spline)
218 Записывает в InSplineComponent->bStationaryEndpoints значение false
220 Вызывает InSplineComponent->SetClosedLoop(bClosedLoop)
221 Вызывает InSplineComponent->UpdateSpline()
222 Вызывает InSplineComponent->UpdateBounds()
```

<a id="sym-564722"></a>

## FPCGSplineStruct::FPCGSplineStruct

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 225 · function

```
FPCGSplineStruct::FPCGSplineStruct(const FPCGSplineStruct & Other)
```

AST · строки 225–228

```
227 Записывает в *this значение Other
```

<a id="sym-564723"></a>

## FPCGSplineStruct::FPCGSplineStruct

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 230 · function

```
FPCGSplineStruct::FPCGSplineStruct(FPCGSplineStruct && Other)
```

AST · строки 230–233

```
232 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-564724"></a>

## FPCGSplineStruct::operator =

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 235 · function

```
FPCGSplineStruct & FPCGSplineStruct::operator =(const FPCGSplineStruct & Other)
```

Границы Ctags · строки 235–251

```
237 Записывает в WarninglessSplineCurves() значение Other.WarninglessSplineCurves()
238 Записывает в Spline значение Other.Spline
240 Записывает в Transform значение Other.Transform
241 Записывает в DefaultUpVector значение Other.DefaultUpVector
242 Записывает в ReparamStepsPerSegment значение Other.ReparamStepsPerSegment
243 Записывает в bClosedLoop значение Other.bClosedLoop
245 Записывает в Bounds значение Other.Bounds
246 Записывает в LocalBounds значение Other.LocalBounds
248 Записывает в ControlPointsEntryKeys значение Other.ControlPointsEntryKeys
250 Возвращает *this
```

<a id="sym-564725"></a>

## FPCGSplineStruct::operator =

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 253 · function

```
FPCGSplineStruct & FPCGSplineStruct::operator =(FPCGSplineStruct && Other)
```

Границы Ctags · строки 253–269

```
255 Записывает в WarninglessSplineCurves() значение MoveTemp(Other.WarninglessSplineCurves())
256 Записывает в Spline значение MoveTemp(Other.Spline)
258 Записывает в Transform значение MoveTemp(Other.Transform)
259 Записывает в DefaultUpVector значение MoveTemp(Other.DefaultUpVector)
260 Записывает в ReparamStepsPerSegment значение MoveTemp(Other.ReparamStepsPerSegment)
261 Записывает в bClosedLoop значение MoveTemp(Other.bClosedLoop)
263 Записывает в Bounds значение MoveTemp(Other.Bounds)
264 Записывает в LocalBounds значение MoveTemp(Other.LocalBounds)
266 Записывает в ControlPointsEntryKeys значение MoveTemp(Other.ControlPointsEntryKeys)
268 Возвращает *this
```

<a id="sym-564726"></a>

## FPCGSplineStruct::AddPoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 271 · function

```
void FPCGSplineStruct::AddPoint(const FSplinePoint & InSplinePoint,bool bUpdateSpline,const int64 * InOptionalControlPointEntryKey)
```

AST · строки 271–323

```
273 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
275   Вызывает TangentSpline->AddPoint(InSplinePoint)
278 Объявляет — const int32 Index = PCGSplineStruct::UpperBound(WarninglessSplineCurves().Position.Points, InSplinePoint.InputKey);
280 Вызывает WarninglessSplineCurves().Position.Points.Insert(FInterpCurvePoint<FVector>( InSplinePoint.InputKey, InSplinePoint.Position, InSplinePoint.ArriveTangent, InSplinePoint.LeaveTangent, ConvertSplinePointTypeToInterpCurveMode(InSplinePoint.Type) ), Index)
288 Вызывает WarninglessSplineCurves().Rotation.Points.Insert(FInterpCurvePoint<FQuat>( InSplinePoint.InputKey, InSplinePoint.Rotation.Quaternion(), FQuat::Identity, FQuat::Identity, CIM_CurveAuto ), Index)
296 Вызывает WarninglessSplineCurves().Scale.Points.Insert(FInterpCurvePoint<FVector>( InSplinePoint.InputKey, InSplinePoint.Scale, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto ), Index)
304 Если (!ControlPointsEntryKeys.IsEmpty())
306   Вызывает ControlPointsEntryKeys.Insert(InOptionalControlPointEntryKey ? *InOptionalControlPointEntryKey : PCGInvalidEntryKey, Index)
308 Иначе
308   Если (InOptionalControlPointEntryKey)
312     Вызывает ControlPointsEntryKeys.SetNumUninitialized(GetNumberOfPoints())
313     Цикл — for (int32 i = 0; i < ControlPointsEntryKeys.Num(); ++i)
315       Записывает в ControlPointsEntryKeys[i] значение i == Index ? *InOptionalControlPointEntryKey : PCGInvalidEntryKey
319 Если (bUpdateSpline)
321   Вызывает UpdateSpline()
```

<a id="sym-564727"></a>

## FPCGSplineStruct::AddPoints

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 325 · function

```
void FPCGSplineStruct::AddPoints(const TArray<FSplinePoint> & InSplinePoints,bool bUpdateSpline,const TArray<int64> * InOptionalControlPointsEntryKeys)
```

AST · строки 325–343

```
327 Если (!ControlPointsEntryKeys.IsEmpty())
329   Вызывает ControlPointsEntryKeys.Reserve(ControlPointsEntryKeys.Num() + InSplinePoints.Num())
332 Вызывает check(!InOptionalControlPointsEntryKeys || InSplinePoints.Num() == InOptionalControlPointsEntryKeys->Num())
334 Цикл — for (int SplinePointIndex = 0; SplinePointIndex < InSplinePoints.Num(); ++SplinePointIndex)
336   Вызывает AddPoint(InSplinePoints[SplinePointIndex], false, InOptionalControlPointsEntryKeys ? &((*InOptionalControlPointsEntryKeys)[SplinePointIndex]) : nullptr)
339 Если (bUpdateSpline)
341   Вызывает UpdateSpline()
```

<a id="sym-564728"></a>

## FPCGSplineStruct::SetLocation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 345 · function

```
void FPCGSplineStruct::SetLocation(int32 Index,const FVector & InLocation)
```

AST · строки 345–353

```
347 Записывает в WarninglessSplineCurves().Position.Points[Index].OutVal значение InLocation
349 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
351   Вызывает TangentSpline->SetLocation(Index, InLocation)
```

<a id="sym-564729"></a>

## FPCGSplineStruct::GetLocation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 355 · function

```
FVector FPCGSplineStruct::GetLocation(const int32 Index) const
```

AST · строки 355–373

```
357 Объявляет — FVector Location = FVector::ZeroVector;
359 Если (ShouldUseSplineCurves())
361   Записывает в Location значение WarninglessSplineCurves().Position.Points[Index].OutVal
363 Иначе
363   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
365     Записывает в Location значение TangentSpline->GetLocation(Index)
367   Иначе
369     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
372 Возвращает Location
```

<a id="sym-564730"></a>

## FPCGSplineStruct::SetArriveTangent

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 375 · function

```
void FPCGSplineStruct::SetArriveTangent(const int32 Index,const FVector & InArriveTangent)
```

AST · строки 375–383

```
377 Записывает в WarninglessSplineCurves().Position.Points[Index].ArriveTangent значение InArriveTangent
379 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
381   Вызывает TangentSpline->SetInTangent(Index, InArriveTangent)
```

<a id="sym-564731"></a>

## FPCGSplineStruct::GetArriveTangent

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 385 · function

```
FVector FPCGSplineStruct::GetArriveTangent(const int32 Index) const
```

AST · строки 385–403

```
387 Объявляет — FVector Tangent = FVector::ZeroVector;
389 Если (ShouldUseSplineCurves())
391   Записывает в Tangent значение WarninglessSplineCurves().Position.Points[Index].ArriveTangent
393 Иначе
393   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
395     Записывает в Tangent значение TangentSpline->GetInTangent(Index)
397   Иначе
399     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
402 Возвращает Tangent
```

<a id="sym-564732"></a>

## FPCGSplineStruct::SetLeaveTangent

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 405 · function

```
void FPCGSplineStruct::SetLeaveTangent(const int32 Index,const FVector & InLeaveTangent)
```

AST · строки 405–413

```
407 Записывает в WarninglessSplineCurves().Position.Points[Index].LeaveTangent значение InLeaveTangent
409 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
411   Вызывает TangentSpline->SetOutTangent(Index, InLeaveTangent)
```

<a id="sym-564733"></a>

## FPCGSplineStruct::GetLeaveTangent

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 415 · function

```
FVector FPCGSplineStruct::GetLeaveTangent(const int32 Index) const
```

AST · строки 415–433

```
417 Объявляет — FVector Tangent = FVector::ZeroVector;
419 Если (ShouldUseSplineCurves())
421   Записывает в Tangent значение WarninglessSplineCurves().Position.Points[Index].LeaveTangent
423 Иначе
423   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
425     Записывает в Tangent значение TangentSpline->GetOutTangent(Index)
427   Иначе
429     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
432 Возвращает Tangent
```

<a id="sym-564734"></a>

## FPCGSplineStruct::SetRotation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 435 · function

```
void FPCGSplineStruct::SetRotation(int32 Index,const FQuat & InRotation)
```

AST · строки 435–443

```
437 Записывает в WarninglessSplineCurves().Rotation.Points[Index].OutVal значение InRotation
439 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
441   Вызывает TangentSpline->SetRotation(Index, InRotation)
```

<a id="sym-564735"></a>

## FPCGSplineStruct::GetRotation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 445 · function

```
FQuat FPCGSplineStruct::GetRotation(const int32 Index) const
```

AST · строки 445–463

```
447 Объявляет — FQuat Quat = FQuat::Identity;
449 Если (ShouldUseSplineCurves())
451   Записывает в Quat значение WarninglessSplineCurves().Rotation.Points[Index].OutVal
453 Иначе
453   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
455     Записывает в Quat значение TangentSpline->GetRotation(Index)
457   Иначе
459     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
462 Возвращает Quat
```

<a id="sym-564736"></a>

## FPCGSplineStruct::SetScale

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 465 · function

```
void FPCGSplineStruct::SetScale(int32 Index,const FVector & InScale)
```

AST · строки 465–473

```
467 Записывает в WarninglessSplineCurves().Scale.Points[Index].OutVal значение InScale
469 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
471   Вызывает TangentSpline->SetScale(Index, InScale)
```

<a id="sym-564737"></a>

## FPCGSplineStruct::GetScale

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 475 · function

```
FVector FPCGSplineStruct::GetScale(const int32 Index) const
```

AST · строки 475–493

```
477 Объявляет — FVector Scale = FVector::OneVector;
479 Если (ShouldUseSplineCurves())
481   Записывает в Scale значение WarninglessSplineCurves().Scale.Points[Index].OutVal
483 Иначе
483   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
485     Записывает в Scale значение TangentSpline->GetScale(Index)
487   Иначе
489     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
492 Возвращает Scale
```

<a id="sym-564738"></a>

## FPCGSplineStruct::SetSplinePointType

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 495 · function

```
void FPCGSplineStruct::SetSplinePointType(int32 Index,EInterpCurveMode Type)
```

AST · строки 495–503

```
497 Записывает в WarninglessSplineCurves().Position.Points[Index].InterpMode значение Type
499 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
501   Вызывает TangentSpline->SetSplinePointType(Index, Type)
```

<a id="sym-564739"></a>

## FPCGSplineStruct::GetSplinePointType

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 505 · function

```
EInterpCurveMode FPCGSplineStruct::GetSplinePointType(int32 Index) const
```

AST · строки 505–523

```
507 Объявляет — EInterpCurveMode Mode = CIM_Unknown;
509 Если (ShouldUseSplineCurves())
511   Записывает в Mode значение WarninglessSplineCurves().Position.Points[Index].InterpMode.GetValue()
513 Иначе
513   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
515     Записывает в Mode значение TangentSpline->GetSplinePointType(Index)
517   Иначе
519     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
522 Возвращает Mode
```

<a id="sym-564740"></a>

## FPCGSplineStruct::GetAttributeChannelNames

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 525 · function

```
const TArray<FName> & FPCGSplineStruct::GetAttributeChannelNames() const
```

Границы Ctags · строки 525–549

```
527 Если (ShouldUseSplineCurves())
529   Если (!CachedSortedAttributeChannelNames.IsEmpty())
531     Вызывает CachedSortedAttributeChannelNames.Empty()
534 Иначе
534   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
536     Если (TArray<FName> Channels = TangentSpline->GetAttributeChannelNamesByValueType<float>(); Channels.Num() != CachedSortedAttributeChannelNames.Num())
538       Вызывает Channels.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
541       Если (PCG::TScopeLock ScopeLock(Lock); Channels.Num() != CachedSortedAttributeChannelNames.Num())
543         Записывает в CachedSortedAttributeChannelNames значение MoveTemp(Channels)
548 Возвращает CachedSortedAttributeChannelNames
```

<a id="sym-564741"></a>

## FPCGSplineStruct::GetAttributeChannelNames::__anon58b425f60102

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 539 · function

```
FPCGSplineStruct::GetAttributeChannelNames::__anon58b425f60102(const FName& A, const FName& B)
```

Лямбда AST · строки 539–539

```
538 Захват лямбды — []
539 Возвращает A.ToString() < B.ToString()
```

<a id="sym-564742"></a>

## FPCGSplineStruct::GetAttributeValue

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 551 · function

```
float FPCGSplineStruct::GetAttributeValue(float InputKey,FName ChannelName) const
```

AST · строки 551–566

```
553 Если (ShouldUseSplineCurves())
555   Возвращает 0.f
557 Иначе
557   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
559     Возвращает TangentSpline->EvaluateAttribute<float>(ChannelName, InputKey)
561   Иначе
563     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
564     Возвращает 0.f
```

<a id="sym-564743"></a>

## FPCGSplineStruct::UpdateSpline

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 568 · function

```
void FPCGSplineStruct::UpdateSpline()
```

AST · строки 568–588

```
571 Если (PCGSplineStruct::GUseSplineCurves == false && Spline.GetCurrentImplementation() != UE::Spline::ESplineType::Tangent)
573   Записывает в Spline значение WarninglessSplineCurves()
576 Объявляет — const bool bLoopPositionOverride = false;
577 Объявляет — const bool bStationaryEndpoints = false;
578 Объявляет — const float LoopPosition = 0.0f;
580 Объявляет — FTangentSpline::FUpdateSplineParams Params{bClosedLoop, bStationaryEndpoints, ReparamStepsPerSegment, bLoopPositionOverride, LoopPosition};
582 Вызывает WarninglessSplineCurves().UpdateSpline(Params.bClosedLoop, Params.bStationaryEndpoints, Params.ReparamStepsPerSegment, Params.bLoopPositionOverride, Params.LoopPosition, Params.Scale3D)
584 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
586   Вызывает TangentSpline->UpdateSpline(Params)
```

<a id="sym-564744"></a>

## FPCGSplineStruct::GetNumberOfSplineSegments

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 590 · function

```
int FPCGSplineStruct::GetNumberOfSplineSegments() const
```

AST · строки 590–594

```
592 Объявляет — const int32 NumPoints = GetNumberOfPoints();
593 Возвращает (bClosedLoop ? NumPoints : FMath::Max(0, NumPoints - 1))
```

<a id="sym-564745"></a>

## FPCGSplineStruct::GetNumberOfPoints

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 596 · function

```
int FPCGSplineStruct::GetNumberOfPoints() const
```

AST · строки 596–611

```
598 Если (ShouldUseSplineCurves())
600   Возвращает WarninglessSplineCurves().Position.Points.Num()
602 Иначе
602   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
604     Возвращает TangentSpline->GetSpline().GetNumPoints()
606   Иначе
608     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
609     Возвращает 0
```

<a id="sym-564746"></a>

## FPCGSplineStruct::GetLoopKeyOffset

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 613 · function

```
float FPCGSplineStruct::GetLoopKeyOffset() const
```

AST · строки 613–628

```
615 Если (ShouldUseSplineCurves())
617   Возвращает WarninglessSplineCurves().Position.LoopKeyOffset
619 Иначе
619   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
621     Возвращает TangentSpline->GetSplinePointsPosition().LoopKeyOffset
623   Иначе
625     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
626     Возвращает 0.f
```

<a id="sym-564747"></a>

## FPCGSplineStruct::SetLoopKeyOffset

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 630 · function

```
void FPCGSplineStruct::SetLoopKeyOffset(float LoopKeyOffset)
```

AST · строки 630–649

```
633 Если (bClosedLoop)
635   Объявляет — const bool bStationaryEndpoints = false;
636   Объявляет — const bool bLoopPositionOverride = true;
637   Объявляет — const float LoopPosition = LoopKeyOffset + (WarninglessSplineCurves().Position.Points.IsEmpty() ? 0.0f : WarninglessSplineCurves().Position.Points.Last().InVal);
639   Объявляет — FTangentSpline::FUpdateSplineParams Params{ bClosedLoop, bStationaryEndpoints, ReparamStepsPerSegment, bLoopPositionOverride, LoopPosition };
641   Вызывает WarninglessSplineCurves().UpdateSpline(Params.bClosedLoop, Params.bStationaryEndpoints, Params.ReparamStepsPerSegment, Params.bLoopPositionOverride, Params.LoopPosition, Params.Scale3D)
643   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
645     Вызывает TangentSpline->UpdateSpline(Params)
```

<a id="sym-564748"></a>

## FPCGSplineStruct::GetSplineLength

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 651 · function

```
FVector::FReal FPCGSplineStruct::GetSplineLength() const
```

AST · строки 651–667

```
653 Если (ShouldUseSplineCurves())
655   Возвращает WarninglessSplineCurves().GetSplineLength()
657 Иначе
657   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
659     Объявляет — const float MaxParameter = TangentSpline->GetParameterSpace().Max;
660     Возвращает TangentSpline->GetDistanceAtParameter(MaxParameter)
662   Иначе
664     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
665     Возвращает 0.f
```

<a id="sym-564749"></a>

## FPCGSplineStruct::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 669 · function

```
FBox FPCGSplineStruct::GetBounds() const
```

AST · строки 669–683

```
671 Объявляет — FBoxSphereBounds BoundsFromStruct;
673 Если (ShouldUseSplineCurves())
675   Записывает в BoundsFromStruct значение PCGSplineStruct::CalcBounds(WarninglessSplineCurves(), bClosedLoop, FTransform::Identity)
677 Иначе
679   Записывает в BoundsFromStruct значение PCGSplineStruct::CalcBounds(Spline, bClosedLoop, FTransform::Identity)
682 Возвращает BoundsFromStruct.GetBox()
```

<a id="sym-564750"></a>

## FPCGSplineStruct::GetSegmentBounds

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 685 · function

```
FBox FPCGSplineStruct::GetSegmentBounds(int32 SegmentIndex) const
```

AST · строки 685–710

```
687 Если (SegmentIndex < 0 || SegmentIndex >= GetNumberOfSplineSegments())
689   Возвращает FBox(EForceInit::ForceInit)
692 Объявляет — const FInterpCurveVector& SplinePointsPosition = GetSplinePointsPosition();
694 Объявляет — const int32 NumPoints = SplinePointsPosition.Points.Num();
695 Объявляет — const bool bLoopSegment = (SegmentIndex == NumPoints - 1);
696 Объявляет — const int32 NextIndex = bLoopSegment ? 0 : SegmentIndex + 1;
697 Объявляет — const FInterpCurvePoint<FVector>& ThisInterpPoint = SplinePointsPosition.Points[SegmentIndex];
698 Объявляет — FInterpCurvePoint<FVector> NextInterpPoint = SplinePointsPosition.Points[NextIndex];
699 Если (bLoopSegment)
701   Записывает в NextInterpPoint.InVal значение ThisInterpPoint.InVal + SplinePointsPosition.LoopKeyOffset
704 Объявляет — FVector CurrentMin(WORLD_MAX);
705 Объявляет — FVector CurrentMax(-WORLD_MAX);
707 Вызывает CurveVectorFindIntervalBounds(ThisInterpPoint, NextInterpPoint, CurrentMin, CurrentMax)
709 Возвращает FBox(CurrentMin, CurrentMax)
```

<a id="sym-564751"></a>

## FPCGSplineStruct::GetSplinePointsScale

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 712 · function

```
const FInterpCurveVector & FPCGSplineStruct::GetSplinePointsScale() const
```

Границы Ctags · строки 712–733

```
714 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
719 Объявляет — const bool bShouldUseSplineCurves = ShouldUseSplineCurves();
720 Если (!bShouldUseSplineCurves)
722   Вызывает ensureAlwaysMsgf(TangentSpline, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
725 Если (bShouldUseSplineCurves || !TangentSpline)
727   Возвращает WarninglessSplineCurves().Scale
729 Иначе
731   Возвращает TangentSpline->GetSplinePointsScale()
```

<a id="sym-564752"></a>

## FPCGSplineStruct::GetSplinePointsPosition

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 735 · function

```
const FInterpCurveVector & FPCGSplineStruct::GetSplinePointsPosition() const
```

Границы Ctags · строки 735–756

```
737 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
742 Объявляет — const bool bShouldUseSplineCurves = ShouldUseSplineCurves();
743 Если (!bShouldUseSplineCurves)
745   Вызывает ensureAlwaysMsgf(TangentSpline, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
748 Если (bShouldUseSplineCurves || !TangentSpline)
750   Возвращает WarninglessSplineCurves().Position
752 Иначе
754   Возвращает TangentSpline->GetSplinePointsPosition()
```

<a id="sym-564753"></a>

## FPCGSplineStruct::GetSplinePointsRotation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 758 · function

```
const FInterpCurveQuat & FPCGSplineStruct::GetSplinePointsRotation() const
```

Границы Ctags · строки 758–779

```
760 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
765 Объявляет — const bool bShouldUseSplineCurves = ShouldUseSplineCurves();
766 Если (!bShouldUseSplineCurves)
768   Вызывает ensureAlwaysMsgf(TangentSpline, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
771 Если (bShouldUseSplineCurves || !TangentSpline)
773   Возвращает WarninglessSplineCurves().Rotation
775 Иначе
777   Возвращает TangentSpline->GetSplinePointsRotation()
```

<a id="sym-564754"></a>

## FPCGSplineStruct::GetDistanceAlongSplineAtSplinePoint

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 781 · function

```
FVector::FReal FPCGSplineStruct::GetDistanceAlongSplineAtSplinePoint(int32 PointIndex) const
```

AST · строки 781–813

```
783 Если (IsClosedLoop() && PointIndex == GetNumberOfPoints())
786   Возвращает GetSplineLength()
789 Если (ShouldUseSplineCurves())
791   Объявляет — const int32 NumPoints = GetNumberOfPoints();
792   Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
793   Объявляет — const int32 NumReparamPoints = WarninglessSplineCurves().ReparamTable.Points.Num();
797   Если ((PointIndex >= 0) && (PointIndex < NumSegments + 1) && ((PointIndex * ReparamStepsPerSegment) < NumReparamPoints))
799     Возвращает WarninglessSplineCurves().ReparamTable.Points[PointIndex * ReparamStepsPerSegment].InVal
802 Иначе
802   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
804     Объявляет — const float ParameterAtIndex = TangentSpline->GetParameterAtIndex(PointIndex);
805     Возвращает TangentSpline->GetDistanceAtParameter(ParameterAtIndex)
807   Иначе
809     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
812 Возвращает 0.0f
```

<a id="sym-564755"></a>

## FPCGSplineStruct::GetLocationAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 815 · function

```
FVector FPCGSplineStruct::GetLocationAtDistanceAlongSpline(FVector::FReal Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 815–819

```
817 Объявляет — const float Param = GetInputKeyAtDistanceAlongSpline(Distance);
818 Возвращает GetLocationAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-564756"></a>

## FPCGSplineStruct::GetTransformAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 821 · function

```
FTransform FPCGSplineStruct::GetTransformAtDistanceAlongSpline(FVector::FReal Distance,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 821–825

```
823 Объявляет — const float Param = GetInputKeyAtDistanceAlongSpline(Distance);
824 Возвращает GetTransformAtSplineInputKey(Param, CoordinateSpace, bUseScale)
```

<a id="sym-564757"></a>

## FPCGSplineStruct::GetInputKeyAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 827 · function

```
float FPCGSplineStruct::GetInputKeyAtDistanceAlongSpline(FVector::FReal Distance) const
```

AST · строки 827–849

```
829 Объявляет — const int32 NumPoints = GetNumberOfPoints();
831 Если (NumPoints < 2)
833   Возвращает 0.0f
836 Если (ShouldUseSplineCurves())
838   Возвращает WarninglessSplineCurves().ReparamTable.Eval(Distance, 0.0f)
840 Иначе
840   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
842     Возвращает TangentSpline->GetParameterAtDistance(Distance)
844   Иначе
846     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
847     Возвращает 0.f
```

<a id="sym-564758"></a>

## FPCGSplineStruct::GetRightVectorAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 851 · function

```
FVector FPCGSplineStruct::GetRightVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 851–862

```
853 Объявляет — const FQuat Quat = GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local);
854 Объявляет — FVector RightVector = Quat.RotateVector(FVector::RightVector);
856 Если (CoordinateSpace == ESplineCoordinateSpace::World)
858   Записывает в RightVector значение Transform.TransformVectorNoScale(RightVector)
861 Возвращает RightVector
```

<a id="sym-564759"></a>

## FPCGSplineStruct::GetTransformAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 864 · function

```
FTransform FPCGSplineStruct::GetTransformAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 864–878

```
866 Объявляет — const FVector Location(GetLocationAtSplineInputKey(InKey, ESplineCoordinateSpace::Local));
867 Объявляет — const FQuat Rotation(GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local));
868 Объявляет — const FVector Scale = bUseScale ? GetScaleAtSplineInputKey(InKey) : FVector(1.0f);
870 Объявляет — FTransform KeyTransform(Rotation, Location, Scale);
872 Если (CoordinateSpace == ESplineCoordinateSpace::World)
874   Записывает в KeyTransform значение KeyTransform * Transform
877 Возвращает KeyTransform
```

<a id="sym-564760"></a>

## FPCGSplineStruct::FindInputKeyClosestToWorldLocation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 880 · function

```
float FPCGSplineStruct::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 880–898

```
882 Объявляет — const FVector LocalLocation = Transform.InverseTransformPosition(WorldLocation);
883 Объявляет — float Dummy;
885 Если (ShouldUseSplineCurves())
887   Возвращает WarninglessSplineCurves().Position.FindNearest(LocalLocation, Dummy)
889 Иначе
889   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
891     Возвращает TangentSpline->FindNearest(LocalLocation, Dummy)
893   Иначе
895     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
896     Возвращает 0.f
```

<a id="sym-564761"></a>

## FPCGSplineStruct::FindInputKeyOnSegmentClosestToWorldLocation

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 900 · function

```
float FPCGSplineStruct::FindInputKeyOnSegmentClosestToWorldLocation(const FVector & WorldLocation,int32 Index) const
```

AST · строки 900–918

```
902 Объявляет — const FVector LocalLocation = Transform.InverseTransformPosition(WorldLocation);
903 Объявляет — float Dummy;
905 Если (ShouldUseSplineCurves())
907   Возвращает WarninglessSplineCurves().Position.FindNearestOnSegment(LocalLocation, Index, Dummy)
909 Иначе
909   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
911     Возвращает TangentSpline->FindNearestOnSegment(LocalLocation, Index, Dummy)
913   Иначе
915     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
916     Возвращает 0.f
```

<a id="sym-564762"></a>

## FPCGSplineStruct::GetSegmentStartIndexAndKeyAtInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 920 · function

```
TTuple<int,float> FPCGSplineStruct::GetSegmentStartIndexAndKeyAtInputKey(float InKey) const
```

AST · строки 920–924

```
922 Объявляет — const int32 Index = GetSplinePointsPosition().GetPointIndexForInputValue(InKey);
923 Возвращает {Index, GetInputKeyAtSegmentStart(Index)}
```

<a id="sym-564763"></a>

## FPCGSplineStruct::GetInputKeyAtSegmentStart

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 926 · function

```
float FPCGSplineStruct::GetInputKeyAtSegmentStart(int InSegmentIndex) const
```

AST · строки 926–939

```
928 Объявляет — const auto& SplinePointsPosition = GetSplinePointsPosition();
930 Если (IsClosedLoop() && !SplinePointsPosition.Points.IsEmpty() && InSegmentIndex >= SplinePointsPosition.Points.Num())
933   Возвращает SplinePointsPosition.Points.Last().InVal + SplinePointsPosition.LoopKeyOffset
935 Иначе
937   Возвращает SplinePointsPosition.Points.IsValidIndex(InSegmentIndex) ? SplinePointsPosition.Points[InSegmentIndex].InVal : 0.0f
```

<a id="sym-564764"></a>

## FPCGSplineStruct::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 941 · function

```
void FPCGSplineStruct::AllocateMetadataEntries()
```

AST · строки 941–959

```
944 Объявляет — const int32 NumPoints = GetNumberOfPoints();
946 Если (ControlPointsEntryKeys.Num() != NumPoints)
948   Вызывает ControlPointsEntryKeys.Empty(NumPoints)
951 Если (ControlPointsEntryKeys.IsEmpty())
953   Вызывает ControlPointsEntryKeys.Reserve(NumPoints)
954   Цикл — for (int32 i = 0; i < NumPoints; ++i)
956     Вызывает ControlPointsEntryKeys.Add(PCGInvalidEntryKey)
```

<a id="sym-564765"></a>

## FPCGSplineStruct::GetLocationAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 961 · function

```
FVector FPCGSplineStruct::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 961–973

```
963 Объявляет — FVector Location = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.Eval(InKey, FVector::ZeroVector) : Spline.Evaluate(InKey);
967 Если (CoordinateSpace == ESplineCoordinateSpace::World)
969   Записывает в Location значение Transform.TransformPosition(Location)
972 Возвращает Location
```

<a id="sym-564766"></a>

## FPCGSplineStruct::GetQuaternionAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 975 · function

```
FQuat FPCGSplineStruct::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 975–1007

```
977 Объявляет — FQuat Quat = FQuat::Identity;
978 Если (ShouldUseSplineCurves())
980   Записывает в Quat значение WarninglessSplineCurves().Rotation.Eval(InKey, FQuat::Identity)
982 Иначе
982   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
984     Записывает в Quat значение TangentSpline->EvaluateRotation(InKey)
986   Иначе
988     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
989     Возвращает Quat
991 Вызывает Quat.Normalize()
993 Объявляет — FVector Direction = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal() : Spline.EvaluateDerivative(InKey).GetSafeNormal();
997 Объявляет — const FVector UpVector = Quat.RotateVector(DefaultUpVector);
999 Объявляет — FQuat Rot = (FRotationMatrix::MakeFromXZ(Direction, UpVector)).ToQuat();
1001 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1003   Записывает в Rot значение Transform.GetRotation() * Rot
1006 Возвращает Rot
```

<a id="sym-564767"></a>

## FPCGSplineStruct::GetScaleAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1009 · function

```
FVector FPCGSplineStruct::GetScaleAtSplineInputKey(float InKey) const
```

AST · строки 1009–1027

```
1011 Объявляет — FVector Scale = FVector::OneVector;
1013 Если (ShouldUseSplineCurves())
1015   Записывает в Scale значение WarninglessSplineCurves().Scale.Eval(InKey, FVector::OneVector)
1017 Иначе
1017   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1019     Записывает в Scale значение TangentSpline->EvaluateScale(InKey)
1021   Иначе
1023     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
1026 Возвращает Scale
```

<a id="sym-564768"></a>

## FPCGSplineStruct::GetTangentAtSplineInputKey

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1029 · function

```
FVector FPCGSplineStruct::GetTangentAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1029–1041

```
1031 Объявляет — FVector Tangent = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(InKey, FVector::ZeroVector) : Spline.EvaluateDerivative(InKey);
1035 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1037   Записывает в Tangent значение Transform.TransformVector(Tangent)
1040 Возвращает Tangent
```

<a id="sym-564769"></a>

## FPCGSplineStruct::ConvertSplineSegmentToPolyLine

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1044 · function

```
bool FPCGSplineStruct::ConvertSplineSegmentToPolyLine(int32 SplinePointStartIndex,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 1044–1092

```
1046 Вызывает OutPoints.Empty()
1048 Объявляет — TArray<double> DummyDistances;
1050 Объявляет — const double StartDist = GetDistanceAlongSplineAtSplinePoint(SplinePointStartIndex);
1051 Объявляет — const double StopDist = GetDistanceAlongSplineAtSplinePoint(SplinePointStartIndex + 1);
1053 Объявляет — const int32 NumLines = 2;
1054 Объявляет — double Dist = StopDist - StartDist;
1055 Объявляет — double SubstepSize = Dist / NumLines;
1056 Если (SubstepSize == 0.0)
1059   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(StopDist, CoordinateSpace))
1060   Возвращает true
1064 Если (GetSplinePointType(SplinePointStartIndex) == EInterpCurveMode::CIM_Linear)
1066   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(StartDist, CoordinateSpace))
1067   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(StopDist, CoordinateSpace))
1068   Возвращает true
1071 Объявляет — double SubstepStartDist = StartDist;
1072 Цикл — for (int32 i = 0; i < NumLines; ++i)
1074   Объявляет — double SubstepEndDist = SubstepStartDist + SubstepSize;
1075   Объявляет — TArray<FVector> NewPoints;
1076   Вызывает DummyDistances.Reset()
1078   Если (DivideSplineIntoPolylineRecursiveWithDistancesHelper(SubstepStartDist, SubstepEndDist, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints, DummyDistances))
1080     Если (OutPoints.Num() > 0)
1082       Вызывает check(OutPoints.Last() == NewPoints[0])
1083       Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
1085     Вызывает OutPoints.Append(NewPoints)
1088   Записывает в SubstepStartDist значение SubstepEndDist
1091 Возвращает (OutPoints.Num() > 0)
```

<a id="sym-564770"></a>

## FPCGSplineStruct::ConvertSplineToPolyLine

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1095 · function

```
bool FPCGSplineStruct::ConvertSplineToPolyLine(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 1095–1116

```
1097 Объявляет — int32 NumSegments = GetNumberOfSplineSegments();
1098 Вызывает OutPoints.Empty()
1099 Вызывает OutPoints.Reserve(NumSegments * 2)
1101 Объявляет — TArray<FVector> SegmentPoints;
1102 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
1104   Если (ConvertSplineSegmentToPolyLine(SegmentIndex, CoordinateSpace, MaxSquareDistanceFromSpline, SegmentPoints))
1106     Если (OutPoints.Num() > 0)
1108       Вызывает check(OutPoints.Last() == SegmentPoints[0])
1109       Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
1111     Вызывает OutPoints.Append(SegmentPoints)
1115 Возвращает (OutPoints.Num() > 0)
```

<a id="sym-564771"></a>

## FPCGSplineStruct::DivideSplineIntoPolylineRecursiveWithDistancesHelper

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1119 · function

```
bool FPCGSplineStruct::DivideSplineIntoPolylineRecursiveWithDistancesHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

AST с фрагментами · строки 1119–1166

```
1121 Объявляет — double Dist = EndDistanceAlongSpline - StartDistanceAlongSpline;
1122 Если (Dist <= 0.0f)
1124   Возвращает false
1126 Объявляет — double MiddlePointDistancAlongSpline = StartDistanceAlongSpline + Dist / 2.0f;
1127 Объявляет — FVector Samples[3];
1128 Записывает в Samples[0] значение GetLocationAtDistanceAlongSpline(StartDistanceAlongSpline, CoordinateSpace)
1129 Записывает в Samples[1] значение GetLocationAtDistanceAlongSpline(MiddlePointDistancAlongSpline, CoordinateSpace)
1130 Записывает в Samples[2] значение GetLocationAtDistanceAlongSpline(EndDistanceAlongSpline, CoordinateSpace)
1132 Если (FMath::PointDistToSegmentSquared(Samples[1], Samples[0], Samples[2]) > MaxSquareDistanceFromSpline)
1134   Объявляет — TArray<FVector> NewPoints[2];
1135   Объявляет — TArray<double> NewDistancesAlongSpline[2];
1136   Вызывает DivideSplineIntoPolylineRecursiveWithDistancesHelper(StartDistanceAlongSpline, MiddlePointDistancAlongSpline, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints[0], NewDistancesAlongSpline[0])
1137   Вызывает DivideSplineIntoPolylineRecursiveWithDistancesHelper(MiddlePointDistancAlongSpline, EndDistanceAlongSpline, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints[1], NewDistancesAlongSpline[1])
1138   Если ((NewPoints[0].Num() > 0) && (NewPoints[1].Num() > 0))
1140     Вызывает check(NewPoints[0].Last() == NewPoints[1][0])
1141     Вызывает check(NewDistancesAlongSpline[0].Last() == NewDistancesAlongSpline[1][0])
1142     Вызывает NewPoints[0].RemoveAt(NewPoints[0].Num() - 1)
1143     Вызывает NewDistancesAlongSpline[0].RemoveAt(NewDistancesAlongSpline[0].Num() - 1)
1145   Вызывает NewPoints[0].Append(NewPoints[1])
1146   Вызывает NewDistancesAlongSpline[0].Append(NewDistancesAlongSpline[1])
1147   Вызывает OutPoints.Append(NewPoints[0])
1148   Вызывает OutDistancesAlongSpline.Append(NewDistancesAlongSpline[0])
1150 Иначе
1153   Вызывает OutPoints.Add(Samples[0])
1154   Вызывает OutDistancesAlongSpline.Add(StartDistanceAlongSpline)
1156   Если (Samples[0] != Samples[2])
1158     Вызывает OutPoints.Add(Samples[2])
1159     Вызывает OutDistancesAlongSpline.Add(EndDistanceAlongSpline)
1164 Вызывает check(OutPoints.Num() == OutDistancesAlongSpline.Num()) return (OutPoints.Num() > 0)
```

<a id="sym-564772"></a>

## FPCGSplineStruct::PostSerialize

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1168 · function

```
void FPCGSplineStruct::PostSerialize(const FArchive & Ar)
```

AST · строки 1168–1181

```
1170 Ветка препроцессора — #if WITH_EDITOR
1171   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
1175     Если (Spline.GetPreviousImplementation() == UE::Spline::ESplineType::Unimplemented && !PCGSplineStruct::GUseSplineCurves)
1177       Записывает в Spline значение WarninglessSplineCurves()
```

<a id="sym-564773"></a>

## FPCGSplineStruct::ShouldUseSplineCurves

Plugins/PCG/Source/PCG/Private/Data/PCGSplineStruct.cpp, строка 1183 · function

```
bool FPCGSplineStruct::ShouldUseSplineCurves() const
```

AST · строки 1183–1186

```
1185 Возвращает PCGSplineStruct::GUseSplineCurves || Spline.GetCurrentImplementation() != UE::Spline::ESplineType::Tangent
```

<a id="sym-564774"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGStaticMeshResourceData.cpp, строка 7 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoStaticMeshResource,UPCGStaticMeshResourceData)
```

Выполняет присваивание StaticMesh из InStaticMesh. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 7–12

```
11 Записывает в StaticMesh значение InStaticMesh
```

<a id="sym-564775"></a>

## UPCGStaticMeshResourceData::GetResourcePath

Plugins/PCG/Source/PCG/Private/Data/PCGStaticMeshResourceData.cpp, строка 14 · function

```
FSoftObjectPath UPCGStaticMeshResourceData::GetResourcePath() const
```

Возвращает результат StaticMesh.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает StaticMesh.ToSoftObjectPath()
```

<a id="sym-564776"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGSurfaceData.cpp, строка 8 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoSurface,UPCGSurfaceData)
```

Границы Ctags · строки 8–14

```
12 Записывает в NewSurfaceData->Transform значение Transform
13 Записывает в NewSurfaceData->bKeepZeroDensityPoints значение bKeepZeroDensityPoints
```

<a id="sym-564777"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 15 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoTexture2DArray,UPCGTexture2DArrayData)
```

Границы Ctags · строки 15–23

```
19 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
22 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564778"></a>

## UPCGTexture2DArrayData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 25 · function

```
UPCGSpatialData * UPCGTexture2DArrayData::CopyInternal(FPCGContext * Context) const
```

AST · строки 25–32

```
27 Объявляет — UPCGTexture2DArrayData* NewData = FPCGContext::NewObject_AnyThread<UPCGTexture2DArrayData>(Context);
29 Вызывает CopyTexture2DArrayData(NewData)
31 Возвращает NewData
```

<a id="sym-564779"></a>

## UPCGTexture2DArrayData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 34 · function

```
const UPCGPointData * UPCGTexture2DArrayData::CreatePointData(FPCGContext * InContext) const
```

AST · строки 34–37

```
36 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(InContext, UPCGPointData::StaticClass()))
```

<a id="sym-564780"></a>

## UPCGTexture2DArrayData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 39 · function

```
const UPCGPointArrayData * UPCGTexture2DArrayData::CreatePointArrayData(FPCGContext * InContext,const FBox & InBounds) const
```

AST · строки 39–42

```
41 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(InContext, UPCGPointArrayData::StaticClass()))
```

<a id="sym-564781"></a>

## UPCGTexture2DArrayData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 44 · function

```
bool UPCGTexture2DArrayData::Initialize(UTexture * InTexture,const FPCGTexture2DArrayDataInitParams & InParams)
```

AST · строки 44–50

```
46 Записывает в Texture значение InTexture
47 Записывает в ResourceType значение EPCGTextureResourceType::TextureObject
49 Возвращает InitializeInternal(InParams)
```

<a id="sym-564782"></a>

## UPCGTexture2DArrayData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 52 · function

```
bool UPCGTexture2DArrayData::Initialize(TRefCountPtr<IPooledRenderTarget> InExportedTextureHandle,const FPCGTexture2DArrayDataInitParams & InParams)
```

AST · строки 52–58

```
54 Записывает в TextureHandle значение InExportedTextureHandle
55 Записывает в ResourceType значение EPCGTextureResourceType::ExportedTexture
57 Возвращает InitializeInternal(InParams)
```

<a id="sym-564783"></a>

## UPCGTexture2DArrayData::GetRHI

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 60 · function

```
FTextureRHIRef UPCGTexture2DArrayData::GetRHI() const
```

AST · строки 60–71

```
62 Если (ResourceType == EPCGTextureResourceType::TextureObject)
64   Объявляет — FTextureResource* Resource = Texture.IsValid() ? Texture->GetResource() : nullptr;
65   Возвращает Resource ? Resource->GetTextureRHI() : nullptr
67 Иначе
69   Возвращает TextureHandle ? TextureHandle->GetRHI() : nullptr
```

<a id="sym-564784"></a>

## UPCGTexture2DArrayData::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 73 · function

```
bool UPCGTexture2DArrayData::InitializeInternal(const FPCGTexture2DArrayDataInitParams & InParams)
```

AST · строки 73–93

```
75 Если (ensure(GetRHI()))
77   Объявляет — const FRHITextureDesc& Desc = GetRHI()->GetDesc();
78   Записывает в Resolution значение Desc.Extent
79   Записывает в ArraySize значение Desc.ArraySize
80   Записывает в NumMips значение Desc.NumMips
81   Записывает в Format значение Desc.Format
84 Записывает в Transform значение InParams.Transform
85 Записывает в Filter значение InParams.Filter
87 Записывает в Bounds значение FBox(EForceInit::ForceInit)
88 Обновляет Bounds операцией += с FVector(-1.0f, -1.0f, 0.0f)
89 Обновляет Bounds операцией += с FVector(1.0f, 1.0f, 0.0f)
90 Записывает в Bounds значение Bounds.TransformBy(Transform)
92 Возвращает true
```

<a id="sym-564785"></a>

## UPCGTexture2DArrayData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 95 · function

```
const UPCGBasePointData * UPCGTexture2DArrayData::CreateBasePointData(FPCGContext * InContext,TSubclassOf<UPCGBasePointData> InPointDataClass) const
```

AST · строки 95–101

```
97 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(InContext, GetTransientPackage(), InPointDataClass);
98 Вызывает Data->InitializeFromData(this)
100 Возвращает Data
```

<a id="sym-564786"></a>

## UPCGTexture2DArrayData::CopyTexture2DArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DArrayData.cpp, строка 103 · function

```
void UPCGTexture2DArrayData::CopyTexture2DArrayData(UPCGTexture2DArrayData * NewTextureData) const
```

AST · строки 103–116

```
105 Вызывает CopyBaseSurfaceData(NewTextureData)
107 Записывает в NewTextureData->Texture значение Texture
108 Записывает в NewTextureData->TextureHandle значение TextureHandle
109 Записывает в NewTextureData->ResourceType значение ResourceType
110 Записывает в NewTextureData->Resolution значение Resolution
111 Записывает в NewTextureData->ArraySize значение ArraySize
112 Записывает в NewTextureData->NumMips значение NumMips
113 Записывает в NewTextureData->Format значение Format
114 Записывает в NewTextureData->Filter значение Filter
115 Записывает в NewTextureData->Bounds значение Bounds
```

<a id="sym-564787"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DBaseData.cpp, строка 15 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoTexture2DBase,UPCGTexture2DBaseData)
```

Границы Ctags · строки 15–25

```
19 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
21 Если (TextureHandle.IsValid())
23   Вызывает CumulativeResourceSize.AddDedicatedVideoMemoryBytes(TextureHandle->ComputeMemorySize())
```

<a id="sym-564788"></a>

## UPCGTexture2DBaseData::CopyTexture2DBaseData

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DBaseData.cpp, строка 27 · function

```
void UPCGTexture2DBaseData::CopyTexture2DBaseData(UPCGTexture2DBaseData * NewTextureData) const
```

AST · строки 27–36

```
29 Вызывает CopyBaseSurfaceData(NewTextureData)
31 Записывает в NewTextureData->Format значение Format
32 Записывает в NewTextureData->NumMips значение NumMips
33 Записывает в NewTextureData->Filter значение Filter
34 Записывает в NewTextureData->TextureHandle значение TextureHandle
35 Записывает в NewTextureData->Bounds значение Bounds
```

<a id="sym-564789"></a>

## UPCGTexture2DBaseData::ComputeTransform

Plugins/PCG/Source/PCG/Private/Data/PCGTexture2DBaseData.cpp, строка 38 · function

```
FTransform UPCGTexture2DBaseData::ComputeTransform(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 38–50

```
40 Объявляет — FTransform Transform = FTransform::Identity;
42 Если (InExecutionSource)
44   Объявляет — const FBox Bounds = InExecutionSource->GetExecutionState().GetBounds();
45   Записывает в Transform значение InExecutionSource->GetExecutionState().GetTransform()
46   Вызывает Transform.SetScale3D(Transform.GetScale3D() * Bounds.GetExtent())
49 Возвращает Transform
```

<a id="sym-564790"></a>

## PCGTextureSamplingHelpers::IsTextureCPUAccessible

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 32 · function

```
TOptional<bool> PCGTextureSamplingHelpers::IsTextureCPUAccessible(UTexture2D * Texture)
```

AST · строки 32–49

```
34 Если (!Texture)
36   Возвращает false
39 Ветка препроцессора — #if WITH_EDITOR
40   Если (!Texture->IsAsyncCacheComplete())
42     Возвращает {}
46 Объявляет — FTexturePlatformData* PlatformData = Texture ? Texture->GetPlatformData() : nullptr;
48 Возвращает PlatformData && PlatformData->GetHasCpuCopy()
```

<a id="sym-564791"></a>

## PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 51 · function

```
TOptional<bool> PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed(UTexture2D * Texture)
```

AST · строки 51–75

```
54 Если (!Texture || Texture->SRGB)
56   Возвращает false
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (!Texture->IsAsyncCacheComplete())
62     Возвращает {}
66 Объявляет — FTexturePlatformData* PlatformData = Texture->GetPlatformData();
69 Если (!PlatformData || PlatformData->GetHasCpuCopy())
71   Возвращает false
74 Возвращает PlatformData->Mips.Num() == 1 && PlatformData->PixelFormat == PF_B8G8R8A8
```

<a id="sym-564792"></a>

## PCGTextureSamplingHelpers::SampleInternal

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 78 · function

```
ValueType PCGTextureSamplingHelpers::SampleInternal(FVector2D PositionLocalSpace,int32 Width,int32 Height,EPCGTextureFilter Filter,TFunctionRef<ValueType (int32 Index)> SamplingFunction)
```

AST · строки 78–120

```
84 Объявляет — const double TexelX = PositionLocalSpace.X * Width;
85 Объявляет — const double TexelY = PositionLocalSpace.Y * Height;
87 Объявляет — ValueType Result{};
89 Если (Filter == EPCGTextureFilter::Point)
91   Объявляет — const int32 X = FMath::Clamp(FMath::FloorToInt(TexelX), 0, Width - 1);
92   Объявляет — const int32 Y = FMath::Clamp(FMath::FloorToInt(TexelY), 0, Height - 1);
94   Записывает в Result значение SamplingFunction(X + Y * Width)
96 Иначе
96   Если (Filter == EPCGTextureFilter::Bilinear)
99     Объявляет — const double TexelXOffset = TexelX - 0.5;
100     Объявляет — const double TexelYOffset = TexelY - 0.5;
102     Объявляет — const int32 X0 = FMath::Clamp(FMath::FloorToInt(TexelXOffset), 0, Width - 1);
103     Объявляет — const int32 X1 = FMath::Min(X0 + 1, Width - 1);
104     Объявляет — const int32 Y0 = FMath::Clamp(FMath::FloorToInt(TexelYOffset), 0, Height - 1);
105     Объявляет — const int32 Y1 = FMath::Min(Y0 + 1, Height - 1);
107     Объявляет — const ValueType SampleX0Y0 = SamplingFunction(X0 + Y0 * Width);
108     Объявляет — const ValueType SampleX1Y0 = SamplingFunction(X1 + Y0 * Width);
109     Объявляет — const ValueType SampleX0Y1 = SamplingFunction(X0 + Y1 * Width);
110     Объявляет — const ValueType SampleX1Y1 = SamplingFunction(X1 + Y1 * Width);
112     Записывает в Result значение FMath::BiLerp(SampleX0Y0, SampleX1Y0, SampleX0Y1, SampleX1Y1, TexelXOffset - X0, TexelYOffset - Y0)
114   Иначе
116     Вызывает ensureMsgf(false, TEXT("Unrecognized PCG texture filtering mode."))
119 Возвращает Result
```

<a id="sym-564793"></a>

## PCGTextureSamplingHelpers::Sample

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 123 · function

```
bool PCGTextureSamplingHelpers::Sample(const FVector2D & InPosition,const FBox2D & InSurface,const UPCGTexture2DSingleBaseData * InTextureData,int32 Width,int32 Height,ValueType & SampledValue,TFunctionRef<ValueType (int32 Index)> SamplingFunction)
```

AST · строки 123–177

```
131 Вызывает check(Width > 0 && Height > 0)
132 Если (Width <= 0 || Height <= 0 || InSurface.GetSize().SquaredLength() <= 0)
134   Возвращает false
137 Вызывает check(InTextureData)
139 Объявляет — const FVector2D LocalSpacePos = (InPosition - InSurface.Min) / InSurface.GetSize();
140 Объявляет — FVector2D Pos = FVector2D::ZeroVector;
141 Если (!InTextureData->bUseAdvancedTiling)
143   Записывает в Pos.X значение FMath::Clamp(LocalSpacePos.X, 0.0, 1.0)
144   Записывает в Pos.Y значение FMath::Clamp(LocalSpacePos.Y, 0.0, 1.0)
146 Иначе
153   Объявляет — const FRotator Rotation = FRotator(0.0, -InTextureData->Rotation, 0.0);
154   Объявляет — FVector Scale = FVector(InTextureData->Tiling, 1.0);
155   Записывает в Scale.X значение ((FMath::Abs(Scale.X) > SMALL_NUMBER) ? (1.0 / Scale.X) : 0.0)
156   Записывает в Scale.Y значение ((FMath::Abs(Scale.Y) > SMALL_NUMBER) ? (1.0 / Scale.Y) : 0.0)
157   Объявляет — const FVector Translation = FVector(0.5 + InTextureData->CenterOffset.X, 0.5 + InTextureData->CenterOffset.Y, 0);
159   Объявляет — FTransform Transform = FTransform(Rotation, Translation, Scale);
162   Объявляет — const FVector2D SamplePosition = FVector2D(Transform.InverseTransformPosition(FVector(LocalSpacePos, 0.f)));
164   Если (InTextureData->bUseTileBounds && !InTextureData->TileBounds.IsInsideOrOn(SamplePosition))
166     Возвращает false
169   Объявляет — FVector::FReal X = FMath::Frac(SamplePosition.X + 0.5);
170   Объявляет — FVector::FReal Y = FMath::Frac(SamplePosition.Y + 0.5);
172   Записывает в Pos значение FVector2D(X, Y)
175 Записывает в SampledValue значение SampleInternal(Pos, Width, Height, InTextureData->Filter, SamplingFunction)
176 Возвращает true
```

<a id="sym-564794"></a>

## PCGTextureSamplingHelpers::SampleFloatChannel

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 179 · function

```
float PCGTextureSamplingHelpers::SampleFloatChannel(const FLinearColor & InColor,EPCGTextureColorChannel ColorChannel)
```

AST · строки 179–193

```
181 Выбор ветви — switch (ColorChannel)
183   Ветка EPCGTextureColorChannel::Red
184     Возвращает InColor.R
185   Ветка EPCGTextureColorChannel::Green
186     Возвращает InColor.G
187   Ветка EPCGTextureColorChannel::Blue
188     Возвращает InColor.B
189   Ветка EPCGTextureColorChannel::Alpha
190   Ветка default
191     Возвращает InColor.A
```

<a id="sym-564795"></a>

## UPCGTexture2DSingleBaseData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 196 · function

```
void UPCGTexture2DSingleBaseData::PostLoad()
```

AST с фрагментами · строки 196–214

```
198 Вызывает Super::PostLoad()
200 Ветка препроцессора — #if WITH_EDITOR
201   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DensityFunction != EPCGTextureDensityFunction::Multiply)
204   Записывает в bUseDensitySourceChannel значение false
206   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
210 Если (!ColorData.IsEmpty())
212   Записывает в bIsReadbackComplete значение true
```

<a id="sym-564796"></a>

## UPCGTexture2DSingleBaseData::GetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 217 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPCGTextureDensityFunction UPCGTexture2DSingleBaseData::GetDensityFunctionEquivalent() const
```

Выбирает возвращаемое выражение по условию bUseDensitySourceChannel. При истинном условии вычисляется EPCGTextureDensityFunction::Multiply, при ложном — EPCGTextureDensityFunction::Ignore.

AST · строки 217–220

```
219 Возвращает bUseDensitySourceChannel ? EPCGTextureDensityFunction::Multiply : EPCGTextureDensityFunction::Ignore
```

<a id="sym-564797"></a>

## UPCGTexture2DSingleBaseData::SetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 222 · function

```
void UPCGTexture2DSingleBaseData::SetDensityFunctionEquivalent(EPCGTextureDensityFunction InDensityFunction)
```

AST · строки 222–225

```
224 Записывает в bUseDensitySourceChannel значение (InDensityFunction != EPCGTextureDensityFunction::Ignore)
```

<a id="sym-564798"></a>

## UPCGTexture2DSingleBaseData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 228 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPCGTexture2DSingleBaseData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 228–277

```
238 Если (!IsValid())
240   Возвращает false
243 Если (ColorData.IsEmpty())
245   Если (!bEmittedNoReadbackDataError)
247     Вызывает UE_LOGF(LogPCG, Error, "Texture data was not read back to CPU - point cannot be sampled.")
248     Записывает в bEmittedNoReadbackDataError значение true
251   Возвращает false
256 Записывает в OutPoint.Transform значение InTransform
257 Объявляет — FVector PointPositionInLocalSpace = Transform.InverseTransformPosition(InTransform.GetLocation());
258 Вызывает OutPoint.Transform.SetLocation(Transform.TransformPosition(PointPositionInLocalSpace))
259 Вызывает OutPoint.SetLocalBounds(InBounds)
263 Объявляет — FVector2D Position2D(PointPositionInLocalSpace.X, PointPositionInLocalSpace.Y);
264 Объявляет — FBox2D Surface(FVector2D(-1.0f, -1.0f), FVector2D(1.0f, 1.0f));
266 Объявляет — FLinearColor Color = FLinearColor(EForceInit::ForceInit);
267 Если (PCGTextureSamplingHelpers::Sample<FLinearColor>(Position2D, Surface, this, Width, Height, Color, [this](int32 Index) { return ColorData[Index]; }))
269   Записывает в OutPoint.Color значение Color
270   Записывает в OutPoint.Density значение bUseDensitySourceChannel ? PCGTextureSamplingHelpers::SampleFloatChannel(Color, ColorChannel) : 1.0f
271   Возвращает OutPoint.Density > 0 || bKeepZeroDensityPoints
273 Иначе
275   Возвращает false
```

<a id="sym-564799"></a>

## UPCGTexture2DSingleBaseData::SamplePoint::__anon560e6f510102

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 267 · function

```
UPCGTexture2DSingleBaseData::SamplePoint::__anon560e6f510102(int32 Index)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [this]
267 Возвращает ColorData[Index]
```

<a id="sym-564800"></a>

## UPCGTexture2DSingleBaseData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 279 · function

```
const UPCGPointData * UPCGTexture2DSingleBaseData::CreatePointData(FPCGContext * Context) const
```

AST · строки 279–282

```
281 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()))
```

<a id="sym-564801"></a>

## UPCGTexture2DSingleBaseData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 284 · function

```
const UPCGPointArrayData * UPCGTexture2DSingleBaseData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 284–287

```
286 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()))
```

<a id="sym-564802"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 289 · function

```
const UPCGBasePointData * UPCGTexture2DSingleBaseData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 289–395

```
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTexture2DSingleBaseData::CreatePointData)
292 Объявляет — FBox2D LocalSurfaceBounds(FVector2D(-1.0f, -1.0f), FVector2D(1.0f, 1.0f));
294 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
295 Вызывает Data->InitializeFromData(this)
298 Если (!IsValid())
300   Вызывает UE_LOGF(LogPCG, Error, "Texture data does not have valid sizes - will return empty data.")
301   Возвращает Data
304 Если (ColorData.IsEmpty())
306   Вызывает UE_LOGF(LogPCG, Error, "Texture data was not read back to CPU - will return empty data.")
308   Возвращает Data
312 Объявляет — const FVector::FReal XSize = 2.0 * Transform.GetScale3D().X;
313 Объявляет — const FVector::FReal YSize = 2.0 * Transform.GetScale3D().Y;
315 Объявляет — const int32 XCount = FMath::Floor(XSize / TexelSize);
316 Объявляет — const int32 YCount = FMath::Floor(YSize / TexelSize);
317 Объявляет — const int32 PointCount = XCount * YCount;
319 Если (PointCount <= 0)
321   Вызывает UE_LOGF(LogPCG, Warning, "Texture data has a texel size larger than its data - will return empty data")
322   Возвращает Data
325 Объявляет — const FBox2D Surface(FVector2D(-1.0f, -1.0f), FVector2D(1.0f, 1.0f));
327 Вызывает Data->SetNumPoints(PointCount, /*bInitializeValues=*/false)
328 Вызывает Data->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Seed | EPCGPointNativeProperties::Density | EPCGPointNativeProperties::Color)
331 Если (Data->GetAllocatedProperties() != EPCGPointNativeProperties::All)
333   Вызывает Data->SetExtents(FVector(TexelSize / 2.0))
336 Объявляет — auto ProcessRangeFunc = [this, XCount, YCount, &Surface, Data](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; FPCGPointValueRanges OutRanges(Data, /*bAllocate=*/false); for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { const int X = (ReadIndex % XCount); const int Y = (ReadIndex / XCount); const int32 WriteIndex = StartWriteIndex + NumWritten; // Full expression: -1.0 + 2.0 * (X + /*TexelCenter*/0.5) / XCount FVector2D LocalCoordinate((2.0 * X + 1.0) / XCount - 1.0, (2.0 * Y + 1.0) / YCount - 1.0); FLinearColor Color = FLinearColor(EForceInit::ForceInit); if (PCGTextureSamplingHelpers::Sample<FLinearColor>(LocalCoordinate, Surface, this, Width, Height, Color, [this](int32 Index) { return ColorData[Index]; })) { const float Density = bUseDensitySourceChannel ? PCGTextureSamplingHelpers::SampleFloatChannel(Color, ColorChannel) : 1.0f; if (Density > 0 || bKeepZeroDensityPoints) { FVector LocalPosition(LocalCoordinate, 0); FPCGPoint OutPoint(FTransform(Transform.TransformPosition(LocalPosition)), Density, PCGHelpers::ComputeSeed(X, Y)); // Always the same extents so property wasn't allocated OutPoint.SetExtents(FVector(TexelSize / 2.0)); OutPoint.Color = Color; OutRanges.SetFromPoint(WriteIndex, OutPoint); ++NumWritten; } } } return NumWritten; };
375 Объявляет — auto MoveDataRangeFunc = [Data](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { Data->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
380 Объявляет — auto FinishedFunc = [Data](int32 NumWritten) { Data->SetNumPoints(NumWritten); };
385 Вызывает FPCGAsync::AsyncProcessingRangeEx( Context ? &Context->AsyncState : nullptr, PointCount, [] {}, ProcessRangeFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false)
394 Возвращает Data
```

<a id="sym-564803"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510202

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 337 · function

```
UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510202(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 337–373

```
336 Захват лямбды — [this, XCount, YCount, &Surface, Data]
338 Объявляет — int32 NumWritten = 0;
339 Объявляет — FPCGPointValueRanges OutRanges(Data, /*bAllocate=*/false);
341 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
343   Объявляет — const int X = (ReadIndex % XCount);
344   Объявляет — const int Y = (ReadIndex / XCount);
346   Объявляет — const int32 WriteIndex = StartWriteIndex + NumWritten;
349   Объявляет — FVector2D LocalCoordinate((2.0 * X + 1.0) / XCount - 1.0, (2.0 * Y + 1.0) / YCount - 1.0);
350   Объявляет — FLinearColor Color = FLinearColor(EForceInit::ForceInit);
352   Если (PCGTextureSamplingHelpers::Sample<FLinearColor>(LocalCoordinate, Surface, this, Width, Height, Color, [this](int32 Index) { return ColorData[Index]; }))
354     Объявляет — const float Density = bUseDensitySourceChannel ? PCGTextureSamplingHelpers::SampleFloatChannel(Color, ColorChannel) : 1.0f;
355     Если (Density > 0 || bKeepZeroDensityPoints)
357       Объявляет — FVector LocalPosition(LocalCoordinate, 0);
358       Объявляет — FPCGPoint OutPoint(FTransform(Transform.TransformPosition(LocalPosition)), Density, PCGHelpers::ComputeSeed(X, Y));
363       Вызывает OutPoint.SetExtents(FVector(TexelSize / 2.0))
364       Записывает в OutPoint.Color значение Color
366       Вызывает OutRanges.SetFromPoint(WriteIndex, OutPoint)
367       Операция — ++NumWritten
372 Возвращает NumWritten
```

<a id="sym-564804"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510202::__anon560e6f510302

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 352 · function

```
UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510202::__anon560e6f510302(int32 Index)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает ColorData[Index]
```

<a id="sym-564805"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510402

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 376 · function

```
UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510402(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [Data]
377 Вызывает Data->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-564806"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510502

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 381 · function

```
UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510502(int32 NumWritten)
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [Data]
382 Вызывает Data->SetNumPoints(NumWritten)
```

<a id="sym-564807"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510602

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 388 · function

```
UPCGTexture2DSingleBaseData::CreateBasePointData::__anon560e6f510602
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Пустое тело функции.
```

<a id="sym-564808"></a>

## UPCGTexture2DSingleBaseData::IsValid

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 397 · function

```
bool UPCGTexture2DSingleBaseData::IsValid() const
```

AST · строки 397–401

```
400 Возвращает Height > 0 && Width > 0 && (!bIsReadbackComplete || !ColorData.IsEmpty())
```

<a id="sym-564809"></a>

## UPCGTexture2DSingleBaseData::SamplePointLocal

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 403 · function

```
bool UPCGTexture2DSingleBaseData::SamplePointLocal(const FVector2D & LocalPosition,FVector4 & OutColor,float & OutDensity) const
```

AST · строки 403–431

```
405 Если (!IsValid())
407   Возвращает false
410 Если (ColorData.IsEmpty())
412   Если (!bEmittedNoReadbackDataError)
414     Вызывает UE_LOGF(LogPCG, Error, "Texture data was not read back to CPU - point cannot be sampled.")
415     Записывает в bEmittedNoReadbackDataError значение true
418   Возвращает false
421 Объявляет — FVector2D Pos;
422 Записывает в Pos.X значение FMath::Frac(LocalPosition.X)
423 Записывает в Pos.Y значение FMath::Frac(LocalPosition.Y)
425 Объявляет — const FLinearColor OutSample = PCGTextureSamplingHelpers::SampleInternal<FLinearColor>(Pos, Width, Height, Filter, [this](int32 Index) { return ColorData[Index]; });
427 Записывает в OutColor значение OutSample
428 Записывает в OutDensity значение bUseDensitySourceChannel ? PCGTextureSamplingHelpers::SampleFloatChannel(OutSample, ColorChannel) : 1.0f
430 Возвращает OutDensity > 0.0 || bKeepZeroDensityPoints
```

<a id="sym-564810"></a>

## UPCGTexture2DSingleBaseData::SamplePointLocal::__anon560e6f510702

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 425 · function

```
UPCGTexture2DSingleBaseData::SamplePointLocal::__anon560e6f510702(int32 Index)
```

Лямбда AST · строки 425–425

```
425 Захват лямбды — [this]
425 Возвращает ColorData[Index]
```

<a id="sym-564811"></a>

## UPCGTexture2DSingleBaseData::CopyBaseTextureData

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 433 · function

```
void UPCGTexture2DSingleBaseData::CopyBaseTextureData(UPCGTexture2DSingleBaseData * NewTextureData) const
```

AST · строки 433–453

```
435 Вызывает CopyTexture2DBaseData(NewTextureData)
437 Записывает в NewTextureData->bUseDensitySourceChannel значение bUseDensitySourceChannel
438 Записывает в NewTextureData->ColorChannel значение ColorChannel
439 Записывает в NewTextureData->TexelSize значение TexelSize
440 Записывает в NewTextureData->bUseAdvancedTiling значение bUseAdvancedTiling
441 Записывает в NewTextureData->Tiling значение Tiling
442 Записывает в NewTextureData->CenterOffset значение CenterOffset
443 Записывает в NewTextureData->Rotation значение Rotation
444 Записывает в NewTextureData->bUseTileBounds значение bUseTileBounds
445 Записывает в NewTextureData->TileBounds значение TileBounds
446 Записывает в NewTextureData->ColorData значение ColorData
447 Записывает в NewTextureData->Height значение Height
448 Записывает в NewTextureData->Width значение Width
450 Записывает в NewTextureData->bReadbackInitiated значение false
452 Записывает в NewTextureData->bIsReadbackComplete значение !ColorData.IsEmpty()
```

<a id="sym-564812"></a>

## UPCGTexture2DSingleBaseData::RequestCPUReadback

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 455 · function

```
bool UPCGTexture2DSingleBaseData::RequestCPUReadback() const
```

AST · строки 455–459

```
458 Возвращает const_cast<UPCGTexture2DSingleBaseData*>(this)->RequestCPUReadback()
```

<a id="sym-564813"></a>

## UPCGTextureData::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 461 · function

```
void UPCGTextureData::InitializeInternal(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool * bOutInitializeCompleted,bool bCreateCPUDuplicateEditorOnly)
```

AST · строки 461–514

```
463 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTextureData::InitializeInternal)
465 Объявляет — auto SetInitCompleted = [bOutInitializeCompleted](bool bIsDone) { if (bOutInitializeCompleted) { *bOutInitializeCompleted = bIsDone; } };
473 Если (bSuccessfullyInitialized)
475   Вызывает SetInitCompleted(true)
476   Завершает вызов без значения
479 Если (!InTexture)
481   Вызывает SetInitCompleted(true)
482   Завершает вызов без значения
485 Записывает в ResourceType значение EPCGTextureResourceType::TextureObject
486 Записывает в Texture значение InTexture
487 Записывает в TextureIndex значение InTextureIndex
488 Записывает в Transform значение InTransform
489 Объявляет — const FTextureRHIRef InitRHI = GetTextureRHI();
490 Записывает в Format значение InitRHI ? InitRHI->GetDesc().Format : PF_Unknown
491 Записывает в NumMips значение InitRHI ? InitRHI->GetDesc().NumMips : 0
493 Записывает в Bounds значение FBox(EForceInit::ForceInit)
494 Обновляет Bounds операцией += с FVector(-1.0f, -1.0f, 0.0f)
495 Обновляет Bounds операцией += с FVector(1.0f, 1.0f, 0.0f)
496 Записывает в Bounds значение Bounds.TransformBy(Transform)
499 Объявляет — FTextureRHIRef ResourceRHI = GetTextureRHI();
500 Объявляет — const FIntPoint Extent = ResourceRHI ? ResourceRHI->GetDesc().Extent : FIntPoint::ZeroValue;
501 Записывает в Width значение Extent.X
502 Записывает в Height значение Extent.Y
504 Ветка препроцессора — #if WITH_EDITOR
505   Если (bCreateCPUDuplicateEditorOnly && !PrepareCPUDuplicateTexture())
507     Вызывает SetInitCompleted(false)
508     Завершает вызов без значения
512 Записывает в bSuccessfullyInitialized значение true
513 Вызывает SetInitCompleted(true)
```

<a id="sym-564814"></a>

## UPCGTextureData::InitializeInternal::__anon560e6f510802

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 466 · function

```
UPCGTextureData::InitializeInternal::__anon560e6f510802(bool bIsDone)
```

Лямбда AST · строки 466–471

```
465 Захват лямбды — [bOutInitializeCompleted]
467 Если (bOutInitializeCompleted)
469   Записывает в *bOutInitializeCompleted значение bIsDone
```

<a id="sym-564815"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 516 · function

```
bool UPCGTextureData::Initialize(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool bCreateCPUDuplicateEditorOnly)
```

AST · строки 516–523

```
518 Записывает в ResourceType значение EPCGTextureResourceType::TextureObject
520 Объявляет — bool bInitializeDone = false;
521 Вызывает InitializeInternal(InTexture, InTextureIndex, InTransform, &bInitializeDone, bCreateCPUDuplicateEditorOnly)
522 Возвращает bInitializeDone
```

<a id="sym-564816"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 526 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPCGTextureData::Initialize(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool bCreateCPUDuplicateEditorOnly,bool bInSkipReadbackToCPU)
```

Возвращает результат Initialize с аргументами InTexture, InTextureIndex, InTransform, bCreateCPUDuplicateEditorOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает Initialize(InTexture, InTextureIndex, InTransform, bCreateCPUDuplicateEditorOnly)
```

<a id="sym-564817"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 532 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UPCGTextureData::Initialize(TRefCountPtr<IPooledRenderTarget> InTextureHandle,uint32 InTextureIndex,const FTransform & InTransform)
```

AST · строки 532–552

```
534 Записывает в ResourceType значение EPCGTextureResourceType::ExportedTexture
535 Записывает в TextureHandle значение InTextureHandle
536 Записывает в TextureIndex значение InTextureIndex
537 Записывает в Transform значение InTransform
538 Записывает в Format значение InTextureHandle.IsValid() ? InTextureHandle->GetDesc().Format : PF_Unknown
540 Записывает в Bounds значение FBox(EForceInit::ForceInit)
541 Обновляет Bounds операцией += с FVector(-1.0f, -1.0f, 0.0f)
542 Обновляет Bounds операцией += с FVector(1.0f, 1.0f, 0.0f)
543 Записывает в Bounds значение Bounds.TransformBy(Transform)
546 Объявляет — const FIntPoint Extent = InTextureHandle.IsValid() ? InTextureHandle->GetDesc().Extent : FIntPoint::ZeroValue;
547 Записывает в Width значение Extent.X
548 Записывает в Height значение Extent.Y
549 Записывает в bSuccessfullyInitialized значение true
551 Возвращает bSuccessfullyInitialized
```

<a id="sym-564818"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 555 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPCGTextureData::Initialize(TRefCountPtr<IPooledRenderTarget> InTextureHandle,uint32 InTextureIndex,const FTransform & InTransform,bool bInSkipReadbackToCPU)
```

AST · строки 555–558

```
557 Возвращает Initialize(MoveTemp(InTextureHandle), InTextureIndex, InTransform)
```

<a id="sym-564819"></a>

## UPCGTexture2DSingleBaseData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 561 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UPCGTexture2DSingleBaseData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 561–565

```
563 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
564 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ColorData.GetAllocatedSize())
```

<a id="sym-564820"></a>

## UPCGTextureData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 567 · function

```
void UPCGTextureData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 567–583

```
569 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
571 Ветка препроцессора — #if WITH_EDITORONLY_DATA
572   Если (FPCGGraphCache::IsGatheringCacheSize() && FPCGGraphCache::CacheSizeDetailLevel() == 0 && ::IsValid(DuplicateTexture) && DuplicateTexture->Source.IsValid() && DuplicateTexture->Source.GetNumMips() > 0)
578     Вызывает DuplicateTexture->Source.LockMipReadOnly(0)
579     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(DuplicateTexture->Source.CalcMipSize(0))
580     Вызывает DuplicateTexture->Source.UnlockMip(0)
```

<a id="sym-564821"></a>

## UPCGTextureData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 585 · function

```
void UPCGTextureData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 585–591

```
587 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
590 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564822"></a>

## UPCGTextureData::GetTextureRHI

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 593 · function

```
FTextureRHIRef UPCGTextureData::GetTextureRHI() const
```

AST · строки 593–604

```
595 Если (ResourceType == EPCGTextureResourceType::TextureObject)
597   Объявляет — FTextureResource* Resource = Texture.IsValid() ? Texture->GetResource() : nullptr;
598   Возвращает Resource ? Resource->GetTextureRHI() : nullptr
600 Иначе
602   Возвращает TextureHandle ? TextureHandle->GetRHI() : nullptr
```

<a id="sym-564823"></a>

## UPCGTextureData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 606 · function

```
UPCGSpatialData * UPCGTextureData::CopyInternal(FPCGContext * Context) const
```

AST · строки 606–616

```
608 Объявляет — UPCGTextureData* NewTextureData = FPCGContext::NewObject_AnyThread<UPCGTextureData>(Context);
610 Вызывает CopyBaseTextureData(NewTextureData)
612 Записывает в NewTextureData->ResourceType значение ResourceType
613 Записывает в NewTextureData->Texture значение Texture
615 Возвращает NewTextureData
```

<a id="sym-564824"></a>

## UPCGTextureData::TryReadbackFromCPUTexture

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 618 · function

```
TOptional<bool> UPCGTextureData::TryReadbackFromCPUTexture()
```

AST · строки 618–749

```
620 Если (!Texture.IsValid())
622   Возвращает false
626 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
627 Если (!Texture2D)
629   Возвращает false
632 Ветка препроцессора — #if WITH_EDITOR
633   Если (!Texture2D->IsAsyncCacheComplete())
636     Возвращает {}
640 Объявляет — FSharedImageConstRef CPUTextureRef = Texture2D->GetCPUCopy();
641 Если (!CPUTextureRef.IsValid())
643   Возвращает false
646 Записывает в Width значение CPUTextureRef->SizeX
647 Записывает в Height значение CPUTextureRef->SizeY
649 Объявляет — const int32 PixelCount = Width * Height;
650 Вызывает ColorData.SetNum(PixelCount)
652 Если (CPUTextureRef->Format == ERawImageFormat::G8)
654   Объявляет — const TArrayView64<const uint8> DataView = CPUTextureRef->AsG8();
656   Цикл — for (int32 D = 0; D < PixelCount; ++D)
658     Записывает в ColorData[D] значение FColor(DataView[D], DataView[D], DataView[D]).ReinterpretAsLinear()
661 Иначе
661   Если (CPUTextureRef->Format == ERawImageFormat::BGRA8)
663     Объявляет — const TArrayView64<const FColor> DataView = CPUTextureRef->AsBGRA8();
666     Цикл — for (int32 D = 0; D < PixelCount; ++D)
668       Записывает в ColorData[D] значение DataView[D].ReinterpretAsLinear()
671   Иначе
671     Если (CPUTextureRef->Format == ERawImageFormat::BGRE8)
673       Объявляет — const TArrayView64<const FColor> DataView = CPUTextureRef->AsBGRE8();
676       Цикл — for (int32 D = 0; D < PixelCount; ++D)
678         Записывает в ColorData[D] значение DataView[D].ReinterpretAsLinear()
681     Иначе
681       Если (CPUTextureRef->Format == ERawImageFormat::RGBA16)
683         Объявляет — const TArrayView64<const uint16> DataView = CPUTextureRef->AsRGBA16();
684         Вызывает check(PixelCount * 4 == DataView.Num())
686         Цикл — for (int32 D = 0; D < PixelCount; ++D)
688           Объявляет — const uint32 Index = D * 4;
689           Записывает в ColorData[D] значение FLinearColor(DataView[Index + 0], DataView[Index + 1], DataView[Index + 2], DataView[Index + 3])
692       Иначе
692         Если (CPUTextureRef->Format == ERawImageFormat::RGBA16F)
694           Объявляет — const TArrayView64<const FFloat16Color> DataView = CPUTextureRef->AsRGBA16F();
696           Цикл — for (int32 D = 0; D < PixelCount; ++D)
698             Записывает в ColorData[D] значение FLinearColor(DataView[D])
701         Иначе
701           Если (CPUTextureRef->Format == ERawImageFormat::RGBA32F)
703             Объявляет — const TArrayView64<const FLinearColor> DataView = CPUTextureRef->AsRGBA32F();
705             Цикл — for (int32 D = 0; D < PixelCount; ++D)
707               Записывает в ColorData[D] значение DataView[D]
710           Иначе
710             Если (CPUTextureRef->Format == ERawImageFormat::G16)
712               Объявляет — const TArrayView64<const uint16> DataView = CPUTextureRef->AsG16();
714               Цикл — for (int32 D = 0; D < PixelCount; ++D)
716                 Записывает в ColorData[D] значение FColor(DataView[D], DataView[D], DataView[D]).ReinterpretAsLinear()
719             Иначе
719               Если (CPUTextureRef->Format == ERawImageFormat::R16F)
721                 Объявляет — const TArrayView64<const FFloat16> DataView = CPUTextureRef->AsR16F();
723                 Цикл — for (int32 D = 0; D < PixelCount; ++D)
725                   Записывает в ColorData[D] значение FLinearColor(DataView[D], DataView[D], DataView[D])
728               Иначе
728                 Если (CPUTextureRef->Format == ERawImageFormat::R32F)
730                   Объявляет — const TArrayView64<const float> DataView = CPUTextureRef->AsR32F();
732                   Цикл — for (int32 D = 0; D < PixelCount; ++D)
734                     Записывает в ColorData[D] значение FLinearColor(DataView[D], DataView[D], DataView[D])
737                 Иначе
739                   Вызывает UE_LOGF(LogPCG, Error, "PCGTextureReadback has an invalid format (%d) for CPU texture '%ls'.", CPUTextureRef->Format, *Texture2D->GetFName().ToString())
741                   Записывает в Width значение 0
742                   Записывает в Height значение 0
743                   Вызывает ColorData.SetNum(0)
745                   Возвращает false
748 Возвращает true
```

<a id="sym-564825"></a>

## UPCGTextureData::DispatchReadbackFromGPU

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 751 · function

```
bool UPCGTextureData::DispatchReadbackFromGPU()
```

AST · строки 751–873

```
753 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTextureData::DispatchReadbackFromGPU)
755 Если (bReadbackInitiated)
757   Возвращает bIsReadbackComplete
760 Если (ResourceType == EPCGTextureResourceType::TextureObject)
762   Если (!Texture.IsValid())
764     Возвращает true
767   Если (!bUpdatedReadbackTextureResource)
771     Если (!Texture->GetResource())
773       Вызывает Texture->UpdateResource()
776     Записывает в bUpdatedReadbackTextureResource значение true
779   Если (Texture->HasPendingInitOrStreaming())
781     Возвращает false
785 Если (FTextureRHIRef TextureRHI = GetTextureRHI())
787   Объявляет — FPCGTextureReadbackDispatchParams Params;
788   Записывает в Params.SourceTexture значение TextureRHI
790   Записывает в Params.SourceSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
791   Записывает в Params.SourceTextureIndex значение TextureIndex
793   Объявляет — const FIntVector TextureSize = TextureRHI->GetDesc().GetSize();
794   Записывает в Params.SourceDimensions значение FIntPoint(TextureSize.X, TextureSize.Y)
796   Объявляет — TWeakObjectPtr<UPCGTextureData> ThisWeakPtr(this);
797   Объявляет — const FString ResourceName = *TextureRHI->GetName().ToString();
799   Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(PCGTextureSamplingHelpers::GTriggerReadbackCaptureDispatches > 0, TEXT("PCGTextureReadbackCapture"));
800   Записывает в PCGTextureSamplingHelpers::GTriggerReadbackCaptureDispatches значение FMath::Max(PCGTextureSamplingHelpers::GTriggerReadbackCaptureDispatches - 1, 0)
802   Вызывает FPCGTextureReadbackInterface::Dispatch(Params, [ThisWeakPtr, TextureSize, ResourceName](void* OutBuffer, int32 ReadbackWidth, int32 ReadbackHeight) { TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTextureData::DispatchReadbackFromGPU::DispatchCallback); UPCGTextureData* This = ThisWeakPtr.IsValid() ? ThisWeakPtr.Get() : nullptr; if (!This) { return; } // Texture readbacks can require memory alignment, e.g. a 127x127 texture can be readback as 128x128. // So when initializing the CPU data, we should ignore the additional pixels. const int32 ReadbackPaddingWidth = ReadbackWidth - TextureSize.X; const int32 ReadbackPaddingHeight = ReadbackHeight - TextureSize.Y; if (ReadbackPaddingWidth < 0 || ReadbackPaddingHeight < 0) { UE_LOGF(LogPCG, Error, "PCGTextureData readback has smaller dimensions than the source texture '%ls'. Expected greater than or equal to (%d, %d), received (%d, %d).", *ResourceName, TextureSize.X, TextureSize.Y, ReadbackWidth, ReadbackHeight); This->bIsReadbackComplete = true; return; } if (const FColor* FormattedImageData = reinterpret_cast<const FColor*>(OutBuffer)) { This->Width = TextureSize.X; This->Height = TextureSize.Y; This->ColorData.SetNum(TextureSize.X * TextureSize.Y); int32 ActualTexelIndex = 0; for (int32 TexelY = 0; TexelY < TextureSize.Y; ++TexelY) { for (int32 TexelX = 0; TexelX < TextureSize.X; ++TexelX) { const int32 ReadbackTexelIndex = TexelY * ReadbackWidth + TexelX; This->ColorData[ActualTexelIndex++] = FormattedImageData[ReadbackTexelIndex].ReinterpretAsLinear(); } } } else { UE_LOGF(LogPCG, Error, "PCGTextureData unable to get readback results from '%ls'.", *ResourceName); } This->bIsReadbackComplete = true; })
853   Записывает в bReadbackInitiated значение true
855 Иначе
857   Если (Texture.IsValid())
859     Вызывает UE_LOGF(LogPCG, Error, "PCGTextureData failed to acquire texture resource for '%ls'.", *Texture->GetFName().ToString())
861   Иначе
863     Вызывает UE_LOGF(LogPCG, Error, "PCGTextureData failed to acquire texture resource.")
867   Записывает в bIsReadbackComplete значение true
868   Возвращает true
872 Возвращает false
```

<a id="sym-564826"></a>

## UPCGTextureData::DispatchReadbackFromGPU::__anon560e6f510902

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 803 · function

```
UPCGTextureData::DispatchReadbackFromGPU::__anon560e6f510902(void* OutBuffer, int32 ReadbackWidth, int32 ReadbackHeight)
```

Лямбда AST · строки 803–851

```
802 Захват лямбды — [ThisWeakPtr, TextureSize, ResourceName]
804 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGTextureData::DispatchReadbackFromGPU::DispatchCallback)
806 Объявляет — UPCGTextureData* This = ThisWeakPtr.IsValid() ? ThisWeakPtr.Get() : nullptr;
807 Если (!This)
809   Завершает вызов без значения
814 Объявляет — const int32 ReadbackPaddingWidth = ReadbackWidth - TextureSize.X;
815 Объявляет — const int32 ReadbackPaddingHeight = ReadbackHeight - TextureSize.Y;
817 Если (ReadbackPaddingWidth < 0 || ReadbackPaddingHeight < 0)
819   Вызывает UE_LOGF(LogPCG, Error, "PCGTextureData readback has smaller dimensions than the source texture '%ls'. Expected greater than or equal to (%d, %d), received (%d, %d).", *ResourceName, TextureSize.X, TextureSize.Y, ReadbackWidth, ReadbackHeight)
824   Записывает в This->bIsReadbackComplete значение true
825   Завершает вызов без значения
828 Если (const FColor* FormattedImageData = reinterpret_cast<const FColor*>(OutBuffer))
830   Записывает в This->Width значение TextureSize.X
831   Записывает в This->Height значение TextureSize.Y
832   Вызывает This->ColorData.SetNum(TextureSize.X * TextureSize.Y)
834   Объявляет — int32 ActualTexelIndex = 0;
836   Цикл — for (int32 TexelY = 0; TexelY < TextureSize.Y; ++TexelY)
838     Цикл — for (int32 TexelX = 0; TexelX < TextureSize.X; ++TexelX)
840       Объявляет — const int32 ReadbackTexelIndex = TexelY * ReadbackWidth + TexelX;
841       Записывает в This->ColorData[ActualTexelIndex++] значение FormattedImageData[ReadbackTexelIndex].ReinterpretAsLinear()
845 Иначе
847   Вызывает UE_LOGF(LogPCG, Error, "PCGTextureData unable to get readback results from '%ls'.", *ResourceName)
850 Записывает в This->bIsReadbackComplete значение true
```

<a id="sym-564827"></a>

## UPCGTextureData::RequestCPUReadback

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 875 · function

```
bool UPCGTextureData::RequestCPUReadback()
```

AST · строки 875–919

```
877 Вызывает check(IsInGameThread())
879 Если (IsReadbackComplete())
881   Возвращает true
885 Если (ResourceType == EPCGTextureResourceType::TextureObject)
887   Объявляет — TOptional<bool> ReadbackFromCPU = TryReadbackFromCPUTexture();
888   Если (!ReadbackFromCPU.IsSet())
891     Возвращает false
894   Если (*ReadbackFromCPU)
896     Записывает в bIsReadbackComplete значение true
897     Возвращает true
901 Ветка препроцессора — #if WITH_EDITOR
903   Объявляет — TOptional<bool> ReadbackFromBulkData = TryReadbackFromTextureBulkData();
904   Если (!ReadbackFromBulkData.IsSet())
907     Возвращает false
910   Если (*ReadbackFromBulkData)
912     Записывает в bIsReadbackComplete значение true
913     Возвращает true
918 Возвращает DispatchReadbackFromGPU()
```

<a id="sym-564828"></a>

## UPCGTextureData::TryReadbackFromTextureBulkData

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 922 · function

```
TOptional<bool> UPCGTextureData::TryReadbackFromTextureBulkData()
```

AST · строки 922–1000

```
924 Объявляет — UTexture2D* TextureAs2D = Cast<UTexture2D>(Texture.Get());
925 Если (!TextureAs2D)
927   Если (UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture))
929     Записывает в TextureAs2D значение Texture2DArray->SourceTextures.IsValidIndex(TextureIndex) ? Texture2DArray->SourceTextures[TextureIndex] : nullptr
933 Объявляет — UTexture2D* TextureForReadback = nullptr;
934 Объявляет — TOptional<bool> bCanGPUTextureBeCPUAccessed = PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed(TextureAs2D);
935 Если (!bCanGPUTextureBeCPUAccessed.IsSet())
937   Возвращает {}
940 Если (TextureAs2D && *bCanGPUTextureBeCPUAccessed)
942   Записывает в TextureForReadback значение TextureAs2D
944 Иначе
946   Объявляет — TOptional<bool> bCanGPUTextureBeCPUAccessedDupe = PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed(DuplicateTexture);
947   Если (!bCanGPUTextureBeCPUAccessedDupe.IsSet())
949     Возвращает {}
952   Если (*bCanGPUTextureBeCPUAccessedDupe)
954     Записывает в TextureForReadback значение DuplicateTexture
958 Если (!TextureForReadback)
960   Возвращает false
963 Если (!TextureForReadback->IsAsyncCacheComplete())
965   Возвращает {}
968 Объявляет — FTexturePlatformData* PlatformData = TextureForReadback->GetPlatformData();
969 Если (!PlatformData)
971   Вызывает UE_LOGF(LogPCG, Warning, "GetPlatformData failed")
972   Возвращает false
975 Объявляет — bool bBulkDataAccessed = false;
977 Если (const uint8_t* BulkData = reinterpret_cast<const uint8_t*>(PlatformData->Mips.IsEmpty() ? nullptr : PlatformData->Mips[0].BulkData.LockReadOnly()))
979   Записывает в bBulkDataAccessed значение true
981   Записывает в Width значение PlatformData->SizeX
982   Записывает в Height значение PlatformData->SizeY
983   Объявляет — const int32 PixelCount = Width * Height;
984   Вызывает ColorData.SetNum(PixelCount)
986   Объявляет — const FColor* FormattedImageData = reinterpret_cast<const FColor*>(BulkData);
987   Цикл — for (int32 D = 0; D < PixelCount; ++D)
989     Записывает в ColorData[D] значение FormattedImageData[D].ReinterpretAsLinear()
992   Вызывает PlatformData->Mips[0].BulkData.Unlock()
994 Иначе
994   Если (Texture.IsValid())
996     Вызывает UE_LOGF(LogPCG, Error, "PCGTextureData unable to get bulk data from '%ls'.", *Texture->GetFName().ToString())
999 Возвращает bBulkDataAccessed
```

<a id="sym-564829"></a>

## UPCGTextureData::PrepareCPUDuplicateTexture

Plugins/PCG/Source/PCG/Private/Data/PCGTextureData.cpp, строка 1002 · function

```
bool UPCGTextureData::PrepareCPUDuplicateTexture()
```

AST · строки 1002–1060

```
1006 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
1007 Если (!Texture2D)
1009   Если (UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture))
1011     Записывает в Texture2D значение Texture2DArray->SourceTextures.IsValidIndex(TextureIndex) ? Texture2DArray->SourceTextures[TextureIndex] : nullptr
1015 Если (!Texture2D)
1017   Возвращает true
1020 Объявляет — TOptional<bool> CanGPUTextureBeCPUAccessed = PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed(Texture2D);
1021 Если (!CanGPUTextureBeCPUAccessed.IsSet())
1024   Возвращает false
1027 Объявляет — TOptional<bool> IsCPUAccessible = PCGTextureSamplingHelpers::IsTextureCPUAccessible(Texture2D);
1028 Если (!IsCPUAccessible.IsSet())
1031   Возвращает false
1034 Если (!DuplicateTexture && !*CanGPUTextureBeCPUAccessed && !*IsCPUAccessible)
1037   Объявляет — FObjectDuplicationParameters DuplicationParams(Texture2D, /*Outer=*/this);
1038   Записывает в DuplicationParams.FlagMask значение GetFlags() & ~(RF_Standalone | RF_Public)
1039   Записывает в DuplicateTexture значение CastChecked<UTexture2D>(StaticDuplicateObjectEx(DuplicationParams))
1042 Если (DuplicateTexture && !bDuplicateTextureInitialized)
1045   Если (!DuplicateTexture->IsAsyncCacheComplete())
1047     Возвращает false
1050   Вызывает DuplicateTexture->PreEditChange(nullptr)
1051   Записывает в DuplicateTexture->MipGenSettings значение TextureMipGenSettings::TMGS_NoMipmaps
1052   Записывает в DuplicateTexture->CompressionSettings значение TextureCompressionSettings::TC_VectorDisplacementmap
1053   Записывает в DuplicateTexture->SRGB значение false
1054   Вызывает DuplicateTexture->PostEditChange()
1056   Записывает в bDuplicateTextureInitialized значение true
1059 Возвращает true
```

<a id="sym-564830"></a>

## FPCGInteractiveToolWorkingBaseData::GetWorkingDataIdentifier

Plugins/PCG/Source/PCG/Private/Data/PCGToolData.cpp, строка 7 · function

```
FName FPCGInteractiveToolWorkingBaseData::GetWorkingDataIdentifier() const
```

AST · строки 7–10

```
9 Возвращает WorkingDataIdentifier
```

<a id="sym-564831"></a>

## FPCGGraphToolData::FPCGGraphToolData

Plugins/PCG/Source/PCG/Private/Data/PCGToolData.cpp, строка 12 · function

```
FPCGGraphToolData::FPCGGraphToolData()
```

AST · строки 12–16

```
13 Инициализирует — : InitialActorClassToSpawn(AActor::StaticClass())
14 Пустое тело функции.
```

<a id="sym-564832"></a>

## FPCGInteractiveToolDataContainer::FindToolDataStruct

Plugins/PCG/Source/PCG/Private/Data/PCGToolData.cpp, строка 18 · function

```
const TInstancedStruct<FPCGInteractiveToolWorkingBaseData> * FPCGInteractiveToolDataContainer::FindToolDataStruct(FName WorkingDataIdentifier) const
```

AST · строки 18–29

```
20 Перебор — for (const TInstancedStruct<FPCGInteractiveToolWorkingBaseData>& Data : ToolData)
22   Если (const FPCGInteractiveToolWorkingBaseData* DataPtr = Data.GetPtr<FPCGInteractiveToolWorkingBaseData>(); DataPtr && DataPtr->GetWorkingDataIdentifier().IsEqual(WorkingDataIdentifier))
24     Возвращает &Data
28 Возвращает nullptr
```

<a id="sym-564833"></a>

## FPCGInteractiveToolDataContainer::FindMutableToolDataStruct

Plugins/PCG/Source/PCG/Private/Data/PCGToolData.cpp, строка 31 · function

```
TInstancedStruct<FPCGInteractiveToolWorkingBaseData> * FPCGInteractiveToolDataContainer::FindMutableToolDataStruct(FName WorkingDataIdentifier)
```

AST · строки 31–42

```
33 Перебор — for (TInstancedStruct<FPCGInteractiveToolWorkingBaseData>& Data : ToolData)
35   Если (const FPCGInteractiveToolWorkingBaseData* DataPtr = Data.GetPtr<FPCGInteractiveToolWorkingBaseData>(); DataPtr && DataPtr->GetWorkingDataIdentifier().IsEqual(WorkingDataIdentifier))
37     Возвращает &Data
41 Возвращает nullptr
```

<a id="sym-564834"></a>

## FPCGInteractiveToolDataContainer::RemoveToolData

Plugins/PCG/Source/PCG/Private/Data/PCGToolData.cpp, строка 44 · function

```
int32 FPCGInteractiveToolDataContainer::RemoveToolData(FName WorkingDataIdentifier)
```

AST · строки 44–57

```
46 Объявляет — int32 Result = 0;
47 Цикл — for (auto It = ToolData.CreateIterator(); It; ++It)
49   Если (const FPCGInteractiveToolWorkingBaseData* DataPtr = It->GetPtr<FPCGInteractiveToolWorkingBaseData>(); DataPtr && DataPtr->GetWorkingDataIdentifier().IsEqual(WorkingDataIdentifier))
51     Вызывает It.RemoveCurrent()
52     Операция — Result++
56 Возвращает Result
```

<a id="sym-564835"></a>

## PCGUnionDataMaths::ComputeDensity

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 19 · function

```
float PCGUnionDataMaths::ComputeDensity(float InDensityToUpdate,float InOtherDensity,EPCGUnionDensityFunction DensityFunction)
```

AST · строки 19–33

```
21 Если (DensityFunction == EPCGUnionDensityFunction::ClampedAddition)
23   Возвращает FMath::Min(InDensityToUpdate + InOtherDensity, 1.0f)
25 Иначе
25   Если (DensityFunction == EPCGUnionDensityFunction::Binary)
27     Возвращает (InOtherDensity > 0) ? 1.0f : InDensityToUpdate
29   Иначе
31     Возвращает FMath::Max(InDensityToUpdate, InOtherDensity)
```

<a id="sym-564836"></a>

## PCGUnionDataMaths::UpdateDensity

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 35 · function

```
float PCGUnionDataMaths::UpdateDensity(float & InDensityToUpdate,float InOtherDensity,EPCGUnionDensityFunction DensityFunction)
```

AST · строки 35–39

```
37 Записывает в InDensityToUpdate значение ComputeDensity(InDensityToUpdate, InOtherDensity, DensityFunction)
38 Возвращает InDensityToUpdate
```

<a id="sym-564837"></a>

## UPCGUnionData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 42 · function

```
void UPCGUnionData::Initialize(const UPCGSpatialData * InA,const UPCGSpatialData * InB)
```

AST · строки 42–47

```
44 Вызывает check(InA && InB)
45 Вызывает AddData(InA)
46 Вызывает AddData(InB)
```

<a id="sym-564838"></a>

## UPCGUnionData::AddData

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 49 · function

```
void UPCGUnionData::AddData(const UPCGSpatialData * InData)
```

AST · строки 49–74

```
51 Вызывает check(InData)
52 Вызывает check(Metadata)
54 Вызывает Data.Add(InData)
56 Если (Data.Num() == 1)
58   Записывает в TargetActor значение InData->TargetActor
59   Записывает в CachedBounds значение InData->GetBounds()
60   Записывает в CachedStrictBounds значение InData->GetStrictBounds()
61   Записывает в CachedDimension значение InData->GetDimension()
63 Иначе
65   Обновляет CachedBounds операцией += с InData->GetBounds()
66   Записывает в CachedStrictBounds значение PCGHelpers::OverlapBounds(CachedStrictBounds, InData->GetStrictBounds())
67   Записывает в CachedDimension значение FMath::Max(CachedDimension, InData->GetDimension())
70 Если (!FirstNonTrivialTransformData && InData->HasNonTrivialTransform())
72   Записывает в FirstNonTrivialTransformData значение InData
```

<a id="sym-564839"></a>

## UPCGUnionData::VisitDataNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 76 · function

```
void UPCGUnionData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

AST · строки 76–85

```
78 Перебор — for (const TObjectPtr<const UPCGSpatialData>& Datum : Data)
80   Если (Datum)
82     Вызывает Datum->VisitDataNetwork(Action)
```

<a id="sym-564840"></a>

## UPCGUnionData::ComputeCrc

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 87 · function

```
FPCGCrc UPCGUnionData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 87–107

```
89 Объявляет — FArchiveCrc32 Ar;
91 Вызывает AddToCrc(Ar, bFullDataCrc)
94 Объявляет — int32 NumOperands = Data.Num();
95 Операция — Ar << NumOperands
97 Перебор — for (const TObjectPtr<const UPCGSpatialData>& Datum : Data)
99   Если (Datum)
101     Объявляет — uint32 DatumCrc = Datum->GetOrComputeCrc(bFullDataCrc).GetValue();
102     Операция — Ar << DatumCrc
106 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-564841"></a>

## UPCGUnionData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 109 · function

```
void UPCGUnionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 109–124

```
111 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
116 Объявляет — FString ClassName = StaticClass()->GetPathName();
117 Операция — Ar << ClassName
119 Объявляет — uint32 UnionTypeValue = static_cast<uint32>(UnionType);
120 Операция — Ar << UnionTypeValue
122 Объявляет — uint32 DensityFunctionValue = static_cast<uint32>(DensityFunction);
123 Операция — Ar << DensityFunctionValue
```

<a id="sym-564842"></a>

## UPCGUnionData::GetDimension

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 126 · function

```
int UPCGUnionData::GetDimension() const
```

AST · строки 126–129

```
128 Возвращает CachedDimension
```

<a id="sym-564843"></a>

## UPCGUnionData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 131 · function

```
FBox UPCGUnionData::GetBounds() const
```

AST · строки 131–134

```
133 Возвращает CachedBounds
```

<a id="sym-564844"></a>

## UPCGUnionData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 136 · function

```
FBox UPCGUnionData::GetStrictBounds() const
```

AST · строки 136–139

```
138 Возвращает CachedStrictBounds
```

<a id="sym-564845"></a>

## UPCGUnionData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 141 · function

```
bool UPCGUnionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 141–213

```
144 Объявляет — FTransform PointTransform = InTransform;
145 Объявляет — bool bHasSetPoint = false;
147 Если (FirstNonTrivialTransformData)
149   Если (FirstNonTrivialTransformData->SamplePoint(InTransform, InBounds, OutPoint, OutMetadata))
151     Записывает в PointTransform значение OutPoint.Transform
152     Записывает в bHasSetPoint значение true
154     Если (DensityFunction == EPCGUnionDensityFunction::Binary && OutPoint.Density > 0)
156       Записывает в OutPoint.Density значение 1.0f
161 Объявляет — TArray<const UPCGSpatialData*> DataRawPtr = Data;
163 Объявляет — const bool bSkipLoop = (bHasSetPoint && !OutMetadata && OutPoint.Density >= 1.0f);
164 Объявляет — const int32 DataCount = DataRawPtr.Num();
165 Цикл — for (int32 DataIndex = 0; DataIndex < DataCount && !bSkipLoop; ++DataIndex)
167   Если (DataRawPtr[DataIndex] == FirstNonTrivialTransformData)
169     Переходит к следующей итерации — continue;
172   Объявляет — FPCGPoint PointInData;
173   Если (DataRawPtr[DataIndex]->SamplePoint(PointTransform, InBounds, PointInData, OutMetadata))
175     Если (!bHasSetPoint)
177       Записывает в OutPoint значение PointInData
178       Записывает в bHasSetPoint значение true
180     Иначе
183       Вызывает PCGUnionDataMaths::UpdateDensity(OutPoint.Density, PointInData.Density, DensityFunction)
185       Записывает в OutPoint.Color значение FVector4( FMath::Max(OutPoint.Color.X, PointInData.Color.X), FMath::Max(OutPoint.Color.Y, PointInData.Color.Y), FMath::Max(OutPoint.Color.Z, PointInData.Color.Z), FMath::Max(OutPoint.Color.W, PointInData.Color.W))
192       Если (OutMetadata)
194         Если (OutPoint.MetadataEntry != PCGInvalidEntryKey && PointInData.MetadataEntry != PCGInvalidEntryKey)
196           Вызывает OutMetadata->MergePointAttributesSubset(OutPoint, OutMetadata, OutMetadata, PointInData, OutMetadata, DataRawPtr[DataIndex]->Metadata, OutPoint, EPCGMetadataOp::Max)
198         Иначе
198           Если (PointInData.MetadataEntry != PCGInvalidEntryKey)
200             Записывает в OutPoint.MetadataEntry значение PointInData.MetadataEntry
205     Если (bHasSetPoint && !OutMetadata && OutPoint.Density >= 1.0f)
207       Выходит из ближайшего цикла или switch — break;
212 Возвращает (bHasSetPoint && OutPoint.Density > 0)
```

<a id="sym-564846"></a>

## UPCGUnionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 215 · function

```
bool UPCGUnionData::HasNonTrivialTransform() const
```

AST · строки 215–218

```
217 Возвращает (FirstNonTrivialTransformData != nullptr || Super::HasNonTrivialTransform())
```

<a id="sym-564847"></a>

## UPCGUnionData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 220 · function

```
const UPCGSpatialData * UPCGUnionData::FindFirstConcreteShapeFromNetwork() const
```

AST · строки 220–233

```
223 Перебор — for (const TObjectPtr<const UPCGSpatialData>& Datum : Data)
225   Объявляет — const UPCGSpatialData* Candidate = Datum ? Datum->FindFirstConcreteShapeFromNetwork() : nullptr;
226   Если (Candidate)
228     Возвращает Candidate
232 Возвращает nullptr
```

<a id="sym-564848"></a>

## UPCGUnionData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 235 · function

```
const UPCGPointData * UPCGUnionData::CreatePointData(FPCGContext * Context) const
```

AST · строки 235–240

```
237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGUnionData::CreatePointData)
239 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass(), [](FPCGContext* InContext, const UPCGSpatialData* InSpatialData) { return InSpatialData->ToPointData(InContext); }), ECastCheckedType::NullAllowed)
```

<a id="sym-564849"></a>

## UPCGUnionData::CreatePointData::__anon11606fe90102

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 239 · function

```
UPCGUnionData::CreatePointData::__anon11606fe90102(FPCGContext* InContext, const UPCGSpatialData* InSpatialData)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Возвращает InSpatialData->ToPointData(InContext)
```

<a id="sym-564850"></a>

## UPCGUnionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 242 · function

```
const UPCGPointArrayData * UPCGUnionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 242–247

```
244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGUnionData::CreatePointArrayData)
246 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass(), [](FPCGContext* InContext, const UPCGSpatialData* InSpatialData) { return InSpatialData->ToPointArrayData(InContext); }), ECastCheckedType::NullAllowed)
```

<a id="sym-564851"></a>

## UPCGUnionData::CreatePointArrayData::__anon11606fe90202

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 246 · function

```
UPCGUnionData::CreatePointArrayData::__anon11606fe90202(FPCGContext* InContext, const UPCGSpatialData* InSpatialData)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Возвращает InSpatialData->ToPointArrayData(InContext)
```

<a id="sym-564852"></a>

## UPCGUnionData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 249 · function

```
const UPCGBasePointData * UPCGUnionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const UPCGSpatialData *)> ToPointDataFunc) const
```

AST · строки 249–397

```
251 Объявляет — const bool bBinaryDensity = (DensityFunction == EPCGUnionDensityFunction::Binary);
254 Если (Data.Num() == 0)
256   Вызывает UE_LOGF(LogPCG, Error, "Invalid union")
257   Возвращает nullptr
259 Иначе
259   Если (Data.Num() == 1 && !bBinaryDensity)
261     Вызывает UE_LOGF(LogPCG, Verbose, "Union is trivial")
262     Возвращает ToPointDataFunc(Context, Data[0])
266 Объявляет — TArray<const UPCGSpatialData*> DataRawPtr = Data;
267 Объявляет — TArray<const UPCGMetadata*> InputMetadatas;
268 Вызывает InputMetadatas.SetNumUninitialized(Data.Num())
270 Объявляет — const UPCGBasePointData* FirstSource = ToPointDataFunc(Context, DataRawPtr[0]);
271 Записывает в InputMetadatas[0] значение FirstSource->Metadata
273 Цикл — for (int32 i = 1; i < DataRawPtr.Num(); i++)
275   Записывает в InputMetadatas[i] значение ToPointDataFunc(Context, DataRawPtr[i])->Metadata
278 Объявляет — UPCGBasePointData* PointData = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
279 Объявляет — UPCGMetadata* OutMetadata = PointData->MutableMetadata();
281 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
282 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
284 Записывает в InitializeFromDataParams.SourceOverride значение FirstSource
285 Вызывает PointData->InitializeFromDataWithParams(InitializeFromDataParams)
287 Выбор ветви — switch (UnionType)
289   Ветка EPCGUnionType::LeftToRightPriority
290   Ветка default
291     Вызывает CreateSequentialPointData(Context, DataRawPtr, InputMetadatas, PointData, OutMetadata, /*bLeftToRight=*/true, ToPointDataFunc)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка EPCGUnionType::RightToLeftPriority
295     Вызывает CreateSequentialPointData(Context, DataRawPtr, InputMetadatas, PointData, OutMetadata, /*bLeftToRight=*/false, ToPointDataFunc)
296     Выходит из ближайшего цикла или switch — break;
298   Ветка EPCGUnionType::KeepAll
300     Объявляет — int32 PointInputCount = 0;
301     Объявляет — TArray<const UPCGBasePointData*> PointInputDatas;
302     Вызывает PointInputDatas.SetNumUninitialized(DataRawPtr.Num())
303     Цикл — for (int32 Index = 0; Index < PointInputDatas.Num(); ++Index)
305       Записывает в PointInputDatas[Index] значение ToPointDataFunc(Context, DataRawPtr[Index])
306       Обновляет PointInputCount операцией += с PointInputDatas[Index]->GetNumPoints()
309     Объявляет — const EPCGPointNativeProperties PropertiesToAllocate = UPCGBasePointData::GetPropertiesToAllocateFromPointData(PointInputDatas);
311     Если (PointInputCount > 0)
313       Вызывает PointData->SetNumPoints(PointInputCount)
314       Вызывает PointData->AllocateProperties(PropertiesToAllocate)
316       Объявляет — int32 NumWritten = 0;
318       Цикл — for (int32 DataIndex = 0; DataIndex < DataRawPtr.Num(); ++DataIndex)
320         Объявляет — const UPCGSpatialData* Datum = DataRawPtr[DataIndex];
321         Объявляет — const UPCGBasePointData* DatumPointData = PointInputDatas[DataIndex];
322         Объявляет — const UPCGMetadata* DatumPointMetadata = DatumPointData->Metadata;
324         Объявляет — const int32 DatumNumPoints = DatumPointData->GetNumPoints();
325         Объявляет — const int32 TargetPointOffset = NumWritten;
327         Если (DatumNumPoints > 0)
329           Вызывает DatumPointData->CopyPointsTo(PointData, 0, TargetPointOffset, DatumNumPoints)
330           Обновляет NumWritten операцией += с DatumNumPoints
332           Если (DataIndex > 0)
334             Объявляет — TPCGValueRange<int64> TargetMetadataEntryRange = PointData->GetMetadataEntryValueRange();
337             Цикл — for (int32 TargetIndex = TargetPointOffset; TargetIndex < TargetPointOffset + DatumNumPoints; ++TargetIndex)
339               Записывает в TargetMetadataEntryRange[TargetIndex] значение PCGInvalidEntryKey
342             Если (OutMetadata && DatumPointMetadata && DatumPointMetadata->GetAttributeCount() > 0)
344               Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> DatumKeys;
345               Вызывает DatumKeys.SetNumUninitialized(DatumNumPoints)
347               Объявляет — const TConstPCGValueRange<int64> DatumMetadataEntryRange = DatumPointData->GetConstMetadataEntryValueRange();
348               Цикл — for (int32 DatumIndex = 0; DatumIndex < DatumKeys.Num(); ++DatumIndex)
350                 Записывает в DatumKeys[DatumIndex] значение DatumMetadataEntryRange[DatumIndex]
353               Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> TargetKeys;
354               Вызывает TargetKeys.SetNumUninitialized(DatumNumPoints)
356               Цикл — for (int32 TargetIndex = 0; TargetIndex < TargetKeys.Num(); ++TargetIndex)
358                 Записывает в TargetKeys[TargetIndex] значение PCGInvalidEntryKey
361               Вызывает PointData->Metadata->SetAttributes(DatumKeys, DatumPointMetadata, TargetKeys, Context)
364               Цикл — for (int32 TargetIndex = 0; TargetIndex < TargetKeys.Num(); ++TargetIndex)
366                 Записывает в TargetMetadataEntryRange[TargetPointOffset + TargetIndex] значение TargetKeys[TargetIndex]
374       Если (bBinaryDensity)
376         Если (EnumHasAllFlags(PointData->GetAllocatedProperties(), EPCGPointNativeProperties::Density))
378           Объявляет — TPCGValueRange<float> DensityRange = PointData->GetDensityValueRange(/*bAllocate=*/false);
379           Перебор — for (float& Density : DensityRange)
381             Записывает в Density значение ((Density > 0) ? 1.0f : 0)
384         Иначе
386           Вызывает PointData->SetDensity(PointData->GetDensity(0) > 0 ? 1.0f : 0)
391     Выходит из ближайшего цикла или switch — break;
394 Вызывает UE_LOGF(LogPCG, Verbose, "Union generated %d points out of %d data sources", PointData->GetNumPoints(), Data.Num())
396 Возвращает PointData
```

<a id="sym-564853"></a>

## UPCGUnionData::CreateSequentialPointData

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 399 · function

```
void UPCGUnionData::CreateSequentialPointData(FPCGContext * Context,TArray<const UPCGSpatialData * > & InputDatas,TArray<const UPCGMetadata * > & InputMetadatas,UPCGBasePointData * OutPointData,UPCGMetadata * OutMetadata,bool bLeftToRight,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const UPCGSpatialData *)> ToPointDataFunc) const
```

AST · строки 399–570

```
401 Вызывает check(OutPointData)
403 Объявляет — int32 PointInputCount = 0;
405 Объявляет — TArray<const UPCGBasePointData*> PointInputDatas;
406 Вызывает PointInputDatas.SetNumUninitialized(InputDatas.Num())
407 Цикл — for (int32 Index = 0; Index < PointInputDatas.Num(); ++Index)
409   Записывает в PointInputDatas[Index] значение ToPointDataFunc(Context, InputDatas[Index])
410   Обновляет PointInputCount операцией += с PointInputDatas[Index]->GetNumPoints()
413 Вызывает OutPointData->SetNumPoints(PointInputCount, /*bInitializeValues=*/false)
415 Объявляет — const EPCGPointNativeProperties PropertiesToAllocate = UPCGBasePointData::GetPropertiesToAllocateFromPointData(PointInputDatas);
416 Вызывает OutPointData->AllocateProperties(PropertiesToAllocate | EPCGPointNativeProperties::MetadataEntry | EPCGPointNativeProperties::Density)
417 Объявляет — const bool bSetColor = EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Color);
419 Операция — struct FIndexParams { FIndexParams(const int32 InFirstDataIndex, const int32 InLastDataIndex, const int32 InDataIndexIncrement) : FirstDataIndex(InFirstDataIndex), LastDataIndex(InLastDataIndex), DataIndexIncrement(InDataIndexIncrement), CurrentIndex(0) {} const int32 FirstDataIndex; const int32 LastDataIndex; const int32 DataIndexIncrement; int32 CurrentIndex; }
430 Объявляет — FIndexParams IndexParams( /*InFirstDataIndex=*/bLeftToRight ? 0 : InputDatas.Num() - 1, /*InLastDataIndex=*/bLeftToRight ? InputDatas.Num() : -1, /*InDataIndexIncrement=*/bLeftToRight ? 1 : -1);
435 Объявляет — int32 PointOffset = 0;
437 Объявляет — auto MoveDataRange = [OutPointData, &PointOffset](int32 ReadIndex, int32 WriteIndex, int32 Count) { OutPointData->MoveRange(ReadIndex + PointOffset, WriteIndex + PointOffset, Count); };
442 Объявляет — auto Finished = [&PointOffset](int32 Count) { PointOffset += Count; };
447 Объявляет — auto ProcessRange = [this, &PointOffset, &PointInputDatas, &InputDatas, &InputMetadatas, OutPointData, OutMetadata, bSetColor](int32 StartReadIndex, int32 StartWriteIndex, int32 Count, FIndexParams& IndexParams) { const UPCGBasePointData* CurrentPointData = PointInputDatas[IndexParams.CurrentIndex]; const FConstPCGPointValueRanges InRanges(CurrentPointData); FPCGPointValueRanges OutRanges(OutPointData, /*bAllocate=*/false); // Use const range for values we are not explicitely writing to const FConstPCGPointValueRanges ConstOutRanges(OutPointData); int32 NumWritten = 0; for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { const int32 WriteIndex = StartWriteIndex + NumWritten; // Discard point if it is already covered by a previous data bool bPointToExclude = false; for (int32 PreviousDataIndex = IndexParams.FirstDataIndex; PreviousDataIndex != IndexParams.CurrentIndex; PreviousDataIndex += IndexParams.DataIndexIncrement) { if (InputDatas[PreviousDataIndex]->GetDensityAtPosition(InRanges.TransformRange[ReadIndex].GetLocation()) != 0) { bPointToExclude = true; break; } } if (bPointToExclude) { continue; } check(OutMetadata); OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex); ++NumWritten; if (OutMetadata->GetParent() != InputMetadatas[IndexParams.CurrentIndex]) { OutRanges.MetadataEntryRange[WriteIndex] = OutMetadata->AddEntry(); // Since we can't inherit from the parent point, we'll set the values directly here OutMetadata->SetAttributes(InRanges.MetadataEntryRange[ReadIndex], InputMetadatas[IndexParams.CurrentIndex], OutRanges.MetadataEntryRange[WriteIndex]); } if (DensityFunction == EPCGUnionDensityFunction::Binary && OutRanges.DensityRange[WriteIndex] > 0) { OutRanges.DensityRange[WriteIndex] = 1.0f; } // Update density & metadata based on current & following data for (int32 FollowingDataIndex = IndexParams.CurrentIndex + IndexParams.DataIndexIncrement; FollowingDataIndex != IndexParams.LastDataIndex; FollowingDataIndex += IndexParams.DataIndexIncrement) { const UPCGMetadata* FollowingMetadata = InputMetadatas[FollowingDataIndex]; // If density is saturated and there are no metadata attributes then we can skip this data as it will not contribute. if (OutRanges.DensityRange[WriteIndex] >= 1.0f && (!FollowingMetadata || FollowingMetadata->GetAttributeCount() == 0)) { continue; } FPCGPoint PointInData; const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(ConstOutRanges.BoundsMinRange[WriteIndex], ConstOutRanges.BoundsMaxRange[WriteIndex]); if (InputDatas[FollowingDataIndex]->SamplePoint(ConstOutRanges.TransformRange[WriteIndex], LocalBounds, PointInData, OutMetadata)) { // Update density PCGUnionDataMaths::UpdateDensity(OutRanges.DensityRange[WriteIndex], PointInData.Density, DensityFunction); if (bSetColor) { const FVector4& InColor = InRanges.ColorRange[ReadIndex]; FVector4& OutColor = OutRanges.ColorRange[WriteIndex]; // Update color OutColor = FVector4( FMath::Max(OutColor.X, InColor.X), FMath::Max(OutColor.Y, InColor.Y), FMath::Max(OutColor.Z, InColor.Z), FMath::Max(OutColor.W, InColor.W)); } if (OutRanges.MetadataEntryRange[WriteIndex] != PCGInvalidEntryKey && PointInData.MetadataEntry != PCGInvalidEntryKey) { OutMetadata->MergeAttributesSubset(OutRanges.MetadataEntryRange[WriteIndex], OutMetadata, OutMetadata, PointInData.MetadataEntry, OutMetadata, FollowingMetadata, OutRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Max); } else if (PointInData.MetadataEntry != PCGInvalidEntryKey) { OutRanges.MetadataEntryRange[WriteIndex] = PointInData.MetadataEntry; } } } } return NumWritten; };
546 Цикл — for (int32 DataIndex = IndexParams.FirstDataIndex; DataIndex != IndexParams.LastDataIndex; DataIndex += IndexParams.DataIndexIncrement)
548   Записывает в IndexParams.CurrentIndex значение DataIndex
550   Объявляет — auto ProcessRangeCurrentIndex = [&IndexParams, &ProcessRange, &PointOffset](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) -> int32 { return ProcessRange(StartReadIndex, StartWriteIndex + PointOffset, Count, IndexParams); };
555   Объявляет — const UPCGBasePointData* CurrentPointData = PointInputDatas[DataIndex];
556   Вызывает OutPointData->CopyUnallocatedPropertiesFrom(CurrentPointData)
558   Вызывает FPCGAsync::AsyncProcessingRangeEx( Context ? &Context->AsyncState : nullptr, CurrentPointData->GetNumPoints(), []() {}, ProcessRangeCurrentIndex, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false)
569 Вызывает OutPointData->SetNumPoints(PointOffset)
```

<a id="sym-564854"></a>

## UPCGUnionData::CreateSequentialPointData::FIndexParams::FIndexParams

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 421 · function

```
UPCGUnionData::CreateSequentialPointData::FIndexParams::FIndexParams(const int32 InFirstDataIndex,const int32 InLastDataIndex,const int32 InDataIndexIncrement)
```

AST · строки 421–422

```
422 Инициализирует — : FirstDataIndex(InFirstDataIndex), LastDataIndex(InLastDataIndex), DataIndexIncrement(InDataIndexIncrement), CurrentIndex(0)
422 Пустое тело функции.
```

<a id="sym-564855"></a>

## UPCGUnionData::CreateSequentialPointData::__anon11606fe90302

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 438 · function

```
UPCGUnionData::CreateSequentialPointData::__anon11606fe90302(int32 ReadIndex, int32 WriteIndex, int32 Count)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [OutPointData, &PointOffset]
439 Вызывает OutPointData->MoveRange(ReadIndex + PointOffset, WriteIndex + PointOffset, Count)
```

<a id="sym-564856"></a>

## UPCGUnionData::CreateSequentialPointData::__anon11606fe90402

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 443 · function

```
UPCGUnionData::CreateSequentialPointData::__anon11606fe90402(int32 Count)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [&PointOffset]
444 Обновляет PointOffset операцией += с Count
```

<a id="sym-564857"></a>

## UPCGUnionData::CreateSequentialPointData::__anon11606fe90502

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 448 · function

```
UPCGUnionData::CreateSequentialPointData::__anon11606fe90502(int32 StartReadIndex, int32 StartWriteIndex, int32 Count, FIndexParams& IndexParams)
```

Лямбда AST · строки 448–542

```
447 Захват лямбды — [this, &PointOffset, &PointInputDatas, &InputDatas, &InputMetadatas, OutPointData, OutMetadata, bSetColor]
449 Объявляет — const UPCGBasePointData* CurrentPointData = PointInputDatas[IndexParams.CurrentIndex];
451 Объявляет — const FConstPCGPointValueRanges InRanges(CurrentPointData);
452 Объявляет — FPCGPointValueRanges OutRanges(OutPointData, /*bAllocate=*/false);
455 Объявляет — const FConstPCGPointValueRanges ConstOutRanges(OutPointData);
457 Объявляет — int32 NumWritten = 0;
459 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
461   Объявляет — const int32 WriteIndex = StartWriteIndex + NumWritten;
464   Объявляет — bool bPointToExclude = false;
465   Цикл — for (int32 PreviousDataIndex = IndexParams.FirstDataIndex; PreviousDataIndex != IndexParams.CurrentIndex; PreviousDataIndex += IndexParams.DataIndexIncrement)
467     Если (InputDatas[PreviousDataIndex]->GetDensityAtPosition(InRanges.TransformRange[ReadIndex].GetLocation()) != 0)
469       Записывает в bPointToExclude значение true
470       Выходит из ближайшего цикла или switch — break;
474   Если (bPointToExclude)
476     Переходит к следующей итерации — continue;
479   Вызывает check(OutMetadata)
481   Вызывает OutRanges.SetFromValueRanges(WriteIndex, InRanges, ReadIndex)
482   Операция — ++NumWritten
484   Если (OutMetadata->GetParent() != InputMetadatas[IndexParams.CurrentIndex])
486     Записывает в OutRanges.MetadataEntryRange[WriteIndex] значение OutMetadata->AddEntry()
489     Вызывает OutMetadata->SetAttributes(InRanges.MetadataEntryRange[ReadIndex], InputMetadatas[IndexParams.CurrentIndex], OutRanges.MetadataEntryRange[WriteIndex])
492   Если (DensityFunction == EPCGUnionDensityFunction::Binary && OutRanges.DensityRange[WriteIndex] > 0)
494     Записывает в OutRanges.DensityRange[WriteIndex] значение 1.0f
498   Цикл — for (int32 FollowingDataIndex = IndexParams.CurrentIndex + IndexParams.DataIndexIncrement; FollowingDataIndex != IndexParams.LastDataIndex; FollowingDataIndex += IndexParams.DataIndexIncrement)
500     Объявляет — const UPCGMetadata* FollowingMetadata = InputMetadatas[FollowingDataIndex];
503     Если (OutRanges.DensityRange[WriteIndex] >= 1.0f && (!FollowingMetadata || FollowingMetadata->GetAttributeCount() == 0))
505       Переходит к следующей итерации — continue;
508     Объявляет — FPCGPoint PointInData;
510     Объявляет — const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(ConstOutRanges.BoundsMinRange[WriteIndex], ConstOutRanges.BoundsMaxRange[WriteIndex]);
511     Если (InputDatas[FollowingDataIndex]->SamplePoint(ConstOutRanges.TransformRange[WriteIndex], LocalBounds, PointInData, OutMetadata))
514       Вызывает PCGUnionDataMaths::UpdateDensity(OutRanges.DensityRange[WriteIndex], PointInData.Density, DensityFunction)
516       Если (bSetColor)
518         Объявляет — const FVector4& InColor = InRanges.ColorRange[ReadIndex];
519         Объявляет — FVector4& OutColor = OutRanges.ColorRange[WriteIndex];
522         Записывает в OutColor значение FVector4( FMath::Max(OutColor.X, InColor.X), FMath::Max(OutColor.Y, InColor.Y), FMath::Max(OutColor.Z, InColor.Z), FMath::Max(OutColor.W, InColor.W))
529       Если (OutRanges.MetadataEntryRange[WriteIndex] != PCGInvalidEntryKey && PointInData.MetadataEntry != PCGInvalidEntryKey)
531         Вызывает OutMetadata->MergeAttributesSubset(OutRanges.MetadataEntryRange[WriteIndex], OutMetadata, OutMetadata, PointInData.MetadataEntry, OutMetadata, FollowingMetadata, OutRanges.MetadataEntryRange[WriteIndex], EPCGMetadataOp::Max)
533       Иначе
533         Если (PointInData.MetadataEntry != PCGInvalidEntryKey)
535           Записывает в OutRanges.MetadataEntryRange[WriteIndex] значение PointInData.MetadataEntry
541 Возвращает NumWritten
```

<a id="sym-564858"></a>

## UPCGUnionData::CreateSequentialPointData::__anon11606fe90602

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 551 · function

```
int32 UPCGUnionData::CreateSequentialPointData::__anon11606fe90602(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 551–553

```
550 Захват лямбды — [&IndexParams, &ProcessRange, &PointOffset]
552 Возвращает ProcessRange(StartReadIndex, StartWriteIndex + PointOffset, Count, IndexParams)
```

<a id="sym-564859"></a>

## UPCGUnionData::CreateSequentialPointData::__anon11606fe90702

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 561 · function

```
UPCGUnionData::CreateSequentialPointData::__anon11606fe90702()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Пустое тело функции.
```

<a id="sym-564860"></a>

## UPCGUnionData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 572 · function

```
UPCGSpatialData * UPCGUnionData::CopyInternal(FPCGContext * Context) const
```

AST · строки 572–585

```
574 Объявляет — UPCGUnionData* NewUnionData = FPCGContext::NewObject_AnyThread<UPCGUnionData>(Context);
576 Записывает в NewUnionData->Data значение Data
577 Записывает в NewUnionData->FirstNonTrivialTransformData значение FirstNonTrivialTransformData
578 Записывает в NewUnionData->UnionType значение UnionType
579 Записывает в NewUnionData->DensityFunction значение DensityFunction
580 Записывает в NewUnionData->CachedBounds значение CachedBounds
581 Записывает в NewUnionData->CachedStrictBounds значение CachedStrictBounds
582 Записывает в NewUnionData->CachedDimension значение CachedDimension
584 Возвращает NewUnionData
```

<a id="sym-564861"></a>

## UPCGUnionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGUnionData.cpp, строка 587 · function

```
void UPCGUnionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 587–617

```
589 Вызывает check(InParams.bInheritMetadata)
590 Вызывает check(MetadataToInitialize)
593 Если (InParams.bIsDuplicatingData)
595   Вызывает UPCGSpatialData::InitializeTargetMetadata(InParams, MetadataToInitialize)
596   Завершает вызов без значения
599 Если (!Data.IsEmpty())
603   Объявляет — FPCGInitializeFromDataParams CopyParams = InParams;
604   Записывает в CopyParams.SourceOverride значение nullptr
606   Цикл — for (int32 i = 0; i < Data.Num(); ++i)
608     Если (const UPCGSpatialData* UnionedData = Data[i])
610       Записывает в CopyParams.Source значение (InParams.SourceOverride && i == 0) ? InParams.SourceOverride.Get() : UnionedData
611       Вызывает CopyParams.Source->InitializeTargetMetadata(CopyParams, MetadataToInitialize)
616 Вызывает MetadataToInitialize->AddAttributes(Metadata)
```

<a id="sym-564862"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGVirtualTextureData.cpp, строка 14 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoVirtualTexture,UPCGVirtualTextureData)
```

Границы Ctags · строки 14–20

```
18 Вызывает check(InVirtualTextureComponent)
19 Записывает в RuntimeVirtualTexture значение InVirtualTextureComponent->GetVirtualTexture()
```

<a id="sym-564863"></a>

## UPCGVirtualTextureData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGVirtualTextureData.cpp, строка 22 · function

```
UPCGSpatialData * UPCGVirtualTextureData::CopyInternal(FPCGContext * Context) const
```

AST · строки 22–31

```
24 Объявляет — UPCGVirtualTextureData* NewTextureData = FPCGContext::NewObject_AnyThread<UPCGVirtualTextureData>(Context);
26 Вызывает CopyBaseSurfaceData(NewTextureData)
28 Записывает в NewTextureData->RuntimeVirtualTexture значение RuntimeVirtualTexture
30 Возвращает NewTextureData
```

<a id="sym-564864"></a>

## UPCGVirtualTextureData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGVirtualTextureData.cpp, строка 33 · function

```
const UPCGPointData * UPCGVirtualTextureData::CreatePointData(FPCGContext * Context) const
```

AST · строки 33–39

```
35 Объявляет — UPCGPointData* Data = FPCGContext::NewObject_AnyThread<UPCGPointData>(Context);
36 Вызывает Data->InitializeFromData(this)
38 Возвращает Data
```

<a id="sym-564865"></a>

## UPCGVirtualTextureData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGVirtualTextureData.cpp, строка 41 · function

```
const UPCGPointArrayData * UPCGVirtualTextureData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 41–47

```
43 Объявляет — UPCGPointArrayData* Data = FPCGContext::NewObject_AnyThread<UPCGPointArrayData>(Context);
44 Вызывает Data->InitializeFromData(this)
46 Возвращает Data
```

<a id="sym-564866"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 20 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoVolume,UPCGVolumeData)
```

Передаёт управление ReleaseInternalBodyInstance без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–25

```
24 Вызывает ReleaseInternalBodyInstance()
```

<a id="sym-564867"></a>

## UPCGVolumeData::ReleaseInternalBodyInstance

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 27 · function

```
void UPCGVolumeData::ReleaseInternalBodyInstance()
```

AST · строки 27–39

```
29 Если (VolumeBodyInstance)
31   Если (VolumeBodyInstance->IsValidBodyInstance())
33     Вызывает VolumeBodyInstance->TermBody()
36   Операция — delete VolumeBodyInstance
37   Записывает в VolumeBodyInstance значение nullptr
```

<a id="sym-564868"></a>

## UPCGVolumeData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 41 · function

```
void UPCGVolumeData::Initialize(AVolume * InVolume)
```

AST · строки 41–61

```
43 Вызывает check(InVolume)
44 Записывает в Volume значение InVolume
46 Если (PCGHelpers::IsRuntimeOrPIE())
48   Объявляет — const UBrushComponent* Brush = Volume->GetBrushComponent();
49   Если (Brush && Brush->BodyInstance.GetCollisionProfileName() == UCollisionProfile::NoCollision_ProfileName)
51     Вызывает UE_LOGF(LogPCG, Warning, "Volume Data points to a Brush Component which is set to NoCollision and may not function outside of editor.")
55 Объявляет — FBoxSphereBounds BoxSphereBounds = Volume->GetBounds();
58 Записывает в Bounds значение FBox::BuildAABB(BoxSphereBounds.Origin, BoxSphereBounds.BoxExtent)
60 Вызывает SetupVolumeBodyInstance()
```

<a id="sym-564869"></a>

## UPCGVolumeData::SetupVolumeBodyInstance

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 63 · function

```
void UPCGVolumeData::SetupVolumeBodyInstance()
```

AST · строки 63–86

```
65 Если (AVolume* CurrentVolume = Volume.Get())
68   Если (UBrushComponent* BrushComponent = CurrentVolume->GetBrushComponent())
70     Объявляет — FBodyInstance* BodyInstance = BrushComponent->GetBodyInstance();
71     Объявляет — UBodySetup* BodySetup = BrushComponent->GetBodySetup();
75     Если (BodyInstance && BodySetup && (!FPhysicsInterface::IsValid(BodyInstance->GetPhysicsActor()) || !BodyInstance->IsDynamic()))
77       Вызывает ReleaseInternalBodyInstance()
79       Записывает в VolumeBodyInstance значение new FBodyInstance()
80       Записывает в VolumeBodyInstance->bAutoWeld значение false
81       Записывает в VolumeBodyInstance->bSimulatePhysics значение false
82       Вызывает VolumeBodyInstance->InitBody(BodySetup, BrushComponent->GetComponentTransform(), nullptr, nullptr)
```

<a id="sym-564870"></a>

## UPCGVolumeData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 88 · function

```
void UPCGVolumeData::Initialize(const FBox & InBounds)
```

AST · строки 88–92

```
90 Записывает в Bounds значение InBounds
91 Записывает в StrictBounds значение InBounds
```

<a id="sym-564871"></a>

## UPCGVolumeData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 94 · function

```
void UPCGVolumeData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 94–127

```
96 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
100 Объявляет — FString ClassName = StaticClass()->GetPathName();
101 Операция — Ar << ClassName
103 Если (VolumeBodyInstance)
106   Вызывает FBodyInstance::StaticStruct()->SerializeItem(Ar, const_cast<FBodyInstance*>(VolumeBodyInstance), nullptr)
110 Вызывает Ar.Serialize((void*)&VoxelSize, sizeof(FVector))
113 Объявляет — auto SerializeBounds = [&Ar](FBox* Box) { check(Box); Ar << Box->IsValid; if (Box->IsValid) { Ar << Box->Min; Ar << Box->Max; } };
125 Вызывает SerializeBounds(const_cast<FBox*>(&Bounds))
126 Вызывает SerializeBounds(const_cast<FBox*>(&StrictBounds))
```

<a id="sym-564872"></a>

## UPCGVolumeData::AddToCrc::__anon30dc06b80102

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 114 · function

```
UPCGVolumeData::AddToCrc::__anon30dc06b80102(FBox* Box)
```

Лямбда AST · строки 114–123

```
113 Захват лямбды — [&Ar]
115 Вызывает check(Box)
116 Операция — Ar << Box->IsValid
118 Если (Box->IsValid)
120   Операция — Ar << Box->Min
121   Операция — Ar << Box->Max
```

<a id="sym-564873"></a>

## UPCGVolumeData::GetBounds

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 129 · function

```
FBox UPCGVolumeData::GetBounds() const
```

AST · строки 129–132

```
131 Возвращает Bounds
```

<a id="sym-564874"></a>

## UPCGVolumeData::GetStrictBounds

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 134 · function

```
FBox UPCGVolumeData::GetStrictBounds() const
```

AST · строки 134–137

```
136 Возвращает StrictBounds
```

<a id="sym-564875"></a>

## UPCGVolumeData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 139 · function

```
const UPCGPointData * UPCGVolumeData::CreatePointData(FPCGContext * Context) const
```

AST · строки 139–144

```
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGVolumeData::CreatePointData)
143 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564876"></a>

## UPCGVolumeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 146 · function

```
const UPCGPointArrayData * UPCGVolumeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 146–151

```
148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGVolumeData::CreatePointArrayData)
150 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564877"></a>

## UPCGVolumeData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 153 · function

```
const UPCGBasePointData * UPCGVolumeData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 153–167

```
155 Объявляет — PCGVolumeSampler::FVolumeSamplerParams SamplerParams;
156 Записывает в SamplerParams.VoxelSize значение VoxelSize
157 Записывает в SamplerParams.Bounds значение GetBounds()
159 Объявляет — const UPCGBasePointData* Data = PCGVolumeSampler::SampleVolume(Context, PointDataClass, SamplerParams, this);
161 Если (Data)
163   Вызывает UE_LOGF(LogPCG, Verbose, "Volume extracted %d points", Data->GetNumPoints())
166 Возвращает Data
```

<a id="sym-564878"></a>

## UPCGVolumeData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 169 · function

```
bool UPCGVolumeData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 169–209

```
177 Объявляет — const FVector InPosition = InTransform.GetLocation();
178 Если (PCGHelpers::IsInsideBounds(GetBounds(), InPosition))
180   Объявляет — float PointDensity = 0.0f;
182   Если (!Volume.IsValid() || PCGHelpers::IsInsideBounds(GetStrictBounds(), InPosition))
184     Записывает в PointDensity значение 1.0f
186   Иначе
186     Если (VolumeBodyInstance)
188       Объявляет — float OutDistanceSquared = -1.0f;
189       Если (FPhysicsInterface::GetSquaredDistanceToBody(VolumeBodyInstance, InPosition, OutDistanceSquared))
191         Записывает в PointDensity значение (OutDistanceSquared == 0.0f ? 1.0f : 0.0f)
194     Иначе
196       Записывает в PointDensity значение Volume->EncompassesPoint(InPosition) ? 1.0f : 0.0f
199   Записывает в OutPoint.Transform значение InTransform
200   Вызывает OutPoint.SetLocalBounds(InBounds)
201   Записывает в OutPoint.Density значение PointDensity
203   Возвращает OutPoint.Density > 0
205 Иначе
207   Возвращает false
```

<a id="sym-564879"></a>

## UPCGVolumeData::CopyBaseVolumeData

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 211 · function

```
void UPCGVolumeData::CopyBaseVolumeData(UPCGVolumeData * NewVolumeData) const
```

AST · строки 211–217

```
213 Записывает в NewVolumeData->VoxelSize значение VoxelSize
214 Записывает в NewVolumeData->Volume значение Volume
215 Записывает в NewVolumeData->Bounds значение Bounds
216 Записывает в NewVolumeData->StrictBounds значение StrictBounds
```

<a id="sym-564880"></a>

## UPCGVolumeData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 219 · function

```
UPCGSpatialData * UPCGVolumeData::CopyInternal(FPCGContext * Context) const
```

AST · строки 219–262

```
221 Объявляет — UPCGVolumeData* NewVolumeData = FPCGContext::NewObject_AnyThread<UPCGVolumeData>(Context);
223 Вызывает CopyBaseVolumeData(NewVolumeData)
229 Если (VolumeBodyInstance)
231   Объявляет — auto FinishVolumeSetup = [WeakVolumeData = TWeakObjectPtr<UPCGVolumeData>(NewVolumeData)](FPCGContext* InContext) { if (UPCGVolumeData* VolumeData = WeakVolumeData.Get()) { VolumeData->SetupVolumeBodyInstance(); } return true; };
241   Если (IsInGameThread())
243     Вызывает FinishVolumeSetup(Context)
245   Иначе
247     Объявляет — FPCGScheduleGenericParams Params(FinishVolumeSetup, Context->ExecutionSource.Get());
250     Записывает в Params.bCanExecuteOnlyOnMainThread значение true
252     Объявляет — FPCGTaskId MainThreadTaskId = Context->ScheduleGeneric(Params);
254     Если (MainThreadTaskId != InvalidPCGTaskId)
256       Вызывает Context->DynamicDependencies.Add(MainThreadTaskId)
261 Возвращает NewVolumeData
```

<a id="sym-564881"></a>

## UPCGVolumeData::CopyInternal::__anon30dc06b80202

Plugins/PCG/Source/PCG/Private/Data/PCGVolumeData.cpp, строка 232 · function

```
UPCGVolumeData::CopyInternal::__anon30dc06b80202(FPCGContext* InContext)
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [WeakVolumeData = TWeakObjectPtr<UPCGVolumeData>(NewVolumeData)]
233 Если (UPCGVolumeData* VolumeData = WeakVolumeData.Get())
235   Вызывает VolumeData->SetupVolumeBodyInstance()
238 Возвращает true
```

<a id="sym-564882"></a>

## PCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 32 · function

```
bool PCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded(const FPCGWorldCommonQueryParams & InParams,const UPCGData * InData,Container & OutContainer,FPCGContext * InContext,Func TransformLambda)
```

AST · строки 32–48

```
34 Если (InParams.ActorFilterFromInput != EPCGWorldQueryFilter::None)
36   Объявляет — TArray<FSoftObjectPath> FilterActors;
38   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(InData, InParams.ActorFilterInputSource, FilterActors, InContext))
40     Возвращает false
43   Вызывает OutContainer.Empty(FilterActors.Num())
44   Вызывает Algo::Transform(FilterActors, OutContainer, TransformLambda)
47 Возвращает true
```

<a id="sym-564883"></a>

## FPCGWorldCommonQueryParams::AddFilterPinIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 51 · function

```
void FPCGWorldCommonQueryParams::AddFilterPinIfNeeded(TArray<FPCGPinProperties> & PinProperties) const
```

AST · строки 51–60

```
53 Если (ActorFilterFromInput != EPCGWorldQueryFilter::None)
55   Объявляет — FPCGPinProperties& FilterActors = PinProperties.Emplace_GetRef(PCGWorldRayHitConstants::FilterActorPinLabel, EPCGDataType::PointOrParam);
56   Ветка препроцессора — #if WITH_EDITOR
57     Записывает в FilterActors.Tooltip значение LOCTEXT("ActorFilterFromInputTooltip", "All hit actors will be filtered against this list. Can be 1 list or N lists, N being the number of data in Origins pin.")
```

<a id="sym-564884"></a>

## FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 63 · function

```
bool FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded(const UPCGData * InData,TArray<TSoftObjectPtr<AActor>> & OutArray,FPCGContext * InContext) const
```

AST · строки 63–67

```
65 Возвращает PCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded<TSoftObjectPtr<AActor>>(*this, InData, OutArray, InContext, [](const FSoftObjectPath& ActorPath) -> TSoftObjectPtr<AActor> { return TSoftObjectPtr<AActor>(ActorPath); })
```

<a id="sym-564885"></a>

## FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded::__anonf85822280102

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 66 · function

```
TSoftObjectPtr<AActor> FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded::__anonf85822280102(const FSoftObjectPath& ActorPath)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Возвращает TSoftObjectPtr<AActor>(ActorPath)
```

<a id="sym-564886"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 70 · function

```
bool FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded(const UPCGData * InData,TSet<TObjectKey<AActor>> & OutSet,FPCGContext * InContext) const
```

AST · строки 70–74

```
72 Возвращает PCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded<TObjectKey<AActor>>(*this, InData, OutSet, InContext, [](const FSoftObjectPath& ActorPath) -> TObjectKey<AActor> { return TObjectKey<AActor>(Cast<AActor>(ActorPath.ResolveObject())); })
```

<a id="sym-564887"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded::__anonf85822280202

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 73 · function

```
TObjectKey<AActor> FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded::__anonf85822280202(const FSoftObjectPath& ActorPath)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает TObjectKey<AActor>(Cast<AActor>(ActorPath.ResolveObject()))
```

<a id="sym-564888"></a>

## FPCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 76 · function

```
bool FPCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded(const UPCGData * InData,TArray<FSoftObjectPath> & OutArray,FPCGContext * InContext) const
```

AST · строки 76–87

```
78 Если (ActorFilterFromInput != EPCGWorldQueryFilter::None)
80   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(InData, ActorFilterInputSource, OutArray, InContext))
82     Возвращает false
86 Возвращает true
```

<a id="sym-564889"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 89 · function

```
bool FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded(const UPCGData * InData,TSet<FObjectKey> & OutSet,FPCGContext * InContext) const
```

AST · строки 89–93

```
91 Возвращает PCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded<FObjectKey>(*this, InData, OutSet, InContext, [](const FSoftObjectPath& ObjectPath) -> FObjectKey { return FObjectKey(ObjectPath.ResolveObject()); })
```

<a id="sym-564890"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded::__anonf85822280302

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 92 · function

```
FObjectKey FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded::__anonf85822280302(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FObjectKey(ObjectPath.ResolveObject())
```

<a id="sym-564891"></a>

## FPCGWorldCommonQueryParams::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 95 · function

```
void FPCGWorldCommonQueryParams::Initialize()
```

AST · строки 95–110

```
97 Если (ActorTagFilter == EPCGWorldQueryFilter::None)
99   Вызывает ParsedActorTagsList.Reset()
101 Иначе
103   Объявляет — TArray<FString> ParsedList = PCGHelpers::GetStringArrayFromCommaSeparatedList(ActorTagsList);
104   Вызывает ParsedActorTagsList.Reset()
105   Перебор — for (const FString& Tag : ParsedList)
107     Вызывает ParsedActorTagsList.Add(FName(Tag))
```

<a id="sym-564892"></a>

## FPCGWorldVolumetricQueryParams::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 112 · function

```
void FPCGWorldVolumetricQueryParams::Initialize()
```

Передаёт управление FPCGWorldCommonQueryParams::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает FPCGWorldCommonQueryParams::Initialize()
```

<a id="sym-564893"></a>

## FPCGWorldRaycastQueryParams::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 117 · function

```
void FPCGWorldRaycastQueryParams::Initialize()
```

Передаёт управление FPCGWorldCommonQueryParams::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает FPCGWorldCommonQueryParams::Initialize()
```

<a id="sym-564894"></a>

## FPCGWorldRayHitQueryParams::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 122 · function

```
void FPCGWorldRayHitQueryParams::Initialize()
```

Передаёт управление FPCGWorldCommonQueryParams::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает FPCGWorldCommonQueryParams::Initialize()
```

<a id="sym-564895"></a>

## FPCGWorldCommonQueryParams::CommonPostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 128 · function

```
void FPCGWorldCommonQueryParams::CommonPostLoad()
```

AST · строки 128–135

```
130 Если (bIgnoreLandscapeHits_DEPRECATED != false)
132   Записывает в SelectLandscapeHits значение EPCGWorldQuerySelectLandscapeHits::Exclude
133   Записывает в bIgnoreLandscapeHits_DEPRECATED значение false
```

<a id="sym-564896"></a>

## FPCGWorldRaycastQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 138 · function

```
void FPCGWorldRaycastQueryParams::PostSerialize(const FArchive & Ar)
```

AST · строки 138–146

```
140 Ветка препроцессора — #if WITH_EDITOR
141   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
143     Вызывает CommonPostLoad()
```

<a id="sym-564897"></a>

## FPCGWorldVolumetricQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 148 · function

```
void FPCGWorldVolumetricQueryParams::PostSerialize(const FArchive & Ar)
```

AST · строки 148–156

```
150 Ветка препроцессора — #if WITH_EDITOR
151   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
153     Вызывает CommonPostLoad()
```

<a id="sym-564898"></a>

## FPCGWorldRayHitQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 158 · function

```
void FPCGWorldRayHitQueryParams::PostSerialize(const FArchive & Ar)
```

AST · строки 158–166

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
163     Вызывает CommonPostLoad()
```

<a id="sym-564899"></a>

## UPCGWorldVolumetricData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 168 · function

```
void UPCGWorldVolumetricData::Initialize(IPCGGraphExecutionSource * InExecutionSource,const FBox & InBounds)
```

AST · строки 168–173

```
170 Вызывает Super::Initialize(InBounds)
171 Вызывает SetOriginatingSource(InExecutionSource)
172 Вызывает check(InExecutionSource && InExecutionSource->GetExecutionState().GetWorld())
```

<a id="sym-564900"></a>

## UPCGWorldVolumetricData::GetOriginatingSource

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 175 · function

```
IPCGGraphExecutionSource * UPCGWorldVolumetricData::GetOriginatingSource() const
```

AST · строки 175–180

```
178 Объявляет — FGCScopeGuard Guard{};
179 Возвращает Cast<IPCGGraphExecutionSource>(OriginatingObject.ResolveObject())
```

<a id="sym-564901"></a>

## UPCGWorldVolumetricData::GetWorld

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 182 · function

```
UWorld * UPCGWorldVolumetricData::GetWorld() const
```

AST · строки 182–192

```
184 Если (IPCGGraphExecutionSource* ExecutionSource = GetOriginatingSource())
186   Возвращает ExecutionSource->GetExecutionState().GetWorld()
188 Иначе
190   Возвращает nullptr
```

<a id="sym-564902"></a>

## UPCGWorldVolumetricData::SetOriginatingSource

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 194 · function

```
void UPCGWorldVolumetricData::SetOriginatingSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 194–197

```
196 Записывает в OriginatingObject значение Cast<UObject>(InExecutionSource)
```

<a id="sym-564903"></a>

## UPCGWorldVolumetricData::GetCachedFilteredObjects

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 199 · function

```
const TSet<FObjectKey> & UPCGWorldVolumetricData::GetCachedFilteredObjects() const
```

Границы Ctags · строки 199–213

```
201 Если (!FilteredObjects.IsEmpty() && CachedFilteredObjectsDirty)
203   Объявляет — PCG::TScopeLock Lock(CachedFilteredObjectsLock);
204   Если (CachedFilteredObjectsDirty)
206     Вызывает CachedFilteredObjects.Empty(FilteredObjects.Num())
207     Вызывает Algo::Transform(FilteredObjects, CachedFilteredObjects, [](const FSoftObjectPath& SoftObjectPath) { return FObjectKey(SoftObjectPath.ResolveObject()); })
208     Записывает в CachedFilteredObjectsDirty значение false
212 Возвращает CachedFilteredObjects
```

<a id="sym-564904"></a>

## UPCGWorldVolumetricData::GetCachedFilteredObjects::__anonf85822280402

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 207 · function

```
UPCGWorldVolumetricData::GetCachedFilteredObjects::__anonf85822280402(const FSoftObjectPath& SoftObjectPath)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает FObjectKey(SoftObjectPath.ResolveObject())
```

<a id="sym-564905"></a>

## UPCGWorldVolumetricData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 215 · function

```
void UPCGWorldVolumetricData::PostLoad()
```

AST с фрагментами · строки 215–239

```
217 Вызывает Super::PostLoad()
219 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
221 Ветка препроцессора — #if WITH_EDITOR
223   Если (!ActorFilter.FilterActors_DEPRECATED.IsEmpty())
225     Вызывает Algo::Transform(ActorFilter.FilterActors_DEPRECATED, GetMutableFilteredObjects(), [](const TSoftObjectPtr<AActor> InActor) { return InActor.ToSoftObjectPath(); })
228   Если (OriginatingComponent.IsValid())
230     Вызывает SetOriginatingSource(OriginatingComponent.Get())
231     Записывает в OriginatingComponent значение nullptr
235 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Cache is dirty if filtered objects is not empty on load CachedFilteredObjectsDirty = GetConstFilteredObjects().Num() > 0;
```

<a id="sym-564906"></a>

## UPCGWorldVolumetricData::PostLoad::__anonf85822280502

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 225 · function

```
UPCGWorldVolumetricData::PostLoad::__anonf85822280502(const TSoftObjectPtr<AActor> InActor)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает InActor.ToSoftObjectPath()
```

<a id="sym-564907"></a>

## UPCGWorldVolumetricData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 241 · function

```
bool UPCGWorldVolumetricData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 241–280

```
244 Объявляет — UWorld* ResolvedWorld = GetWorld();
245 Если (!ensure(ResolvedWorld))
247   Возвращает false
250 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* ActorOverlappedAttribute = ((OutMetadata && QueryParams.bGetReferenceToActorHit) ? OutMetadata->FindOrCreateAttribute<FSoftObjectPath>(PCGPointDataConstants::ActorReferenceAttribute) : nullptr);
252 Объявляет — FCollisionObjectQueryParams ObjectQueryParams(QueryParams.CollisionChannel);
253 Объявляет — FCollisionShape CollisionShape = FCollisionShape::MakeBox(InBounds.GetExtent() * InTransform.GetScale3D());
254 Объявляет — FCollisionQueryParams Params;
255 Записывает в Params.bTraceComplex значение QueryParams.bTraceComplex
257 Объявляет — TArray<FOverlapResult> Overlaps;
258 Вызывает ResolvedWorld->OverlapMultiByObjectType(Overlaps, InTransform.TransformPosition(InBounds.GetCenter()), InTransform.GetRotation(), ObjectQueryParams, CollisionShape, Params)
260 Объявляет — TOptional<FOverlapResult> Overlap = PCGWorldQueryHelpers::FilterOverlapResults(QueryParams, GetOriginatingSource(), Overlaps, GetCachedFilteredObjects());
263 Если (Overlap.IsSet() == QueryParams.bSearchForOverlap)
265   Записывает в OutPoint значение FPCGPoint(InTransform, 1.0f, UPCGBlueprintHelpers::ComputeSeedFromPosition(InTransform.GetLocation()))
266   Вызывает OutPoint.SetLocalBounds(InBounds)
268   Если (Overlap.IsSet() && ActorOverlappedAttribute && Overlap.GetValue().GetActor())
270     Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
271     Вызывает ActorOverlappedAttribute->SetValue(OutPoint.MetadataEntry, FSoftObjectPath(Overlap.GetValue().GetActor()))
274   Возвращает true
276 Иначе
278   Возвращает false
```

<a id="sym-564908"></a>

## UPCGWorldVolumetricData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 282 · function

```
const UPCGPointData * UPCGWorldVolumetricData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 282–286

```
284 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGWorldVolumetricData::CreatePointData)
285 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, InBounds, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564909"></a>

## UPCGWorldVolumetricData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 288 · function

```
const UPCGPointArrayData * UPCGWorldVolumetricData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 288–292

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGWorldVolumetricData::CreatePointArrayData)
291 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, InBounds, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564910"></a>

## UPCGWorldVolumetricData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 294 · function

```
const UPCGBasePointData * UPCGWorldVolumetricData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 294–334

```
296 Объявляет — FBox EffectiveBounds = Bounds;
297 Если (InBounds.IsValid)
299   Если (Bounds.IsValid)
301     Записывает в EffectiveBounds значение Bounds.Overlap(InBounds)
303   Иначе
305     Записывает в EffectiveBounds значение InBounds
310 Если (!EffectiveBounds.IsValid)
312   Если (!Bounds.IsValid && !InBounds.IsValid)
314     Вызывает UE_LOGF(LogPCG, Error, "PCG World Volumetric Data cannot generate without sampling bounds. Consider using a Volume Sampler with the Unbounded option disabled.")
317   Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
319   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(this);
320   Записывает в InitializeFromDataParams.bInheritSpatialData значение false
321   Вызывает Data->InitializeFromDataWithParams(InitializeFromDataParams)
323   Возвращает Data
326 Объявляет — PCGVolumeSampler::FVolumeSamplerParams SamplerParams;
327 Записывает в SamplerParams.VoxelSize значение VoxelSize
328 Записывает в SamplerParams.Bounds значение EffectiveBounds
330 Объявляет — UPCGBasePointData* Data = PCGVolumeSampler::SampleVolume(Context, PointDataClass, SamplerParams, this);
331 Вызывает UE_LOGF(LogPCG, Verbose, "Volumetric world extracted %d points", Data->GetNumPoints())
333 Возвращает Data
```

<a id="sym-564911"></a>

## UPCGWorldVolumetricData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 336 · function

```
UPCGSpatialData * UPCGWorldVolumetricData::CopyInternal(FPCGContext * Context) const
```

AST · строки 336–348

```
338 Объявляет — UPCGWorldVolumetricData* NewVolumetricData = FPCGContext::NewObject_AnyThread<UPCGWorldVolumetricData>(Context);
340 Вызывает CopyBaseVolumeData(NewVolumetricData)
342 Вызывает NewVolumetricData->SetOriginatingSource(GetOriginatingSource())
343 Записывает в NewVolumetricData->QueryParams значение QueryParams
344 Вызывает NewVolumetricData->QueryParams.Initialize()
345 Записывает в NewVolumetricData->GetMutableFilteredObjects() значение GetConstFilteredObjects()
347 Возвращает NewVolumetricData
```

<a id="sym-564912"></a>

## UPCGWorldRayHitData::Initialize

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 351 · function

```
void UPCGWorldRayHitData::Initialize(IPCGGraphExecutionSource * InExecutionSource,const FTransform & InTransform,const FBox & InBounds,const FBox & InLocalBounds)
```

AST · строки 351–358

```
354 Вызывает SetOriginatingSource(InExecutionSource)
355 Записывает в Transform значение InTransform
356 Записывает в Bounds значение InBounds
357 Записывает в LocalBounds значение InLocalBounds
```

<a id="sym-564913"></a>

## UPCGWorldRayHitData::GetOriginatingSource

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 360 · function

```
IPCGGraphExecutionSource * UPCGWorldRayHitData::GetOriginatingSource() const
```

AST · строки 360–365

```
363 Объявляет — FGCScopeGuard Guard{};
364 Возвращает Cast<IPCGGraphExecutionSource>(OriginatingObject.ResolveObject())
```

<a id="sym-564914"></a>

## UPCGWorldRayHitData::GetWorld

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 367 · function

```
UWorld * UPCGWorldRayHitData::GetWorld() const
```

AST · строки 367–377

```
369 Если (IPCGGraphExecutionSource* ExecutionSource = GetOriginatingSource())
371   Возвращает ExecutionSource->GetExecutionState().GetWorld()
373 Иначе
375   Возвращает nullptr
```

<a id="sym-564915"></a>

## UPCGWorldRayHitData::SetOriginatingSource

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 379 · function

```
void UPCGWorldRayHitData::SetOriginatingSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 379–382

```
381 Записывает в OriginatingObject значение Cast<UObject>(InExecutionSource)
```

<a id="sym-564916"></a>

## UPCGWorldRayHitData::GetCachedFilteredObjects

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 384 · function

```
const TSet<FObjectKey> & UPCGWorldRayHitData::GetCachedFilteredObjects() const
```

Границы Ctags · строки 384–398

```
386 Если (!FilteredObjects.IsEmpty() && CachedFilteredObjectsDirty)
388   Объявляет — PCG::TScopeLock Lock(CachedFilteredObjectsLock);
389   Если (CachedFilteredObjectsDirty)
391     Вызывает CachedFilteredObjects.Empty(FilteredObjects.Num())
392     Вызывает Algo::Transform(FilteredObjects, CachedFilteredObjects, [](const FSoftObjectPath& SoftObjectPath) { return FObjectKey(SoftObjectPath.ResolveObject()); })
393     Записывает в CachedFilteredObjectsDirty значение false
397 Возвращает CachedFilteredObjects
```

<a id="sym-564917"></a>

## UPCGWorldRayHitData::GetCachedFilteredObjects::__anonf85822280602

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 392 · function

```
UPCGWorldRayHitData::GetCachedFilteredObjects::__anonf85822280602(const FSoftObjectPath& SoftObjectPath)
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — []
392 Возвращает FObjectKey(SoftObjectPath.ResolveObject())
```

<a id="sym-564918"></a>

## UPCGWorldRayHitData::PostLoad

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 400 · function

```
void UPCGWorldRayHitData::PostLoad()
```

AST с фрагментами · строки 400–424

```
402 Вызывает Super::PostLoad()
404 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
406 Ветка препроцессора — #if WITH_EDITOR
408   Если (!ActorFilter.FilterActors_DEPRECATED.IsEmpty())
410     Вызывает Algo::Transform(ActorFilter.FilterActors_DEPRECATED, GetMutableFilteredObjects(), [](const TSoftObjectPtr<AActor> InActor) { return InActor.ToSoftObjectPath(); })
413   Если (OriginatingComponent.IsValid())
415     Вызывает SetOriginatingSource(OriginatingComponent.Get())
416     Записывает в OriginatingComponent значение nullptr
420 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Cache is dirty if filtered objects is not empty on load CachedFilteredObjectsDirty = GetConstFilteredObjects().Num() > 0;
```

<a id="sym-564919"></a>

## UPCGWorldRayHitData::PostLoad::__anonf85822280702

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 410 · function

```
UPCGWorldRayHitData::PostLoad::__anonf85822280702(const TSoftObjectPtr<AActor> InActor)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает InActor.ToSoftObjectPath()
```

<a id="sym-564920"></a>

## UPCGWorldRayHitData::AddToCrc

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 426 · function

```
void UPCGWorldRayHitData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 426–432

```
428 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
431 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-564921"></a>

## UPCGWorldRayHitData::SamplePoint

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 434 · function

```
bool UPCGWorldRayHitData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 434–472

```
437 Объявляет — UWorld* ResolvedWorld = GetWorld();
438 Если (!ensure(ResolvedWorld))
440   Возвращает false
444 Объявляет — const FCollisionObjectQueryParams ObjectQueryParams(QueryParams.CollisionChannel);
445 Объявляет — const FCollisionQueryParams CollisionQueryParams = QueryParams.ToCollisionQuery();
447 Объявляет — FVector RayOrigin = InTransform.GetLocation() - ((InTransform.GetLocation() - QueryParams.RayOrigin) | QueryParams.RayDirection) * QueryParams.RayDirection;
448 Объявляет — FVector RayEnd = RayOrigin + QueryParams.RayDirection * QueryParams.RayLength;
450 Объявляет — TArray<FHitResult> Hits;
451 Если (ResolvedWorld->SweepMultiByObjectType( Hits, RayOrigin, RayEnd, FQuat(CollisionShape.ShapeRotation), ObjectQueryParams, CollisionShape.ToCollisionShape(), CollisionQueryParams))
460   Объявляет — TOptional<FHitResult> HitResult = PCGWorldQueryHelpers::FilterRayHitResults(QueryParams, GetOriginatingSource(), Hits, GetCachedFilteredObjects());
462   Если (HitResult.IsSet())
464     Объявляет — const FHitResult& Hit = HitResult.GetValue();
465     Записывает в OutPoint значение FPCGPoint(PCGWorldQueryHelpers::GetOrthonormalImpactTransform(Hit), 1.0f, UPCGBlueprintHelpers::ComputeSeedFromPosition(Hit.Location))
466     Вызывает PCGWorldQueryHelpers::ApplyRayHitMetadata(Hit, QueryParams, QueryParams.RayDirection, OutPoint.Transform, OutPoint.MetadataEntry, OutMetadata, ResolvedWorld)
467     Возвращает true
471 Возвращает false
```

<a id="sym-564922"></a>

## UPCGWorldRayHitData::CreatePointData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 474 · function

```
const UPCGPointData * UPCGWorldRayHitData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 474–477

```
476 Возвращает CastChecked<UPCGPointData>(CreateBasePointData(Context, InBounds, UPCGPointData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564923"></a>

## UPCGWorldRayHitData::CreatePointArrayData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 479 · function

```
const UPCGPointArrayData * UPCGWorldRayHitData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

AST · строки 479–482

```
481 Возвращает CastChecked<UPCGPointArrayData>(CreateBasePointData(Context, InBounds, UPCGPointArrayData::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-564924"></a>

## UPCGWorldRayHitData::CreateBasePointData

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 484 · function

```
const UPCGBasePointData * UPCGWorldRayHitData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 484–515

```
486 Объявляет — FBox EffectiveBounds = Bounds;
487 Если (InBounds.IsValid)
489   Если (Bounds.IsValid)
491     Записывает в EffectiveBounds значение Bounds.Overlap(InBounds)
493   Иначе
495     Записывает в EffectiveBounds значение InBounds
500 Если (!EffectiveBounds.IsValid)
502   Если (!Bounds.IsValid && !InBounds.IsValid)
504     Вызывает UE_LOGF(LogPCG, Error, "PCG World Ray Hit Data cannot generate without sampling bounds. Consider using a Surface Sampler with the Unbounded option disabled.")
507   Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
508   Вызывает Data->InitializeFromData(this)
509   Возвращает Data
513 Объявляет — const PCGSurfaceSampler::FSurfaceSamplerParams Params;
514 Возвращает PCGSurfaceSampler::SampleSurface(Context, Params, /*InSurface=*/this, /*InBoundingShape=*/nullptr, EffectiveBounds, PointDataClass)
```

<a id="sym-564925"></a>

## UPCGWorldRayHitData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 517 · function

```
void UPCGWorldRayHitData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

AST · строки 517–539

```
519 Вызывает check(MetadataToInitialize)
522 Вызывает Super::InitializeTargetMetadata(InParams, MetadataToInitialize)
525 Объявляет — FPCGMetadataDomain* MetadataDomain = MetadataToInitialize->GetMetadataDomain(PCGMetadataDomainID::Elements);
526 Если (!MetadataDomain)
528   Завершает вызов без значения
532 Перебор — for (const FName LayerName : CachedLandscapeLayerNames)
534   Вызывает MetadataDomain->FindOrCreateAttribute<float>(LayerName, 0.0f, /*bAllowInterpolation=*/true)
538 Вызывает PCGWorldQueryHelpers::CreateRayHitAttributes(QueryParams, MetadataDomain)
```

<a id="sym-564926"></a>

## UPCGWorldRayHitData::CopyInternal

Plugins/PCG/Source/PCG/Private/Data/PCGWorldData.cpp, строка 541 · function

```
UPCGSpatialData * UPCGWorldRayHitData::CopyInternal(FPCGContext * Context) const
```

AST · строки 541–555

```
543 Объявляет — UPCGWorldRayHitData* NewData = FPCGContext::NewObject_AnyThread<UPCGWorldRayHitData>(Context);
545 Вызывает CopyBaseSurfaceData(NewData)
547 Вызывает NewData->SetOriginatingSource(GetOriginatingSource())
548 Записывает в NewData->Bounds значение Bounds
549 Записывает в NewData->QueryParams значение QueryParams
550 Вызывает NewData->QueryParams.Initialize()
551 Записывает в NewData->GetMutableFilteredObjects() значение GetConstFilteredObjects()
552 Записывает в NewData->CachedLandscapeLayerNames значение CachedLandscapeLayerNames
554 Возвращает NewData
```

<a id="sym-564927"></a>

## FPCGActorMeshParsingContext::CreateTagAttributes

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataFunctionRegistryHelpers.cpp, строка 22 · function

```
void FPCGActorMeshParsingContext::CreateTagAttributes(AActor * InActor)
```

AST · строки 22–79

```
24 Вызывает check(InActor)
26 Если (!TagToAttributeMap || !SanitizedAttributeNames)
28   Завершает вызов без значения
31 Объявляет — UPCGMetadata* Metadata = PointMetadata ? PointMetadata : (PointData ? PointData->MutableMetadata() : nullptr);
32 Если (!Metadata)
34   Завершает вызов без значения
39 Объявляет — TSet<FName> ReservedAttributeNames;
41 Объявляет — TArray<FName> DefaultDomainAttributeNames;
42 Объявляет — TArray<EPCGMetadataTypes> DefaultDomainAttributeTypes;
43 Вызывает Metadata->GetAttributes(DefaultDomainAttributeNames, DefaultDomainAttributeTypes)
45 Вызывает ReservedAttributeNames.Append(DefaultDomainAttributeNames)
48 Объявляет — const TArray<FName>& Tags = ActorTags ? *ActorTags : InActor->Tags;
49 Перебор — for (const FName& Tag : Tags)
51   Объявляет — PCG::Private::FParseTagResult TagData(Tag);
53   Если (!TagData.IsValid())
55     Переходит к следующей итерации — continue;
58   Объявляет — const FName OriginalAttributeName(TagData.GetOriginalAttribute());
59   Объявляет — const FName SanitizedAttributeName(TagData.Attribute);
61   Если (ReservedAttributeNames.Contains(SanitizedAttributeName) || TagToAttributeMap->Contains(OriginalAttributeName) || SanitizedAttributeNames->Contains(SanitizedAttributeName))
63     Переходит к следующей итерации — continue;
66   Если (!PCG::Private::CreateAttributeFromTag(TagData, Metadata))
68     Переходит к следующей итерации — continue;
71   Если (TagData.HasBeenSanitized())
73     Вызывает UE_LOGF(LogPCG, Warning, "Sanitized tag string on actor '%ls' to remove invalid characters: '%ls' -> '%ls'", *InActor->GetName(), *TagData.GetOriginalAttribute(), *TagData.Attribute)
76   Вызывает TagToAttributeMap->Add(OriginalAttributeName, Metadata->GetMutableAttribute(SanitizedAttributeName))
77   Вызывает SanitizedAttributeNames->Add(SanitizedAttributeName)
```

<a id="sym-564928"></a>

## FPCGActorMeshParsingContext::ParseActorComponents

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataFunctionRegistryHelpers.cpp, строка 81 · function

```
int FPCGActorMeshParsingContext::ParseActorComponents(AActor * InActor)
```

AST · строки 81–378

```
83 Вызывает check(InActor && PointData)
85 Объявляет — UPCGMetadata* Metadata = PointMetadata ? PointMetadata : PointData->MutableMetadata();
86 Объявляет — const TArray<FName>& Tags = ActorTags ? *ActorTags : InActor->Tags;
88 Вызывает CreateTagAttributes(InActor)
91 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents;
92 Вызывает InActor->GetComponents(PrimitiveComponents)
95 Объявляет — const int NumPointsBefore = PointData->GetNumPoints();
96 Объявляет — int NumPointsToAdd = 0;
100 Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
102   Если (bIgnorePCGCreatedComponents && PrimComp->ComponentTags.Contains(PCGHelpers::DefaultPCGTag))
104     Переходит к следующей итерации — continue;
108   Если (Cast<UBillboardComponent>(PrimComp))
110     Переходит к следующей итерации — continue;
113   Если (UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(PrimComp))
115     Объявляет — UStaticMesh* StaticMesh = SMC->GetStaticMesh();
116     Если (!StaticMesh)
118       Переходит к следующей итерации — continue;
121     Если (UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(SMC))
123       Обновляет NumPointsToAdd операцией += с ISMC->GetNumInstances()
125     Иначе
127       Операция — ++NumPointsToAdd
130   Иначе
130     Если (USkinnedMeshComponent* SKMC = Cast<USkinnedMeshComponent>(PrimComp))
132       Объявляет — USkinnedAsset* SkinnedAsset = SKMC->GetSkinnedAsset();
133       Если (!SkinnedAsset)
135         Переходит к следующей итерации — continue;
138       Если (UInstancedSkinnedMeshComponent* ISKMC = Cast<UInstancedSkinnedMeshComponent>(SKMC))
140         Обновляет NumPointsToAdd операцией += с ISKMC->GetInstanceCount()
142       Иначе
144         Операция — ++NumPointsToAdd
147     Иначе
147       Если (!bOnlyMeshComponents)
149         Операция — ++NumPointsToAdd
155 Если (NumPointsToAdd == 0)
157   Возвращает NumPointsToAdd
161 Вызывает PointData->SetNumPoints(NumPointsBefore + NumPointsToAdd)
163 Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange();
164 Объявляет — TPCGValueRange<int32> SeedRange = PointData->GetSeedValueRange();
165 Объявляет — TPCGValueRange<FVector> BoundsMinRange = PointData->GetBoundsMinValueRange();
166 Объявляет — TPCGValueRange<FVector> BoundsMaxRange = PointData->GetBoundsMaxValueRange();
167 Объявляет — TPCGValueRange<int64> MetadataRange = PointData->GetMetadataEntryValueRange();
170 Объявляет — const FSoftObjectPath ActorPath(InActor);
171 Объявляет — PCGMetadataValueKey ActorReferenceValueKey = ActorReferenceAttribute ? ActorReferenceAttribute->AddValue(ActorPath) : PCGNotFoundValueKey;
174 Объявляет — auto WritePointAttributes = [this, Metadata, &Tags, &TransformRange, &SeedRange, &BoundsMinRange, &BoundsMaxRange, &MetadataRange, ActorReferenceValueKey](int32 PointIndex, const FTransform& Transform, const PCGMetadataValueKey ComponentReferenceValueKey, const PCGMetadataValueKey MeshPathValueKey, const PCGMetadataValueKey SkeletalMeshPathValueKey, const FBox& Bounds, const PCGMetadataValueKey MaterialPathValueKey) { TransformRange[PointIndex] = Transform; SeedRange[PointIndex] = PCGHelpers::ComputeSeedFromPosition(Transform.GetLocation()); BoundsMinRange[PointIndex] = Bounds.Min; BoundsMaxRange[PointIndex] = Bounds.Max; int64& MetadataEntry = MetadataRange[PointIndex]; Metadata->InitializeOnSet(MetadataEntry); if (MeshAttribute && MeshPathValueKey != PCGNotFoundValueKey) { MeshAttribute->SetValueFromValueKey(MetadataEntry, MeshPathValueKey); } if (SkeletalMeshAttribute && SkeletalMeshPathValueKey != PCGNotFoundValueKey) { SkeletalMeshAttribute->SetValueFromValueKey(MetadataEntry, SkeletalMeshPathValueKey); } if (MaterialAttribute && MaterialPathValueKey != PCGNotFoundValueKey) { MaterialAttribute->SetValueFromValueKey(MetadataEntry, MaterialPathValueKey); } if (ActorIndexAttribute) { ActorIndexAttribute->SetValue(MetadataEntry, ActorIndex); } if (ParentIndexAttribute) { ParentIndexAttribute->SetValue(MetadataEntry, ParentIndex); } if (RelativeTransformAttribute) { RelativeTransformAttribute->SetValue(MetadataEntry, RelativeTransform); } if (HierarchyDepthAttribute) { HierarchyDepthAttribute->SetValue(MetadataEntry, HierarchyDepth); } if (ActorReferenceAttribute) { ActorReferenceAttribute->SetValueFromValueKey(MetadataEntry, ActorReferenceValueKey); } if (ComponentReferenceAttribute) { ComponentReferenceAttribute->SetValueFromValueKey(MetadataEntry, ComponentReferenceValueKey); } // Set tag attribute values from the pre-built map if (TagToAttributeMap) { for (const FName& Tag : Tags) { PCG::Private::FParseTagResult TagData(Tag); if (TagData.IsValid() && TagToAttributeMap->Contains(FName(TagData.GetOriginalAttribute()))) { PCG::Private::SetAttributeFromTag(TagData, Metadata, MetadataEntry); } } } };
243 Объявляет — int PointWriteIndex = NumPointsBefore;
245 Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
247   Если (bIgnorePCGCreatedComponents && PrimComp->ComponentTags.Contains(PCGHelpers::DefaultPCGTag))
249     Переходит к следующей итерации — continue;
253   Если (Cast<UBillboardComponent>(PrimComp))
255     Переходит к следующей итерации — continue;
258   Объявляет — const FSoftObjectPath ComponentPath(PrimComp);
260   Если (UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(PrimComp))
262     Объявляет — UStaticMesh* StaticMesh = SMC->GetStaticMesh();
263     Если (!StaticMesh)
265       Переходит к следующей итерации — continue;
269     Объявляет — const PCGMetadataValueKey ComponentReferenceValueKey = ComponentReferenceAttribute ? ComponentReferenceAttribute->AddValue(ComponentPath) : PCGNotFoundValueKey;
270     Объявляет — const PCGMetadataValueKey MeshPathValueKey = MeshAttribute ? MeshAttribute->AddValue(FSoftObjectPath(StaticMesh)) : PCGNotFoundValueKey;
271     Объявляет — const PCGMetadataValueKey SkeletalMeshPathValueKey = PCGNotFoundValueKey;
272     Объявляет — PCGMetadataValueKey MaterialPathValueKey = PCGNotFoundValueKey;
274     Если (MaterialAttribute)
276       Объявляет — TArray<UMaterialInterface*> Materials = SMC->GetMaterials();
277       Если (!Materials.IsEmpty())
280         Объявляет — UMaterialInterface* Material = Materials[0];
281         Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
282         Цикл с условием — while (MaterialInstance && !MaterialInstance->IsAsset())
284           Записывает в Material значение MaterialInstance->Parent
285           Записывает в MaterialInstance значение Cast<UMaterialInstance>(Material)
288         Записывает в MaterialPathValueKey значение MaterialAttribute->AddValue(FSoftObjectPath(Material))
292     Объявляет — const FBox MeshBounds = StaticMesh->GetBoundingBox();
294     Если (UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(SMC))
296       Объявляет — const int32 InstanceCount = ISMC->GetNumInstances();
297       Цикл — for (int32 I = 0; I < InstanceCount; ++I)
299         Объявляет — FTransform InstanceTransform;
300         Вызывает ISMC->GetInstanceTransform(I, InstanceTransform, /*bWorldSpace=*/true)
301         Вызывает WritePointAttributes(PointWriteIndex + I, InstanceTransform, ComponentReferenceValueKey, MeshPathValueKey, SkeletalMeshPathValueKey, MeshBounds, MaterialPathValueKey)
304       Обновляет PointWriteIndex операцией += с InstanceCount
306     Иначе
308       Вызывает WritePointAttributes(PointWriteIndex, SMC->GetComponentTransform(), ComponentReferenceValueKey, MeshPathValueKey, SkeletalMeshPathValueKey, MeshBounds, MaterialPathValueKey)
309       Операция — ++PointWriteIndex
312   Иначе
312     Если (USkinnedMeshComponent* SKMC = Cast<USkinnedMeshComponent>(PrimComp))
314       Объявляет — USkinnedAsset* SkinnedAsset = SKMC->GetSkinnedAsset();
315       Если (!SkinnedAsset)
317         Переходит к следующей итерации — continue;
321       Объявляет — const PCGMetadataValueKey ComponentReferenceValueKey = ComponentReferenceAttribute ? ComponentReferenceAttribute->AddValue(ComponentPath) : PCGNotFoundValueKey;
322       Объявляет — const PCGMetadataValueKey MeshPathValueKey = PCGNotFoundValueKey;
323       Объявляет — const PCGMetadataValueKey SkeletalMeshPathValueKey = SkeletalMeshAttribute ? SkeletalMeshAttribute->AddValue(FSoftObjectPath(SkinnedAsset)) : PCGNotFoundValueKey;
324       Объявляет — PCGMetadataValueKey MaterialPathValueKey = PCGNotFoundValueKey;
326       Если (MaterialAttribute)
328         Объявляет — TArray<UMaterialInterface*> Materials = SKMC->GetMaterials();
329         Если (!Materials.IsEmpty())
332           Объявляет — UMaterialInterface* Material = Materials[0];
333           Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
334           Цикл с условием — while (MaterialInstance && !MaterialInstance->IsAsset())
336             Записывает в Material значение MaterialInstance->Parent
337             Записывает в MaterialInstance значение Cast<UMaterialInstance>(Material)
340           Записывает в MaterialPathValueKey значение MaterialAttribute->AddValue(FSoftObjectPath(Material))
345       Объявляет — const FBox MeshBounds = SkinnedAsset->GetBounds().GetBox();
347       Если (UInstancedSkinnedMeshComponent* ISKMC = Cast<UInstancedSkinnedMeshComponent>(SKMC))
349         Объявляет — const int32 InstanceCount = ISKMC->GetInstanceCount();
350         Цикл — for (int32 I = 0; I < InstanceCount; ++I)
352           Объявляет — FTransform InstanceTransform;
353           Вызывает ISKMC->GetInstanceTransform(ISKMC->GetInstanceId(I), InstanceTransform, /*bWorldSpace=*/true)
354           Вызывает WritePointAttributes(PointWriteIndex + I, InstanceTransform, ComponentReferenceValueKey, MeshPathValueKey, SkeletalMeshPathValueKey, MeshBounds, MaterialPathValueKey)
357         Обновляет PointWriteIndex операцией += с InstanceCount
359       Иначе
361         Вызывает WritePointAttributes(PointWriteIndex, SKMC->GetComponentTransform(), ComponentReferenceValueKey, MeshPathValueKey, SkeletalMeshPathValueKey, MeshBounds, MaterialPathValueKey)
362         Операция — ++PointWriteIndex
365     Иначе
365       Если (!bOnlyMeshComponents)
368         Объявляет — const FBoxSphereBounds LocalBounds = PrimComp->CalcLocalBounds();
369         Объявляет — PCGMetadataValueKey ComponentReferenceValueKey = ComponentReferenceAttribute ? ComponentReferenceAttribute->AddValue(ComponentPath) : PCGNotFoundValueKey;
370         Вызывает WritePointAttributes(PointWriteIndex, PrimComp->GetComponentTransform(), ComponentReferenceValueKey, PCGNotFoundValueKey, PCGNotFoundValueKey, LocalBounds.GetBox(), PCGNotFoundValueKey)
371         Операция — ++PointWriteIndex
375 Вызывает check(PointWriteIndex == NumPointsBefore + NumPointsToAdd)
377 Возвращает NumPointsToAdd
```

<a id="sym-564929"></a>

## FPCGActorMeshParsingContext::ParseActorComponents::__anon6da9169a0102

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataFunctionRegistryHelpers.cpp, строка 175 · function

```
FPCGActorMeshParsingContext::ParseActorComponents::__anon6da9169a0102(int32 PointIndex, const FTransform& Transform, const PCGMetadataValueKey ComponentReferenceValueKey, const PCGMetadataValueKey MeshPathValueKey, const PCGMetadataValueKey SkeletalMeshPathValueKey, const FBox& Bounds, const PCGMetadataValueKey MaterialPathValueKey)
```

Лямбда AST · строки 175–241

```
174 Захват лямбды — [this, Metadata, &Tags, &TransformRange, &SeedRange, &BoundsMinRange, &BoundsMaxRange, &MetadataRange, ActorReferenceValueKey]
176 Записывает в TransformRange[PointIndex] значение Transform
177 Записывает в SeedRange[PointIndex] значение PCGHelpers::ComputeSeedFromPosition(Transform.GetLocation())
178 Записывает в BoundsMinRange[PointIndex] значение Bounds.Min
179 Записывает в BoundsMaxRange[PointIndex] значение Bounds.Max
181 Объявляет — int64& MetadataEntry = MetadataRange[PointIndex];
182 Вызывает Metadata->InitializeOnSet(MetadataEntry)
184 Если (MeshAttribute && MeshPathValueKey != PCGNotFoundValueKey)
186   Вызывает MeshAttribute->SetValueFromValueKey(MetadataEntry, MeshPathValueKey)
189 Если (SkeletalMeshAttribute && SkeletalMeshPathValueKey != PCGNotFoundValueKey)
191   Вызывает SkeletalMeshAttribute->SetValueFromValueKey(MetadataEntry, SkeletalMeshPathValueKey)
194 Если (MaterialAttribute && MaterialPathValueKey != PCGNotFoundValueKey)
196   Вызывает MaterialAttribute->SetValueFromValueKey(MetadataEntry, MaterialPathValueKey)
199 Если (ActorIndexAttribute)
201   Вызывает ActorIndexAttribute->SetValue(MetadataEntry, ActorIndex)
204 Если (ParentIndexAttribute)
206   Вызывает ParentIndexAttribute->SetValue(MetadataEntry, ParentIndex)
209 Если (RelativeTransformAttribute)
211   Вызывает RelativeTransformAttribute->SetValue(MetadataEntry, RelativeTransform)
214 Если (HierarchyDepthAttribute)
216   Вызывает HierarchyDepthAttribute->SetValue(MetadataEntry, HierarchyDepth)
219 Если (ActorReferenceAttribute)
221   Вызывает ActorReferenceAttribute->SetValueFromValueKey(MetadataEntry, ActorReferenceValueKey)
224 Если (ComponentReferenceAttribute)
226   Вызывает ComponentReferenceAttribute->SetValueFromValueKey(MetadataEntry, ComponentReferenceValueKey)
230 Если (TagToAttributeMap)
232   Перебор — for (const FName& Tag : Tags)
234     Объявляет — PCG::Private::FParseTagResult TagData(Tag);
235     Если (TagData.IsValid() && TagToAttributeMap->Contains(FName(TagData.GetOriginalAttribute())))
237       Вызывает PCG::Private::SetAttributeFromTag(TagData, Metadata, MetadataEntry)
```

<a id="sym-564930"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 26 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfo,UPCGData)
```

Границы Ctags · строки 26–32

```
31 Пустое тело функции.
```

<a id="sym-564931"></a>

## FPCGDataTypeBaseId::IsValid

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 34 · function

```
bool FPCGDataTypeBaseId::IsValid() const
```

Результат определяет оператор != для левого операнда Struct и правого операнда nullptr.

AST · строки 34–37

```
36 Возвращает Struct != nullptr
```

<a id="sym-564932"></a>

## FPCGDataTypeBaseId::IsChildOf

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 39 · function

```
bool FPCGDataTypeBaseId::IsChildOf(const FPCGDataTypeBaseId & Other) const
```

AST · строки 39–42

```
41 Возвращает Struct && Struct->IsChildOf(Other.Struct)
```

<a id="sym-564933"></a>

## FPCGDataTypeBaseId::ToString

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 44 · function

```
FString FPCGDataTypeBaseId::ToString() const
```

AST с фрагментами · строки 44–77

```
46 Если (!IsValid())
48   Возвращает TEXT("None")
50 Иначе
50   Если (Struct == FPCGDataTypeInfo::StaticStruct())
52     Возвращает TEXT("Any")
54 Ветка препроцессора — #if WITH_EDITOR
55   Объявляет — else if (Struct->HasMetaData(PCGObjectMetadata::DataTypeDisplayName))
57   Возвращает Struct->GetMetaData(PCGObjectMetadata::DataTypeDisplayName)
60 Операция — else { // Strip `PCGDataTypeInfo` of the name static const FString Prefix = TEXT("DataTypeInfo")
64 Объявляет — static const int32 PrefixSize = Prefix.Len();
66 Объявляет — FString Result = Struct->GetName();
67 Объявляет — const int32 PrefixIndex = Result.Find(Prefix);
68 Если (PrefixIndex != INDEX_NONE)
70   Возвращает FString(FStringView(Result).RightChop(PrefixIndex + PrefixSize))
72 Иначе
74   Возвращает Result
```

<a id="sym-564934"></a>

## FPCGDataTypeInfo::SupportsConversionFrom

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 80 · function

```
bool FPCGDataTypeInfo::SupportsConversionFrom(const FPCGDataTypeIdentifier & InputType,const FPCGDataTypeIdentifier & ThisType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-564935"></a>

## FPCGDataTypeInfo::SupportsConversionTo

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 85 · function

```
bool FPCGDataTypeInfo::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-564936"></a>

## FPCGDataTypeInfo::AddConversionNodesFrom

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 90 · function

```
TOptional<TArray<UPCGNode * >> FPCGDataTypeInfo::AddConversionNodesFrom(const FPCGDataTypeIdentifier & InputType,const FPCGDataTypeIdentifier & ThisType,UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin) const
```

AST · строки 90–101

```
92 Объявляет — TSubclassOf<UPCGSettings> SettingsClass;
93 Если (SupportsConversionFrom(InputType, ThisType, &SettingsClass) && SettingsClass)
95   Возвращает TArray<UPCGNode*>{FPCGSubgraphHelpers::SpawnNodeAndConnect(InGraph, InUpstreamPin, InDownstreamPin, SettingsClass)}
97 Иначе
99   Возвращает {}
```

<a id="sym-564937"></a>

## FPCGDataTypeInfo::AddConversionNodesTo

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 103 · function

```
TOptional<TArray<UPCGNode * >> FPCGDataTypeInfo::AddConversionNodesTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin) const
```

AST · строки 103–114

```
105 Объявляет — TSubclassOf<UPCGSettings> SettingsClass;
106 Если (SupportsConversionTo(ThisType, OutputType, &SettingsClass) && SettingsClass)
108   Возвращает TArray<UPCGNode*>{FPCGSubgraphHelpers::SpawnNodeAndConnect(InGraph, InUpstreamPin, InDownstreamPin, SettingsClass)}
110 Иначе
112   Возвращает {}
```

<a id="sym-564938"></a>

## FPCGDataTypeInfo::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 118 · function

```
TOptional<FText> FPCGDataTypeInfo::GetSubtypeTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

AST · строки 118–121

```
120 Возвращает {}
```

<a id="sym-564939"></a>

## FPCGDataTypeInfo::GetExtraTooltip

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 123 · function

```
TOptional<FText> FPCGDataTypeInfo::GetExtraTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

AST · строки 123–126

```
125 Возвращает {}
```

<a id="sym-564940"></a>

## FPCGDataTypeInfo::Hidden

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 128 · function

```
bool FPCGDataTypeInfo::Hidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–131

```
130 Возвращает false
```

<a id="sym-564941"></a>

## FPCGDataTypeBaseId::MakeFromLegacyType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 134 · function

```
FPCGDataTypeBaseId FPCGDataTypeBaseId::MakeFromLegacyType(EPCGDataType DataType)
```

AST · строки 134–188

```
136 Выбор ветви — switch (DataType)
138   Ветка EPCGDataType::Any
139     Возвращает Construct<FPCGDataTypeInfo>()
140   Ветка EPCGDataType::Point
141     Возвращает Construct<FPCGDataTypeInfoPoint>()
142   Ветка EPCGDataType::Spline
143     Возвращает Construct<FPCGDataTypeInfoSpline>()
144   Ветка EPCGDataType::LandscapeSpline
145     Возвращает Construct<FPCGDataTypeInfoLandscapeSpline>()
146   Ветка EPCGDataType::PolyLine
147     Возвращает Construct<FPCGDataTypeInfoPolyline>()
148   Ветка EPCGDataType::Polygon2D
149     Возвращает Construct<FPCGDataTypeInfoPolygon2D>()
150   Ветка EPCGDataType::Landscape
151     Возвращает Construct<FPCGDataTypeInfoLandscape>()
152   Ветка EPCGDataType::Texture
153     Возвращает Construct<FPCGDataTypeInfoTexture2D>()
154   Ветка EPCGDataType::RenderTarget
155     Возвращает Construct<FPCGDataTypeInfoRenderTarget2D>()
156   Ветка EPCGDataType::VirtualTexture
157     Возвращает Construct<FPCGDataTypeInfoVirtualTexture>()
158   Ветка EPCGDataType::BaseTexture
159     Возвращает Construct<FPCGDataTypeInfoTexture2DSingleBase>()
160   Ветка EPCGDataType::Surface
161     Возвращает Construct<FPCGDataTypeInfoSurface>()
162   Ветка EPCGDataType::Volume
163     Возвращает Construct<FPCGDataTypeInfoVolume>()
164   Ветка EPCGDataType::Primitive
165     Возвращает Construct<FPCGDataTypeInfoPrimitive>()
166   Ветка EPCGDataType::DynamicMesh
167     Возвращает Construct<FPCGDataTypeInfoDynamicMesh>()
168   Ветка EPCGDataType::StaticMeshResource
169     Возвращает Construct<FPCGDataTypeInfoStaticMeshResource>()
170   Ветка EPCGDataType::Concrete
171     Возвращает Construct<FPCGDataTypeInfoConcrete>()
172   Ветка EPCGDataType::Composite
173     Возвращает Construct<FPCGDataTypeInfoComposite>()
174   Ветка EPCGDataType::Spatial
175     Возвращает Construct<FPCGDataTypeInfoSpatial>()
176   Ветка EPCGDataType::ProxyForGPU
177     Возвращает Construct<FPCGDataTypeInfoProxyForGPU>()
178   Ветка EPCGDataType::Param
179     Возвращает Construct<FPCGDataTypeInfoParam>()
180   Ветка EPCGDataType::Settings
181     Возвращает Construct<FPCGDataTypeInfoSettings>()
182   Ветка EPCGDataType::Other
183     Возвращает Construct<FPCGDataTypeInfoOther>()
184   Ветка EPCGDataType::None
185   Ветка default
186     Возвращает FPCGDataTypeBaseId{}
```

<a id="sym-564942"></a>

## FPCGDataTypeBaseId::AsLegacyType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataType.cpp, строка 190 · function

```
EPCGDataType FPCGDataTypeBaseId::AsLegacyType() const
```

AST с фрагментами · строки 190–225

```
192 Операция — #define PCG_DATA_TYPE_TEST(TestStruct) if (Struct == TestStruct::StaticStruct()) { return TestStruct::GetStaticAssociatedLegacyType(); }
194 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfo)
195 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoSpatial)
196 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoConcrete)
197 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoPoint)
198 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoComposite)
199 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoParam)
200 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoSpline)
201 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoLandscapeSpline)
202 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoPolyline)
203 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoPolygon2D)
204 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoLandscape)
205 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoTexture2D)
206 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoRenderTarget2D)
207 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoVirtualTexture)
208 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoTexture2DSingleBase)
209 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoSurface)
210 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoVolume)
211 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoPrimitive)
212 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoDynamicMesh)
213 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoStaticMeshResource)
214 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoConcrete)
215 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoComposite)
216 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoSpatial)
217 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoProxyForGPU)
218 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoParam)
219 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoSettings)
220 Вызывает PCG_DATA_TYPE_TEST(FPCGDataTypeInfoOther)
222 Операция — #undef PCG_DATA_TYPE_TEST
224 Возвращает EPCGDataType::None
```

<a id="sym-564943"></a>

## FPCGDataTypeIdentifier::ComposeFromLegacyType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 50 · function

```
void FPCGDataTypeIdentifier::ComposeFromLegacyType(EPCGDataType LegacyType)
```

AST · строки 50–77

```
52 Объявляет — FPCGDataTypeBaseId BaseId = FPCGDataTypeBaseId::MakeFromLegacyType(LegacyType);
53 Если (BaseId.IsValid())
55   Вызывает ComposeFromBaseId(BaseId)
56   Завершает вызов без значения
60 Перебор — for (EPCGDataType Type : PCGDataTypeIdentifier::HierarchyDataType)
62   Если ((Type & LegacyType) == Type)
64     Записывает в BaseId значение FPCGDataTypeBaseId::MakeFromLegacyType(Type)
65     Если (BaseId.IsValid())
67       Вызывает ComposeFromBaseId(BaseId)
68       Обновляет LegacyType операцией &= с ~Type
72   Если (!LegacyType)
74     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-564944"></a>

## FPCGDataTypeIdentifier::ComposeFromPCGDataSubclass

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 79 · function

```
void FPCGDataTypeIdentifier::ComposeFromPCGDataSubclass(TSubclassOf<UPCGData> Subclass)
```

AST · строки 79–85

```
81 Если (Subclass)
83   Вызывает ComposeFromBaseId(Subclass->GetDefaultObject<UPCGData>()->GetDataTypeId())
```

<a id="sym-564945"></a>

## FPCGDataTypeIdentifier::PrepareForCompose

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 87 · function

```
bool FPCGDataTypeIdentifier::PrepareForCompose(const FPCGDataTypeBaseId & BaseId)
```

AST · строки 87–121

```
89 Если (!BaseId.IsValid())
91   Возвращает false
95 Если (BaseId == FPCGDataTypeInfo::AsId())
97   Вызывает Ids.Empty(1)
98   Возвращает true
105 Цикл — for (int32 i = Ids.Num() - 1; i >= 0; --i)
107   Объявляет — const FPCGDataTypeBaseId& ThisId = Ids[i];
110   Если (BaseId.IsChildOf(ThisId))
112     Возвращает false
114   Иначе
114     Если (ThisId.IsChildOf(BaseId))
116       Вызывает Ids.RemoveAtSwap(i)
120 Возвращает true
```

<a id="sym-564946"></a>

## FPCGDataTypeIdentifier::ComposeFromBaseId

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 123 · function

```
void FPCGDataTypeIdentifier::ComposeFromBaseId(const FPCGDataTypeBaseId & BaseId)
```

AST · строки 123–130

```
125 Если (PrepareForCompose(BaseId))
128   Вызывает Ids.Add(BaseId)
```

<a id="sym-564947"></a>

## FPCGDataTypeIdentifier::ComposeFromBaseId

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 132 · function

```
void FPCGDataTypeIdentifier::ComposeFromBaseId(FPCGDataTypeBaseId && BaseId)
```

AST · строки 132–139

```
134 Если (PrepareForCompose(BaseId))
137   Вызывает Ids.Add(MoveTemp(BaseId))
```

<a id="sym-564948"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 141 · function

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(EPCGDataType LegacyType)
```

Передаёт управление ComposeFromLegacyType с аргументами LegacyType. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает ComposeFromLegacyType(LegacyType)
```

<a id="sym-564949"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 146 · function

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(const FPCGDataTypeBaseId & BaseId)
```

Передаёт управление ComposeFromBaseId с аргументами BaseId. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает ComposeFromBaseId(BaseId)
```

<a id="sym-564950"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 151 · function

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(const TSubclassOf<UPCGData> & DataClass)
```

Передаёт управление ComposeFromPCGDataSubclass с аргументами DataClass. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ComposeFromPCGDataSubclass(DataClass)
```

<a id="sym-564951"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 156 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct(TConstArrayView<FPCGDataTypeIdentifier> InIds)
```

AST · строки 156–169

```
158 Объявляет — FPCGDataTypeIdentifier Result;
160 Перебор — for (const FPCGDataTypeIdentifier& Id : InIds)
162   Перебор — for (const FPCGDataTypeBaseId& BaseId : Id.GetIds())
164     Вызывает Result.ComposeFromBaseId(BaseId)
168 Возвращает Result
```

<a id="sym-564952"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 171 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct(TConstArrayView<TSubclassOf<UPCGData>> Classes)
```

AST · строки 171–181

```
173 Объявляет — FPCGDataTypeIdentifier Result;
175 Перебор — for (TSubclassOf<UPCGData> Class : Classes)
177   Вызывает Result.ComposeFromPCGDataSubclass(Class)
180 Возвращает Result
```

<a id="sym-564953"></a>

## FPCGDataTypeIdentifier::operator EPCGDataType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 183 · function

```
FPCGDataTypeIdentifier::operator EPCGDataType() const
```

Границы Ctags · строки 183–192

```
185 Объявляет — EPCGDataType Result = EPCGDataType::None;
186 Перебор — for (const FPCGDataTypeBaseId& Id : Ids)
188   Обновляет Result операцией |= с Id.AsLegacyType()
191 Возвращает Result
```

<a id="sym-564954"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 194 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(EPCGDataType OtherLegacyType)
```

Границы Ctags · строки 194–198

```
196 Записывает в *this значение operator|(OtherLegacyType)
197 Возвращает *this
```

<a id="sym-564955"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 200 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(const FPCGDataTypeIdentifier & Other)
```

Границы Ctags · строки 200–216

```
203 Если (!IsValid())
205   Записывает в *this значение Other
207 Иначе
209   Перебор — for (const FPCGDataTypeBaseId& Id : Other.GetIds())
211     Вызывает ComposeFromBaseId(Id)
215 Возвращает *this
```

<a id="sym-564956"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 218 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(FPCGDataTypeIdentifier && Other)
```

Границы Ctags · строки 218–234

```
221 Если (!IsValid())
223   Вызывает Swap(*this, Other)
225 Иначе
227   Перебор — for (FPCGDataTypeBaseId& Id : Other.Ids)
229     Вызывает ComposeFromBaseId(MoveTemp(Id))
233 Возвращает *this
```

<a id="sym-564957"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 236 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(EPCGDataType OtherLegacyType) const
```

AST · строки 236–239

```
238 Возвращает *this | FPCGDataTypeIdentifier{OtherLegacyType}
```

<a id="sym-564958"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 241 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 241–246

```
243 Объявляет — FPCGDataTypeIdentifier Result = *this;
244 Обновляет Result операцией |= с Other
245 Возвращает Result
```

<a id="sym-564959"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 248 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(FPCGDataTypeIdentifier && Other) const
```

AST · строки 248–253

```
250 Объявляет — FPCGDataTypeIdentifier Result = *this;
251 Обновляет Result операцией |= с MoveTemp(Other)
252 Возвращает Result
```

<a id="sym-564960"></a>

## FPCGDataTypeIdentifier::operator &=

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 255 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator &=(EPCGDataType OtherLegacyType)
```

Границы Ctags · строки 255–259

```
257 Записывает в *this значение operator&(OtherLegacyType)
258 Возвращает *this
```

<a id="sym-564961"></a>

## FPCGDataTypeIdentifier::operator &=

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 261 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator &=(const FPCGDataTypeIdentifier & Other)
```

Границы Ctags · строки 261–293

```
263 Объявляет — TArray<FPCGDataTypeBaseId> CommonTypes;
265 Перебор — for (const FPCGDataTypeBaseId& ThisID : Ids)
267   Если (!ensure(ThisID.IsValid()))
269     Переходит к следующей итерации — continue;
272   Перебор — for (const FPCGDataTypeBaseId& OtherID : Other.GetIds())
274     Если (!ensure(OtherID.IsValid()))
276       Переходит к следующей итерации — continue;
279     Если (ThisID.IsChildOf(OtherID))
281       Вызывает CommonTypes.AddUnique(ThisID)
283     Иначе
283       Если (OtherID.IsChildOf(ThisID))
285         Вызывает CommonTypes.AddUnique(OtherID)
290 Записывает в Ids значение MoveTemp(CommonTypes)
292 Возвращает *this
```

<a id="sym-564962"></a>

## FPCGDataTypeIdentifier::operator &

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 295 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator &(EPCGDataType OtherLegacyType) const
```

AST · строки 295–298

```
297 Возвращает *this & FPCGDataTypeIdentifier{OtherLegacyType}
```

<a id="sym-564963"></a>

## FPCGDataTypeIdentifier::operator &

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 300 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator &(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 300–323

```
302 Объявляет — TArray<FPCGDataTypeBaseId> CommonTypes;
304 Перебор — for (const FPCGDataTypeBaseId& ThisID : Ids)
306   Перебор — for (const FPCGDataTypeBaseId& OtherID : Other.GetIds())
308     Если (ThisID.IsChildOf(OtherID))
310       Вызывает CommonTypes.AddUnique(ThisID)
312     Иначе
312       Если (OtherID.IsChildOf(ThisID))
314         Вызывает CommonTypes.AddUnique(OtherID)
319 Объявляет — FPCGDataTypeIdentifier Result;
320 Записывает в Result.Ids значение MoveTemp(CommonTypes)
322 Возвращает Result
```

<a id="sym-564964"></a>

## FPCGDataTypeIdentifier::Intersects

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 325 · function

```
bool FPCGDataTypeIdentifier::Intersects(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 325–339

```
327 Перебор — for (const FPCGDataTypeBaseId& ThisID : Ids)
329   Перебор — for (const FPCGDataTypeBaseId& OtherID : Other.GetIds())
331     Если (ThisID.IsChildOf(OtherID) || OtherID.IsChildOf(ThisID))
333       Возвращает true
338 Возвращает false
```

<a id="sym-564965"></a>

## FPCGDataTypeIdentifier::Compose

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 341 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Compose(const FPCGDataTypeIdentifier & Other)
```

Возвращает результат Compose с аргументами TConstArrayView<FPCGDataTypeIdentifier>{{*this, Other}}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает Compose(TConstArrayView<FPCGDataTypeIdentifier>{{*this, Other}})
```

<a id="sym-564966"></a>

## FPCGDataTypeIdentifier::Compose

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 346 · function

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Compose(TConstArrayView<FPCGDataTypeIdentifier> IDs)
```

AST · строки 346–349

```
348 Возвращает FPCGModule::GetConstDataTypeRegistry().GetIdentifiersComposition(IDs)
```

<a id="sym-564967"></a>

## FPCGDataTypeIdentifier::operator !

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 351 · function

```
bool FPCGDataTypeIdentifier::operator !() const
```

AST · строки 351–354

```
353 Возвращает !IsValid()
```

<a id="sym-564968"></a>

## FPCGDataTypeIdentifier::SupportsType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 356 · function

```
bool FPCGDataTypeIdentifier::SupportsType(EPCGDataType OtherLegacyType) const
```

AST · строки 356–367

```
358 Объявляет — const FPCGDataTypeIdentifier OtherID(OtherLegacyType);
359 Если (OtherID.IsComposition())
361   Возвращает Algo::AllOf(OtherID.GetIds(), [this](const FPCGDataTypeBaseId& Id) { return Ids.Contains(Id); })
363 Иначе
365   Возвращает SupportsType(FPCGDataTypeIdentifier(OtherLegacyType))
```

<a id="sym-564969"></a>

## FPCGDataTypeIdentifier::SupportsType::__anon2d12846d0102

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 361 · function

```
FPCGDataTypeIdentifier::SupportsType::__anon2d12846d0102(const FPCGDataTypeBaseId& Id)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Возвращает Ids.Contains(Id)
```

<a id="sym-564970"></a>

## FPCGDataTypeIdentifier::GetId

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 369 · function

```
FPCGDataTypeBaseId FPCGDataTypeIdentifier::GetId() const
```

AST · строки 369–379

```
371 Если (ensure(!IsComposition() && IsValid()))
373   Возвращает Ids[0]
375 Иначе
377   Возвращает FPCGDataTypeBaseId{}
```

<a id="sym-564971"></a>

## FPCGDataTypeIdentifier::GetIds

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 381 · function

```
TConstArrayView<FPCGDataTypeBaseId> FPCGDataTypeIdentifier::GetIds() const
```

AST · строки 381–384

```
383 Возвращает Ids
```

<a id="sym-564972"></a>

## FPCGDataTypeIdentifier::IsSameType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 386 · function

```
bool FPCGDataTypeIdentifier::IsSameType(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 386–389

```
388 Возвращает (!IsValid() && !Other.IsValid()) || (Ids.Num() == Other.Ids.Num() && SupportsType(Other))
```

<a id="sym-564973"></a>

## FPCGDataTypeIdentifier::SupportsType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 391 · function

```
bool FPCGDataTypeIdentifier::SupportsType(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 391–394

```
393 Возвращает IsValid() && Algo::AllOf(Other.GetIds(), [this](const FPCGDataTypeBaseId& Id) { return Ids.Contains(Id); })
```

<a id="sym-564974"></a>

## FPCGDataTypeIdentifier::SupportsType::__anon2d12846d0202

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 393 · function

```
FPCGDataTypeIdentifier::SupportsType::__anon2d12846d0202(const FPCGDataTypeBaseId& Id)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — [this]
393 Возвращает Ids.Contains(Id)
```

<a id="sym-564975"></a>

## FPCGDataTypeIdentifier::IsWider

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 396 · function

```
bool FPCGDataTypeIdentifier::IsWider(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 396–405

```
398 Если (IsSameType(Other))
400   Возвращает false
403 Объявляет — const FPCGDataTypeIdentifier Intersection = *this & Other;
404 Возвращает !Intersection.IsSameType(*this)
```

<a id="sym-564976"></a>

## FPCGDataTypeIdentifier::IsIdentical

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 407 · function

```
bool FPCGDataTypeIdentifier::IsIdentical(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 407–410

```
409 Возвращает IsSameType(Other) && CustomSubtype == Other.CustomSubtype
```

<a id="sym-564977"></a>

## FPCGDataTypeIdentifier::IsChildOf

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 412 · function

```
bool FPCGDataTypeIdentifier::IsChildOf(const FPCGDataTypeIdentifier & Other) const
```

AST · строки 412–423

```
414 Если (IsComposition() || Other.IsComposition())
416   Возвращает (*this & Other).IsSameType(*this)
418 Иначе
421   Возвращает GetId().IsChildOf(Other.GetId())
```

<a id="sym-564978"></a>

## FPCGDataTypeIdentifier::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 425 · function

```
bool FPCGDataTypeIdentifier::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 425–452

```
427 Объявляет — const UEnum* Enum = StaticEnum<EPCGDataType>();
428 Вызывает check(Enum)
430 Если (Tag.GetType().IsEnum(Enum->GetFName()))
433   Объявляет — FName EnumValueName;
434   Операция — Slot << EnumValueName
436   Если (EnumValueName != NAME_None)
438     Объявляет — int64 EnumValue = Enum->GetValueOrBitfieldFromString(*EnumValueName.ToString());
439     Если (EnumValue != INDEX_NONE)
441       Объявляет — FPCGDataTypeIdentifier Temp = FPCGDataTypeIdentifier(static_cast<EPCGDataType>(EnumValue));
442       Записывает в Ids значение Temp.GetIds()
446   Возвращает true
448 Иначе
450   Возвращает false
```

<a id="sym-564979"></a>

## FPCGDataTypeIdentifier::ToString

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 454 · function

```
FString FPCGDataTypeIdentifier::ToString() const
```

AST · строки 454–457

```
456 Возвращает IsValid() ? FString::JoinBy(Ids, TEXT(" | "), [](const FPCGDataTypeBaseId& Id) { return Id.ToString(); }) : TEXT("None")
```

<a id="sym-564980"></a>

## FPCGDataTypeIdentifier::ToString::__anon2d12846d0302

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 456 · function

```
FPCGDataTypeIdentifier::ToString::__anon2d12846d0302(const FPCGDataTypeBaseId& Id)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Возвращает Id.ToString()
```

<a id="sym-564981"></a>

## FPCGDataTypeIdentifier::ToDisplayText

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 459 · function

```
FText FPCGDataTypeIdentifier::ToDisplayText() const
```

AST · строки 459–462

```
461 Возвращает FText::FromString(ToString())
```

<a id="sym-564982"></a>

## FPCGDataTypeIdentifier::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 465 · function

```
FText FPCGDataTypeIdentifier::GetSubtypeTooltip() const
```

AST · строки 465–479

```
467 Если (IsValid() && !IsComposition())
469   Если (const FPCGDataTypeInfo* Info = FPCGModule::GetConstDataTypeRegistry().GetTypeInfo(GetId()))
471     Если (TOptional<FText> Tooltip = Info->GetSubtypeTooltip(*this); Tooltip.IsSet())
473       Возвращает MoveTemp(Tooltip.GetValue())
478 Возвращает ToDisplayText()
```

<a id="sym-564983"></a>

## FPCGDataTypeIdentifier::GetExtraTooltip

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 481 · function

```
FText FPCGDataTypeIdentifier::GetExtraTooltip() const
```

AST · строки 481–495

```
483 Если (IsValid() && !IsComposition())
485   Если (const FPCGDataTypeInfo* Info = FPCGModule::GetConstDataTypeRegistry().GetTypeInfo(GetId()))
487     Если (TOptional<FText> Tooltip = Info->GetExtraTooltip(*this); Tooltip.IsSet())
489       Возвращает MoveTemp(Tooltip.GetValue())
494 Возвращает {}
```

<a id="sym-564984"></a>

## UPCGDataTypeIdentifierHelpers::GetIdentifierFromLegacyType

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 498 · function

```
FPCGDataTypeIdentifier UPCGDataTypeIdentifierHelpers::GetIdentifierFromLegacyType(EPCGExclusiveDataType LegacyDataType)
```

AST · строки 498–519

```
500 Объявляет — const UEnum* DataTypeEnum = StaticEnum<EPCGDataType>();
501 Объявляет — const UEnum* ExclusiveDataTypeEnum = StaticEnum<EPCGExclusiveDataType>();
503 Объявляет — EPCGDataType InternalDataType = EPCGDataType::Other;
505 Если (DataTypeEnum && ExclusiveDataTypeEnum)
507   Объявляет — FName ExclusiveDataTypeName = ExclusiveDataTypeEnum->GetNameByValue(static_cast<__underlying_type(EPCGExclusiveDataType)>(LegacyDataType));
508   Если (ensure(ExclusiveDataTypeName != NAME_None))
510     Объявляет — const int64 MatchingType = DataTypeEnum->GetValueByName(ExclusiveDataTypeName);
511     Если (ensure(MatchingType != INDEX_NONE))
513       Записывает в InternalDataType значение static_cast<EPCGDataType>(MatchingType)
518 Возвращает FPCGDataTypeIdentifier(InternalDataType)
```

<a id="sym-564985"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 521 · function

```
uint32 GetTypeHash(const FPCGDataTypeIdentifier & Id)
```

AST · строки 521–529

```
524 Объявляет — TArray<int32, TInlineAllocator<16>> IdsHash;
525 Вызывает IdsHash.Reserve(Id.Ids.Num())
526 Вызывает Algo::Transform(Id.Ids, IdsHash, [](const FPCGDataTypeBaseId& BaseId) { return GetTypeHash(BaseId); })
527 Вызывает IdsHash.Sort()
528 Возвращает HashCombine(GetTypeHash(IdsHash), Id.CustomSubtype)
```

<a id="sym-564986"></a>

## GetTypeHash::__anon2d12846d0402

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeIdentifier.cpp, строка 526 · function

```
GetTypeHash::__anon2d12846d0402(const FPCGDataTypeBaseId& BaseId)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — []
526 Возвращает GetTypeHash(BaseId)
```

<a id="sym-564987"></a>

## PCGDataTypeHierarchy::FNode::~FNode

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 21 · prototype

```
PCGDataTypeHierarchy::FNode::~FNode()
```

[Разбор связанной реализации](symbols-0565.md#sym-564997)

<a id="sym-564988"></a>

## PCGDataTypeHierarchy::FNode::AddChild

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 23 · prototype

```
void PCGDataTypeHierarchy::FNode::AddChild(FNode * Child)
```

[Разбор связанной реализации](symbols-0565.md#sym-564998)

<a id="sym-564989"></a>

## PCGDataTypeHierarchy::FTree::FTree

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 39 · prototype

```
PCGDataTypeHierarchy::FTree::FTree()
```

[Разбор связанной реализации](symbols-0565.md#sym-564999)

<a id="sym-564990"></a>

## PCGDataTypeHierarchy::FTree::AddEntry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 41 · prototype

```
void PCGDataTypeHierarchy::FTree::AddEntry(const FPCGDataTypeBaseId & BaseID)
```

[Разбор связанной реализации](symbols-0565.md#sym-565000)

<a id="sym-564991"></a>

## PCGDataTypeHierarchy::FTree::RemoveEntry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 42 · prototype

```
void PCGDataTypeHierarchy::FTree::RemoveEntry(const FPCGDataTypeBaseId & BaseID)
```

[Разбор связанной реализации](symbols-0566.md#sym-565002)

<a id="sym-564992"></a>

## PCGDataTypeHierarchy::FTree::QueryHierarchy

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 50 · prototype

```
bool PCGDataTypeHierarchy::FTree::QueryHierarchy(const FPCGDataTypeIdentifier & TypeA,const FPCGDataTypeIdentifier & TypeB,FPCGDataTypeIdentifier & OutCommonAncestor) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565004)

Комментарий исходника

```
Verify if TypeA and TypeB has a hierarchy relationship.
OutCommonAncestor will contain the type if of the type that is higher in the hierarchy than TypeA and TypeB.
If TypeA is a child of TypeB, OutCommonAncestor will be TypeB, and vice versa.
returns false if identifiers are invalid.
```

<a id="sym-564993"></a>

## PCGDataTypeHierarchy::FTree::BreadthSearch

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 53 · prototype

```
requires std::is_invocable_r_v<FPCGDataTypeRegistry::ESearchCommand,Func,FNode *,int32> void PCGDataTypeHierarchy::FTree::BreadthSearch(Func InFunc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564995)

<a id="sym-564994"></a>

## PCGDataTypeHierarchy::FTree::DepthSearch

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 56 · prototype

```
requires std::is_invocable_r_v<FPCGDataTypeRegistry::ESearchCommand,Func,FNode *,int32> void PCGDataTypeHierarchy::FTree::DepthSearch(Func InFunc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564996)

<a id="sym-564995"></a>

## PCGDataTypeHierarchy::FTree::BreadthSearch

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 62 · function

```
requires std::is_invocable_r_v<FPCGDataTypeRegistry::ESearchCommand,Func,FNode *,int32> void PCGDataTypeHierarchy::FTree::BreadthSearch(Func InFunc) const
```

AST · строки 62–89

```
66 Объявляет — TArray<TTuple<FNode*, int32>, TInlineAllocator<64>> List{{const_cast<FNode*>(&Root), 0}};
67 Объявляет — int32 i = 0;
69 Цикл с условием — while (i < List.Num())
71   Объявляет — FNode* Curr = List[i].Get<0>();
72   Объявляет — const int32 Depth = List[i++].Get<1>();
74   Объявляет — const FPCGDataTypeRegistry::ESearchCommand Command = InFunc(Curr, Depth);
76   Если (Command == FPCGDataTypeRegistry::ESearchCommand::Stop)
78     Завершает вызов без значения
81   Если (Command == FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue)
83     Перебор — for (FNode* Child : Curr->Children)
85       Вызывает List.Emplace(Child, Depth + 1)
```

<a id="sym-564996"></a>

## PCGDataTypeHierarchy::FTree::DepthSearch

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 92 · function

```
requires std::is_invocable_r_v<FPCGDataTypeRegistry::ESearchCommand,Func,FNode *,int32> void PCGDataTypeHierarchy::FTree::DepthSearch(Func InFunc) const
```

AST · строки 92–119

```
96 Объявляет — TArray<TTuple<FNode*, int32>, TInlineAllocator<64>> Stack{{const_cast<FNode*>(&Root), 0}};
98 Цикл с условием — while (!Stack.IsEmpty())
100   Объявляет — TTuple<FNode*, int32> It = Stack.Pop(EAllowShrinking::No);
101   Объявляет — FNode* Curr = It.Get<0>();
102   Объявляет — const int32 Depth = It.Get<1>();
104   Объявляет — const FPCGDataTypeRegistry::ESearchCommand Command = InFunc(Curr, Depth);
106   Если (Command == FPCGDataTypeRegistry::ESearchCommand::Stop)
108     Завершает вызов без значения
111   Если (Command == FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue)
113     Перебор — for (FNode* Child : Curr->Children)
115       Вызывает Stack.Emplace(Child, Depth + 1)
```

<a id="sym-564997"></a>

## PCGDataTypeHierarchy::FNode::~FNode

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 121 · function

```
PCGDataTypeHierarchy::FNode::~FNode()
```

AST · строки 121–127

```
123 Перебор — for (FNode* Child : Children)
125   Операция — delete Child
```

<a id="sym-564998"></a>

## PCGDataTypeHierarchy::FNode::AddChild

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 129 · function

```
void PCGDataTypeHierarchy::FNode::AddChild(FNode * Child)
```

AST · строки 129–133

```
131 Записывает в Child->Parent значение this
132 Вызывает Children.Add(Child)
```

<a id="sym-564999"></a>

## PCGDataTypeHierarchy::FTree::FTree

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 135 · function

```
PCGDataTypeHierarchy::FTree::FTree()
```

AST · строки 135–138

```
137 Записывает в Root.BaseID значение FPCGDataTypeInfo::StaticStruct()
```

<a id="sym-565000"></a>

## PCGDataTypeHierarchy::FTree::AddEntry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 140 · function

```
void PCGDataTypeHierarchy::FTree::AddEntry(const FPCGDataTypeBaseId & BaseID)
```

AST · строки 140–178

```
142 Объявляет — FNode* Parent = &Root;
144 Объявляет — FNode* NewNode = new FNode();
145 Записывает в NewNode->BaseID значение BaseID
147 Объявляет — const UScriptStruct* EntryStruct = BaseID.GetStruct();
149 Вызывает BreadthSearch([&Parent, EntryStruct](FNode* Curr, int32 Depth) -> FPCGDataTypeRegistry::ESearchCommand { if (EntryStruct->IsChildOf(Curr->BaseID.GetStruct())) { Parent = Curr; } // Don't stop until the end. return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; })
161 Объявляет — int32 i = 0 ;
162 Цикл с условием — while (i < Parent->Children.Num())
164   Объявляет — FNode* Curr = Parent->Children[i];
165   Если (Curr->BaseID.GetStruct()->IsChildOf(EntryStruct))
167     Вызывает NewNode->AddChild(Curr)
168     Вызывает Parent->Children.RemoveAt(i)
170   Иначе
172     Операция — ++i
177 Вызывает Parent->AddChild(NewNode)
```

