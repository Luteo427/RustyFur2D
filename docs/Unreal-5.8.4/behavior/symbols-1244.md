# Записи 1243001–1244000

[По модулям](README.md) · [Предыдущий том](symbols-1243.md) · [Следующий том](symbols-1245.md)

<a id="sym-1243001"></a>

## FEnumProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 280 · function

```
void FEnumProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 280–350

```
282 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
284 Вызывает check(UnderlyingProp)
286 Если (Enum && UnderlyingArchive.UseToResolveEnumerators())
288   Вызывает Slot.EnterStream()
289   Объявляет — int64 IntValue = UnderlyingProp->GetSignedIntPropertyValue(Value);
290   Объявляет — int64 ResolvedIndex = Enum->ResolveEnumerator(UnderlyingArchive, IntValue);
291   Вызывает UnderlyingProp->SetIntPropertyValue(Value, ResolvedIndex)
292   Завершает вызов без значения
296 Если (UnderlyingArchive.IsLoading())
298   Объявляет — FName EnumValueName;
299   Объявляет — int64 EnumValue = 0;
300   Если (!TryLoadEnumValueByName(Slot, UnderlyingArchive, Enum, EnumValueName, EnumValue))
302     Ветка препроцессора — #if WITH_EDITORONLY_DATA
303       Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
304       Если (UNLIKELY(SerializeContext->bTrackUnknownEnumNames))
306         Вызывает UE::FUnknownEnumNames(SerializeContext->SerializedObject).Add(Enum, UE::FindOriginalType(this), EnumValueName)
310   Вызывает UnderlyingProp->SetIntPropertyValue(Value, EnumValue)
313 Иначе
313   Если (UnderlyingArchive.IsSaving())
315     Объявляет — FName EnumValueName;
316     Если (Enum)
318       Объявляет — const int64 IntValue = UnderlyingProp->GetSignedIntPropertyValue(Value);
320       Если (Enum->HasAnyEnumFlags(EEnumFlags::Flags))
322         Если (IntValue != 0)
324           Записывает в EnumValueName значение *Enum->GetValueOrBitfieldAsString(IntValue)
327       Иначе
329         Если (Enum->IsValidEnumValue(IntValue))
331           Записывает в EnumValueName значение Enum->GetNameByValue(IntValue)
333           Ветка препроцессора — #if WITH_EDITORONLY_DATA
335             Если (UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
337               Записывает в EnumValueName значение FName(EnumValueName.ToString().Replace(*Enum->GetName(), *OriginalType.GetName().ToString()))
344     Операция — Slot << EnumValueName
346   Иначе
348     Вызывает UnderlyingProp->SerializeItem(Slot, Value, Defaults)
```

<a id="sym-1243002"></a>

## FEnumProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 352 · function

```
bool FEnumProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 352–366

```
354 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
356 Если (Ar.EngineNetVer() < FEngineNetworkCustomVersion::FixEnumSerialization)
358   Вызывает Ar.SerializeBits(Data, FMath::CeilLogTwo64(Enum->GetMaxEnumValue()))
360 Иначе
362   Вызывает Ar.SerializeBits(Data, GetMaxNetSerializeBits())
365 Возвращает true
```

<a id="sym-1243003"></a>

## FEnumProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 368 · function

```
void FEnumProperty::Serialize(FArchive & Ar)
```

AST · строки 368–377

```
370 Вызывает Super::Serialize(Ar)
371 Операция — Ar << Enum
372 Если (Enum != nullptr)
374   Вызывает Ar.Preload(Enum)
376 Вызывает SerializeSingleField(Ar, UnderlyingProp, this)
```

<a id="sym-1243004"></a>

## FEnumProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 379 · function

```
void FEnumProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 379–383

```
381 Вызывает Collector.AddReferencedObject(Enum)
382 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1243005"></a>

## FEnumProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 385 · function

```
FString FEnumProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 385–409

```
387 Вызывает check(Enum)
388 Вызывает check(UnderlyingProp)
390 Объявляет — const bool bNonNativeEnum = Enum->GetClass() != UEnum::StaticClass();
392 Если (!Enum->CppType.IsEmpty())
394   Возвращает Enum->CppType
397 Объявляет — FString EnumName = Enum->GetName();
401 Если ((CPPExportFlags & CPPF_BlueprintCppBackend) && bNonNativeEnum)
403   Вызывает ensure(Enum->CppType.IsEmpty())
404   Объявляет — FString Result = ::UnicodeToCPPIdentifier(EnumName, false, TEXT("E__"));
405   Возвращает Result
408 Возвращает EnumName
```

<a id="sym-1243006"></a>

## FEnumProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 411 · function

```
void FEnumProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 411–428

```
413 Если (Enum == nullptr)
415   Вызывает UE_LOGF( LogClass, Warning, "Member 'Enum' of %ls is nullptr, export operation would fail. This can occur when the enum class has been moved or deleted.", *GetFullName() )
421   Завершает вызов без значения
424 Объявляет — FNumericProperty* LocalUnderlyingProp = UnderlyingProp;
425 Вызывает check(LocalUnderlyingProp)
427 Вызывает UE::CoreUObject::Private::ExportEnumToBuffer(Enum, this, UnderlyingProp, ValueStr, PropertyValueOrContainer, PropertyPointerType, DefaultValue, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1243007"></a>

## FEnumProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 430 · function

```
const TCHAR * FEnumProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 430–443

```
432 Вызывает check(Enum)
433 Вызывает check(UnderlyingProp)
435 Если (!(PortFlags & PPF_ConsoleVariable))
437   Возвращает UE::CoreUObject::Private::ImportEnumFromBuffer(Enum, this, UnderlyingProp, TEXT("FEnumProperty"), Buffer, ContainerOrPropertyPtr, PropertyPointerType, ErrorText)
441 Записывает в Buffer значение UnderlyingProp->ImportText_Internal(Buffer, PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), EPropertyPointerType::Direct, Parent, PortFlags, ErrorText)
442 Возвращает Buffer
```

<a id="sym-1243008"></a>

## FEnumProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 445 · function

```
FString FEnumProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 445–449

```
447 Записывает в ExtendedTypeText значение Enum->GetName()
448 Возвращает TEXT("ENUM")
```

<a id="sym-1243009"></a>

## FEnumProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 451 · function

```
void FEnumProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 451–456

```
453 Вызывает Super::GetPreloadDependencies(OutDeps)
455 Вызывает OutDeps.Add(Enum)
```

<a id="sym-1243010"></a>

## FEnumProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 458 · function

```
void FEnumProperty::LinkInternal(FArchive & Ar)
```

AST · строки 458–468

```
460 Вызывает check(UnderlyingProp)
462 Вызывает UnderlyingProp->Link(Ar)
464 Вызывает this->SetElementSize(UnderlyingProp->GetElementSize())
465 Обновляет this->PropertyFlags операцией |= с CPF_IsPlainOldData | CPF_NoDestructor | CPF_ZeroConstructor
467 Обновляет PropertyFlags операцией |= с (UnderlyingProp->PropertyFlags & CPF_HasGetValueTypeHash)
```

<a id="sym-1243011"></a>

## FEnumProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 470 · function

```
bool FEnumProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

Возвращает результат UnderlyingProp->Identical с аргументами A, B, PortFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает UnderlyingProp->Identical(A, B, PortFlags)
```

<a id="sym-1243012"></a>

## FEnumProperty::GetMinAlignment

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 475 · function

```
int32 FEnumProperty::GetMinAlignment() const
```

Возвращает результат UnderlyingProp->GetMinAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает UnderlyingProp->GetMinAlignment()
```

<a id="sym-1243013"></a>

## FEnumProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 480 · function

```
bool FEnumProperty::SameType(const FProperty * Other) const
```

AST · строки 480–483

```
482 Возвращает Super::SameType(Other) && static_cast<const FEnumProperty*>(Other)->Enum == Enum
```

<a id="sym-1243014"></a>

## FEnumProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 485 · function

```
EConvertFromTypeResult FEnumProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 485–579

```
487 Объявляет — const EName* TagType = Tag.Type.ToEName();
488 Если (!TagType || Tag.Type.GetNumber())
490   Возвращает EConvertFromTypeResult::UseSerializeItem
493 Если (*TagType == NAME_EnumProperty)
495   Ветка препроцессора — #if WITH_EDITORONLY_DATA
496     Если (UNLIKELY(FUObjectThreadContext::Get().GetSerializeContext()->bTrackUnknownProperties && !CanSerializeFromTypeName(Tag.GetType())))
498       Объявляет — FName EnumValueName;
499       Объявляет — int64 EnumValue = 0;
500       Вызывает TryLoadEnumValueByName(Slot, Slot.GetUnderlyingArchive(), Enum, EnumValueName, EnumValue)
502       Вызывает check(UnderlyingProp)
503       Вызывает UnderlyingProp->SetIntPropertyValue(ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex), EnumValue)
505       Возвращает EConvertFromTypeResult::Converted
508   Возвращает EConvertFromTypeResult::UseSerializeItem
511 Если (!Enum || !UnderlyingProp)
513   Возвращает EConvertFromTypeResult::UseSerializeItem
516 Выбор ветви — switch (*TagType)
518   Ветка default
519     Возвращает EConvertFromTypeResult::UseSerializeItem
520   Ветка NAME_ByteProperty
521     Если (Tag.GetType().GetParameterCount() == 0)
524       Если (GetOwner<FProperty>() && Slot.GetArchiveState().UEVer() < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
526         Объявляет — UE::FPropertyTypeNameBuilder TypeBuilder;
527         Вызывает TypeBuilder.AddName(Tag.Type)
528         Вызывает TypeBuilder.BeginParameters()
529         Вызывает TypeBuilder.AddPath(Enum)
530         Вызывает TypeBuilder.EndParameters()
532         Объявляет — FPropertyTag InnerPropertyTag;
533         Вызывает InnerPropertyTag.SetType(TypeBuilder.Build())
534         Записывает в InnerPropertyTag.Name значение Tag.Name
535         Записывает в InnerPropertyTag.ArrayIndex значение 0
537         Объявляет — int64 PreviousValue = FNumericProperty::ReadEnumAsInt64(Slot, DefaultsStruct, InnerPropertyTag);
538         Вызывает UnderlyingProp->SetIntPropertyValue(ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex), PreviousValue)
540       Иначе
543         Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<uint8>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
546     Иначе
548       Объявляет — FName EnumValueName;
549       Объявляет — int64 EnumValue = 0;
550       Вызывает TryLoadEnumValueByName(Slot, Slot.GetUnderlyingArchive(), Enum, EnumValueName, EnumValue)
551       Вызывает UnderlyingProp->SetIntPropertyValue(ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex), EnumValue)
553     Возвращает EConvertFromTypeResult::Converted
554   Ветка NAME_Int8Property
555     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<int8>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
556     Возвращает EConvertFromTypeResult::Converted
557   Ветка NAME_Int16Property
558     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<int16>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
559     Возвращает EConvertFromTypeResult::Converted
560   Ветка NAME_IntProperty
561     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<int32>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
562     Возвращает EConvertFromTypeResult::Converted
563   Ветка NAME_Int64Property
564     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<int64>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
565     Возвращает EConvertFromTypeResult::Converted
566   Ветка NAME_UInt16Property
567     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<uint16>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
568     Возвращает EConvertFromTypeResult::Converted
569   Ветка NAME_UInt32Property
570     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<uint32>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
571     Возвращает EConvertFromTypeResult::Converted
572   Ветка NAME_UInt64Property
573     Вызывает UE::CoreUObject::Private::ConvertIntToEnumProperty<uint64>(Slot, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
574     Возвращает EConvertFromTypeResult::Converted
575   Ветка NAME_BoolProperty
576     Вызывает UE::CoreUObject::Private::ConvertIntValueToEnumProperty<uint8>(Tag.BoolVal, this, UnderlyingProp, Enum, ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex))
577     Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1243015"></a>

## FEnumProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 582 · function

```
void FEnumProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 582–615

```
584 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
585 Если (Enum)
587   Объявляет — FNameBuilder NameBuilder;
588   Вызывает Enum->GetPathName(nullptr, NameBuilder)
589   Вызывает Builder.Update(NameBuilder.GetData(), NameBuilder.Len() * sizeof(NameBuilder.GetData()[0]))
590   Объявляет — int32 Num = Enum->NumEnums();
591   Цикл — for (int32 Index = 0; Index < Num; ++Index)
593     Вызывает AppendHash(Builder, Enum->GetNameByIndex(Index))
605   Объявляет — FCoreRedirectObjectName OldName(*NameBuilder);
606   Объявляет — FCoreRedirectObjectName NewName;
607   Объявляет — const FCoreRedirect* Redirect = nullptr;
608   Вызывает FCoreRedirects::RedirectNameAndValues(ECoreRedirectFlags::Type_Enum, OldName, NewName, &Redirect)
610   Если (Redirect)
612     Вызывает Redirect->AppendHash(Builder)
```

<a id="sym-1243016"></a>

## FEnumProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 618 · function

```
uint32 FEnumProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 618–622

```
620 Вызывает check(UnderlyingProp)
621 Возвращает UnderlyingProp->GetValueTypeHash(Src)
```

<a id="sym-1243017"></a>

## FEnumProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 624 · function

```
FField * FEnumProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 624–631

```
626 Если (UnderlyingProp && UnderlyingProp->GetFName() == InName)
628   Возвращает UnderlyingProp
630 Возвращает nullptr
```

<a id="sym-1243018"></a>

## FEnumProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 634 · function

```
void FEnumProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 634–641

```
636 Если (UnderlyingProp)
638   Вызывает OutFields.Add(UnderlyingProp)
639   Вызывает UnderlyingProp->GetInnerFields(OutFields)
```

<a id="sym-1243019"></a>

## FEnumProperty::GetMaxNetSerializeBits

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 643 · function

```
uint64 FEnumProperty::GetMaxNetSerializeBits() const
```

AST · строки 643–649

```
645 Объявляет — const uint64 MaxBits = GetElementSize() * 8;
646 Объявляет — const uint64 DesiredBits = FMath::CeilLogTwo64(Enum->GetMaxEnumValue() + 1);
648 Возвращает FMath::Min(DesiredBits, MaxBits)
```

<a id="sym-1243020"></a>

## FEnumProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 651 · function

```
bool FEnumProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 651–683

```
653 Если (!Super::LoadTypeName(Type, Tag))
655   Возвращает false
658 Объявляет — const UE::FPropertyTypeName TypePath = Type.GetParameter(0);
659 Объявляет — UEnum* LocalEnum = UE::FindObjectByTypePath<UEnum>(TypePath);
660 Если (!LocalEnum)
662   Ветка препроцессора — #if WITH_EDITORONLY_DATA
663     Записывает в LocalEnum значение StaticEnum<EFallbackEnum>()
664     Вызывает SetMetaData(UE::NAME_OriginalType, *WriteToString<256>(TypePath))
665     Ветка препроцессора — #else
666       Возвращает false
670 Объявляет — const UE::FPropertyTypeName UnderlyingType = Type.GetParameter(1);
671 Объявляет — FField* Field = FField::TryConstruct(UnderlyingType.GetName(), this, GetFName());
672 Если (FNumericProperty* Property = CastField<FNumericProperty>(Field); Property && Property->LoadTypeName(UnderlyingType, Tag))
674   Записывает в Enum значение LocalEnum
675   Вызывает UE_CLOGF(!Property->CanHoldValue(Enum->GetMaxEnumValue()), LogClass, Warning, "Enum '%ls' does not fit in a %ls loading property '%ls'.", *WriteToString<64>(Enum->GetFName()), *WriteToString<32>(Property->GetID()), *WriteToString<32>(GetFName()))
678   Вызывает AddCppProperty(Property)
679   Возвращает true
681 Операция — delete Field
682 Возвращает false
```

<a id="sym-1243021"></a>

## FEnumProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 685 · function

```
void FEnumProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST с фрагментами · строки 685–706

```
687 Вызывает Super::SaveTypeName(Type)
689 Если (const UEnum* LocalEnum = Enum)
691   Вызывает check(UnderlyingProp)
692   Вызывает Type.BeginParameters()
693   Ветка препроцессора — #if WITH_EDITORONLY_DATA
694     Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
696       Вызывает Type.AddType(OriginalType)
698     Фрагмент с неоднозначным синтаксисом — else
701   Вызывает Type.AddPath(LocalEnum)
703   Вызывает UnderlyingProp->SaveTypeName(Type)
704   Вызывает Type.EndParameters()
```

<a id="sym-1243022"></a>

## FEnumProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 708 · function

```
bool FEnumProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 708–735

```
710 Если (!Super::CanSerializeFromTypeName(Type))
712   Возвращает false
715 Объявляет — const UEnum* LocalEnum = Enum;
716 Если (!LocalEnum)
718   Возвращает false
721 Объявляет — const FName EnumName = Type.GetParameterName(0);
722 Если (EnumName == LocalEnum->GetFName())
724   Возвращает true
727 Ветка препроцессора — #if WITH_EDITORONLY_DATA
728   Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
730     Возвращает EnumName == OriginalType.GetName()
734 Возвращает false
```

<a id="sym-1243023"></a>

## TExpandingChunkedList::DeleteChunks

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 31 · function

```
void TExpandingChunkedList::DeleteChunks(FChunk * Head)
```

AST · строки 31–39

```
33 Цикл — for (FChunk* Chunk = Head; Chunk;)
35   Объявляет — FChunk* NextChunk = Chunk->Next;
36   Вызывает FMemory::Free(Chunk)
37   Записывает в Chunk значение NextChunk
```

<a id="sym-1243024"></a>

## TExpandingChunkedList::~TExpandingChunkedList

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 43 · function

```
TExpandingChunkedList::~TExpandingChunkedList()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Empty()
```

<a id="sym-1243025"></a>

## TExpandingChunkedList::Push

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 51 · function

```
void TExpandingChunkedList::Push(T Item)
```

AST · строки 51–84

```
55 Вызывает Lock.Lock()
56 Объявляет — FChunk* OldHead = Head;
57 Если (Head != nullptr && Head->NumItems < NumElementsPerChunk)
59   Записывает в Head->Items[Head->NumItems++] значение Item
60   Вызывает Lock.Unlock()
61   Завершает вызов без значения
65 Вызывает Lock.Unlock()
66 Объявляет — FChunk* NewChunk = new (FMemory::Malloc(sizeof(FChunk), PLATFORM_CACHE_LINE_SIZE)) FChunk();
67 Вызывает Lock.Lock()
70 Если (Head != nullptr && OldHead != Head && Head->NumItems < NumElementsPerChunk)
72   Записывает в Head->Items[Head->NumItems++] значение Item
73   Вызывает Lock.Unlock()
74   Вызывает FMemory::Free(NewChunk)
75   Завершает вызов без значения
79 Записывает в NewChunk->Next значение Head
80 Записывает в Head значение NewChunk
81 Записывает в Head->Items[Head->NumItems++] значение Item
82 Вызывает Lock.Unlock()
83 Завершает вызов без значения
```

<a id="sym-1243026"></a>

## TExpandingChunkedList::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 89 · function

```
bool TExpandingChunkedList::IsEmpty() const
```

AST · строки 89–95

```
91 Вызывает Lock.Lock()
92 Объявляет — bool bIsEmpty = Head == nullptr;
93 Вызывает Lock.Unlock()
94 Возвращает bIsEmpty
```

<a id="sym-1243027"></a>

## TExpandingChunkedList::Empty

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 100 · function

```
void TExpandingChunkedList::Empty()
```

AST · строки 100–107

```
102 Вызывает Lock.Lock()
103 Объявляет — FChunk* Current = Head;
104 Записывает в Head значение nullptr
105 Вызывает Lock.Unlock()
106 Вызывает DeleteChunks(Current)
```

<a id="sym-1243028"></a>

## TExpandingChunkedList::PopAllAndEmpty

Source/Runtime/CoreUObject/Private/UObject/ExpandingChunkedList.h, строка 112 · function

```
void TExpandingChunkedList::PopAllAndEmpty(TArray<T> & OutArray)
```

AST · строки 112–124

```
114 Вызывает Lock.Lock()
115 Объявляет — FChunk* Current = Head;
116 Записывает в Head значение nullptr
117 Вызывает Lock.Unlock()
119 Цикл — for (FChunk* Chunk = Current; Chunk; Chunk = Chunk->Next)
121   Вызывает OutArray.Append(Chunk->Items, Chunk->NumItems)
123 Вызывает DeleteChunks(Current)
```

<a id="sym-1243029"></a>

## FRegisterFieldClass::FRegisterFieldClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 48 · function

```
FRegisterFieldClass::FRegisterFieldClass(FFieldClass * InFieldClass,const TCHAR * InCppName)
```

AST · строки 48–56

```
50 Ветка препроцессора — #if !IS_MONOLITHIC
51   Записывает в InFieldClass->SuperClass значение InFieldClass->GetSuperStaticClass()
53 Записывает в InFieldClass->Name значение &InCppName[1]
54 Вызывает FFieldClass::GetAllFieldClasses().Add(InFieldClass)
55 Вызывает FFieldClass::GetNameToFieldClassMap().Add(InFieldClass->Name, InFieldClass)
```

<a id="sym-1243030"></a>

## FFieldClass::FFieldClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 59 · function

```
FFieldClass::FFieldClass(const TCHAR * InCPPName,uint64 InId,EClassCastFlags InCastFlags,FFieldClass * InSuperClass,FConstructFunction InConstructFn)
```

AST · строки 59–74

```
60 Инициализирует — : ClassFlags(CLASS_None) , Id(InId) , CastFlags(InCastFlags) , SuperClass(InSuperClass) , DefaultObject(nullptr) , ConstructFn(InConstructFn)
67 Вызывает check(InCPPName)
69 Вызывает check(InCPPName[0] == 'F')
70 Записывает в Name значение ++InCPPName
72 Вызывает GetAllFieldClasses().Add(this)
73 Вызывает GetNameToFieldClassMap().Add(Name, this)
```

<a id="sym-1243031"></a>

## FFieldClass::~FFieldClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 76 · function

```
FFieldClass::~FFieldClass()
```

AST · строки 76–80

```
78 Операция — delete DefaultObject
79 Записывает в DefaultObject значение nullptr
```

<a id="sym-1243032"></a>

## FFieldClass::GetAllFieldClasses

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 82 · function

```
TArray<FFieldClass * > & FFieldClass::GetAllFieldClasses()
```

Границы Ctags · строки 82–86

```
84 Объявляет — static TArray<FFieldClass*> AllClasses;
85 Возвращает AllClasses
```

<a id="sym-1243033"></a>

## FFieldClass::GetNameToFieldClassMap

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 87 · function

```
TMap<FName,FFieldClass * > & FFieldClass::GetNameToFieldClassMap()
```

Границы Ctags · строки 87–91

```
89 Объявляет — static TMap<FName, FFieldClass*> NameToFieldClassMap;
90 Возвращает NameToFieldClassMap
```

<a id="sym-1243034"></a>

## FFieldClass::ConstructDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 93 · function

```
FField * FFieldClass::ConstructDefaultObject()
```

AST · строки 93–97

```
95 Объявляет — FField* NewDefault = Construct(UClass::StaticClass()->GetOutermost(), *FString::Printf(TEXT("Default__%s"), *GetName()));
96 Возвращает NewDefault
```

<a id="sym-1243035"></a>

## FFieldClass::GetDescription

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 99 · function

```
FString FFieldClass::GetDescription() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GetName()
```

<a id="sym-1243036"></a>

## FFieldClass::GetDisplayNameText

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 104 · function

```
FText FFieldClass::GetDisplayNameText() const
```

AST · строки 104–107

```
106 Возвращает FText::FromString(GetName())
```

<a id="sym-1243037"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 109 · function

```
FArchive & operator <<(FArchive & Ar,FFieldClass * & InOutFieldClass)
```

Границы Ctags · строки 109–125

```
111 Объявляет — FName ClassName = InOutFieldClass ? InOutFieldClass->GetFName() : NAME_None;
112 Операция — Ar << ClassName
113 Если (Ar.IsLoading())
115   Если (ClassName != NAME_None)
117     Записывает в InOutFieldClass значение FFieldClass::GetNameToFieldClassMap().FindRef(ClassName)
119   Иначе
121     Записывает в InOutFieldClass значение nullptr
124 Возвращает Ar
```

<a id="sym-1243038"></a>

## FFieldVariant::GetOwnerVariant

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 127 · function

```
FFieldVariant FFieldVariant::GetOwnerVariant() const
```

AST · строки 127–137

```
129 Если (IsUObject())
131   Возвращает ToUObjectUnsafe()->GetOuter()
133 Иначе
135   Возвращает ToFieldUnsafe()->GetOwnerVariant()
```

<a id="sym-1243039"></a>

## FFieldVariant::IsA

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 139 · function

```
bool FFieldVariant::IsA(const UClass * InClass) const
```

AST · строки 139–142

```
141 Возвращает IsUObject() && ToUObjectUnsafe() && ToUObjectUnsafe()->IsA(InClass)
```

<a id="sym-1243040"></a>

## FFieldVariant::IsA

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 143 · function

```
bool FFieldVariant::IsA(const FFieldClass * InClass) const
```

AST · строки 143–146

```
145 Возвращает !IsUObject() && ToFieldUnsafe() && ToFieldUnsafe()->IsA(InClass)
```

<a id="sym-1243041"></a>

## FFieldVariant::GetOwnerClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 148 · function

```
UClass * FFieldVariant::GetOwnerClass() const
```

AST · строки 148–159

```
150 Вызывает check(Container.Object)
151 Если (IsUObject())
153   Возвращает CastChecked<UField>(ToUObjectUnsafe())->GetOwnerClass()
155 Иначе
157   Возвращает ToFieldUnsafe()->GetOwnerClass()
```

<a id="sym-1243042"></a>

## FFieldVariant::GetFullName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 161 · function

```
FString FFieldVariant::GetFullName() const
```

AST · строки 161–171

```
163 Если (IsUObject())
165   Возвращает ToUObjectUnsafe()->GetFullName()
167 Иначе
169   Возвращает ToFieldUnsafe()->GetFullName()
```

<a id="sym-1243043"></a>

## FFieldVariant::GetPathName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 173 · function

```
FString FFieldVariant::GetPathName() const
```

AST · строки 173–183

```
175 Если (IsUObject())
177   Возвращает ToUObjectUnsafe()->GetPathName()
179 Иначе
181   Возвращает ToFieldUnsafe()->GetPathName()
```

<a id="sym-1243044"></a>

## FFieldVariant::GetName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 185 · function

```
FString FFieldVariant::GetName() const
```

AST · строки 185–195

```
187 Если (IsUObject())
189   Возвращает ToUObjectUnsafe()->GetName()
191 Иначе
193   Возвращает ToFieldUnsafe()->GetName()
```

<a id="sym-1243045"></a>

## FFieldVariant::GetFName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 197 · function

```
FName FFieldVariant::GetFName() const
```

AST · строки 197–207

```
199 Если (IsUObject())
201   Возвращает ToUObjectUnsafe()->GetFName()
203 Иначе
205   Возвращает ToFieldUnsafe()->GetFName()
```

<a id="sym-1243046"></a>

## FFieldVariant::GetClassName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 209 · function

```
FString FFieldVariant::GetClassName() const
```

AST · строки 209–220

```
211 Вызывает check(Container.Object)
212 Если (IsUObject())
214   Возвращает ToUObjectUnsafe()->GetClass()->GetName()
216 Иначе
218   Возвращает ToFieldUnsafe()->GetClass()->GetName()
```

<a id="sym-1243047"></a>

## FFieldVariant::IsNative

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 222 · function

```
bool FFieldVariant::IsNative() const
```

AST · строки 222–233

```
224 Вызывает check(Container.Object)
225 Если (IsUObject())
227   Возвращает ToUObjectUnsafe()->IsNative()
229 Иначе
231   Возвращает ToFieldUnsafe()->IsNative()
```

<a id="sym-1243048"></a>

## FFieldVariant::GetOutermost

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 235 · function

```
UPackage * FFieldVariant::GetOutermost() const
```

AST · строки 235–246

```
237 Вызывает check(Container.Object)
238 Если (IsUObject())
240   Возвращает ToUObjectUnsafe()->GetOutermost()
242 Иначе
244   Возвращает ToFieldUnsafe()->GetOutermost()
```

<a id="sym-1243049"></a>

## FFieldVariant::IsValidLowLevel

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 248 · function

```
bool FFieldVariant::IsValidLowLevel() const
```

AST · строки 248–259

```
250 Вызывает check(Container.Object)
251 Если (IsUObject())
253   Возвращает ToUObjectUnsafe()->IsValidLowLevel()
255 Иначе
257   Возвращает !!ToFieldUnsafe()
```

<a id="sym-1243050"></a>

## FFieldVariant::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 262 · function

```
bool FFieldVariant::HasMetaData(const FName & Key) const
```

AST · строки 262–273

```
264 Вызывает check(Container.Object)
265 Если (IsUObject())
267   Возвращает CastChecked<UField>(ToUObjectUnsafe())->HasMetaData(Key)
269 Иначе
271   Возвращает ToFieldUnsafe()->HasMetaData(Key)
```

<a id="sym-1243051"></a>

## FField::Construct

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 280 · function

```
FField * FField::Construct(const FFieldVariant & InOwner,const FName & InName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 280–284

```
283 Возвращает nullptr
```

<a id="sym-1243052"></a>

## FField::StaticClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 290 · function

```
FFieldClass * FField::StaticClass()
```

AST · строки 290–298

```
292 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
293   Возвращает &ConstInitClass
294   Ветка препроцессора — #else
295     Объявляет — static FFieldClass StaticFieldClass(TEXT("FField"), FField::StaticClassCastFlagsPrivate(), FField::StaticClassCastFlags(), nullptr, &FField::Construct);
296     Возвращает &StaticFieldClass
```

<a id="sym-1243053"></a>

## FField::FField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 300 · function

```
FField::FField(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 300–309

```
301 Инициализирует — : ClassPrivate(InClass) , Owner(nullptr) , Next(nullptr) #if WITH_METADATA , MetaDataMap(nullptr)
308 Вызывает checkSlow(ClassPrivate)
```

<a id="sym-1243054"></a>

## FField::FField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 311 · function

```
FField::FField(FFieldVariant InOwner,const FName & InName)
```

AST · строки 311–319

```
312 Инициализирует — : Owner(InOwner) , Next(nullptr) , NamePrivate(InName) #if WITH_METADATA , MetaDataMap(nullptr)
318 Пустое тело функции.
```

<a id="sym-1243055"></a>

## FField::~FField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 321 · function

```
FField::~FField()
```

AST · строки 321–330

```
323 Ветка препроцессора — #if WITH_METADATA
324   Если (MetaDataMap)
326     Операция — delete MetaDataMap
327     Записывает в MetaDataMap значение nullptr
```

<a id="sym-1243056"></a>

## FField::FField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 333 · function

```
FField::FField(UField * InField)
```

AST · строки 333–365

```
334 Инициализирует — : Next(nullptr) , NamePrivate(InField->GetFName()) , MetaDataMap(nullptr)
338 Вызывает check(InField)
339 Вызывает InField->ConditionalPreload()
342 Вызывает InField->SetAssociatedFField(this)
344 Объявляет — UObject* OriginalOuter = InField->GetOuter();
345 Если (UProperty* OuterProperty = Cast<UProperty>(OriginalOuter))
347   Объявляет — FField* NewOwnerField = OuterProperty->GetAssociatedFField();
348   Если (!NewOwnerField)
350     Записывает в NewOwnerField значение CreateFromUField(OuterProperty)
351     Вызывает OuterProperty->SetAssociatedFField(NewOwnerField)
353   Записывает в Owner значение NewOwnerField
355 Иначе
357   Записывает в Owner значение OriginalOuter
360 Объявляет — TMap<FName, FString>* FieldMetaDataMap = FMetaData::GetMapForObject(InField);
361 Если (FieldMetaDataMap && FieldMetaDataMap->Num())
363   Записывает в MetaDataMap значение new TMap<FName, FString>(*FieldMetaDataMap)
```

<a id="sym-1243057"></a>

## FField::GetOwnerClass

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 368 · function

```
UClass * FField::GetOwnerClass() const
```

AST · строки 368–387

```
370 Объявляет — UField* OwnerUField = GetOwnerUField();
371 Если (OwnerUField)
373   Объявляет — UClass* OwnerClass = Cast<UClass>(OwnerUField);
374   Если (OwnerClass)
376     Возвращает OwnerClass
378   Иначе
380     Возвращает OwnerUField->GetOwnerClass()
383 Иначе
385   Возвращает nullptr
```

<a id="sym-1243058"></a>

## FField::GetOwnerStruct

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 389 · function

```
UStruct * FField::GetOwnerStruct() const
```

AST · строки 389–402

```
391 Объявляет — UObject* Obj = GetOwnerUObject();
392 Тело цикла — do
394   Если (UStruct* Result = Cast<UStruct>(Obj))
396     Возвращает Result
398   Записывает в Obj значение Obj->GetOuter()
392 Условие продолжения — (Obj)
401 Возвращает nullptr
```

<a id="sym-1243059"></a>

## FField::GetOwnerUField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 404 · function

```
UField * FField::GetOwnerUField() const
```

AST · строки 404–408

```
406 Объявляет — UObject* Obj = GetOwnerUObject();
407 Возвращает CastChecked<UField>(Obj)
```

<a id="sym-1243060"></a>

## FField::GetOutermost

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 410 · function

```
UPackage * FField::GetOutermost() const
```

AST · строки 410–415

```
412 Объявляет — UObject* OwnerUObject = GetOwnerUObject();
413 Вызывает check(OwnerUObject)
414 Возвращает OwnerUObject->GetOutermost()
```

<a id="sym-1243061"></a>

## FField::Serialize

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 417 · function

```
void FField::Serialize(FArchive & Ar)
```

AST · строки 417–455

```
419 Операция — Ar << NamePrivate
421 Если (!Ar.IsFilterEditorOnly())
423   Объявляет — uint32 FlagsPrivateDummy = 0;
424   Операция — Ar << FlagsPrivateDummy
427 Ветка препроцессора — #if WITH_METADATA
428   Если (!Ar.IsCooking())
430     Объявляет — UPackage* Package = GetOutermost();
431     Если (!Package || !Package->HasAnyPackageFlags(PKG_Cooked))
433       Объявляет — bool bHasMetaData = false;
434       Если (Ar.IsLoading())
436         Операция — Ar << bHasMetaData
439       Иначе
441         Записывает в bHasMetaData значение MetaDataMap && MetaDataMap->Num()
442         Операция — Ar << bHasMetaData
444       Если (bHasMetaData)
446         Если (!MetaDataMap)
448           Записывает в MetaDataMap значение new TMap<FName, FString>()
450         Операция — Ar << *MetaDataMap
```

<a id="sym-1243062"></a>

## FField::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 457 · function

```
void FField::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 457–460

```
458 Пустое тело функции.
```

<a id="sym-1243063"></a>

## FField::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 462 · function

```
void FField::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 462–473

```
464 Объявляет — TObjectPtr<UObject> OwnerUObject = ObjectPtrWrap(Owner.ToUObject());
465 Если (OwnerUObject)
467   Вызывает Collector.AddReferencedObject(OwnerUObject)
468   Если (!OwnerUObject)
470     Записывает в Owner значение FFieldVariant{}
```

<a id="sym-1243064"></a>

## FField::IsRooted

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 475 · function

```
bool FField::IsRooted() const
```

AST · строки 475–492

```
477 Объявляет — bool bIsRooted = false;
478 Объявляет — UObject* OwnerObject = GetOwnerUObject();
479 Цикл с условием — while (OwnerObject)
481   Если (OwnerObject->IsRooted())
483     Записывает в bIsRooted значение true
484     Выходит из ближайшего цикла или switch — break;
486   Иначе
488     Записывает в OwnerObject значение OwnerObject->GetOuter()
491 Возвращает bIsRooted
```

<a id="sym-1243065"></a>

## FField::IsNative

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 494 · function

```
bool FField::IsNative() const
```

AST · строки 494–503

```
496 Объявляет — UObject* OwnerObject = GetOwnerUObject();
497 Если (OwnerObject)
499   Возвращает OwnerObject->IsNative()
501 Вызывает check(false)
502 Возвращает true
```

<a id="sym-1243066"></a>

## FField::IsValidLowLevel

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 505 · function

```
bool FField::IsValidLowLevel() const
```

AST с фрагментами · строки 505–510

```
507 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsThisNotNull(this, "FField::IsValidLowLevel");
509 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1243067"></a>

## FField::IsIn

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 512 · function

```
bool FField::IsIn(const UObject * InOwner) const
```

AST · строки 512–528

```
514 Вызывает check(InOwner)
515 Объявляет — UObject* OwnerObject = GetOwnerUObject();
516 Если (OwnerObject)
518   Если (OwnerObject == InOwner)
520     Возвращает true
522   Иначе
524     Возвращает OwnerObject->IsIn(InOwner)
527 Возвращает false
```

<a id="sym-1243068"></a>

## FField::IsIn

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 530 · function

```
bool FField::IsIn(const FField * InOwner) const
```

AST · строки 530–540

```
532 Цикл — for (FField* OwnerField = GetOwner<FField>(); OwnerField; OwnerField = OwnerField->GetOwner<FField>())
534   Если (OwnerField == InOwner)
536     Возвращает true
539 Возвращает false
```

<a id="sym-1243069"></a>

## FField::GetLinker

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 542 · function

```
FLinkerLoad * FField::GetLinker() const
```

AST · строки 542–546

```
544 Объявляет — UObject* OwnerObject = GetOwnerUObject();
545 Возвращает OwnerObject ? OwnerObject->GetLinker() : nullptr
```

<a id="sym-1243070"></a>

## FField::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 548 · function

```
void FField::AddCppProperty(FProperty * Property)
```

Передаёт управление UE_LOGF с аргументами LogClass, Fatal, "FField::AddCppProperty". Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает UE_LOGF(LogClass, Fatal, "FField::AddCppProperty")
```

<a id="sym-1243071"></a>

## FField::GetPathName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 553 · function

```
FString FField::GetPathName(const UObject * StopOuter) const
```

AST · строки 553–558

```
555 Объявляет — TStringBuilder<256> ResultString;
556 Вызывает GetPathName(StopOuter, ResultString)
557 Возвращает FString(FStringView(ResultString))
```

<a id="sym-1243072"></a>

## FField::GetPathName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 560 · function

```
void FField::GetPathName(const UObject * StopOuter,FStringBuilderBase & ResultString) const
```

AST · строки 560–585

```
562 Объявляет — TArray<FName, TInlineAllocator<16>> ParentFields;
563 Цикл — for (FFieldVariant TempOwner = Owner; TempOwner.IsValid(); TempOwner = TempOwner.GetOwnerVariant())
565   Если (!TempOwner.IsUObject())
567     Объявляет — FField* FieldOwner = TempOwner.ToField();
568     Вызывает ParentFields.Add(FieldOwner->GetFName())
570   Иначе
572     Объявляет — UObject* ObjectOwner = TempOwner.ToUObject();
573     Вызывает ObjectOwner->GetPathName(StopOuter, ResultString)
574     Операция — ResultString << SUBOBJECT_DELIMITER_CHAR
575     Выходит из ближайшего цикла или switch — break;
579 Цикл — for (int FieldIndex = ParentFields.Num() - 1; FieldIndex >= 0; --FieldIndex)
581   Вызывает ParentFields[FieldIndex].AppendString(ResultString)
582   Операция — ResultString << TEXT(".")
584 Вызывает GetFName().AppendString(ResultString)
```

<a id="sym-1243073"></a>

## FField::GetFullName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 587 · function

```
FString FField::GetFullName() const
```

AST · строки 587–593

```
589 Объявляет — FString FullName = GetClass()->GetName();
590 Обновляет FullName операцией += с TEXT(" ")
591 Обновляет FullName операцией += с GetPathName()
592 Возвращает FullName
```

<a id="sym-1243074"></a>

## FField::GetTypedOwner

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 595 · function

```
UObject * FField::GetTypedOwner(UClass * Target) const
```

AST · строки 595–606

```
597 Объявляет — UObject* Result = nullptr;
598 Цикл — for (UObject* NextOuter = GetOwnerUObject(); Result == nullptr && NextOuter != nullptr; NextOuter = NextOuter->GetOuter())
600   Если (NextOuter->IsA(Target))
602     Записывает в Result значение NextOuter
605 Возвращает Result
```

<a id="sym-1243075"></a>

## FField::GetAuthoredName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 608 · function

```
FString FField::GetAuthoredName() const
```

AST · строки 608–616

```
610 Объявляет — UStruct* Struct = GetOwnerStruct();
611 Если (Struct)
613   Возвращает Struct->GetAuthoredNameForField(this)
615 Возвращает FString()
```

<a id="sym-1243076"></a>

## FField::Rename

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 618 · function

```
void FField::Rename(const FName & NewName)
```

Выполняет присваивание NamePrivate из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 618–622

```
620 Записывает в NamePrivate значение NewName
```

<a id="sym-1243077"></a>

## FField::GetTypedOwner

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 624 · function

```
FField * FField::GetTypedOwner(FFieldClass * Target) const
```

AST · строки 624–635

```
626 Объявляет — FField* Result = nullptr;
627 Цикл — for (FField* NextOuter = GetOwner<FField>(); Result == nullptr && NextOuter != nullptr; NextOuter = NextOuter->GetOwner<FField>())
629   Если (NextOuter->IsA(Target))
631     Записывает в Result значение NextOuter
634 Возвращает Result
```

<a id="sym-1243078"></a>

## FField::FindMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 638 · function

```
const FString * FField::FindMetaData(const TCHAR * Key) const
```

AST · строки 638–641

```
640 Возвращает FindMetaData(FName(Key, FNAME_Find))
```

<a id="sym-1243079"></a>

## FField::FindMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 643 · function

```
const FString * FField::FindMetaData(const FName & Key) const
```

AST · строки 643–646

```
645 Возвращает (MetaDataMap ? MetaDataMap->Find(Key) : nullptr)
```

<a id="sym-1243080"></a>

## FField::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 654 · function

```
const FString & FField::GetMetaData(const TCHAR * Key) const
```

Границы Ctags · строки 654–657

```
656 Возвращает GetMetaData(FName(Key, FNAME_Find))
```

<a id="sym-1243081"></a>

## FField::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 659 · function

```
const FString & FField::GetMetaData(const FName & Key) const
```

Границы Ctags · строки 659–681

```
662 Объявляет — static FString EmptyString;
665 Если (Key == NAME_None || !MetaDataMap)
667   Возвращает EmptyString
671 Объявляет — const FString* ValuePtr = MetaDataMap->Find(Key);
674 Если (!ValuePtr)
676   Возвращает EmptyString
680 Возвращает *ValuePtr
```

<a id="sym-1243082"></a>

## FField::GetMetaDataText

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 683 · function

```
const FText FField::GetMetaDataText(const TCHAR * MetaDataKey,const FTextKey LocalizationNamespace,const FTextKey LocalizationKey) const
```

AST · строки 683–704

```
685 Объявляет — FString DefaultMetaData;
687 Если (const FString* FoundMetaData = FindMetaData(MetaDataKey))
689   Записывает в DefaultMetaData значение *FoundMetaData
693 Если (DefaultMetaData.IsEmpty() && FString(MetaDataKey) == TEXT("DisplayName"))
695   Записывает в DefaultMetaData значение FName::NameToDisplayString(GetAuthoredName(), IsA(FBoolProperty::StaticClass()))
698 Объявляет — FText LocalizedMetaData;
699 Если (!DefaultMetaData.IsEmpty())
701   Записывает в LocalizedMetaData значение FText::AsLocalizable_Advanced(LocalizationNamespace, LocalizationKey, MoveTemp(DefaultMetaData))
703 Возвращает LocalizedMetaData
```

<a id="sym-1243083"></a>

## FField::GetMetaDataText

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 706 · function

```
const FText FField::GetMetaDataText(const FName & MetaDataKey,const FTextKey LocalizationNamespace,const FTextKey LocalizationKey) const
```

AST · строки 706–727

```
708 Объявляет — FString DefaultMetaData;
710 Если (const FString* FoundMetaData = FindMetaData(MetaDataKey))
712   Записывает в DefaultMetaData значение *FoundMetaData
716 Если (DefaultMetaData.IsEmpty() && MetaDataKey == TEXT("DisplayName"))
718   Записывает в DefaultMetaData значение FName::NameToDisplayString(GetAuthoredName(), IsA(FBoolProperty::StaticClass()))
721 Объявляет — FText LocalizedMetaData;
722 Если (!DefaultMetaData.IsEmpty())
724   Записывает в LocalizedMetaData значение FText::AsLocalizable_Advanced(LocalizationNamespace, LocalizationKey, MoveTemp(DefaultMetaData))
726 Возвращает LocalizedMetaData
```

<a id="sym-1243084"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 735 · function

```
void FField::SetMetaData(const TCHAR * Key,const TCHAR * InValue)
```

AST · строки 735–738

```
737 Вызывает SetMetaData(FName(Key), FString(InValue))
```

<a id="sym-1243085"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 740 · function

```
void FField::SetMetaData(const TCHAR * Key,FString && InValue)
```

AST · строки 740–743

```
742 Вызывает SetMetaData(FName(Key), MoveTemp(InValue))
```

<a id="sym-1243086"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 745 · function

```
void FField::SetMetaData(const FName & Key,const TCHAR * InValue)
```

AST · строки 745–748

```
747 Вызывает SetMetaData(Key, FString(InValue))
```

<a id="sym-1243087"></a>

## FField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 750 · function

```
void FField::SetMetaData(const FName & Key,FString && InValue)
```

AST · строки 750–758

```
752 Вызывает check(Key != NAME_None)
753 Если (!MetaDataMap)
755   Записывает в MetaDataMap значение new TMap<FName, FString>()
757 Вызывает MetaDataMap->Add(Key, MoveTemp(InValue))
```

<a id="sym-1243088"></a>

## FField::GetClassMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 760 · function

```
UClass * FField::GetClassMetaData(const TCHAR * Key) const
```

AST · строки 760–765

```
762 Объявляет — const FString& ClassName = GetMetaData(Key);
763 Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName);
764 Возвращает FoundClass
```

<a id="sym-1243089"></a>

## FField::GetClassMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 767 · function

```
UClass * FField::GetClassMetaData(const FName & Key) const
```

AST · строки 767–772

```
769 Объявляет — const FString& ClassName = GetMetaData(Key);
770 Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName);
770 Операция — ;
771 Возвращает FoundClass
```

<a id="sym-1243090"></a>

## FField::RemoveMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 774 · function

```
void FField::RemoveMetaData(const TCHAR * Key)
```

AST · строки 774–777

```
776 Вызывает RemoveMetaData(FName(Key))
```

<a id="sym-1243091"></a>

## FField::RemoveMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 779 · function

```
void FField::RemoveMetaData(const FName & Key)
```

AST · строки 779–786

```
781 Вызывает check(Key != NAME_None)
782 Если (MetaDataMap)
784   Вызывает MetaDataMap->Remove(Key)
```

<a id="sym-1243092"></a>

## FField::GetMetaDataMap

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 788 · function

```
const TMap<FName,FString> * FField::GetMetaDataMap() const
```

AST · строки 788–791

```
790 Возвращает MetaDataMap
```

<a id="sym-1243093"></a>

## FField::AppendMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 793 · function

```
void FField::AppendMetaData(const TMap<FName,FString> & MetaDataMapToAppend)
```

AST · строки 793–806

```
795 Если (MetaDataMapToAppend.Num() > 0)
797   Если (MetaDataMap)
799     Вызывает MetaDataMap->Append(MetaDataMapToAppend)
801   Иначе
803     Записывает в MetaDataMap значение new TMap<FName, FString>(MetaDataMapToAppend)
```

<a id="sym-1243094"></a>

## FField::CopyMetaData

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 808 · function

```
void FField::CopyMetaData(const FField * InSourceField,FField * InDestField)
```

AST · строки 808–825

```
810 Вызывает check(InSourceField)
811 Вызывает check(InDestField)
812 Если (InSourceField->MetaDataMap)
814   Если (!InDestField->MetaDataMap)
816     Записывает в InDestField->MetaDataMap значение new TMap<FName, FString>()
818   Записывает в *InDestField->MetaDataMap значение *InSourceField->MetaDataMap
820 Иначе
820   Если (InDestField->MetaDataMap)
822     Операция — delete InDestField->MetaDataMap
823     Записывает в InDestField->MetaDataMap значение nullptr
```

<a id="sym-1243095"></a>

## FField::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 829 · function

```
void FField::PostDuplicate(const FField & InField)
```

AST · строки 829–832

```
830 Пустое тело функции.
```

<a id="sym-1243096"></a>

## FField::Duplicate

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 834 · function

```
FField * FField::Duplicate(const FField * InField,FFieldVariant DestOwner,const FName DestName)
```

AST · строки 834–840

```
836 Вызывает check(InField)
837 Объявляет — FField* NewField = InField->GetClass()->Construct(DestOwner, (DestName == NAME_None) ? InField->GetFName() : DestName);
838 Вызывает NewField->PostDuplicate(*InField)
839 Возвращает NewField
```

<a id="sym-1243097"></a>

## FField::Construct

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 842 · function

```
FField * FField::Construct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName)
```

AST · строки 842–848

```
844 Объявляет — FFieldClass** FieldClassPtr = FFieldClass::GetNameToFieldClassMap().Find(FieldTypeName);
845 Вызывает checkf(FieldClassPtr, TEXT("Field type %s does not exist"), *FieldTypeName.ToString())
846 Объявляет — FField* Instance = (*FieldClassPtr)->Construct(InOwner, InName);
847 Возвращает Instance
```

<a id="sym-1243098"></a>

## FField::TryConstruct

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 850 · function

```
FField * FField::TryConstruct(const FName & FieldTypeName,const FFieldVariant & InOwner,const FName & InName)
```

AST · строки 850–857

```
852 Если (FFieldClass* FieldClassPtr = FFieldClass::GetNameToFieldClassMap().FindRef(FieldTypeName))
854   Возвращает FieldClassPtr->Construct(InOwner, InName)
856 Возвращает nullptr
```

<a id="sym-1243099"></a>

## FField::GenerateFFieldName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 859 · function

```
FName FField::GenerateFFieldName(FFieldVariant InOwner,FFieldClass * InClass)
```

AST · строки 859–863

```
861 Вызывает check(InClass)
862 Возвращает FName(*InClass->GetName(), InClass->GetNextUniqueNameIndex())
```

<a id="sym-1243100"></a>

## FField::GetFullGroupName

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 866 · function

```
FString FField::GetFullGroupName(bool bStartWithOuter) const
```

AST · строки 866–890

```
868 Если (bStartWithOuter)
870   Если (Owner.IsValid())
872     Если (Owner.IsUObject())
874       Возвращает Owner.ToUObject()->GetPathName(Owner.ToUObject()->GetOutermost())
876     Иначе
878       Возвращает Owner.ToField()->GetPathName(GetOutermost())
881   Иначе
883     Возвращает FString()
886 Иначе
888   Возвращает GetPathName(GetOutermost())
```

<a id="sym-1243101"></a>

## FFieldDisplayNameHelper::Get

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 894 · function

```
FString FFieldDisplayNameHelper::Get(const FField & Object)
```

AST · строки 894–905

```
896 Если (const FProperty* Property = CastField<FProperty>(&Object))
898   Если (auto OwnerStruct = Property->GetOwnerStruct())
900     Возвращает OwnerStruct->GetAuthoredNameForField(Property)
904 Возвращает Object.GetName()
```

<a id="sym-1243102"></a>

## FField::GetDisplayNameText

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 913 · function

```
FText FField::GetDisplayNameText() const
```

AST · строки 913–931

```
915 Объявляет — static const FTextKey Namespace = TEXT("UObjectDisplayNames");
916 Объявляет — static const FName NAME_DisplayName("DisplayName");
918 Объявляет — const FString Key = GetFullGroupName(false);
920 Объявляет — FString NativeDisplayName;
921 Если (const FString* FoundMetaData = FindMetaData(NAME_DisplayName))
923   Записывает в NativeDisplayName значение *FoundMetaData
925 Иначе
927   Записывает в NativeDisplayName значение FName::NameToDisplayString(FFieldDisplayNameHelper::Get(*this), IsA<FBoolProperty>())
930 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeDisplayName))
```

<a id="sym-1243103"></a>

## FField::GetToolTipText

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 938 · function

```
FText FField::GetToolTipText(bool bShortTooltip) const
```

AST · строки 938–980

```
940 Объявляет — bool bFoundShortTooltip = false;
941 Объявляет — static const FName NAME_Tooltip("Tooltip");
942 Объявляет — static const FName NAME_ShortTooltip("ShortTooltip");
943 Объявляет — FText LocalizedToolTip;
944 Объявляет — FString NativeToolTip;
946 Если (bShortTooltip)
948   Записывает в NativeToolTip значение GetMetaData(NAME_ShortTooltip)
949   Если (NativeToolTip.IsEmpty())
951     Записывает в NativeToolTip значение GetMetaData(NAME_Tooltip)
953   Иначе
955     Записывает в bFoundShortTooltip значение true
958 Иначе
960   Записывает в NativeToolTip значение GetMetaData(NAME_Tooltip)
963 Объявляет — const FString Namespace = bFoundShortTooltip ? TEXT("UObjectShortTooltips") : TEXT("UObjectToolTips");
964 Объявляет — const FString Key = GetFullGroupName(false);
965 Если (!FText::FindTextInLiveTable_Advanced(Namespace, Key, /*OUT*/LocalizedToolTip, &NativeToolTip))
967   Если (!NativeToolTip.IsEmpty())
969     Объявляет — static const FString DoxygenSee("@see");
970     Объявляет — static const FString TooltipSee("See:");
971     Если (NativeToolTip.ReplaceInline(*DoxygenSee, *TooltipSee) > 0)
973       Вызывает NativeToolTip.TrimEndInline()
976   Записывает в LocalizedToolTip значение FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeToolTip))
979 Возвращает LocalizedToolTip
```

<a id="sym-1243104"></a>

## FField::GetConvertCustomUFieldToFFieldDelegate

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 982 · function

```
FField::FOnConvertCustomUFieldToFField & FField::GetConvertCustomUFieldToFFieldDelegate()
```

Границы Ctags · строки 982–986

```
984 Объявляет — static FOnConvertCustomUFieldToFField ConvertCustomUFieldToFFieldDelegate;
985 Возвращает ConvertCustomUFieldToFFieldDelegate
```

<a id="sym-1243105"></a>

## FField::CreateFromUField

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 988 · function

```
FField * FField::CreateFromUField(UField * InField)
```

AST · строки 988–1123

```
990 Объявляет — FField* NewField = nullptr;
991 Объявляет — UClass* UFieldClass = InField->GetClass();
993 Если (UFieldClass == UByteProperty::StaticClass())
995   Записывает в NewField значение new FByteProperty(InField)
997 Иначе
997   Если (UFieldClass == UInt8Property::StaticClass())
999     Записывает в NewField значение new FInt8Property(InField)
1001   Иначе
1001     Если (UFieldClass == UInt16Property::StaticClass())
1003       Записывает в NewField значение new FInt16Property(InField)
1005     Иначе
1005       Если (UFieldClass == UIntProperty::StaticClass())
1007         Записывает в NewField значение new FIntProperty(InField)
1009       Иначе
1009         Если (UFieldClass == UInt64Property::StaticClass())
1011           Записывает в NewField значение new FInt64Property(InField)
1013         Иначе
1013           Если (UFieldClass == UUInt16Property::StaticClass())
1015             Записывает в NewField значение new FUInt16Property(InField)
1017           Иначе
1017             Если (UFieldClass == UUInt32Property::StaticClass())
1019               Записывает в NewField значение new FUInt32Property(InField)
1021             Иначе
1021               Если (UFieldClass == UUInt64Property::StaticClass())
1023                 Записывает в NewField значение new FUInt64Property(InField)
1025               Иначе
1025                 Если (UFieldClass == UFloatProperty::StaticClass())
1027                   Записывает в NewField значение new FFloatProperty(InField)
1029                 Иначе
1029                   Если (UFieldClass == UDoubleProperty::StaticClass())
1031                     Записывает в NewField значение new FDoubleProperty(InField)
1033                   Иначе
1033                     Если (UFieldClass == UBoolProperty::StaticClass())
1035                       Записывает в NewField значение new FBoolProperty(InField)
1037                     Иначе
1037                       Если (UFieldClass == UObjectProperty::StaticClass())
1039                         Объявляет — FObjectProperty* ObjectProperty = new FObjectProperty(InField);
1040                         Записывает в NewField значение ObjectProperty
1041                         Если (FLinkerLoad::IsImportLazyLoadEnabled())
1043                           Вызывает ObjectProperty->SetPropertyFlags(CPF_TObjectPtrWrapper)
1046                       Иначе
1046                         Если (UFieldClass == UWeakObjectProperty::StaticClass())
1048                           Записывает в NewField значение new FWeakObjectProperty(InField)
1050                         Иначе
1050                           Если (UFieldClass == ULazyObjectProperty::StaticClass())
1052                             Записывает в NewField значение new FLazyObjectProperty(InField)
1054                           Иначе
1054                             Если (UFieldClass == USoftObjectProperty::StaticClass())
1056                               Записывает в NewField значение new FSoftObjectProperty(InField)
1058                             Иначе
1058                               Если (UFieldClass == UClassProperty::StaticClass())
1060                                 Записывает в NewField значение new FClassProperty(InField)
1062                               Иначе
1062                                 Если (UFieldClass == USoftClassProperty::StaticClass())
1064                                   Записывает в NewField значение new FSoftClassProperty(InField)
1066                                 Иначе
1066                                   Если (UFieldClass == UInterfaceProperty::StaticClass())
1068                                     Записывает в NewField значение new FInterfaceProperty(InField)
1070                                   Иначе
1070                                     Если (UFieldClass == UNameProperty::StaticClass())
1072                                       Записывает в NewField значение new FNameProperty(InField)
1074                                     Иначе
1074                                       Если (UFieldClass == UStrProperty::StaticClass())
1076                                         Записывает в NewField значение new FStrProperty(InField)
1078                                       Иначе
1078                                         Если (UFieldClass == UArrayProperty::StaticClass())
1080                                           Записывает в NewField значение new FArrayProperty(InField)
1082                                         Иначе
1082                                           Если (UFieldClass == UMapProperty::StaticClass())
1084                                             Записывает в NewField значение new FMapProperty(InField)
1086                                           Иначе
1086                                             Если (UFieldClass == USetProperty::StaticClass())
1088                                               Записывает в NewField значение new FSetProperty(InField)
1090                                             Иначе
1090                                               Если (UFieldClass == UStructProperty::StaticClass())
1092                                                 Записывает в NewField значение new FStructProperty(InField)
1094                                               Иначе
1094                                                 Если (UFieldClass == UDelegateProperty::StaticClass())
1096                                                   Записывает в NewField значение new FDelegateProperty(InField)
1098                                                 Иначе
1098                                                   Если (UFieldClass == UMulticastInlineDelegateProperty::StaticClass())
1100                                                     Записывает в NewField значение new FMulticastInlineDelegateProperty(InField)
1102                                                   Иначе
1102                                                     Если (UFieldClass == UMulticastSparseDelegateProperty::StaticClass())
1104                                                       Записывает в NewField значение new FMulticastSparseDelegateProperty(InField)
1106                                                     Иначе
1106                                                       Если (UFieldClass == UEnumProperty::StaticClass())
1108                                                         Записывает в NewField значение new FEnumProperty(InField)
1110                                                       Иначе
1110                                                         Если (UFieldClass == UTextProperty::StaticClass())
1112                                                           Записывает в NewField значение new FTextProperty(InField)
1114                                                         Иначе
1116                                                           Объявляет — FFieldClass** FieldClassPtr = FFieldClass::GetNameToFieldClassMap().Find(UFieldClass->GetFName());
1117                                                           Вызывает checkf(FieldClassPtr, TEXT("Cannot create an FField from %s. The class is either abstract or not implemented."), *InField->GetFullName())
1118                                                           Вызывает GetConvertCustomUFieldToFFieldDelegate().Broadcast(*FieldClassPtr, InField, NewField)
1119                                                           Вызывает checkf(NewField, TEXT("Cannot create an FField from %s. The class conversion function is not implemented or not bound to FField::GetConvertCustomUFieldToFField() delegate."), *InField->GetFullName())
1122 Возвращает NewField
```

<a id="sym-1243106"></a>

## GetFullNameSafe

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 1126 · function

```
FString GetFullNameSafe(const FField * InField)
```

AST · строки 1126–1136

```
1128 Если (InField)
1130   Возвращает InField->GetFullName()
1132 Иначе
1134   Возвращает TEXT("none")
```

<a id="sym-1243107"></a>

## GetPathNameSafe

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 1138 · function

```
FString GetPathNameSafe(const FField * InField,const UObject * StopOuter)
```

AST · строки 1138–1148

```
1140 Если (InField)
1142   Возвращает InField->GetPathName(StopOuter)
1144 Иначе
1146   Возвращает TEXT("none")
```

<a id="sym-1243108"></a>

## FindFPropertyByPath

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 1150 · function

```
FField * FindFPropertyByPath(const TCHAR * InFieldPath)
```

AST · строки 1150–1185

```
1153 Объявляет — FField* FoundField = nullptr;
1154 Объявляет — TCHAR PathBuffer[NAME_SIZE];
1155 Объявляет — int32 LastSubobjectDelimiterIndex = -1;
1157 Цикл — for (int32 Index = 0; InFieldPath[Index] != '\0'; ++Index)
1159   Если (InFieldPath[Index] == SUBOBJECT_DELIMITER_CHAR)
1161     Записывает в LastSubobjectDelimiterIndex значение Index
1164 Если (LastSubobjectDelimiterIndex >= 0)
1167   Вызывает FCString::Strncpy(PathBuffer, InFieldPath, LastSubobjectDelimiterIndex + 1)
1170   Обновляет InFieldPath операцией += с (LastSubobjectDelimiterIndex + 1)
1172   Объявляет — UStruct* Owner = FindObject<UStruct>(nullptr, PathBuffer);
1173   Если (Owner)
1175     Ветка препроцессора — #if DO_CHECK
1176       Цикл — for (const TCHAR* TestChar = InFieldPath; *TestChar != '\0'; TestChar++)
1178         Вызывает checkf(*TestChar != ':' && *TestChar != '.', TEXT("FindFieldByPath can't resolve nested properties: %s"), InFieldPath)
1181     Записывает в FoundField значение FindFProperty<FField>(Owner, InFieldPath)
1184 Возвращает FoundField
```

<a id="sym-1243109"></a>

## FFieldCastTest::RunTest

Source/Runtime/CoreUObject/Private/UObject/Field.cpp, строка 1210 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFieldCastTest,"UObject.Field Cast",EAutomationTestFlags::EditorContext|EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ServerContext|EAutomationTestFlags::SmokeFilter)bool FFieldCastTest::RunTest(const FString & Parameters)
```

AST · строки 1210–1237

```
1212 Объявляет — FBoolProperty* DefaultBoolProperty = static_cast<FBoolProperty*>(FBoolProperty::StaticClass()->GetDefaultObject());
1213 Объявляет — FIntProperty* DefaultIntProperty = static_cast<FIntProperty*>(FIntProperty::StaticClass()->GetDefaultObject());
1214 Объявляет — FNumericProperty* DefaultNumericProperty = static_cast<FNumericProperty*>(FNumericProperty::StaticClass()->GetDefaultObject());
1215 Объявляет — FProperty* BaseProperty = nullptr;
1217 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(DefaultBoolProperty) == DefaultBoolProperty, TEXT("DefaultBoolProperty could not be CastField to a FBoolProperty."))
1218 Записывает в BaseProperty значение DefaultBoolProperty
1219 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(BaseProperty) == DefaultBoolProperty, TEXT("Property could not be CastField to a FBoolProperty."))
1221 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(DefaultIntProperty) == nullptr, TEXT("DefaultIntProperty was CastField to a FBoolProperty."))
1222 Записывает в BaseProperty значение DefaultIntProperty
1223 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(BaseProperty) == nullptr, TEXT("DefaultIntProperty was CastField to a FBoolProperty."))
1225 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(DefaultNumericProperty) == nullptr, TEXT("DefaultNumericProperty was CastField to a FBoolProperty."))
1226 Записывает в BaseProperty значение DefaultNumericProperty
1227 Вызывает AddErrorIfFalse(CastField<FBoolProperty>(BaseProperty) == nullptr, TEXT("BaseProperty was CastField to a FBoolProperty."))
1229 Вызывает AddErrorIfFalse(CastField<FNumericProperty>(DefaultIntProperty) == DefaultIntProperty, TEXT("DefaultIntProperty could not be CastField to a FNumericProperty."))
1230 Записывает в BaseProperty значение DefaultIntProperty
1231 Вызывает AddErrorIfFalse(CastField<FNumericProperty>(BaseProperty) == DefaultIntProperty, TEXT("BaseProperty could not be CastField to a FNumericProperty."))
1233 Записывает в BaseProperty значение nullptr
1234 Вызывает AddErrorIfFalse(CastField<FNumericProperty>(BaseProperty) == nullptr, TEXT("nullptr was CastField to a FNumericProperty."))
1236 Возвращает true
```

<a id="sym-1243110"></a>

## PathToString

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 20 · function

```
FString PathToString(const TArray<FName> & InPath)
```

AST · строки 20–64

```
26 Объявляет — int32 PathLength = InPath.Num() ? (InPath.Num() - 1) : 0;
27 Перебор — for (FName PathSegment : InPath)
29   Обновляет PathLength операцией += с PathSegment.GetStringLength()
31 Объявляет — FString Result;
32 Если (PathLength)
35   Вызывает Result.Reserve(PathLength)
36   Обновляет Result операцией += с InPath.Last().ToString()
38   Если (InPath.Num() > 1)
42     Если (Result.Len() && Result[0] == '/')
44       Обновляет Result операцией += с '.'
46     Иначе
48       Обновляет Result операцией += с SUBOBJECT_DELIMITER_CHAR
52     Цикл — for (int32 PathIndex = InPath.Num() - 2; PathIndex >= 0; --PathIndex)
54       Обновляет Result операцией += с InPath[PathIndex].ToString()
55       Если (PathIndex > 0)
57         Обновляет Result операцией += с SUBOBJECT_DELIMITER_CHAR
63 Возвращает Result
```

<a id="sym-1243111"></a>

## FFieldPath::FFieldPath

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 67 · function

```
FFieldPath::FFieldPath(UField * InField,const FName & InPropertyTypeName)
```

AST · строки 67–75

```
69 Если (InField)
72   Вызывает check(InField->GetClass()->GetFName() == InPropertyTypeName)
73   Вызывает GenerateFromUField(InField)
```

<a id="sym-1243112"></a>

## FFieldPath::Generate

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 78 · function

```
void FFieldPath::Generate(FField * InField)
```

AST · строки 78–105

```
80 Вызывает Reset()
81 Если (InField)
84   Объявляет — UStruct* Owner = InField->GetOwnerStruct();
85   Вызывает check(Owner)
86   Цикл — for (FFieldVariant Iter(InField); Iter.IsValid(); Iter = Iter.GetOwnerVariant())
88     Объявляет — UStruct* MaybeOwner = Iter.Get<UStruct>();
89     Если (MaybeOwner == Owner)
91       Выходит из ближайшего цикла или switch — break;
93     Иначе
95       Вызывает Path.Add(Iter.GetFName())
98   Записывает в ResolvedOwner значение Owner
99   Записывает в ResolvedField значение InField
100   Ветка препроцессора — #if WITH_EDITORONLY_DATA
101     Записывает в FieldPathSerialNumber значение Owner->FieldPathSerialNumber
102     Записывает в InitialFieldClass значение InField->GetClass()
```

<a id="sym-1243113"></a>

## FFieldPath::Generate

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 107 · function

```
void FFieldPath::Generate(const TCHAR * InFieldPathString)
```

AST · строки 107–155

```
110 Вызывает check(InFieldPathString)
111 Вызывает Reset()
113 Объявляет — TArray<FName> Result;
116 Объявляет — TCHAR NameBuffer[NAME_SIZE];
117 Объявляет — int32 NameIndex = 0;
120 Цикл с условием — while (true)
122   Если (*InFieldPathString == TEXT('.') || *InFieldPathString == SUBOBJECT_DELIMITER_CHAR || *InFieldPathString == TEXT('\0'))
124     Записывает в NameBuffer[NameIndex] значение TEXT('\0')
125     Если (NameIndex > 0)
127       Вызывает Result.Add(NameBuffer)
128       Записывает в NameIndex значение 0
130     Если (*InFieldPathString == TEXT('\0'))
132       Выходит из ближайшего цикла или switch — break;
135   Иначе
137     Записывает в NameBuffer[NameIndex++] значение *InFieldPathString
139   Операция — ++InFieldPathString
143 Если (Result.Num() > 1)
146   Вызывает Algo::Reverse(Result)
148 Иначе
148   Если (Result.Num() == 1 && Result[0] == NAME_None)
150     Вызывает Result.Empty()
153 Записывает в Path значение MoveTemp(Result)
154 Вызывает ResolveField()
```

<a id="sym-1243114"></a>

## FFieldPath::ConvertFromFullPath

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 157 · function

```
UStruct * FFieldPath::ConvertFromFullPath(FLinkerLoad * InLinker)
```

AST · строки 157–173

```
160 Объявляет — UStruct* Owner = TryToResolveOwnerFromStruct();
161 Если (!Owner)
165   Если (InLinker)
167     Записывает в Owner значение TryToResolveOwnerFromLinker(InLinker)
171 Вызывает UE_CLOGF(!Owner && Path.Num(), LogProperty, Verbose, "Failed resolve owner when converting from full property path \"%ls\"", *PathToString(Path))
172 Возвращает Owner
```

<a id="sym-1243115"></a>

## HasCommonTrailingSequence

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 176 · function

```
bool HasCommonTrailingSequence(const TArray<FName> & PathA,const TArray<FName> & PathB)
```

AST · строки 176–189

```
178 Объявляет — bool bTrailingSeuenceIdentical = true;
179 Объявляет — const int32 MaxNumToCheck = FMath::Min(PathA.Num(), PathB.Num());
180 Цикл — for (int32 PathIndex = 0; PathIndex < MaxNumToCheck; ++PathIndex)
182   Если (PathA[PathA.Num() - PathIndex - 1] != PathB[PathB.Num() - PathIndex - 1])
184     Записывает в bTrailingSeuenceIdentical значение false
185     Выходит из ближайшего цикла или switch — break;
188 Возвращает bTrailingSeuenceIdentical
```

<a id="sym-1243116"></a>

## FFieldPath::TryToResolveOwnerFromLinker

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 191 · function

```
UStruct * FFieldPath::TryToResolveOwnerFromLinker(FLinkerLoad * InLinker) const
```

AST · строки 191–216

```
193 Объявляет — UStruct* OwnerStruct = nullptr;
194 Вызывает check(InLinker)
195 Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
196 Если (Context && Context->SerializedObject && Context->SerializedObject->IsA<UStruct>())
198   Объявляет — TArray<FName> StructPath;
199   Цикл — for (UObject* Obj = Context->SerializedObject; Obj; Obj = Obj->GetOuter())
201     Вызывает StructPath.Add(Obj->GetFName())
204   Если (StructPath.Num() < Path.Num() && HasCommonTrailingSequence(StructPath, Path))
206     Объявляет — int32 OwnerPathIndex = Path.Num() - StructPath.Num();
207     Записывает в OwnerStruct значение CastChecked<UStruct>(Context->SerializedObject)
208     Записывает в ResolvedOwner значение OwnerStruct
211     Объявляет — FFieldPath* MutableThis = const_cast<FFieldPath*>(this);
212     Вызывает MutableThis->Path.RemoveAt(OwnerPathIndex, Path.Num() - OwnerPathIndex)
215 Возвращает OwnerStruct
```

<a id="sym-1243117"></a>

## FFieldPath::TryToResolveOwnerFromStruct

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 218 · function

```
UStruct * FFieldPath::TryToResolveOwnerFromStruct(UStruct * InCurrentStruct,EPathResolveType InResolveType) const
```

AST · строки 218–266

```
221 Объявляет — UObject* LastOuter = nullptr;
222 Объявляет — int32 LastOuterIndex = -1;
223 Цикл — for (int32 PathIndex = Path.Num() - 1; PathIndex > 0; --PathIndex)
225   Объявляет — UObject* Outer = StaticFindObjectFastSafe(UObject::StaticClass(), LastOuter, Path[PathIndex]);
227   Если (InCurrentStruct && PathIndex == (Path.Num() - 1))
229     Объявляет — UObject* CurrentOutermost = InCurrentStruct->GetOutermost();
231     Если ((InResolveType == FFieldPath::UseStructIfOuterNotFound && !Outer) || // Outer is not found so try to use the provided struct Outer (InResolveType == FFieldPath::UseStructAlways && CurrentOutermost != Outer) // Prioritize the provided struct Outer over the resolved one )
235       Записывает в Outer значение CurrentOutermost
238   Если (!Outer)
240     Выходит из ближайшего цикла или switch — break;
242   Записывает в LastOuterIndex значение PathIndex
243   Записывает в LastOuter значение Outer
245 Объявляет — UStruct* Owner = Cast<UStruct>(LastOuter);
247 Если (!Owner && LastOuter)
250   Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LastOuter))
252     Записывает в LastOuter значение Redirector->DestinationObject
253     Записывает в Owner значение Cast<UStruct>(LastOuter)
257 Если (Owner)
259   Записывает в ResolvedOwner значение Owner
262   Объявляет — FFieldPath* MutableThis = const_cast<FFieldPath*>(this);
263   Вызывает MutableThis->Path.RemoveAt(LastOuterIndex, MutableThis->Path.Num() - LastOuterIndex)
265 Возвращает Owner
```

<a id="sym-1243118"></a>

## FFieldPath::TryToResolvePath

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 268 · function

```
FField * FFieldPath::TryToResolvePath(UStruct * InCurrentStruct,FFieldPath::EPathResolveType InResolveType) const
```

AST · строки 268–298

```
270 Объявляет — FField* Result = nullptr;
271 Объявляет — UStruct* Owner = ResolvedOwner.Get();
272 Если (!Owner)
275   Записывает в Owner значение TryToResolveOwnerFromStruct(InCurrentStruct, InResolveType)
278 Если (Owner && Path.Num() > 0)
280   Объявляет — int32 PathIndex = Path.Num() - 1;
281   Записывает в Result значение FindFProperty<FField>(Owner, Path[PathIndex])
282   Если (!Result)
284     Объявляет — const FName RedirectedName = FProperty::FindRedirectedPropertyName(Owner, Path[PathIndex]);
285     Если (!RedirectedName.IsNone())
287       Записывает в Result значение FindFProperty<FField>(Owner, RedirectedName)
290   Операция — PathIndex--
291   Цикл с условием — while (Result && PathIndex >= 0)
294     Записывает в Result значение Result->GetInnerFieldByName(Path[PathIndex--])
297 Возвращает Result
```

<a id="sym-1243119"></a>

## FFieldPath::ToString

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 300 · function

```
FString FFieldPath::ToString() const
```

AST · строки 300–323

```
302 Объявляет — FString Result;
303 Если (UStruct* Owner = ResolvedOwner.Get())
305   Если (FField* LocalResolvedField = GetTyped(FField::StaticClass()))
307     Записывает в Result значение LocalResolvedField->GetPathName()
309   Иначе
311     Записывает в Result значение Owner->GetPathName()
312     Обновляет Result операцией += с SUBOBJECT_DELIMITER_CHAR
313     Обновляет Result операцией += с PathToString(Path)
316 Иначе
319   Записывает в Result значение PathToString(Path)
322 Возвращает Result
```

<a id="sym-1243120"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 325 · function

```
FArchive & operator <<(FArchive & Ar,FFieldPath & InOutPropertyPath)
```

Границы Ctags · строки 325–406

```
327 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
328 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
330 Если (Ar.IsSaving())
332   Объявляет — UStruct* Owner = InOutPropertyPath.ResolvedOwner.Get();
333   Объявляет — bool bFilterEditorOnlyProperty = false;
334   Если (Owner && Ar.IsFilterEditorOnly())
336     Объявляет — FProperty* ResolvedProperty = CastField<FProperty>(InOutPropertyPath.GetTyped(FProperty::StaticClass()));
337     Если (ResolvedProperty && ResolvedProperty->HasAnyPropertyFlags(CPF_EditorOnly))
339       Записывает в bFilterEditorOnlyProperty значение true
342   Если (!Owner || bFilterEditorOnlyProperty)
347     Объявляет — TArray<FName> EmptyPath;
348     Объявляет — UStruct* NullOwner = nullptr;
349     Операция — Ar << EmptyPath
350     Операция — Ar << NullOwner
351     Вызывает UE_CLOGF(InOutPropertyPath.Path.Num(), LogProperty, Verbose, "Null owner but property path is not empty when saving \"%ls\"", *PathToString(InOutPropertyPath.Path))
353   Иначе
355     Операция — Ar << InOutPropertyPath.Path
356     Операция — Ar << Owner
358   Вызывает checkf(Owner == InOutPropertyPath.ResolvedOwner.Get(), TEXT("FFieldPath owner has changed when saving, this is not allowed (Path: \"%s\", new owner: \"%s\")"), *InOutPropertyPath.ToString(), *GetPathNameSafe(Owner))
361 Иначе
363   Операция — Ar << InOutPropertyPath.Path
365   Если (InOutPropertyPath.Path.Num() == 1 && InOutPropertyPath.Path[0] == NAME_None)
367     Вызывает InOutPropertyPath.Path.Empty()
369   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::FFieldPathOwnerSerialization || Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::FFieldPathOwnerSerialization)
371     Объявляет — TObjectPtr<UStruct> SerializedOwner = InOutPropertyPath.ResolvedOwner.Get();
372     Операция — Ar << SerializedOwner
373     Записывает в InOutPropertyPath.ResolvedOwner значение SerializedOwner
374     Если (!SerializedOwner)
376       Вызывает UE_CLOGF(InOutPropertyPath.Path.Num(), LogProperty, Verbose, "Serialized null owner for property \"%ls\"", *PathToString(InOutPropertyPath.Path))
379       Вызывает InOutPropertyPath.Path.Empty()
382   Иначе
382     Если (InOutPropertyPath.Path.Num())
385       Объявляет — FLinkerLoad* Linker = Cast<FLinkerLoad>(Ar.GetLinker());
386       Объявляет — UStruct* Owner = InOutPropertyPath.ConvertFromFullPath(Linker);
388       Записывает в InOutPropertyPath.ResolvedOwner значение Owner
392       Вызывает UE_CLOGF(!Owner, LogProperty, Verbose, "Failed to resolve property owner from Path \"%ls\"", *PathToString(InOutPropertyPath.Path))
394     Иначе
396       Записывает в InOutPropertyPath.ResolvedOwner значение nullptr
399   Если (!Ar.IsObjectReferenceCollector())
401     Вызывает InOutPropertyPath.ClearCachedField()
405 Возвращает Ar
```

<a id="sym-1243121"></a>

## FFieldPath::GenerateFromUField

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 409 · function

```
void FFieldPath::GenerateFromUField(UField * InField)
```

AST · строки 409–425

```
411 Вызывает Reset()
412 Цикл — for (UObject* Obj = InField; Obj; Obj = Obj->GetOuter())
414   Объявляет — UStruct* MaybeOwner = Cast<UStruct>(Obj);
415   Если (MaybeOwner)
417     Записывает в ResolvedOwner значение MaybeOwner
418     Выходит из ближайшего цикла или switch — break;
420   Иначе
422     Вызывает Path.Add(Obj->GetFName())
```

<a id="sym-1243122"></a>

## FFieldPath::IsFieldPathSerialNumberIdentical

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 427 · function

```
bool FFieldPath::IsFieldPathSerialNumberIdentical(UStruct * InStruct) const
```

Результат определяет оператор == для левого операнда FieldPathSerialNumber и правого операнда InStruct->FieldPathSerialNumber.

AST · строки 427–430

```
429 Возвращает FieldPathSerialNumber == InStruct->FieldPathSerialNumber
```

<a id="sym-1243123"></a>

## FFieldPath::GetFieldPathSerialNumber

Source/Runtime/CoreUObject/Private/UObject/FieldPath.cpp, строка 432 · function

```
int32 FFieldPath::GetFieldPathSerialNumber(UStruct * InStruct) const
```

AST · строки 432–435

```
434 Возвращает InStruct->FieldPathSerialNumber
```

<a id="sym-1243124"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 13 · function

```
IMPLEMENT_FIELD(FFieldPathProperty)
```

Границы Ctags · строки 13–19

```
18 Пустое тело функции.
```

<a id="sym-1243125"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 21 · function

```
FFieldPathProperty::FFieldPathProperty(FFieldVariant InOwner,const UECodeGen_Private::FFieldPathPropertyParams & Prop)
```

AST · строки 21–25

```
22 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
24 Записывает в PropertyClass значение Prop.PropertyClassFunc()
```

<a id="sym-1243126"></a>

## FFieldPathProperty::FFieldPathProperty

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 28 · function

```
FFieldPathProperty::FFieldPathProperty(UField * InField)
```

AST · строки 28–34

```
29 Инициализирует — : Super(InField) , PropertyClass(nullptr)
32 Вызывает check(InField)
33 Записывает в PropertyClass значение FFieldClass::GetNameToFieldClassMap().FindRef(InField->GetClass()->GetFName())
```

<a id="sym-1243127"></a>

## FFieldPathProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 37 · function

```
EConvertFromTypeResult FFieldPathProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 37–74

```
40 Если (Tag.Type == NAME_ObjectProperty)
42   Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
43   Вызывает check(UnderlyingArchive.IsLoading() && UnderlyingArchive.IsPersistent())
44   Объявляет — FLinker* Linker = UnderlyingArchive.GetLinker();
45   Вызывает check(Linker)
47   Объявляет — FFieldPath ConvertedValue;
49   Объявляет — FPackageIndex Index;
50   Операция — UnderlyingArchive << Index
52   Объявляет — bool bExport = Index.IsExport();
53   Цикл с условием — while (!Index.IsNull())
55     Объявляет — const FObjectResource& Res = Linker->ImpExp(Index);
56     Вызывает ConvertedValue.Path.Add(Res.ObjectName)
57     Записывает в Index значение Res.OuterIndex
59   Если (bExport)
61     Вызывает check(Linker->LinkerRoot)
62     Вызывает ConvertedValue.Path.Add(Linker->LinkerRoot->GetFName())
64   Если (ConvertedValue.Path.Num())
66     Вызывает ConvertedValue.ConvertFromFullPath(Cast<FLinkerLoad>(Linker))
69   Вызывает SetPropertyValue_InContainer(Data, ConvertedValue, Tag.ArrayIndex)
70   Возвращает EConvertFromTypeResult::Converted
73 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1243128"></a>

## FFieldPathProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 76 · function

```
bool FFieldPathProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 76–85

```
78 Если (!B)
80   Возвращает false
82 Объявляет — const FFieldPath& ValueA = GetPropertyValue(A);
83 Объявляет — const FFieldPath& ValueB = GetPropertyValue(B);
84 Возвращает ValueA == ValueB
```

<a id="sym-1243129"></a>

## FFieldPathProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 87 · function

```
uint32 FFieldPathProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 87–90

```
89 Возвращает GetTypeHash(GetPropertyValue(Src))
```

<a id="sym-1243130"></a>

## FFieldPathProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 92 · function

```
void FFieldPathProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 92–96

```
94 Объявляет — FFieldPath* FieldPtr = GetPropertyValuePtr(Value);
95 Операция — Slot << *FieldPtr
```

<a id="sym-1243131"></a>

## FFieldPathProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 98 · function

```
void FFieldPathProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 98–128

```
100 Объявляет — FFieldPath Value;
102 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
104   Вызывает GetValue_InContainer(PropertyValueOrContainer, &Value)
106 Иначе
108   Записывает в Value значение GetPropertyValue(PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType))
111 Если (PortFlags & PPF_PropertyWindow)
113   Если (PortFlags & PPF_Delimited)
115     Обновляет ValueStr операцией += с TEXT("\"")
116     Обновляет ValueStr операцией += с Value.ToString()
117     Обновляет ValueStr операцией += с TEXT("\"")
119   Иначе
121     Обновляет ValueStr операцией += с Value.ToString()
124 Иначе
126   Обновляет ValueStr операцией += с Value.ToString()
```

<a id="sym-1243132"></a>

## FFieldPathProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 130 · function

```
const TCHAR * FFieldPathProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 130–190

```
132 Вызывает check(Buffer)
133 Объявляет — FFieldPath ImportedPath;
134 Объявляет — FString PathName;
136 Если (!(PortFlags & PPF_Delimited))
138   Записывает в PathName значение Buffer
140   Обновляет Buffer операцией += с PathName.Len()
142 Иначе
145   Объявляет — int32 SeparatorIndex = 0;
146   Цикл с условием — while (Buffer[SeparatorIndex] != '\0' && Buffer[SeparatorIndex] != ',' && Buffer[SeparatorIndex] != ')')
148     Операция — ++SeparatorIndex
151   Записывает в PathName значение FString::ConstructFromPtrSize(Buffer, SeparatorIndex)
153   Обновляет Buffer операцией += с SeparatorIndex
156 Если (PathName.Len())
159   Вызывает ConstructorHelpers::StripObjectClass(PathName)
160   Если (PathName[0] == '\"')
162     Объявляет — FString UnquotedPathName;
163     Если (!FParse::QuotedString(*PathName, UnquotedPathName))
165       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FieldPathProperty: Bad quoted string: %s"), *PathName)
166       Возвращает nullptr
168     Записывает в PathName значение MoveTemp(UnquotedPathName)
172   Записывает в PathName значение RedirectFieldPathName(PathName)
175   Вызывает ImportedPath.Generate(*PathName)
178   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
180     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, ImportedPath)
182   Иначе
184     Объявляет — FFieldPath* PathPtr = GetPropertyValuePtr(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType));
185     Записывает в *PathPtr значение ImportedPath
189 Возвращает Buffer
```

<a id="sym-1243133"></a>

## FFieldPathProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 192 · function

```
void FFieldPathProperty::Serialize(FArchive & Ar)
```

AST · строки 192–196

```
194 Вызывает Super::Serialize(Ar)
195 Операция — Ar << PropertyClass
```

<a id="sym-1243134"></a>

## FFieldPathProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 198 · function

```
FString FFieldPathProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 198–203

```
200 Вызывает check(PropertyClass)
201 Записывает в ExtendedTypeText значение FString::Printf(TEXT("TFieldPath<F%s>"), *PropertyClass->GetName())
202 Возвращает TEXT("TFIELDPATH")
```

<a id="sym-1243135"></a>

## FFieldPathProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 205 · function

```
FString FFieldPathProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 205–216

```
207 Вызывает checkSlow(PropertyClass)
208 Если (ExtendedTypeText != nullptr)
210   Объявляет — FString& InnerTypeText = *ExtendedTypeText;
211   Записывает в InnerTypeText значение TEXT("<F")
212   Обновляет InnerTypeText операцией += с PropertyClass->GetName()
213   Обновляет InnerTypeText операцией += с TEXT(">")
215 Возвращает TEXT("TFieldPath")
```

<a id="sym-1243136"></a>

## FFieldPathProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 218 · function

```
bool FFieldPathProperty::SupportsNetSharedSerialization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 218–221

```
220 Возвращает false
```

<a id="sym-1243137"></a>

## FFieldPathProperty::RedirectFieldPathName

Source/Runtime/CoreUObject/Private/UObject/FieldPathProperty.cpp, строка 223 · function

```
FString FFieldPathProperty::RedirectFieldPathName(const FString & InPathName)
```

AST · строки 223–263

```
227 Объявляет — FString OldPackageName;
228 Объявляет — FString OldClassName;
229 Объявляет — FString OldFieldName;
230 Объявляет — FString Tmp;
231 Если (InPathName.Split(TEXT("."), &OldPackageName, &Tmp) && Tmp.Split(TEXT(":"), &OldClassName, &OldFieldName))
235   Объявляет — const FCoreRedirectObjectName OldRedirectName = FCoreRedirectObjectName(InPathName);
236   Объявляет — constexpr ECoreRedirectFlags RedirectFlags = ECoreRedirectFlags::Type_Property;
237   Объявляет — FCoreRedirectObjectName NewObjectName;
238   Объявляет — const FCoreRedirect* FoundValueRedirect = nullptr;
239   Если (FCoreRedirects::RedirectNameAndValues(RedirectFlags, OldRedirectName, NewObjectName, &FoundValueRedirect))
241     Объявляет — const FString NewPathName = NewObjectName.ToString();
242     Вызывает UE_LOGF(LogCoreRedirects, Verbose, "FFieldPathProperty: Redirected '%ls' -> '%ls'", *InPathName, *NewPathName)
243     Возвращает NewPathName
249   Объявляет — const FCoreRedirectObjectName OldRedirectName(*OldClassName, NAME_None, *OldPackageName);
250   Объявляет — constexpr ECoreRedirectFlags RedirectFlags = ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Type_Struct;
251   Объявляет — FCoreRedirectObjectName NewObjectName;
252   Объявляет — const FCoreRedirect* FoundValueRedirect = nullptr;
253   Если (FCoreRedirects::RedirectNameAndValues(RedirectFlags, OldRedirectName, NewObjectName, &FoundValueRedirect))
255     Объявляет — const FString NewPathName = FPackageName::ObjectPathCombine(NewObjectName.ToString(), OldFieldName);
256     Вызывает UE_LOGF(LogCoreRedirects, Verbose, "FFieldPathProperty: Redirected '%ls' -> '%ls'", *InPathName, *NewPathName)
257     Возвращает NewPathName
262 Возвращает InPathName
```

<a id="sym-1243138"></a>

## FFindStronglyConnected::FindAllCycles

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.cpp, строка 8 · function

```
void FFindStronglyConnected::FindAllCycles()
```

AST · строки 8–94

```
10 Вызывает UE_LOGF(LogObj, Log, "Finding Edges")
11 Цикл — for( FThreadSafeObjectIterator It; It; ++It )
13   Объявляет — UObject* Object = *It;
15   Вызывает AllObjects.Add(Object)
17   Объявляет — FArchiveFindAllRefs ArFind(Object);
19   Цикл — for (int32 Index = 0; Index < ArFind.References.Num(); Index++)
21     Вызывает AllEdges.Add(Object, ArFind.References[Index])
22     Если (AllEdges.Num() % 25000 == 0)
24       Вызывает UE_LOGF(LogObj, Log, "Finding Edges %d", AllEdges.Num())
29 Вызывает UE_LOGF(LogObj, Log, "Finding Edges Done %d", AllEdges.Num())
31 Вызывает UE_LOGF(LogObj, Log, "Finding permanent objects")
32 Объявляет — TArray<UObject*> Fringe;
33 Цикл — for (int32 Index = 0; Index < AllObjects.Num(); Index++)
35   Объявляет — UObject* Object = AllObjects[Index];
36   Если (Object->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS))
38     Вызывает PermanentObjects.Add(Object)
39     Вызывает Fringe.Add(Object)
42 Цикл с условием — while (Fringe.Num())
44   Объявляет — TArray<UObject*> LastFringe;
45   Вызывает Exchange(LastFringe,Fringe)
46   Цикл — for (int32 Index = 0; Index < LastFringe.Num(); Index++)
48     Объявляет — UObject* Object = LastFringe[Index];
49     Объявляет — TArray<UObject*> Refs;
50     Вызывает AllEdges.MultiFind(Object, Refs)
52     Цикл — for (int32 IndexRef = 0; IndexRef < Refs.Num(); IndexRef++)
54       Объявляет — UObject* RefObject = Refs[IndexRef];
55       Если (!PermanentObjects.Contains(RefObject))
57         Вызывает PermanentObjects.Add(RefObject)
58         Вызывает Fringe.Add(RefObject)
63 Цикл — for (int32 Index = 0; Index < AllObjects.Num(); Index++)
65   Объявляет — UObject* Object = AllObjects[Index];
66   Если (!PermanentObjects.Contains(Object))
68     Вызывает TempObjects.Add(Object)
71 Цикл — for (TMultiMap<UObject*, UObject*>::TIterator It(AllEdges); It; ++It)
73   Если (!PermanentObjects.Contains(It.Key()) && !PermanentObjects.Contains(It.Value()))
75     Вызывает Edges.Add(It.Key(),It.Value())
78 Вызывает UE_LOGF(LogObj, Log, "Finding cycles")
80 Цикл — for (int32 Index = 0; Index < TempObjects.Num(); Index++)
82   Вызывает StrongConnect(TempObjects[Index])
84 Вызывает UE_LOGF(LogObj, Log, "Finding simple cycles")
85 Вызывает Stack.Empty()
86 Вызывает NodeIndex.Empty()
87 Записывает в PrimaryIndex значение 1
89 Цикл — for (int32 Index = 0; Index < Components.Num(); Index++)
91   Объявляет — TArray<UObject*>& Dest = SimpleCycles[SimpleCycles.Add(TArray<UObject*>())];
92   Вызывает FindSimpleCycleForComponent(Dest, Components[Index])
```

<a id="sym-1243139"></a>

## FFindStronglyConnected::FindSimpleCycleForComponent

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.cpp, строка 96 · function

```
void FFindStronglyConnected::FindSimpleCycleForComponent(TArray<UObject * > & Dest,const TArray<UObject * > & Component)
```

AST · строки 96–105

```
98 Если (Component.Num() < 3)
100   Записывает в Dest значение Component
101   Завершает вызов без значения
103 Вызывает FindSimpleCycleForComponentInner(Dest, Component, Component[0])
104 Вызывает Stack.Empty()
```

<a id="sym-1243140"></a>

## FFindStronglyConnected::FindSimpleCycleForComponentInner

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.cpp, строка 107 · function

```
bool FFindStronglyConnected::FindSimpleCycleForComponentInner(TArray<UObject * > & Dest,const TArray<UObject * > & Component,UObject * Node)
```

AST · строки 107–139

```
109 Вызывает Stack.Push(Node)
110 Объявляет — TArray<UObject*> Refs;
111 Вызывает Edges.MultiFind(Node, Refs)
113 Цикл — for (int32 Index = 0; Index < Refs.Num(); Index++)
115   Объявляет — UObject* Other = Refs[Index];
116   Если (!Component.Contains(Other))
118     Переходит к следующей итерации — continue;
120   Если (Stack.Contains(Other))
122     Цикл с условием — while (1)
124       Объявляет — UObject* Out = Stack.Pop(EAllowShrinking::No);
125       Вызывает Dest.Add(Out)
126       Если (Out == Other)
128         Возвращает true
132   Если (FindSimpleCycleForComponentInner(Dest, Component, Other))
134     Возвращает true
137 Вызывает check(0)
138 Возвращает false
```

<a id="sym-1243141"></a>

## FFindStronglyConnected::StrongConnect

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.cpp, строка 142 · function

```
void FFindStronglyConnected::StrongConnect(UObject * Node)
```

AST · строки 142–149

```
144 Если (NodeIndex.Find(Node))
146   Завершает вызов без значения
148 Вызывает StrongConnectInner(Node)
```

<a id="sym-1243142"></a>

## FFindStronglyConnected::StrongConnectInner

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.cpp, строка 151 · function

```
FFindStronglyConnected::NodeInfo * FFindStronglyConnected::StrongConnectInner(UObject * Node)
```

AST · строки 151–196

```
153 Объявляет — NodeInfo NewNode;
154 Записывает в NewNode.IndexValue значение PrimaryIndex
155 Записывает в NewNode.LowIndex значение PrimaryIndex
156 Записывает в NewNode.InStack значение true
157 Операция — PrimaryIndex++
158 Вызывает Stack.Push(Node)
159 Объявляет — NodeInfo* CurrentIndex = &NodeIndex.Add(Node, NewNode);
161 Объявляет — TArray<UObject*> Refs;
162 Вызывает Edges.MultiFind(Node, Refs)
164 Цикл — for (int32 Index = 0; Index < Refs.Num(); Index++)
166   Объявляет — UObject* Other = Refs[Index];
167   Объявляет — NodeInfo* OtherIndexVal = NodeIndex.Find(Other);
168   Если (!OtherIndexVal)
170     Записывает в OtherIndexVal значение StrongConnectInner(Other)
171     Записывает в CurrentIndex значение NodeIndex.Find(Node)
172     Записывает в CurrentIndex->LowIndex значение FMath::Min<int32>(CurrentIndex->LowIndex, OtherIndexVal->LowIndex)
174   Иначе
174     Если (OtherIndexVal->InStack)
176       Записывает в CurrentIndex->LowIndex значение FMath::Min<int32>(CurrentIndex->LowIndex, OtherIndexVal->IndexValue)
180 Если (CurrentIndex->IndexValue == CurrentIndex->LowIndex)
182   Объявляет — TArray<UObject*>& Dest = Components[Components.Add(TArray<UObject*>())];
183   Цикл с условием — while (1)
185     Объявляет — UObject* Out = Stack.Pop(EAllowShrinking::No);
186     Объявляет — NodeInfo* OutVal = NodeIndex.Find(Out);
187     Записывает в OutVal->InStack значение false
188     Вызывает Dest.Add(Out)
189     Если (Out == Node)
191       Выходит из ближайшего цикла или switch — break;
195 Возвращает CurrentIndex
```

<a id="sym-1243143"></a>

## FFindStronglyConnected::FFindStronglyConnected

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 29 · function

```
FFindStronglyConnected::FFindStronglyConnected()
```

AST · строки 29–32

```
30 Инициализирует — : PrimaryIndex(1)
31 Пустое тело функции.
```

<a id="sym-1243144"></a>

## FFindStronglyConnected::FindAllCycles

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 35 · prototype

```
void FFindStronglyConnected::FindAllCycles()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243138)

Комментарий исходника

```
Find all cycles in the uobject reference graph *
```

<a id="sym-1243145"></a>

## FFindStronglyConnected::FindSimpleCycleForComponent

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 37 · prototype

```
void FFindStronglyConnected::FindSimpleCycleForComponent(TArray<UObject * > & Dest,const TArray<UObject * > & Component)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243139)

<a id="sym-1243146"></a>

## FFindStronglyConnected::StrongConnect

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 39 · prototype

```
void FFindStronglyConnected::StrongConnect(UObject * Node)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243141)

<a id="sym-1243147"></a>

## FFindStronglyConnected::FindSimpleCycleForComponentInner

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 42 · prototype

```
bool FFindStronglyConnected::FindSimpleCycleForComponentInner(TArray<UObject * > & Dest,const TArray<UObject * > & Component,UObject * Node)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243140)

<a id="sym-1243148"></a>

## FFindStronglyConnected::StrongConnectInner

Source/Runtime/CoreUObject/Private/UObject/FindStronglyConnected.h, строка 44 · prototype

```
NodeInfo * FFindStronglyConnected::StrongConnectInner(UObject * Node)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243142)

<a id="sym-1243149"></a>

## FGCObjectInfo::TryResolveObject

Source/Runtime/CoreUObject/Private/UObject/GCObjectInfo.cpp, строка 11 · function

```
UObject * FGCObjectInfo::TryResolveObject()
```

AST · строки 11–36

```
13 Если (this == Class)
16   Возвращает UClass::StaticClass()
19 Если (Outer == nullptr)
22   Возвращает StaticFindObjectFast(UObject::StaticClass(), nullptr, Name, EFindObjectFlags::None)
25 Объявляет — UClass* ResolvedClass = Cast<UClass>(Class->TryResolveObject());
26 Если (!ResolvedClass)
28   Возвращает nullptr
31 Если (UObject* OuterObj = Outer->TryResolveObject())
33   Возвращает StaticFindObjectFast(ResolvedClass, OuterObj, Name, EFindObjectFlags::ExactClass)
35 Возвращает nullptr
```

<a id="sym-1243150"></a>

## FGCObjectInfo::GetPathName

Source/Runtime/CoreUObject/Private/UObject/GCObjectInfo.cpp, строка 38 · function

```
void FGCObjectInfo::GetPathName(FStringBuilderBase & ResultString) const
```

AST с фрагментами · строки 38–64

```
40 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
60 Операция — else { ResultString << TEXT("None"); }
```

<a id="sym-1243151"></a>

## FGCObjectInfo::GetPathName

Source/Runtime/CoreUObject/Private/UObject/GCObjectInfo.cpp, строка 66 · function

```
FString FGCObjectInfo::GetPathName() const
```

AST · строки 66–71

```
68 Объявляет — TStringBuilder<256> ResultBuilder;
69 Вызывает GetPathName(ResultBuilder)
70 Возвращает ResultBuilder.ToString()
```

<a id="sym-1243152"></a>

## FGCObjectInfo::GetFullName

Source/Runtime/CoreUObject/Private/UObject/GCObjectInfo.cpp, строка 73 · function

```
FString FGCObjectInfo::GetFullName() const
```

AST · строки 73–76

```
75 Возвращает FString::Printf(TEXT("%s %s"), *GetClassName(), *GetPathName())
```

<a id="sym-1243153"></a>

## FGCObjectInfo::FindOrAddInfoHelper

Source/Runtime/CoreUObject/Private/UObject/GCObjectInfo.cpp, строка 78 · function

```
FGCObjectInfo * FGCObjectInfo::FindOrAddInfoHelper(const UObject * InObject,TMap<const UObject *,FGCObjectInfo * > & InOutObjectToInfoMap)
```

AST · строки 78–92

```
80 Если (FGCObjectInfo** ExistingObjInfo = InOutObjectToInfoMap.Find(InObject))
82   Возвращает *ExistingObjInfo
85 Объявляет — FGCObjectInfo* NewInfo = new FGCObjectInfo(InObject);
86 Вызывает InOutObjectToInfoMap.Add(InObject, NewInfo)
88 Записывает в NewInfo->Class значение FindOrAddInfoHelper(InObject->GetClass(), InOutObjectToInfoMap)
89 Записывает в NewInfo->Outer значение InObject->GetOuter() ? FindOrAddInfoHelper(InObject->GetOuter(), InOutObjectToInfoMap) : nullptr
91 Возвращает NewInfo
```

<a id="sym-1243154"></a>

## FGCCSyncObject::FGCCSyncObject

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 42 · prototype

```
FGCCSyncObject::FGCCSyncObject()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243176)

<a id="sym-1243155"></a>

## FGCCSyncObject::~FGCCSyncObject

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 43 · prototype

```
FGCCSyncObject::~FGCCSyncObject()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243178)

<a id="sym-1243156"></a>

## FGCCSyncObject::Create

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 46 · prototype

```
void FGCCSyncObject::Create()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243179)

Комментарий исходника

```
Creates the singleton object
```

<a id="sym-1243157"></a>

## FGCCSyncObject::Get

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 49 · prototype

```
FGCCSyncObject & FGCCSyncObject::Get()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243182)

Комментарий исходника

```
Gets the singleton object
```

<a id="sym-1243158"></a>

## FGCCSyncObject::LockAsync

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 52 · function

```
void FGCCSyncObject::LockAsync()
```

AST · строки 52–77

```
54 Если (!IsInGameThread())
57   Объявляет — bool bLocked = false;
58   Тело цикла — do
60     Если (GCCounter.GetValue() > 0)
62       Вызывает GCUnlockedEvent->Wait()
68     Объявляет — UE::TSharedLock SharedLock(SharedMutex);
69     Если (GCCounter.GetValue() == 0)
71       Вызывает AsyncCounter.Increment()
72       Записывает в bLocked значение true
58   Условие продолжения — (!bLocked)
```

<a id="sym-1243159"></a>

## FGCCSyncObject::TryLockAsync

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 80 · function

```
bool FGCCSyncObject::TryLockAsync(bool bShouldLock=!IsInGameThread ())
```

AST · строки 80–98

```
82 Объявляет — bool bLocked = true;
83 Если (bShouldLock)
85   Записывает в bLocked значение false
86   Если (GCCounter.GetValue() == 0)
88     Объявляет — UE::TSharedLock SharedLock(SharedMutex);
89     Если (GCCounter.GetValue() == 0)
91       Вызывает AsyncCounter.Increment()
92       Записывает в bLocked значение true
97 Возвращает bLocked
```

<a id="sym-1243160"></a>

## FGCCSyncObject::UnlockAsync

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 101 · function

```
void FGCCSyncObject::UnlockAsync(bool bShouldUnlock=!IsInGameThread ())
```

AST · строки 101–107

```
103 Если (bShouldUnlock)
105   Вызывает AsyncCounter.Decrement()
```

<a id="sym-1243161"></a>

## FGCCSyncObject::GCLock

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 109 · function

```
void FGCCSyncObject::GCLock()
```

AST · строки 109–137

```
112 Вызывает SetGCIsWaiting()
115 Объявляет — bool bLocked = false;
116 Тело цикла — do
118   Вызывает FPlatformProcess::ConditionalSleep([&]() { return AsyncCounter.GetValue() == 0; })
124   Объявляет — UE::TUniqueLock ExclusiveLock(SharedMutex);
125   Если (AsyncCounter.GetValue() == 0)
127     Вызывает GCUnlockedEvent->Reset()
128     Объявляет — int32 GCCounterValue = GCCounter.Increment();
129     Вызывает check(GCCounterValue == 1)
131     Вызывает FPlatformMisc::MemoryBarrier()
132     Вызывает ResetGCIsWaiting()
133     Записывает в bLocked значение true
116 Условие продолжения — (!bLocked)
```

<a id="sym-1243162"></a>

## FGCCSyncObject::GCLock::__anon074215c40102

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 119 · function

```
FGCCSyncObject::GCLock::__anon074215c40102()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&]
120 Возвращает AsyncCounter.GetValue() == 0
```

<a id="sym-1243163"></a>

## FGCCSyncObject::IsAsyncLocked

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 139 · function

```
bool FGCCSyncObject::IsAsyncLocked() const
```

AST · строки 139–142

```
141 Возвращает AsyncCounter.GetValue() != 0
```

<a id="sym-1243164"></a>

## FGCCSyncObject::IsGCLocked

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 144 · function

```
bool FGCCSyncObject::IsGCLocked() const
```

AST · строки 144–147

```
146 Возвращает GCCounter.GetValue() != 0
```

<a id="sym-1243165"></a>

## FGCCSyncObject::TryGCLock

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 149 · function

```
bool FGCCSyncObject::TryGCLock()
```

AST · строки 149–167

```
151 Объявляет — bool bSuccess = false;
152 Если (AsyncCounter.GetValue() != 0)
154   Возвращает bSuccess
157 Объявляет — UE::TUniqueLock ExclusiveLock(SharedMutex);
159 Если (AsyncCounter.GetValue() == 0)
161   Вызывает GCUnlockedEvent->Reset()
162   Объявляет — int32 GCCounterValue = GCCounter.Increment();
163   Вызывает check(GCCounterValue == 1)
164   Записывает в bSuccess значение true
166 Возвращает bSuccess
```

<a id="sym-1243166"></a>

## FGCCSyncObject::GCUnlock

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 169 · function

```
void FGCCSyncObject::GCUnlock()
```

AST · строки 169–173

```
171 Вызывает GCUnlockedEvent->Trigger()
172 Вызывает GCCounter.Decrement()
```

<a id="sym-1243167"></a>

## FGCCSyncObject::SetGCIsWaiting

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 176 · function

```
void FGCCSyncObject::SetGCIsWaiting()
```

AST · строки 176–179

```
178 Операция — GCWantsToRunCounter++
```

<a id="sym-1243168"></a>

## FGCCSyncObject::ResetGCIsWaiting

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 182 · function

```
void FGCCSyncObject::ResetGCIsWaiting()
```

Передаёт управление GCWantsToRunCounter.Store с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает GCWantsToRunCounter.Store(0)
```

<a id="sym-1243169"></a>

## FGCCSyncObject::IsGCWaiting

Source/Runtime/CoreUObject/Private/UObject/GCScopeLock.h, строка 188 · function

```
bool FGCCSyncObject::IsGCWaiting() const
```

AST · строки 188–191

```
190 Возвращает !!GCWantsToRunCounter.Load(EMemoryOrder::Relaxed)
```

<a id="sym-1243170"></a>

## FGCVerseCellInfo::FindOrAddInfoHelper

Source/Runtime/CoreUObject/Private/UObject/GCVerseCellInfo.cpp, строка 6 · function

```
FGCVerseCellInfo * FGCVerseCellInfo::FindOrAddInfoHelper(const Verse::VCell * InCell,TMap<const Verse::VCell *,FGCVerseCellInfo * > & InOutVerseCellToInfoMap)
```

AST · строки 6–17

```
8 Если (FGCVerseCellInfo** ExistingCellInfo = InOutVerseCellToInfoMap.Find(InCell))
10   Возвращает *ExistingCellInfo
13 Объявляет — FGCVerseCellInfo* NewInfo = new FGCVerseCellInfo(InCell);
14 Вызывает InOutVerseCellToInfoMap.Add(InCell, NewInfo)
16 Возвращает NewInfo
```

<a id="sym-1243171"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 79 · prototype

```
DEFINE_LOG_CATEGORY(LogGarbage)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1243172"></a>

## TSAN_ATOMIC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 127 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1243173"></a>

## NotifyUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 134 · prototype

```
void NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

Комментарий исходника

```
Call back into the async loading code to inform of the destruction of serialized objects
```

<a id="sym-1243174"></a>

## FGCHashTableScopeLock::FGCHashTableScopeLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 144 · function

```
FGCHashTableScopeLock::FGCHashTableScopeLock()
```

AST · строки 144–148

```
146 Записывает в GIsGarbageCollectingAndLockingUObjectHashTables значение true
147 Вызывает LockUObjectHashTables()
```

<a id="sym-1243175"></a>

## FGCHashTableScopeLock::~FGCHashTableScopeLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 149 · function

```
FGCHashTableScopeLock::~FGCHashTableScopeLock()
```

AST · строки 149–153

```
151 Вызывает UnlockUObjectHashTables()
152 Записывает в GIsGarbageCollectingAndLockingUObjectHashTables значение false
```

<a id="sym-1243176"></a>

## FGCCSyncObject::FGCCSyncObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 156 · function

```
FGCCSyncObject::FGCCSyncObject()
```

AST · строки 156–160

```
158 Записывает в GCUnlockedEvent значение FPlatformProcess::GetSynchEventFromPool(true)
159 Вызывает UE::Private::SetIsGCLockedFunction([] { return FGCCSyncObject::Get().IsGCLocked(); })
```

<a id="sym-1243177"></a>

## FGCCSyncObject::FGCCSyncObject::__anonecbdfbc70102

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 159 · function

```
FGCCSyncObject::FGCCSyncObject::__anonecbdfbc70102
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает FGCCSyncObject::Get().IsGCLocked()
```

<a id="sym-1243178"></a>

## FGCCSyncObject::~FGCCSyncObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 161 · function

```
FGCCSyncObject::~FGCCSyncObject()
```

AST · строки 161–166

```
163 Вызывает FPlatformProcess::ReturnSynchEventToPool(GCUnlockedEvent)
164 Записывает в GCUnlockedEvent значение nullptr
165 Вызывает UE::Private::SetIsGCLockedFunction(nullptr)
```

<a id="sym-1243179"></a>

## FGCCSyncObject::Create

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 170 · function

```
void FGCCSyncObject::Create()
```

AST · строки 170–180

```
172 Операция — struct FSingletonOwner { FGCCSyncObject Singleton; FSingletonOwner() { GGCSingleton = &Singleton; } ~FSingletonOwner() { GGCSingleton = nullptr; } }
179 Объявляет — static const FSingletonOwner MagicStaticSingleton;
```

<a id="sym-1243180"></a>

## FGCCSyncObject::Create::FSingletonOwner::FSingletonOwner

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 176 · function

```
FGCCSyncObject::Create::FSingletonOwner::FSingletonOwner()
```

AST · строки 176–176

```
176 Записывает в GGCSingleton значение &Singleton
```

<a id="sym-1243181"></a>

## FGCCSyncObject::Create::FSingletonOwner::~FSingletonOwner

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 177 · function

```
FGCCSyncObject::Create::FSingletonOwner::~FSingletonOwner()
```

Выполняет присваивание GGCSingleton из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в GGCSingleton значение nullptr
```

<a id="sym-1243182"></a>

## FGCCSyncObject::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 182 · function

```
FGCCSyncObject & FGCCSyncObject::Get()
```

Границы Ctags · строки 182–187

```
184 Объявляет — FGCCSyncObject* Singleton = GGCSingleton;
185 Вызывает check(Singleton)
186 Возвращает *Singleton
```

<a id="sym-1243183"></a>

## FGCScopeGuard::FGCScopeGuard

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 191 · function

```
FGCScopeGuard::FGCScopeGuard()
```

AST · строки 191–205

```
193 Ветка препроцессора — #if UE_LOG_FGCScopeGuard_LockAsync_Time
194   Объявляет — const double StartTime = FPlatformTime::Seconds();
196 Вызывает FGCCSyncObject::Get().LockAsync()
197 Ветка препроцессора — #if UE_LOG_FGCScopeGuard_LockAsync_Time
198   Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
199   Если (FPlatformProperties::RequiresCookedData() && ElapsedTime > 0.001)
202     Вызывает UE_LOGF(LogGarbage, Warning, "%f ms for acquiring ASYNC lock", ElapsedTime * 1000)
```

<a id="sym-1243184"></a>

## FGCScopeGuard::~FGCScopeGuard

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 207 · function

```
FGCScopeGuard::~FGCScopeGuard()
```

AST · строки 207–210

```
209 Вызывает FGCCSyncObject::Get().UnlockAsync()
```

<a id="sym-1243185"></a>

## FGCScopeTryGuard::FGCScopeTryGuard

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 212 · function

```
FGCScopeTryGuard::FGCScopeTryGuard()
```

AST · строки 212–215

```
214 Записывает в bLockSuccessful значение FGCCSyncObject::Get().TryLockAsync()
```

<a id="sym-1243186"></a>

## FGCScopeTryGuard::~FGCScopeTryGuard

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 217 · function

```
FGCScopeTryGuard::~FGCScopeTryGuard()
```

AST · строки 217–223

```
219 Если (bLockSuccessful)
221   Вызывает FGCCSyncObject::Get().UnlockAsync()
```

<a id="sym-1243187"></a>

## IsGarbageCollectionLocked

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 225 · function

```
bool IsGarbageCollectionLocked()
```

AST · строки 225–228

```
227 Возвращает FGCCSyncObject::Get().IsAsyncLocked()
```

<a id="sym-1243188"></a>

## AllocateReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 257 · function

```
void AllocateReachabilityStressData(FOutputDevice &)
```

Передаёт управление GenerateReachabilityStressData с аргументами GReachabilityStressData. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает GenerateReachabilityStressData(GReachabilityStressData)
```

<a id="sym-1243189"></a>

## UnlinkReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 262 · function

```
void UnlinkReachabilityStressData(FOutputDevice &)
```

AST · строки 262–266

```
264 Вызывает UnlinkReachabilityStressData(GReachabilityStressData)
265 Вызывает GReachabilityStressData.Empty()
```

<a id="sym-1243190"></a>

## UE::GC::FDetailedClassStats::LogClassCountInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 433 · prototype

```
void UE::GC::FDetailedClassStats::LogClassCountInfo(const TCHAR * LogText,TMap<const FName,uint64> & ClassToCountMap,int32 NumItemsToLog,uint64 TotalCount)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243200)

<a id="sym-1243191"></a>

## UE::GC::FDetailedClassStats::IncClusterToObjectRefs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 434 · prototype

```
void UE::GC::FDetailedClassStats::IncClusterToObjectRefs(FUObjectItem * Item)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243201)

<a id="sym-1243192"></a>

## UE::GC::FDetailedClassStats::IncClusterToClusterRefs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 435 · prototype

```
void UE::GC::FDetailedClassStats::IncClusterToClusterRefs(int32 Count)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243202)

<a id="sym-1243193"></a>

## UE::GC::FDetailedClassStats::IncNumClustersTraversed

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 436 · prototype

```
void UE::GC::FDetailedClassStats::IncNumClustersTraversed()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243203)

<a id="sym-1243194"></a>

## UE::GC::FDetailedClassStats::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 438 · prototype

```
void UE::GC::FDetailedClassStats::LogDetailedStatsSummary()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243206)

<a id="sym-1243195"></a>

## UE::GC::FDetailedClassStats::BeginTimingObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 439 · prototype

```
void UE::GC::FDetailedClassStats::BeginTimingObject(UObject * CurrentObject)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243204)

<a id="sym-1243196"></a>

## UE::GC::FDetailedClassStats::UpdateDetailedStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 440 · prototype

```
void UE::GC::FDetailedClassStats::UpdateDetailedStats(UObject * CurrentObject)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243205)

<a id="sym-1243197"></a>

## UE::GC::FDetailedClassStats::IncreaseObjectRefStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 441 · prototype

```
void UE::GC::FDetailedClassStats::IncreaseObjectRefStats(UObject * RefToObject)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243207)

<a id="sym-1243198"></a>

## UE::GC::FDetailedClassStats::IncPurgeCount

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 443 · prototype

```
void UE::GC::FDetailedClassStats::IncPurgeCount(UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243208)

<a id="sym-1243199"></a>

## UE::GC::FDetailedClassStats::LogPurgeStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 444 · prototype

```
void UE::GC::FDetailedClassStats::LogPurgeStats(int32 Total)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243209)

<a id="sym-1243200"></a>

## UE::GC::FDetailedClassStats::LogClassCountInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 456 · function

```
void UE::GC::FDetailedClassStats::LogClassCountInfo(const TCHAR * LogText,TMap<const FName,uint64> & ClassToCountMap,int32 NumItemsToLog,uint64 TotalCount)
```

AST с фрагментами · строки 456–481

```
458 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
460   Объявляет — bool bNeedToCalculateCount = false;
461   Если ( TotalCount == 0 )
463     Перебор — for (const TPair<FName, uint64>& Pair : ClassToCountMap)
465       Обновляет TotalCount операцией += с Pair.Value
468   Вызывает ClassToCountMap.ValueSort(TGreater<uint64>{})
471   Перебор — for (const TPair<FName, uint64>& Pair : ClassToCountMap)
473     Объявляет — const float Percent = 100.f * Pair.Value / TotalCount;
474     Объявляет — const FString PercentString = (TotalCount > 0) ? FString::Printf(TEXT("%6.2f%%"), Percent) : FString("  N/A  ");
475     Вызывает UE_LOG(LogGarbage, Log, TEXT("%5" UINT64_FMT "[% s] % s Class % s"), Pair.Value, *PercentString, LogText, *Pair.Key.ToString() )
479   Вызывает ClassToCountMap.Empty()
```

<a id="sym-1243201"></a>

## UE::GC::FDetailedClassStats::IncClusterToObjectRefs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 483 · function

```
void UE::GC::FDetailedClassStats::IncClusterToObjectRefs(FUObjectItem * ObjectItem)
```

AST · строки 483–492

```
485 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
486   Операция — NumClusterToObjectRefs++
487   Если (ObjectItem->GetOwnerIndex() != 0)
489     Операция — NumClusterToLateClusterRefs++
```

<a id="sym-1243202"></a>

## UE::GC::FDetailedClassStats::IncClusterToClusterRefs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 494 · function

```
void UE::GC::FDetailedClassStats::IncClusterToClusterRefs(int32 Count)
```

AST · строки 494–499

```
496 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
497   Обновляет NumClusterToClusterRefs операцией += с Count
```

<a id="sym-1243203"></a>

## UE::GC::FDetailedClassStats::IncNumClustersTraversed

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 501 · function

```
void UE::GC::FDetailedClassStats::IncNumClustersTraversed()
```

AST · строки 501–506

```
503 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
504   Операция — NumClusterToObjectRefs++
```

<a id="sym-1243204"></a>

## UE::GC::FDetailedClassStats::BeginTimingObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 508 · function

```
void UE::GC::FDetailedClassStats::BeginTimingObject(UObject * CurrentObject)
```

AST · строки 508–513

```
510 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
511   Записывает в CurrentObjectStartCyles значение FPlatformTime::Cycles64()
```

<a id="sym-1243205"></a>

## UE::GC::FDetailedClassStats::UpdateDetailedStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 515 · function

```
void UE::GC::FDetailedClassStats::UpdateDetailedStats(UObject * CurrentObject)
```

AST · строки 515–536

```
517 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
518   Объявляет — uint64 DeltaCycles = FPlatformTime::Cycles64() - CurrentObjectStartCyles;
520   Объявляет — const FName& ClassName = CurrentObject->GetClass()->GetFName();
522   Обновляет ClassToDisregardedObjectRefsMap.FindOrAdd(ClassName) операцией += с CurrentObjectDisregardedObjectRefs
524   Обновляет ClassToRegularObjectRefsMap.FindOrAdd(ClassName) операцией += с CurrentObjectRegularObjectRefs
526   Обновляет ClassToClustersRefsMap.FindOrAdd(ClassName) операцией += с CurrentObjectClusterRefs
528   Объявляет — uint64 ClassCycles = ClassToCyclesMap.FindRef(ClassName);
529   Вызывает ClassToCyclesMap.Add(ClassName, ClassCycles + DeltaCycles)
530   Операция — ++NumObjectsTraversed
532   Записывает в CurrentObjectDisregardedObjectRefs значение 0
533   Записывает в CurrentObjectRegularObjectRefs значение 0
534   Записывает в CurrentObjectClusterRefs значение 0
```

<a id="sym-1243206"></a>

## UE::GC::FDetailedClassStats::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 538 · function

```
void UE::GC::FDetailedClassStats::LogDetailedStatsSummary()
```

AST · строки 538–558

```
540 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
541   Вызывает LogClassCountInfo(TEXT("references to regular objects from"), ClassToRegularObjectRefsMap, 20, 0)
542   Вызывает LogClassCountInfo(TEXT("references to permanent objects from"), ClassToDisregardedObjectRefsMap, 20, 0)
543   Вызывает LogClassCountInfo(TEXT("references to clusters from"), ClassToClustersRefsMap, 20, 0)
544   Вызывает LogClassCountInfo(TEXT("cycles for GC"), ClassToCyclesMap, 20, 0)
546   Вызывает UE_LOGF(LogGarbage, Log, "%d objects traversed", NumObjectsTraversed)
547   Вызывает UE_LOGF(LogGarbage, Log, "%d clusters traversed", NumClustersTraversed)
548   Вызывает UE_LOGF(LogGarbage, Log, "%d cluster to cluster refs followed", NumClusterToClusterRefs)
549   Вызывает UE_LOGF(LogGarbage, Log, "%d cluster to object refs followed", NumClusterToObjectRefs)
550   Вызывает UE_LOGF(LogGarbage, Log, "%d cluster to clustered mutable object refs followed", NumClusterToLateClusterRefs)
552   Записывает в NumObjectsTraversed значение 0
553   Записывает в NumClustersTraversed значение 0
554   Записывает в NumClusterToClusterRefs значение 0
555   Записывает в NumClusterToObjectRefs значение 0
556   Записывает в NumClusterToLateClusterRefs значение 0
```

<a id="sym-1243207"></a>

## UE::GC::FDetailedClassStats::IncreaseObjectRefStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 560 · function

```
void UE::GC::FDetailedClassStats::IncreaseObjectRefStats(UObject * RefToObject)
```

AST · строки 560–586

```
562 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
563   Если (!RefToObject)
565     Завершает вызов без значения
568   Объявляет — FPermanentObjectPoolExtents Extents;
569   Если (Extents.Contains(RefToObject))
571     Операция — ++CurrentObjectDisregardedObjectRefs
573   Иначе
575     Объявляет — FUObjectItem* Item = GUObjectArray.ObjectToObjectItem(RefToObject);
576     Если (Item->HasAnyFlags(EInternalObjectFlags::ClusterRoot) || Item->GetOwnerIndex() > 0)
578       Операция — ++CurrentObjectClusterRefs
580     Иначе
582       Операция — ++CurrentObjectRegularObjectRefs
```

<a id="sym-1243208"></a>

## UE::GC::FDetailedClassStats::IncPurgeCount

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 588 · function

```
void UE::GC::FDetailedClassStats::IncPurgeCount(UObject * Object)
```

AST · строки 588–596

```
590 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
592   Объявляет — const FName& ClassName = Object->GetClass()->GetFName();
593   Объявляет — uint64 InstanceCount = ClassToPurgeCountMap.FindRef( ClassName );
594   Вызывает ClassToPurgeCountMap.Add( ClassName, ++InstanceCount )
```

<a id="sym-1243209"></a>

## UE::GC::FDetailedClassStats::LogPurgeStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 598 · function

```
void UE::GC::FDetailedClassStats::LogPurgeStats(int32 Total)
```

AST · строки 598–603

```
600 Ветка препроцессора — #if PERF_DETAILED_PER_CLASS_GC_STATS
601   Вызывает LogClassCountInfo(TEXT("objects of"), ClassToPurgeCountMap, 10, Total)
```

<a id="sym-1243210"></a>

## UE::GC::MarkAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 605 · function

```
void UE::GC::MarkAsReachable(const UObject * Obj)
```

Передаёт управление Obj->MarkAsReachable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает Obj->MarkAsReachable()
```

<a id="sym-1243211"></a>

## UE::GC::GetReferenceCollectorOptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 610 · prototype

```
EGCOptions UE::GC::GetReferenceCollectorOptions(bool bPerformFullPurge)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243593)

<a id="sym-1243212"></a>

## UE::GC::GetObjectGatherOptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 611 · prototype

```
EGatherOptions UE::GC::GetObjectGatherOptions()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243594)

<a id="sym-1243213"></a>

## UE::GC::TSAN_ATOMIC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 613 · prototype

```
UE::GC::TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1243214"></a>

## UE::GC::Private::SetSkipDestroy

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 640 · function

```
void UE::GC::Private::SetSkipDestroy(bool bSkip)
```

Передаёт управление GSkipDestroyGarbage.store с аргументами bSkip, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 640–643

```
642 Вызывает GSkipDestroyGarbage.store(bSkip, std::memory_order_relaxed)
```

<a id="sym-1243215"></a>

## UE::GC::Private::RemoveFromRootForUnload

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 648 · function

```
void UE::GC::Private::RemoveFromRootForUnload(TSet<const UObject * > ObjectsToRemove)
```

AST · строки 648–668

```
650 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveFromRootForUnload)
652 Вызывает GRootsMutex.Lock()
654 Перебор — for (const UObject* Object : ObjectsToRemove)
656   Объявляет — const int32 Index = GUObjectArray.ObjectToIndex(Object);
657   Если (GUObjectArray.IndexToObject(Index)->GetRefCount() > 0)
659     Вызывает UE_LOGF(LogGarbage, Warning, "Cannot remove refcounted object %ls from roots!", *Object->GetName())
661   Иначе
663     Вызывает GRoots.Remove(Index)
667 Вызывает GRootsMutex.Unlock()
```

<a id="sym-1243216"></a>

## UE::GC::Private::ProcessDirtyRootNoLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 670 · function

```
void UE::GC::Private::ProcessDirtyRootNoLock(int32 Index)
```

AST · строки 670–688

```
674 Объявляет — const FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(Index);
676 Если (ObjectItem->HasAnyFlags(EInternalObjectFlags_RootFlags) || ObjectItem->GetRefCount() != 0)
679   Если (!GUObjectArray.IsIndexDisregardForGC(Index))
681     Вызывает GRoots.Add(Index)
684 Иначе
686   Вызывает GRoots.Remove(Index)
```

<a id="sym-1243217"></a>

## UE::GC::Private::ProcessDirtyRootsNoLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 690 · function

```
void UE::GC::Private::ProcessDirtyRootsNoLock()
```

AST · строки 690–699

```
693 Вызывает GDirtyRoots.ConsumeAllLifo( [](int32 Index) { ProcessDirtyRootNoLock(Index); } )
```

<a id="sym-1243218"></a>

## UE::GC::Private::ProcessDirtyRootsNoLock::__anonecbdfbc70202

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 695 · function

```
UE::GC::Private::ProcessDirtyRootsNoLock::__anonecbdfbc70202(int32 Index)
```

Лямбда AST · строки 695–697

```
694 Захват лямбды — []
696 Вызывает ProcessDirtyRootNoLock(Index)
```

<a id="sym-1243219"></a>

## UE::GC::Private::MarkRootAsDirty

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 701 · function

```
void UE::GC::Private::MarkRootAsDirty(int32 Index)
```

AST · строки 701–719

```
703 Если (GRootsMutex.TryLock())
707   Вызывает ProcessDirtyRootsNoLock()
710   Вызывает ProcessDirtyRootNoLock(Index)
711   Вызывает GRootsMutex.Unlock()
713 Иначе
717   Вызывает GDirtyRoots.ProduceItem(Index)
```

<a id="sym-1243220"></a>

## GatherUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 722 · prototype

```
AUTORTFM_DISABLE bool GatherUnreachableObjects(UE::GC::EGatherOptions Options,double TimeLimit=0.0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6515](symbols-1244.md#sym-1243616)

<a id="sym-1243221"></a>

## FUObjectItem::MarkRootAsDirty

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 724 · function

```
void FUObjectItem::MarkRootAsDirty()
```

AST · строки 724–727

```
726 Вызывает UE::GC::Private::MarkRootAsDirty(GUObjectArray.ObjectToIndex(GetObject()))
```

<a id="sym-1243222"></a>

## FUObjectItem::SetRootFlags

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 729 · function

```
bool FUObjectItem::SetRootFlags(EInternalObjectFlags FlagsToSet)
```

AST · строки 729–760

```
731 Объявляет — using namespace UE::GC;
732 Объявляет — using namespace UE::GC::Private;
734 Объявляет — constexpr int32 RootFlags = (int32)EInternalObjectFlags_RootFlags;
735 Объявляет — bool bIChangedIt = false;
737 Объявляет — int32 OldFlags;
738 Объявляет — int32 OldRefCount;
739 Записывает в bIChangedIt значение AtomicallySetFlag_ForGC(FlagsToSet, OldFlags, OldRefCount)
740 Если (bIChangedIt)
743   Если ((OldFlags & RootFlags) == 0 && OldRefCount == 0)
746     Вызывает checkSlow(IsInGameThread() || IsInParallelGameThread() || IsGarbageCollectionLocked())
748     Вызывает MarkRootAsDirty()
752 Если (bIChangedIt & GIsIncrementalReachabilityPending)
756   Вызывает checkf(GetObject(), TEXT("Setting an internal object flag on a null object entry"))
757   Вызывает GetObject()->MarkAsReachable()
759 Возвращает bIChangedIt
```

<a id="sym-1243223"></a>

## FUObjectItem::ClearRootFlags

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 762 · function

```
bool FUObjectItem::ClearRootFlags(EInternalObjectFlags FlagsToClear)
```

AST · строки 762–780

```
764 Объявляет — using namespace UE::GC::Private;
766 Объявляет — constexpr int32 RootFlags = (int32)EInternalObjectFlags_RootFlags;
768 Объявляет — int32 OldFlags;
769 Объявляет — int32 OldRefCount;
770 Объявляет — bool bIChangedIt = AtomicallyClearFlag_ForGC(FlagsToClear, OldFlags, OldRefCount);
771 Если (bIChangedIt)
773   Если ((OldFlags & RootFlags) != 0 && ((OldFlags & ~(int32)FlagsToClear) & RootFlags) == 0 && OldRefCount == 0)
775     Вызывает MarkRootAsDirty()
779 Возвращает bIChangedIt
```

<a id="sym-1243224"></a>

## UE::GC::Test::IsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 785 · function

```
bool UE::GC::Test::IsReachable(const UObject * Object)
```

AST · строки 785–789

```
787 Объявляет — const FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(GUObjectArray.ObjectToIndex(Object));
788 Возвращает UE::GC::Private::FGCFlags::IsReachable_ForGC(ObjectItem)
```

<a id="sym-1243225"></a>

## UE::GC::Test::IsMaybeUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 790 · function

```
bool UE::GC::Test::IsMaybeUnreachable(const UObject * Object)
```

Возвращает результат UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–793

```
792 Возвращает UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(Object)
```

<a id="sym-1243226"></a>

## UE::GC::Test::SetMaybeUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 794 · function

```
void UE::GC::Test::SetMaybeUnreachable(UObject * Object)
```

AST · строки 794–798

```
796 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(GUObjectArray.ObjectToIndex(Object));
797 Вызывает UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(ObjectItem)
```

<a id="sym-1243227"></a>

## OnDisregardForGCSetDisabled

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 802 · function

```
AUTORTFM_DISABLE void OnDisregardForGCSetDisabled(int32 NumObjects)
```

AST · строки 802–837

```
804 Объявляет — using namespace UE::GC;
805 Объявляет — using namespace UE::GC::Private;
806 Операция — using FDisregardSetDisabledState = TThreadedGather<TSet<int32>>;
808 Объявляет — FDisregardSetDisabledState DisregardSetDisabledState;
810 Вызывает DisregardSetDisabledState.Start(EGatherOptions::Parallel, NumObjects)
811 Объявляет — FDisregardSetDisabledState::FThreadIterators& ThreadIterators = DisregardSetDisabledState.GetThreadIterators();
814 Вызывает ParallelFor(TEXT("GC.OnDisregardForGCSetDisabled"), DisregardSetDisabledState.NumWorkerThreads(), 1, [&ThreadIterators](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(OnDisregardForGCSetDisabledTask); FDisregardSetDisabledState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; while (ThreadState.Index <= ThreadState.LastIndex) { int32 ObjectIndex = ThreadState.Index++; FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex]; if (RootItem->GetObject()) { FGCFlags::SetReachable_ForGC(RootItem); if (RootItem->HasAnyFlags(EInternalObjectFlags_RootFlags)) { ThreadState.Payload.Add(ObjectIndex); } } } }, (DisregardSetDisabledState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
834 Объявляет — UE::TUniqueLock RootsLock(GRootsMutex);
835 Вызывает ProcessDirtyRootsNoLock()
836 Вызывает DisregardSetDisabledState.Finish(GRoots)
```

<a id="sym-1243228"></a>

## OnDisregardForGCSetDisabled::__anonecbdfbc70302

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 815 · function

```
OnDisregardForGCSetDisabled::__anonecbdfbc70302(int32 ThreadIndex)
```

Лямбда AST · строки 815–832

```
814 Захват лямбды — [&ThreadIterators]
816 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnDisregardForGCSetDisabledTask)
817 Объявляет — FDisregardSetDisabledState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
819 Цикл с условием — while (ThreadState.Index <= ThreadState.LastIndex)
821   Объявляет — int32 ObjectIndex = ThreadState.Index++;
822   Объявляет — FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex];
823   Если (RootItem->GetObject())
825     Вызывает FGCFlags::SetReachable_ForGC(RootItem)
826     Если (RootItem->HasAnyFlags(EInternalObjectFlags_RootFlags))
828       Вызывает ThreadState.Payload.Add(ObjectIndex)
```

<a id="sym-1243229"></a>

## FObjectPurge::IsFinished

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 856 · function

```
bool FObjectPurge::IsFinished() const
```

AST · строки 856–859

```
858 Возвращает bFinishedDestroyingObjects
```

<a id="sym-1243230"></a>

## FObjectPurge::Begin

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 862 · function

```
void FObjectPurge::Begin()
```

AST · строки 862–868

```
864 Вызывает check(IsFinished())
865 Записывает в ObjCurrentFreeIndexObjectIndex значение 0
866 Записывает в ObjCurrentPurgeObjectIndex значение 0
867 Записывает в ObjectsDestroyedSinceLastMarkPhase значение 0
```

<a id="sym-1243231"></a>

## FObjectPurge::DestroyObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 877 · function

```
FORCENOINLINE bool FObjectPurge::DestroyObjects(bool bUseTimeLimit,double TimeLimit,double StartTime)
```

AST с фрагментами · строки 877–982

```
879 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FObjectPurge::DestroyObjects)
880 Объявляет — const int32 TimeLimitEnforcementGranularityForDeletion = GIncrementalBeginDestroyGranularity;
881 Объявляет — int32 ProcessedObjectsCount = 0;
884 Вызывает GUObjectArray.LockInternalArray()
892 Цикл с условием — while (ObjCurrentFreeIndexObjectIndex < GUnreachableObjects.Num())
894   Объявляет — UE::GC::FUnreachableObject& UnreachableObject = GUnreachableObjects[ObjCurrentFreeIndexObjectIndex];
895   Объявляет — FUObjectItem* ObjectItem = UnreachableObject.ObjectItem;
896   Вызывает check(ObjectItem->IsUnreachable())
898   Объявляет — UObject* Object = (UObject*)ObjectItem->GetObject();
899   Вызывает check(Object->HasAllFlags(RF_FinishDestroyed | RF_BeginDestroyed))
901   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
902     Если (ObjectItem->HasAllFlags(EInternalObjectFlags::Native))
905       Записывает в UnreachableObject.Object значение nullptr
907     Фрагмент с неоднозначным синтаксисом — else
912   Записывает в UnreachableObject.Object значение Object
919   Объявляет — int32 OffsetToAllocation = Object->GetClass()->GetPropertiesStartOffset();
921   Вызывает GUObjectArray.FreeUObjectIndex(Object)
924   Записывает в Object->InternalIndex значение OffsetToAllocation
926   Операция — ++ProcessedObjectsCount
927   Операция — ++ObjCurrentFreeIndexObjectIndex
930   Если (bUseTimeLimit && (ProcessedObjectsCount >= TimeLimitEnforcementGranularityForDeletion) && (ObjCurrentFreeIndexObjectIndex < GUnreachableObjects.Num()))
932     Записывает в ProcessedObjectsCount значение 0
933     Если ((FPlatformTime::Seconds() - StartTime) > TimeLimit)
935       Выходит из ближайшего цикла или switch — break;
940 Вызывает GUObjectArray.UnlockInternalArray()
942 Если (ObjCurrentFreeIndexObjectIndex == GUnreachableObjects.Num())
945   Цикл с условием — while (ObjCurrentPurgeObjectIndex < GUnreachableObjects.Num())
947     Объявляет — UE::GC::FUnreachableObject& UnreachableObject = GUnreachableObjects[ObjCurrentPurgeObjectIndex];
948     Объявляет — UObject* Object = UnreachableObject.Object;
950     Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
951       Если (Object)
951         Операция — 
954     Вызывает checkSlow(Object)
956     Объявляет — int32 OffsetToObject = -Object->InternalIndex;
957     Записывает в Object->InternalIndex значение INDEX_NONE
959     Вызывает Object->~UObject()
960     Вызывает GUObjectAllocator.FreeUObject(Object, OffsetToObject)
961     Записывает в UnreachableObject.Object значение nullptr
964     Операция — ++ProcessedObjectsCount
965     Операция — ++ObjectsDestroyedSinceLastMarkPhase
966     Операция — ++ObjCurrentPurgeObjectIndex
969     Если (bUseTimeLimit && (ProcessedObjectsCount >= TimeLimitEnforcementGranularityForDeletion) && (ObjCurrentPurgeObjectIndex < GUnreachableObjects.Num()))
971       Записывает в ProcessedObjectsCount значение 0
972       Если ((FPlatformTime::Seconds() - StartTime) > TimeLimit)
974         Выходит из ближайшего цикла или switch — break;
980 Записывает в bFinishedDestroyingObjects значение (ObjCurrentPurgeObjectIndex == GUnreachableObjects.Num())
981 Возвращает bFinishedDestroyingObjects
```

<a id="sym-1243232"></a>

## FObjectPurge::GetObjectsDestroyedSinceLastMarkPhase

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 985 · function

```
int32 FObjectPurge::GetObjectsDestroyedSinceLastMarkPhase() const
```

AST · строки 985–988

```
987 Возвращает ObjectsDestroyedSinceLastMarkPhase
```

<a id="sym-1243233"></a>

## FObjectPurge::ResetObjectsDestroyedSinceLastMarkPhase

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 991 · function

```
void FObjectPurge::ResetObjectsDestroyedSinceLastMarkPhase()
```

Выполняет присваивание ObjectsDestroyedSinceLastMarkPhase из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 991–994

```
993 Записывает в ObjectsDestroyedSinceLastMarkPhase значение 0
```

<a id="sym-1243234"></a>

## FObjectPurge::VerifyAllObjectsDestroyed

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 996 · function

```
FORCENOINLINE void FObjectPurge::VerifyAllObjectsDestroyed() const
```

AST · строки 996–1002

```
998 Перебор — for (UE::GC::FUnreachableObject UnreachableObject : GUnreachableObjects)
1000   Вызывает UE_CLOGF(UnreachableObject.Object, LogGarbage, Fatal, "Object 0x%016llx has not been destroyed during purge", (int64)(PTRINT)UnreachableObject.Object)
```

<a id="sym-1243235"></a>

## UE::GC::FContextPoolScope::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1022 · prototype

```
UE::GC::FContextPoolScope::UE_NONCOPYABLE(FContextPoolScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243236"></a>

## UE::GC::FContextPoolScope::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1026 · prototype

```
FContextPool & UE::GC::FContextPoolScope::Get()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243244)

<a id="sym-1243237"></a>

## UE::GC::FContextPoolScope::CheckGameThread

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1028 · function

```
void UE::GC::FContextPoolScope::CheckGameThread()
```

AST · строки 1028–1031

```
1030 Вызывает checkf(IsInGameThread(), TEXT("Context pool use restricted to game thread"))
```

<a id="sym-1243238"></a>

## UE::GC::FContextPoolScope::FContextPoolScope

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1033 · function

```
UE::GC::FContextPoolScope::FContextPoolScope()
```

AST · строки 1033–1033

```
1033 Инициализирует — : Pool(Get())
1033 Вызывает CheckGameThread()
```

<a id="sym-1243239"></a>

## UE::GC::FContextPoolScope::AllocateFromPool

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1035 · prototype

```
FWorkerContext * UE::GC::FContextPoolScope::AllocateFromPool()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243245)

<a id="sym-1243240"></a>

## UE::GC::FContextPoolScope::ReturnToPool

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1036 · prototype

```
void UE::GC::FContextPoolScope::ReturnToPool(FWorkerContext * Context)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243246)

<a id="sym-1243241"></a>

## UE::GC::FContextPoolScope::PeekFree

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1037 · function

```
TConstArrayView<TUniquePtr<FWorkerContext>> UE::GC::FContextPoolScope::PeekFree()
```

AST · строки 1037–1037

```
1037 Возвращает Pool.Reusable
```

<a id="sym-1243242"></a>

## UE::GC::FContextPoolScope::Cleanup

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1039 · prototype

```
void UE::GC::FContextPoolScope::Cleanup()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243247)

<a id="sym-1243243"></a>

## UE::GC::FContextPoolScope::NumAllocated

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1040 · function

```
int32 UE::GC::FContextPoolScope::NumAllocated() const
```

AST · строки 1040–1040

```
1040 Возвращает Pool.NumAllocated
```

<a id="sym-1243244"></a>

## UE::GC::FContextPoolScope::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1043 · function

```
FContextPool & UE::GC::FContextPoolScope::Get()
```

Границы Ctags · строки 1043–1047

```
1045 Объявляет — static FContextPool Singleton;
1046 Возвращает Singleton
```

<a id="sym-1243245"></a>

## UE::GC::FContextPoolScope::AllocateFromPool

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1049 · function

```
FWorkerContext * UE::GC::FContextPoolScope::AllocateFromPool()
```

AST · строки 1049–1062

```
1051 Вызывает CheckGameThread()
1053 Операция — ++Pool.NumAllocated
1054 Если (Pool.Reusable.IsEmpty())
1056   Возвращает new FWorkerContext()
1059 Объявляет — FWorkerContext* Out = Pool.Reusable.Pop().Release();
1060 Вызывает Out->AllocateWorkerIndex()
1061 Возвращает Out
```

<a id="sym-1243246"></a>

## UE::GC::FContextPoolScope::ReturnToPool

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1064 · function

```
void UE::GC::FContextPoolScope::ReturnToPool(FWorkerContext * Context)
```

AST · строки 1064–1074

```
1066 Вызывает CheckGameThread()
1067 Вызывает check(Pool.NumAllocated >= 1)
1068 Операция — --Pool.NumAllocated
1069 Вызывает Context->FreeWorkerIndex()
1070 Записывает в Context->Stats значение {}
1071 Записывает в Context->IncrementalStructs значение {}
1072 Записывает в Context->bIsSuspended значение false
1073 Вызывает Pool.Reusable.Emplace(Context)
```

<a id="sym-1243247"></a>

## UE::GC::FContextPoolScope::Cleanup

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1076 · function

```
void UE::GC::FContextPoolScope::Cleanup()
```

AST с фрагментами · строки 1076–1087

```
1078 Объявляет — SIZE_T FreedMemory = 0;
1079 Перебор — for (const TUniquePtr<FWorkerContext>& Context : Pool.Reusable)
1081   Вызывает checkf(Context->WeakReferences.Num() == 0, TEXT("Cleaning up with active weak references"))
1082   Обновляет FreedMemory операцией += с Context->GetAllocatedSize()
1084 Вызывает UE_LOG(LogGarbage, Log, TEXT("Freed %" SIZE_T_FMT "b from %d GC contexts"), FreedMemory, Pool.Reusable.Num())
1086 Вызывает Pool.Reusable.Empty()
```

<a id="sym-1243248"></a>

## UE::GC::MarkReferencedClustersAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1092 · prototype

```
AUTORTFM_DISABLE void UE::GC::MarkReferencedClustersAsReachable(int32 ClusterIndex,ContainerType & ObjectsToSerialize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243249"></a>

## UE::GC::TAddAdapter::Add

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1099 · function

```
void UE::GC::TAddAdapter::Add(UObject * Object)
```

AST · строки 1099–1099

```
1099 Вызывает Queue.Add<Options>(Object)
```

<a id="sym-1243250"></a>

## UE::GC::MarkReferencedClustersAsReachableThunk

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1103 · function

```
AUTORTFM_DISABLE void UE::GC::MarkReferencedClustersAsReachableThunk(int32 ClusterIndex,FWorkBlockifier & ObjectsToSerialize)
```

AST · строки 1103–1107

```
1105 Объявляет — TAddAdapter<Options> Adapter{ObjectsToSerialize};
1106 Вызывает MarkReferencedClustersAsReachable<Options>(ClusterIndex, Adapter)
```

<a id="sym-1243251"></a>

## UE::GC::MarkClusterMutableObjectsAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1111 · function

```
AUTORTFM_DISABLE bool UE::GC::MarkClusterMutableObjectsAsReachable(FUObjectCluster & Cluster,ContainerType & ObjectsToSerialize)
```

AST · строки 1111–1166

```
1113 Объявляет — using namespace UE::GC::Private;
1116 Объявляет — bool bAddClusterObjectsToSerialize = false;
1117 Перебор — for (int32& ReferencedMutableObjectIndex : Cluster.MutableObjects)
1119   Если (ReferencedMutableObjectIndex >= 0)
1121     Объявляет — FUObjectItem* ReferencedMutableObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferencedMutableObjectIndex);
1122     Вызывает UE::GC::GDetailedStats.IncClusterToObjectRefs(ReferencedMutableObjectItem)
1123     Если (!ReferencedMutableObjectItem->HasAnyFlags(EInternalObjectFlags::Garbage))
1125       Если (FGCFlags::IsMaybeUnreachable_ForGC(ReferencedMutableObjectItem))
1127         Если (FGCFlags::MarkAsReachableInterlocked_ForGC(ReferencedMutableObjectItem))
1130           Вызывает ObjectsToSerialize.Add(static_cast<UObject*>(ReferencedMutableObjectItem->GetObject()))
1133           Если (ReferencedMutableObjectItem->GetOwnerIndex() < 0)
1135             Вызывает MarkReferencedClustersAsReachable<Options>(ReferencedMutableObjectItem->GetClusterIndex(), ObjectsToSerialize)
1139       Иначе
1139         Если (ReferencedMutableObjectItem->GetOwnerIndex() > 0 && !ReferencedMutableObjectItem->HasAnyFlags(EInternalObjectFlags::ReachableInCluster))
1142           Если (FGCFlags::ThisThreadAtomicallySetFlag_ForGC(ReferencedMutableObjectItem, EInternalObjectFlags::ReachableInCluster))
1145             Объявляет — FUObjectItem* ReferencedMutableObjectsClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferencedMutableObjectItem->GetOwnerIndex());
1146             Если (FGCFlags::IsMaybeUnreachable_ForGC(ReferencedMutableObjectsClusterRootItem))
1149               Если (FGCFlags::MarkAsReachableInterlocked_ForGC(ReferencedMutableObjectsClusterRootItem))
1151                 Вызывает MarkReferencedClustersAsReachable<Options>(ReferencedMutableObjectsClusterRootItem->GetClusterIndex(), ObjectsToSerialize)
1157     Иначе
1160       Записывает в ReferencedMutableObjectIndex значение -1
1161       Записывает в bAddClusterObjectsToSerialize значение true
1165 Возвращает bAddClusterObjectsToSerialize
```

<a id="sym-1243252"></a>

## UE::GC::MarkClusterMutableCellsAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1169 · function

```
AUTORTFM_DISABLE void UE::GC::MarkClusterMutableCellsAsReachable(FUObjectCluster & Cluster)
```

AST · строки 1169–1180

```
1171 Если (GIsFrankenGCCollecting && Cluster.MutableCells.Num() > 0)
1173   Объявляет — Verse::FMarkStack MarkStack;
1174   Перебор — for (Verse::VCell* Cell : Cluster.MutableCells)
1176     Вызывает MarkStack.MarkNonNull(Cell)
1178   Вызывает Verse::FHeap::AddExternalMarkStack(MoveTemp(MarkStack))
```

<a id="sym-1243253"></a>

## UE::GC::MarkClusterMutableCellsAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1182 · function

```
AUTORTFM_DISABLE void UE::GC::MarkClusterMutableCellsAsReachable(FUObjectCluster & Cluster)
```

AST · строки 1182–1184

```
1183 Пустое тело функции.
```

<a id="sym-1243254"></a>

## UE::GC::MarkReferencedClustersAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1189 · function

```
AUTORTFM_DISABLE FORCENOINLINE void UE::GC::MarkReferencedClustersAsReachable(int32 ClusterIndex,ContainerType & ObjectsToSerialize)
```

AST · строки 1189–1241

```
1191 Объявляет — using namespace UE::GC::Private;
1193 Вызывает UE::GC::GDetailedStats.IncNumClustersTraversed()
1199 Объявляет — bool bAddClusterObjectsToSerialize = false;
1200 Объявляет — FUObjectCluster& Cluster = GUObjectClusters[ClusterIndex];
1201 Вызывает UE::GC::GDetailedStats.IncClusterToClusterRefs(Cluster.ReferencedClusters.Num())
1203 Перебор — for (int32& ReferncedClusterIndex : Cluster.ReferencedClusters)
1205   Если (ReferncedClusterIndex >= 0)
1207     Объявляет — FUObjectItem* ReferencedClusterRootObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferncedClusterIndex);
1208     Если (!ReferencedClusterRootObjectItem->HasAnyFlags(EInternalObjectFlags::Garbage))
1210       Если (FGCFlags::MarkAsReachableInterlocked_ForGC(ReferencedClusterRootObjectItem))
1213         Вызывает MarkReferencedClustersAsReachable<Options>(ReferencedClusterRootObjectItem->GetClusterIndex(), ObjectsToSerialize)
1216     Иначе
1219       Записывает в ReferncedClusterIndex значение -1
1220       Записывает в bAddClusterObjectsToSerialize значение true
1224 Если (MarkClusterMutableObjectsAsReachable<Options>(Cluster, ObjectsToSerialize))
1226   Записывает в bAddClusterObjectsToSerialize значение true
1228 Вызывает MarkClusterMutableCellsAsReachable(Cluster)
1229 Если (bAddClusterObjectsToSerialize)
1232   Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
1234     Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
1235     Объявляет — UObject* ClusterObject = static_cast<UObject*>(ClusterObjectItem->GetObject());
1236     Вызывает ObjectsToSerialize.Add(ClusterObject)
1238   Записывает в Cluster.bNeedsDissolving значение true
1239   Вызывает GUObjectClusters.SetClustersNeedDissolving()
```

<a id="sym-1243255"></a>

## UE::GC::ValidateReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1264 · function

```
bool UE::GC::ValidateReference(UObject * Object,FPermanentObjectPoolExtents PermanentPool,FReferenceToken Referencer,FMemberId MemberId)
```

AST с фрагментами · строки 1264–1286

```
1266 Объявляет — bool bOk = (!PermanentPool.Contains(Object)) & (!!Object) & IsObjectHandleResolved_ForGC(reinterpret_cast<FObjectHandle&>(Object));
1268 Ветка препроцессора — #if ENABLE_GC_OBJECT_CHECKS
1269   Если (bOk)
1271     Фрагмент с неоднозначным синтаксисом — if (
1272     Ветка препроцессора — #if DO_POINTER_CHECKS_ON_GC
1273       Фрагмент с неоднозначным синтаксисом — !IsPossiblyAllocatedUObjectPointer(Object) || #endif !Object->IsValidLowLevelFast())
1277       Вызывает UE_LOGF(LogGarbage, Fatal, "Invalid object in GC: 0x%016llx, Referencer: %ls, MemberId %ls (%d)", (int64)(PTRINT)Object, *Referencer.GetDescription(), *Referencer.GetMemberName(MemberId), MemberId.AsPrintableIndex())
1285 Возвращает bOk
```

<a id="sym-1243256"></a>

## UE::GC::FReferenceMetadata::FReferenceMetadata

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1290 · function

```
UE::GC::FReferenceMetadata::FReferenceMetadata()
```

AST · строки 1290–1290

```
1290 Пустое тело функции.
```

<a id="sym-1243257"></a>

## UE::GC::FReferenceMetadata::FReferenceMetadata

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1292 · function

```
UE::GC::FReferenceMetadata::FReferenceMetadata(int32 ObjectIndex)
```

AST · строки 1292–1296

```
1294 Записывает в ObjectItem значение GUObjectArray.IndexToObjectUnsafeForGC(ObjectIndex)
1295 Записывает в Flags значение ObjectItem->GetFlags()
```

<a id="sym-1243258"></a>

## UE::GC::FReferenceMetadata::Has

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1301 · function

```
bool UE::GC::FReferenceMetadata::Has(EInternalObjectFlags InFlags) const
```

AST · строки 1301–1301

```
1301 Возвращает !!(int32(Flags) & int32(InFlags))
```

<a id="sym-1243259"></a>

## UE::GC::GetNumSlowAROs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1308 · prototype

```
int32 UE::GC::GetNumSlowAROs()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243428)

<a id="sym-1243260"></a>

## UE::GC::FPageAllocator::FWorkerCache::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1322 · prototype

```
UE::GC::FPageAllocator::FWorkerCache::UE_NONCOPYABLE(FWorkerCache)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243261"></a>

## UE::GC::FPageAllocator::FWorkerCache::FWorkerCache

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1323 · prototype

```
UE::GC::FPageAllocator::FWorkerCache::FWorkerCache()
```

Явное объявление · строки 1323–1323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243262"></a>

## UE::GC::FPageAllocator::FWorkerCache::~FWorkerCache

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1324 · function

```
UE::GC::FPageAllocator::FWorkerCache::~FWorkerCache()
```

AST · строки 1324–1330

```
1326 Перебор — for (void* Page : MakeArrayView(Pages, Num))
1328   Вызывает FreePage(Page)
```

<a id="sym-1243263"></a>

## UE::GC::FPageAllocator::FWorkerCache::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1332 · function

```
bool UE::GC::FPageAllocator::FWorkerCache::Push(void * Page)
```

AST · строки 1332–1341

```
1334 Вызывает check(Page)
1335 Если (Num < Capacity)
1337   Записывает в Pages[Num++] значение Page
1338   Возвращает true
1340 Возвращает false
```

<a id="sym-1243264"></a>

## UE::GC::FPageAllocator::FWorkerCache::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1343 · function

```
void * UE::GC::FPageAllocator::FWorkerCache::Pop()
```

AST · строки 1343–1346

```
1345 Возвращает Num > 0 ? Pages[--Num] : nullptr
```

<a id="sym-1243265"></a>

## UE::GC::FPageAllocator::FSharedCache::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1355 · prototype

```
UE::GC::FPageAllocator::FSharedCache::UE_NONCOPYABLE(FSharedCache)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243266"></a>

## UE::GC::FPageAllocator::FSharedCache::FSharedCache

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1356 · prototype

```
UE::GC::FPageAllocator::FSharedCache::FSharedCache()
```

Явное объявление · строки 1356–1356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243267"></a>

## UE::GC::FPageAllocator::FSharedCache::~FSharedCache

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1357 · function

```
UE::GC::FPageAllocator::FSharedCache::~FSharedCache()
```

AST · строки 1357–1363

```
1359 Перебор — for (void* Page : Pages)
1361   Вызывает FreePage(Page)
```

<a id="sym-1243268"></a>

## UE::GC::FPageAllocator::FSharedCache::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1365 · function

```
void UE::GC::FPageAllocator::FSharedCache::Push(void * Page)
```

AST · строки 1365–1369

```
1367 Объявляет — FScopeLock Scope(&Lock);
1368 Вызывает Pages.Add(Page)
```

<a id="sym-1243269"></a>

## UE::GC::FPageAllocator::FSharedCache::PushSurplus

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1371 · function

```
void UE::GC::FPageAllocator::FSharedCache::PushSurplus(FWorkerCache & Worker)
```

AST · строки 1371–1382

```
1374 Объявляет — const uint32 NumWorkerInitialPages = 2 + GetNumSlowAROs();
1376 Если (Worker.Num > NumWorkerInitialPages)
1378   Объявляет — FScopeLock Scope(&Lock);
1379   Вызывает Pages.Append(Worker.Pages + NumWorkerInitialPages, Worker.Num - NumWorkerInitialPages)
1380   Записывает в Worker.Num значение NumWorkerInitialPages
```

<a id="sym-1243270"></a>

## UE::GC::FPageAllocator::FSharedCache::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1384 · function

```
void * UE::GC::FPageAllocator::FSharedCache::Pop()
```

AST · строки 1384–1388

```
1386 Объявляет — FScopeLock Scope(&Lock);
1387 Возвращает Pages.IsEmpty() ? nullptr : Pages.Pop(EAllowShrinking::No)
```

<a id="sym-1243271"></a>

## UE::GC::FPageAllocator::AllocatePage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1400 · function

```
void * UE::GC::FPageAllocator::AllocatePage(int32 WorkerIdx)
```

AST · строки 1400–1416

```
1402 Вызывает check(WorkerIdx >=0 && WorkerIdx < NumWorkerCaches)
1403 Если (void* WorkerPage = WorkerCaches[WorkerIdx].Pop())
1405   Вызывает check(IsValidPage(WorkerPage))
1406   Возвращает WorkerPage
1408 Иначе
1408   Если (void* SharedPage = SharedCache.Pop())
1410     Вызывает check(IsValidPage(SharedPage))
1411     Возвращает SharedPage
1414 Объявляет — void* NewPage = FMemory::Malloc(PageSize, PageSize);
1415 Возвращает NewPage
```

<a id="sym-1243272"></a>

## UE::GC::FPageAllocator::ReturnWorkerPage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1418 · function

```
void UE::GC::FPageAllocator::ReturnWorkerPage(int32 WorkerIdx,void * Page)
```

AST · строки 1418–1425

```
1420 Вызывает check(IsValidPage(Page))
1421 Если (!WorkerCaches[WorkerIdx].Push(Page))
1423   Вызывает FreePage(Page)
```

<a id="sym-1243273"></a>

## UE::GC::FPageAllocator::ReturnSharedPage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1427 · function

```
void UE::GC::FPageAllocator::ReturnSharedPage(void * Page)
```

AST · строки 1427–1431

```
1429 Вызывает check(IsValidPage(Page))
1430 Вызывает SharedCache.Push(Page)
```

<a id="sym-1243274"></a>

## UE::GC::FPageAllocator::FreePage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1433 · function

```
void UE::GC::FPageAllocator::FreePage(void * Page)
```

AST · строки 1433–1437

```
1435 Вызывает check(IsValidPage(Page))
1436 Вызывает FMemory::Free(Page)
```

<a id="sym-1243275"></a>

## UE::GC::FPageAllocator::CountBytes

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1439 · function

```
uint64 UE::GC::FPageAllocator::CountBytes() const
```

AST · строки 1439–1447

```
1441 Объявляет — uint64 NumPages = SharedCache.Pages.Num();
1442 Перебор — for (const FWorkerCache& WorkerCache : WorkerCaches)
1444   Обновляет NumPages операцией += с WorkerCache.Num
1446 Возвращает NumPages * PageSize
```

<a id="sym-1243276"></a>

## UE::GC::FPageAllocator::IsValidPage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1449 · function

```
bool UE::GC::FPageAllocator::IsValidPage(void * Page)
```

AST · строки 1449–1452

```
1451 Возвращает Page && UPTRINT(Page) % PageSize == 0
```

<a id="sym-1243277"></a>

## UE::GC::FBatcherBase::TBatchQueue::Max

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1468 · function

```
uint32 UE::GC::FBatcherBase::TBatchQueue::Max()
```

AST · строки 1468–1468

```
1468 Возвращает Capacity
```

<a id="sym-1243278"></a>

## UE::GC::FBatcherBase::TBatchQueue::IsFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1469 · function

```
bool UE::GC::FBatcherBase::TBatchQueue::IsFull() const
```

Результат определяет оператор == для левого операнда Num и правого операнда Capacity.

AST · строки 1469–1469

```
1469 Возвращает Num == Capacity
```

<a id="sym-1243279"></a>

## UE::GC::FBatcherBase::TBatchQueue::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1470 · function

```
void UE::GC::FBatcherBase::TBatchQueue::Push(EntryType Entry)
```

AST · строки 1470–1470

```
1470 Записывает в Entries[Num++] значение Entry
```

<a id="sym-1243280"></a>

## UE::GC::FBatcherBase::TBatchQueue::Slack

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1471 · function

```
uint32 UE::GC::FBatcherBase::TBatchQueue::Slack() const
```

AST · строки 1471–1471

```
1471 Возвращает Capacity - Num
```

<a id="sym-1243281"></a>

## UE::GC::FBatcherBase::TBatchQueue::operator []

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1472 · function

```
EntryType & UE::GC::FBatcherBase::TBatchQueue::operator [](uint32 Idx)
```

Возвращает результат индексирования Entries значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 1472–1472

```
1472 Возвращает Entries[Idx]
```

<a id="sym-1243282"></a>

## UE::GC::FBatcherBase::TBatchQueue::TBatchQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1474 · function

```
UE::GC::FBatcherBase::TBatchQueue::TBatchQueue()
```

Передаёт управление FMemory::Memzero с аргументами Entries. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1474

```
1474 Вызывает FMemory::Memzero(Entries)
```

<a id="sym-1243283"></a>

## UE::GC::FBatcherBase::TBatchQueue::~TBatchQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1475 · function

```
UE::GC::FBatcherBase::TBatchQueue::~TBatchQueue()
```

AST · строки 1475–1475

```
1475 Вызывает checkf(Num == 0, TEXT("Failed to flush"))
```

<a id="sym-1243284"></a>

## UE::GC::FBatcherBase::FValidatedBitmask::Set

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1485 · function

```
void UE::GC::FBatcherBase::FValidatedBitmask::Set(uint32 Idx,bool Value)
```

AST · строки 1485–1485

```
1485 Обновляет Words[Idx/64] операцией |= с (uint64(Value) << (Idx%64))
```

<a id="sym-1243285"></a>

## UE::GC::FBatcherBase::FValidatedBitmask::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1486 · function

```
uint64 UE::GC::FBatcherBase::FValidatedBitmask::Get(uint32 Idx)
```

AST · строки 1486–1486

```
1486 Возвращает (uint64(1) << (Idx%64)) & Words[Idx/64]
```

<a id="sym-1243286"></a>

## UE::GC::FBatcherBase::FValidatedBitmask::CountBits

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1487 · function

```
uint32 UE::GC::FBatcherBase::FValidatedBitmask::CountBits()
```

AST · строки 1487–1495

```
1489 Объявляет — uint32 Out = 0;
1490 Перебор — for (uint64 Word : Words)
1492   Обновляет Out операцией += с FPlatformMath::CountBits64(Word)
1494 Возвращает Out
```

<a id="sym-1243287"></a>

## UE::GC::FBatcherBase::FValidatedBitmask::Or

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1497 · function

```
FValidatedBitmask UE::GC::FBatcherBase::FValidatedBitmask::Or(const FValidatedBitmask & A,const FValidatedBitmask & B)
```

AST · строки 1497–1505

```
1499 Объявляет — FValidatedBitmask Out;
1500 Цикл — for (uint32 WordIdx = 0; WordIdx < NumWords; ++WordIdx)
1502   Записывает в Out.Words[WordIdx] значение A.Words[WordIdx] | B.Words[WordIdx]
1504 Возвращает Out
```

<a id="sym-1243288"></a>

## UE::GC::FBatcherBase::FValidatedBitmask::And

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1507 · function

```
FValidatedBitmask UE::GC::FBatcherBase::FValidatedBitmask::And(const FValidatedBitmask & A,const FValidatedBitmask & B)
```

AST · строки 1507–1515

```
1509 Объявляет — FValidatedBitmask Out;
1510 Цикл — for (uint32 WordIdx = 0; WordIdx < NumWords; ++WordIdx)
1512   Записывает в Out.Words[WordIdx] значение A.Words[WordIdx] & B.Words[WordIdx]
1514 Возвращает Out
```

<a id="sym-1243289"></a>

## UE::GC::GetObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1523 · function

```
UObject * UE::GC::GetObject(FImmutableReference In)
```

AST · строки 1523–1523

```
1523 Возвращает In.Object
```

<a id="sym-1243290"></a>

## UE::GC::GetObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1524 · function

```
UObject * UE::GC::GetObject(FMutableReference In)
```

AST · строки 1524–1524

```
1524 Возвращает *In.Object
```

<a id="sym-1243291"></a>

## UE::GC::GetObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1525 · function

```
UObject * UE::GC::GetObject(FRemoteReference In)
```

AST · строки 1525–1525

```
1525 Возвращает *In.Object
```

<a id="sym-1243292"></a>

## UE::GC::PrefetchObjectPointer

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1526 · function

```
void UE::GC::PrefetchObjectPointer(FImmutableReference)
```

AST · строки 1526–1526

```
1526 Пустое тело функции.
```

<a id="sym-1243293"></a>

## UE::GC::PrefetchObjectPointer

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1527 · function

```
void UE::GC::PrefetchObjectPointer(FMutableReference In)
```

Передаёт управление FPlatformMisc::Prefetch с аргументами In.Object. Сам вызов записан как отдельная инструкция.

AST · строки 1527–1527

```
1527 Вызывает FPlatformMisc::Prefetch(In.Object)
```

<a id="sym-1243294"></a>

## UE::GC::PrefetchObjectPointer

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1528 · function

```
void UE::GC::PrefetchObjectPointer(FRemoteReference In)
```

Передаёт управление FPlatformMisc::Prefetch с аргументами In.Object. Сам вызов записан как отдельная инструкция.

AST · строки 1528–1528

```
1528 Вызывает FPlatformMisc::Prefetch(In.Object)
```

<a id="sym-1243295"></a>

## UE::GC::ToImmutableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1529 · function

```
FImmutableReference UE::GC::ToImmutableReference(FMutableReference In)
```

AST · строки 1529–1529

```
1529 Возвращает {*In.Object}
```

<a id="sym-1243296"></a>

## UE::GC::ToImmutableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1530 · function

```
FImmutableReference UE::GC::ToImmutableReference(FRemoteReference In)
```

AST · строки 1530–1530

```
1530 Возвращает { *In.Object }
```

<a id="sym-1243297"></a>

## UE::GC::ToResolvedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1531 · function

```
FImmutableReference UE::GC::ToResolvedReference(FImmutableReference In)
```

AST · строки 1531–1531

```
1531 Возвращает In
```

<a id="sym-1243298"></a>

## UE::GC::ToResolvedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1532 · function

```
FResolvedMutableReference UE::GC::ToResolvedReference(FMutableReference In)
```

AST · строки 1532–1532

```
1532 Возвращает { ToImmutableReference(In), In.Object }
```

<a id="sym-1243299"></a>

## UE::GC::ToResolvedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1533 · function

```
FResolvedRemoteReference UE::GC::ToResolvedReference(FRemoteReference In)
```

AST · строки 1533–1533

```
1533 Возвращает { ToImmutableReference(In), In.Object }
```

<a id="sym-1243300"></a>

## UE::GC::ToReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1534 · prototype

```
RefType UE::GC::ToReference(FMutableReference In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243301"></a>

## UE::GC::ToReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1535 · function

```
FImmutableReference UE::GC::ToReference(FMutableReference In)
```

Возвращает результат ToImmutableReference с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1535

```
1535 Возвращает ToImmutableReference(In)
```

<a id="sym-1243302"></a>

## UE::GC::ToReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1536 · function

```
FMutableReference UE::GC::ToReference(FMutableReference In)
```

AST · строки 1536–1536

```
1536 Возвращает In
```

<a id="sym-1243303"></a>

## UE::GC::MakeReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1537 · prototype

```
RefType UE::GC::MakeReference(UObject * & Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243304"></a>

## UE::GC::MakeReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1538 · function

```
FImmutableReference UE::GC::MakeReference(UObject * & Object)
```

AST · строки 1538–1538

```
1538 Возвращает {Object}
```

<a id="sym-1243305"></a>

## UE::GC::MakeReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1539 · function

```
FMutableReference UE::GC::MakeReference(UObject * & Object)
```

AST · строки 1539–1539

```
1539 Возвращает {&Object}
```

<a id="sym-1243306"></a>

## UE::GC::MakeReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1540 · function

```
FRemoteReference UE::GC::MakeReference(UObject * & Object)
```

AST · строки 1540–1540

```
1540 Возвращает { &Object }
```

<a id="sym-1243307"></a>

## UE::GC::Split

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1545 · function

```
TArrayView<UObject * > UE::GC::Split(TArrayView<UObject * > & Body,int32 Idx)
```

AST · строки 1545–1551

```
1547 Вызывает check(Idx <= Body.Num())
1548 Объявляет — TArrayView<UObject*> Head(Body.GetData(), Idx);
1549 Записывает в Body значение TArrayView<UObject*>(Body.GetData() + Idx, Body.Num() - Idx)
1550 Возвращает Head
```

<a id="sym-1243308"></a>

## UE::GC::Split

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1553 · function

```
FStridedReferenceView UE::GC::Split(FStridedReferenceView & Body,int32 Idx)
```

AST · строки 1553–1562

```
1555 Вызывает check(Idx <= Body.Num)
1556 Вызывает check(Body.Stride > 0)
1557 Объявляет — FStridedReferenceView Head = Body;
1558 Записывает в Head.Num значение Idx
1559 Обновляет Body.Data операцией += с Idx * Body.Stride
1560 Обновляет Body.Num операцией -= с Idx
1561 Возвращает Head
```

<a id="sym-1243309"></a>

## UE::GC::TReferenceBatcher::TReferenceBatcher

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1588 · function

```
UE::GC::TReferenceBatcher::TReferenceBatcher(FWorkerContext & InContext)
```

AST · строки 1588–1588

```
1588 Инициализирует — : Context(InContext)
1588 Пустое тело функции.
```

<a id="sym-1243310"></a>

## UE::GC::TReferenceBatcher::PushArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1590 · function

```
void UE::GC::TReferenceBatcher::PushArray(TArray<UObject * > & Array)
```

AST · строки 1590–1598

```
1592 Вызывает FPlatformMisc::Prefetch(&Array)
1593 Вызывает UnvalidatedArrays.Push({&Array})
1594 Если (UnvalidatedArrays.IsFull())
1596   Вызывает DrainArraysFull()
```

<a id="sym-1243311"></a>

## UE::GC::TReferenceBatcher::PushArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1600 · function

```
void UE::GC::TReferenceBatcher::PushArray(FStridedReferenceArray StridedArray)
```

AST · строки 1600–1608

```
1602 Вызывает FPlatformMisc::Prefetch(StridedArray.Array)
1603 Вызывает UnvalidatedStridedArrays.Push(StridedArray)
1604 Если (UnvalidatedStridedArrays.IsFull())
1606   Вызывает DrainStridedArraysFull()
```

<a id="sym-1243312"></a>

## UE::GC::TReferenceBatcher::PushReferenceView

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1611 · function

```
void UE::GC::TReferenceBatcher::PushReferenceView(ViewType View)
```

AST · строки 1611–1626

```
1613 Если (GetNum(View))
1616   Цикл — for (uint32 Slack = UnvalidatedReferences.Slack(); (uint32)GetNum(View) >= Slack; Slack = UnvalidatedBatchSize) //-V1021
1618     Вызывает QueueUnvalidated(Split(/* in-out */ View, Slack))
1619     Вызывает check(UnvalidatedReferences.IsFull())
1620     Вызывает DrainUnvalidatedFull()
1623   Вызывает QueueUnvalidated(View)
1624   Вызывает check(!UnvalidatedReferences.IsFull())
```

<a id="sym-1243313"></a>

## UE::GC::TReferenceBatcher::PushReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1628 · function

```
void UE::GC::TReferenceBatcher::PushReference(UnvalidatedReferenceType UnvalidatedReference)
```

AST · строки 1628–1635

```
1630 Вызывает UnvalidatedReferences.Push(UnvalidatedReference)
1631 Если (UnvalidatedReferences.IsFull())
1633   Вызывает DrainUnvalidatedFull()
```

<a id="sym-1243314"></a>

## UE::GC::TReferenceBatcher::FlushQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1637 · function

```
void UE::GC::TReferenceBatcher::FlushQueues()
```

AST · строки 1637–1644

```
1640 Вызывает DrainArrays(UnvalidatedArrays.Num)
1641 Вызывает DrainStridedArrays(UnvalidatedStridedArrays.Num)
1642 Вызывает DrainUnvalidated(UnvalidatedReferences.Num)
1643 Вызывает DrainValidated(ValidatedReferences.Num)
```

<a id="sym-1243315"></a>

## UE::GC::TReferenceBatcher::DrainArrays

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1649 · function

```
void UE::GC::TReferenceBatcher::DrainArrays(uint32 Num)
```

AST · строки 1649–1664

```
1651 Вызывает check(Num <= ArrayBatchSize)
1653 Перебор — for (FReferenceArray Entry : MakeArrayView(UnvalidatedArrays.Entries, Num))
1655   Вызывает FPlatformMisc::Prefetch(Entry.Array->GetData())
1658 Перебор — for (FReferenceArray Entry : MakeArrayView(UnvalidatedArrays.Entries, Num))
1660   Вызывает PushReferenceView(MakeArrayView(*Entry.Array))
1663 Записывает в UnvalidatedArrays.Num значение 0
```

<a id="sym-1243316"></a>

## UE::GC::TReferenceBatcher::DrainStridedArrays

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1667 · function

```
void UE::GC::TReferenceBatcher::DrainStridedArrays(uint32 Num)
```

AST · строки 1667–1688

```
1669 Вызывает check(Num <= ArrayBatchSize)
1671 Объявляет — FStridedReferenceView Views[ArrayBatchSize];
1672 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1674   Записывает в Views[Idx] значение ToView(UnvalidatedStridedArrays.Entries[Idx])
1677 Перебор — for (FStridedReferenceView View : MakeArrayView(Views, Num))
1679   Вызывает FPlatformMisc::Prefetch(View.Data)
1682 Перебор — for (FStridedReferenceView View : MakeArrayView(Views, Num))
1684   Вызывает PushReferenceView(View)
1687 Записывает в UnvalidatedStridedArrays.Num значение 0
```

<a id="sym-1243317"></a>

## UE::GC::TReferenceBatcher::QueueUnvalidated

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1692 · function

```
void UE::GC::TReferenceBatcher::QueueUnvalidated(ViewType View)
```

AST · строки 1692–1703

```
1694 Вызывает check((uint32)GetNum(View) <= UnvalidatedReferences.Slack())
1696 Объявляет — UnvalidatedReferenceType* UnvalidatedIt = UnvalidatedReferences.Entries + UnvalidatedReferences.Num;
1697 Перебор — for (UObject*& Object : View)
1699   Записывает в *UnvalidatedIt++ значение MakeReference<UnvalidatedReferenceType>(Object)
1702 Обновляет UnvalidatedReferences.Num операцией += с GetNum(View)
```

<a id="sym-1243318"></a>

## UE::GC::TReferenceBatcher::DrainUnvalidated

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1706 · function

```
void UE::GC::TReferenceBatcher::DrainUnvalidated(const uint32 Num)
```

AST · строки 1706–1741

```
1708 Вызывает check(Num <= UnvalidatedBatchSize)
1709 Вызывает Context.Stats.AddReferences(Num)
1711 Объявляет — FPermanentObjectPoolExtents Permanent(PermanentPool);
1712 Объявляет — FValidatedBitmask ValidsA, ValidsB;
1713 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1715   Объявляет — UObject* Object = GetObject(UnvalidatedReferences[Idx]);
1716   Объявляет — uint64 ObjectAddress = reinterpret_cast<uint64>(Object);
1717   Вызывает ValidsA.Set(Idx, !Permanent.Contains(Object))
1720 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1722   Объявляет — UObject* Object = GetObject(UnvalidatedReferences[Idx]);
1723   Вызывает ValidsB.Set(Idx, (!!Object) & IsObjectHandleResolved_ForGC(reinterpret_cast<FObjectHandle&>(Object)))
1726 Объявляет — FValidatedBitmask Validations = FValidatedBitmask::And(ValidsA, ValidsB);
1727 Объявляет — uint32 NumValid = Validations.CountBits();
1728 Объявляет — uint32 UnvalidatedIdx = 0;
1729 Цикл — for (uint32 Slack = ValidatedReferences.Slack(); NumValid >= Slack; Slack = ValidatedBatchSize) //-V1021
1731   Вызывает QueueValidReferences(Slack, Validations, /* in-out */ UnvalidatedIdx)
1732   Вызывает check(ValidatedReferences.IsFull())
1733   Вызывает DrainValidatedFull()
1734   Обновляет NumValid операцией -= с Slack
1737 Вызывает QueueValidReferences(NumValid, Validations, UnvalidatedIdx)
1738 Вызывает check(!ValidatedReferences.IsFull())
1740 Записывает в UnvalidatedReferences.Num значение 0
```

<a id="sym-1243319"></a>

## UE::GC::TReferenceBatcher::QueueValidReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1743 · function

```
void UE::GC::TReferenceBatcher::QueueValidReferences(uint32 NumToAppend,FValidatedBitmask Validations,uint32 & InOutIdx)
```

AST · строки 1743–1756

```
1745 Вызывает checkSlow(NumToAppend <= Validations.CountBits())
1746 Вызывает checkSlow(ValidatedReferences.Num + NumToAppend <= ValidatedReferences.Max())
1747 Объявляет — uint32 NewQueueNum = ValidatedReferences.Num + NumToAppend;
1748 Цикл — for (uint32 QueueIdx = ValidatedReferences.Num; QueueIdx < NewQueueNum; ++InOutIdx)
1750   Объявляет — bool bIsValid = !!Validations.Get(InOutIdx);
1751   Записывает в ValidatedReferences[QueueIdx] значение ToResolvedReference(UnvalidatedReferences[InOutIdx])
1752   Обновляет QueueIdx операцией += с bIsValid
1755 Обновляет ValidatedReferences.Num операцией += с NumToAppend
```

<a id="sym-1243320"></a>

## UE::GC::TReferenceBatcher::DrainValidated

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1759 · function

```
void UE::GC::TReferenceBatcher::DrainValidated(const uint32 Num)
```

AST · строки 1759–1837

```
1761 Объявляет — using namespace UE::GC::Private;
1763 Вызывает check(Num <= ValidatedBatchSize)
1769 Объявляет — static constexpr uint32 InternalIndexPrefetchOffset = 0;
1770 Объявляет — static constexpr uint32 PrefetchAhead = ValidatedPrefetchAhead;
1771 Объявляет — static constexpr ::size_t OffsetOfFlags = FGCFlags::OffsetOfFlags_ForGC();
1773 Объявляет — uint32 ObjectIndices[ValidatedBatchSize];
1774 Если (Num > PrefetchAhead)
1776   Цикл — for (uint32 Idx = 0; Idx < PrefetchAhead; ++Idx)
1778     Вызывает FPlatformMisc::Prefetch(ValidatedReferences[Idx].Object, InternalIndexPrefetchOffset)
1780   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1782     Записывает в ObjectIndices[Idx] значение GUObjectArray.ObjectToIndex(ValidatedReferences[Idx].Object)
1783     Вызывает FPlatformMisc::Prefetch(ValidatedReferences[Idx + PrefetchAhead].Object, InternalIndexPrefetchOffset)
1786 Иначе
1788   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1790     Вызывает FPlatformMisc::Prefetch(ValidatedReferences[Idx].Object, InternalIndexPrefetchOffset)
1792   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1794     Записывает в ObjectIndices[Idx] значение GUObjectArray.ObjectToIndex(ValidatedReferences[Idx].Object)
1798 Объявляет — FChunkedFixedUObjectArray& ObjectArray = GUObjectArray.GetObjectItemArrayUnsafe();
1799 Объявляет — FReferenceMetadata Metadatas[ValidatedBatchSize + PrefetchAhead];
1800 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1802   Записывает в Metadatas[Idx].ObjectItem значение ObjectArray.GetObjectPtr(ObjectIndices[Idx])
1805 Если (Num > PrefetchAhead)
1807   Вызывает FMemory::Memzero(Metadatas + Num, PrefetchAhead * sizeof(FReferenceMetadata))
1809   Цикл — for (uint32 Idx = 0; Idx < PrefetchAhead; ++Idx)
1811     Вызывает FPlatformMisc::Prefetch(Metadatas[Idx].ObjectItem, OffsetOfFlags)
1813   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1815     Записывает в Metadatas[Idx].Flags значение Metadatas[Idx].ObjectItem->GetFlags()
1816     Вызывает FPlatformMisc::Prefetch(Metadatas[Idx + PrefetchAhead].ObjectItem, OffsetOfFlags)
1819 Иначе
1821   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1823     Вызывает FPlatformMisc::Prefetch(Metadatas[Idx].ObjectItem, OffsetOfFlags)
1825   Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1827     Записывает в Metadatas[Idx].Flags значение Metadatas[Idx].ObjectItem->GetFlags()
1831 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
1833   Вызывает ProcessorType::HandleBatchedReference(Context, ValidatedReferences[Idx], Metadatas[Idx])
1836 Записывает в ValidatedReferences.Num значение 0
```

<a id="sym-1243321"></a>

## UE::GC::TReferenceBatcher::DrainArraysFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1841 · function

```
FORCENOINLINE void UE::GC::TReferenceBatcher::DrainArraysFull()
```

AST · строки 1841–1841

```
1841 Вызывает DrainArrays(UnvalidatedArrays.Max())
```

<a id="sym-1243322"></a>

## UE::GC::TReferenceBatcher::DrainStridedArraysFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1842 · function

```
FORCENOINLINE void UE::GC::TReferenceBatcher::DrainStridedArraysFull()
```

AST · строки 1842–1842

```
1842 Вызывает DrainStridedArrays(UnvalidatedStridedArrays.Max())
```

<a id="sym-1243323"></a>

## UE::GC::TReferenceBatcher::DrainUnvalidatedFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1843 · function

```
FORCENOINLINE void UE::GC::TReferenceBatcher::DrainUnvalidatedFull()
```

AST · строки 1843–1843

```
1843 Вызывает DrainUnvalidated(UnvalidatedReferences.Max())
```

<a id="sym-1243324"></a>

## UE::GC::TReferenceBatcher::DrainValidatedFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1844 · function

```
FORCENOINLINE void UE::GC::TReferenceBatcher::DrainValidatedFull()
```

AST · строки 1844–1844

```
1844 Вызывает DrainValidated(ValidatedReferences.Max())
```

<a id="sym-1243325"></a>

## UE::GC::FDummyReferenceBatcher::FDummyReferenceBatcher

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1857 · function

```
UE::GC::FDummyReferenceBatcher::FDummyReferenceBatcher(FWorkerContext & InContext)
```

AST · строки 1857–1859

```
1858 Пустое тело функции.
```

<a id="sym-1243326"></a>

## UE::GC::FDummyReferenceBatcher::PushArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1861 · prototype

```
void UE::GC::FDummyReferenceBatcher::PushArray(ArrayType & Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243327"></a>

## UE::GC::FDummyReferenceBatcher::PushReferenceView

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1863 · prototype

```
void UE::GC::FDummyReferenceBatcher::PushReferenceView(ViewType View)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243328"></a>

## UE::GC::FDummyReferenceBatcher::PushReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1865 · prototype

```
void UE::GC::FDummyReferenceBatcher::PushReference(UnvalidatedReferenceType UnvalidatedReference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243329"></a>

## UE::GC::FDummyReferenceBatcher::FlushQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1866 · function

```
void UE::GC::FDummyReferenceBatcher::FlushQueues()
```

AST · строки 1866–1868

```
1867 Пустое тело функции.
```

<a id="sym-1243330"></a>

## UE::GC::FStructArrayBlock::GetPadEnd

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1882 · function

```
FStructArray * UE::GC::FStructArrayBlock::GetPadEnd()
```

AST · строки 1882–1882

```
1882 Возвращает Data + Capacity
```

<a id="sym-1243331"></a>

## UE::GC::FStructBlockifier::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1888 · prototype

```
UE::GC::FStructBlockifier::UE_NONCOPYABLE(FStructBlockifier)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243332"></a>

## UE::GC::FStructBlockifier::FStructBlockifier

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1890 · function

```
UE::GC::FStructBlockifier::FStructBlockifier(FWorkerContext & Context)
```

AST · строки 1890–1903

```
1891 Инициализирует — : WorkerIndex(Context.GetWorkerIndex())
1893 Если (Context.IncrementalStructs.ContainsBatchData())
1895   Записывает в Wip значение Context.IncrementalStructs.Wip
1896   Записывает в WipIt значение Context.IncrementalStructs.WipIt
1897   Записывает в Context.IncrementalStructs значение {}
1899 Иначе
1901   Вызывает AllocateWipBlock(nullptr)
```

<a id="sym-1243333"></a>

## UE::GC::FStructBlockifier::~FStructBlockifier

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1905 · function

```
UE::GC::FStructBlockifier::~FStructBlockifier()
```

AST · строки 1905–1912

```
1907 Если (Wip)
1909   Вызывает check(!CanPop())
1910   Вызывает FreeBlock(Wip)
```

<a id="sym-1243334"></a>

## UE::GC::FStructBlockifier::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1914 · function

```
void UE::GC::FStructBlockifier::Push(FStructArray AoS)
```

AST · строки 1914–1921

```
1916 Записывает в *WipIt значение AoS
1917 Если (++WipIt == Wip->Data+ FStructArrayBlock::Capacity)
1919   Вызывает AllocateWipBlock(Wip)
```

<a id="sym-1243335"></a>

## UE::GC::FStructBlockifier::PushUninitialized

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1923 · function

```
FStructArray * UE::GC::FStructBlockifier::PushUninitialized(int32 Num)
```

AST · строки 1923–1935

```
1925 Вызывает check(Num > 0 && Num <= GetSlack())
1927 Объявляет — FStructArray* Out = WipIt;
1929 Обновляет WipIt операцией += с Num
1930 Если (WipIt == Wip->Data + FStructArrayBlock::Capacity)
1932   Вызывает AllocateWipBlock(Wip)
1934 Возвращает Out
```

<a id="sym-1243336"></a>

## UE::GC::FStructBlockifier::GetSlack

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1937 · function

```
int32 UE::GC::FStructBlockifier::GetSlack() const
```

AST · строки 1937–1940

```
1939 Возвращает IntCastChecked<int32>(Wip->Data + FStructArrayBlock::Capacity - WipIt)
```

<a id="sym-1243337"></a>

## UE::GC::FStructBlockifier::CanPop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1942 · function

```
bool UE::GC::FStructBlockifier::CanPop() const
```

AST · строки 1942–1945

```
1944 Возвращает (PartialNum() > 0) | !!(Wip->NextFull)
```

<a id="sym-1243338"></a>

## UE::GC::FStructBlockifier::PopBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1947 · function

```
FStructArrayBlock * UE::GC::FStructBlockifier::PopBlock(int32 & OutNum)
```

AST · строки 1947–1965

```
1949 Если (FStructArrayBlock* Full = Wip->NextFull)
1951   Вызывает FPlatformMisc::Prefetch(Full->NextFull)
1952   Вызывает FPlatformMisc::Prefetch(Full->Data)
1953   Вызывает PadBlock(Full, FStructArrayBlock::Capacity)
1954   Записывает в Wip->NextFull значение Full->NextFull
1955   Записывает в OutNum значение FStructArrayBlock::Capacity
1956   Возвращает Full
1959 Записывает в OutNum значение PartialNum()
1960 Вызывает check(OutNum > 0)
1961 Вызывает PadBlock(Wip, OutNum)
1962 Объявляет — FStructArrayBlock* Out = Wip;
1963 Вызывает AllocateWipBlock(nullptr)
1964 Возвращает Out
```

<a id="sym-1243339"></a>

## UE::GC::FStructBlockifier::FreeBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1967 · function

```
void UE::GC::FStructBlockifier::FreeBlock(FStructArrayBlock * Block)
```

Передаёт управление GScratchPages.ReturnWorkerPage с аргументами WorkerIndex, Block. Сам вызов записан как отдельная инструкция.

AST · строки 1967–1970

```
1969 Вызывает GScratchPages.ReturnWorkerPage(WorkerIndex, Block)
```

<a id="sym-1243340"></a>

## UE::GC::FStructBlockifier::Suspend

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1972 · function

```
FSuspendedStructBatch UE::GC::FStructBlockifier::Suspend()
```

AST · строки 1972–1978

```
1974 Объявляет — FSuspendedStructBatch SuspendData = { Wip, WipIt };
1975 Записывает в Wip значение nullptr
1976 Записывает в WipIt значение nullptr
1977 Возвращает SuspendData
```

<a id="sym-1243341"></a>

## UE::GC::FStructBlockifier::PartialNum

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1985 · function

```
int32 UE::GC::FStructBlockifier::PartialNum() const
```

AST · строки 1985–1989

```
1987 Вызывает check(WipIt >= Wip->Data && WipIt < Wip->Data + FStructArrayBlock::Capacity)
1988 Возвращает static_cast<int32>(WipIt - Wip->Data)
```

<a id="sym-1243342"></a>

## UE::GC::FStructBlockifier::PadBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1991 · function

```
void UE::GC::FStructBlockifier::PadBlock(FStructArrayBlock * Block,int32 PadIdx)
```

AST · строки 1991–1995

```
1993 Вызывает check(PadIdx <= FStructArrayBlock::Capacity)
1994 Вызывает FMemory::Memzero(Block->Data + PadIdx, sizeof(FStructArray) * FStructArrayBlock::Lookahead)
```

<a id="sym-1243343"></a>

## UE::GC::FStructBlockifier::AllocateWipBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 1997 · function

```
void UE::GC::FStructBlockifier::AllocateWipBlock(FStructArrayBlock * NextFull)
```

AST · строки 1997–2006

```
1999 Вызывает MALLOCLEAK_IGNORE_SCOPE()
2000 Операция — static_assert(sizeof(FStructArrayBlock) <= FPageAllocator::PageSize, "Block must fit in page");
2002 Записывает в Wip значение reinterpret_cast<FStructArrayBlock*>(GScratchPages.AllocatePage(WorkerIndex))
2004 Записывает в Wip->NextFull значение NextFull
2005 Записывает в WipIt значение Wip->Data
```

<a id="sym-1243344"></a>

## UE::GC::CheckValid

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2024 · function

```
void UE::GC::CheckValid(FSchemaView Schema)
```

AST · строки 2024–2029

```
2026 Вызывает check(!Schema.IsEmpty())
2027 Вызывает check(Schema.GetHeader().RefCount.load(std::memory_order_relaxed) > 0)
2028 Вызывает check(Schema.GetHeader().StructStride % 8 == 0)
```

<a id="sym-1243345"></a>

## UE::GC::CopyAndLoadStride

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2031 · function

```
FStructArray UE::GC::CopyAndLoadStride(FStructArrayWithoutStride In)
```

AST · строки 2031–2035

```
2033 Вызывает CheckValid(In.Schema)
2034 Возвращает {In.Schema, In.Data, In.Num, In.Schema.GetStructStride() }
```

<a id="sym-1243346"></a>

## UE::GC::FStructBatcher::FStructBatcher

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2045 · function

```
UE::GC::FStructBatcher::FStructBatcher(FWorkerContext & Context)
```

AST · строки 2045–2045

```
2045 Инициализирует — : ValidatedStructArrays(Context)
2045 Пустое тело функции.
```

<a id="sym-1243347"></a>

## UE::GC::FStructBatcher::PushSparseStructArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2047 · function

```
void UE::GC::FStructBatcher::PushSparseStructArray(FSchemaView Schema,FScriptSet & Array)
```

AST · строки 2047–2056

```
2049 Вызывает CheckValid(Schema)
2051 Вызывает UnvalidatedSparseStructArrays.Push({ Schema, &Array, Array.Num(), Schema.GetStructStride() })
2052 Если (UnvalidatedSparseStructArrays.IsFull())
2054   Вызывает DrainSparseStructArraysFull()
```

<a id="sym-1243348"></a>

## UE::GC::FStructBatcher::PushStructArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2058 · function

```
void UE::GC::FStructBatcher::PushStructArray(FSchemaView Schema,uint8 * Data,int32 Num)
```

AST · строки 2058–2067

```
2060 Вызывает CheckValid(Schema)
2062 Вызывает UnvalidatedStructArrays.Push({Schema, Data, Num})
2063 Если (UnvalidatedStructArrays.IsFull())
2065   Вызывает DrainStructArraysFull()
```

<a id="sym-1243349"></a>

## UE::GC::FStructBatcher::FlushBoundedQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2069 · function

```
void UE::GC::FStructBatcher::FlushBoundedQueues()
```

AST · строки 2069–2073

```
2071 Вызывает DrainSparseStructArrays(UnvalidatedSparseStructArrays.Num)
2072 Вызывает DrainStructArrays(UnvalidatedStructArrays.Num)
```

<a id="sym-1243350"></a>

## UE::GC::FStructBatcher::GetUnboundedQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2075 · function

```
FStructBlockifier & UE::GC::FStructBatcher::GetUnboundedQueue()
```

Границы Ctags · строки 2075–2075

```
2075 Возвращает ValidatedStructArrays
```

<a id="sym-1243351"></a>

## UE::GC::FStructBatcher::Suspend

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2077 · function

```
FSuspendedStructBatch UE::GC::FStructBatcher::Suspend()
```

AST · строки 2077–2081

```
2079 Вызывает FlushBoundedQueues()
2080 Возвращает ValidatedStructArrays.Suspend()
```

<a id="sym-1243352"></a>

## UE::GC::FStructBatcher::DrainSparseStructArrays

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2084 · function

```
void UE::GC::FStructBatcher::DrainSparseStructArrays(uint32 Num)
```

AST · строки 2084–2139

```
2086 Вызывает check(Num <= ArrayBatchSize)
2088 Если (Num == 0)
2090   Завершает вызов без значения
2094 Перебор — for (FSparseStructArray Entry : MakeArrayView(UnvalidatedSparseStructArrays.Entries, Num))
2096   Если (Entry.Num)
2098     Объявляет — FScriptSet& Array = *Entry.Array;
2099     Объявляет — FStructArray Slice = { Entry.Schema, Private::GetSetData(Array), Entry.Num, Entry.Stride };
2100     Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
2101       Вызывает ValidatedStructArrays.Push(Slice)
2102       Ветка препроцессора — #else
2103         Если (Array.IsCompact())
2105           Вызывает ValidatedStructArrays.Push(Slice)
2107         Иначе
2109           Записывает в Slice.Num значение 0
2110           Цикл — for (uint32 Idx = 0, NumIndices = Array.GetMaxIndex(); Idx < NumIndices; ++Idx)
2112             Если (Array.IsValidIndex(Idx))
2114               Операция — ++Slice.Num
2116             Иначе
2118               Если (Slice.Num > 0)
2120                 Вызывает ValidatedStructArrays.Push(Slice)
2121                 Обновляет Slice.Data операцией += с Slice.Stride * Slice.Num
2122                 Записывает в Slice.Num значение 0
2125               Обновляет Slice.Data операцией += с Slice.Stride
2129           Если (Slice.Num > 0)
2131             Вызывает ValidatedStructArrays.Push(Slice)
2138 Записывает в UnvalidatedSparseStructArrays.Num значение 0
```

<a id="sym-1243353"></a>

## UE::GC::FStructBatcher::DrainStructArrays

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2141 · function

```
void UE::GC::FStructBatcher::DrainStructArrays(uint32 Num)
```

AST · строки 2141–2171

```
2143 Вызывает check(Num <= UnvalidatedStructArrays.Max())
2145 Если (Num == 0)
2147   Завершает вызов без значения
2150 Объявляет — uint32 ValidIndices[decltype(UnvalidatedStructArrays)::Max()];
2151 Объявляет — uint32* ValidIt = ValidIndices;
2152 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
2154   Объявляет — bool bIsValid = UnvalidatedStructArrays.Entries[Idx].Num > 0;
2155   Записывает в *ValidIt значение Idx
2156   Обновляет ValidIt операцией += с bIsValid
2159 Цикл — for (uint32* IdxIt = ValidIndices, *IdxEnd = ValidIt; IdxIt != IdxEnd; )
2161   Объявляет — uint32* NextIdxEnd = FMath::Min(IdxIt + ValidatedStructArrays.GetSlack(), IdxEnd);
2162   Объявляет — FStructArray* OutIt = ValidatedStructArrays.PushUninitialized(static_cast<int32>(NextIdxEnd - IdxIt));
2163   Тело цикла — do
2165     Записывает в *OutIt++ значение CopyAndLoadStride(UnvalidatedStructArrays.Entries[*IdxIt++])
2163   Условие продолжения — (IdxIt != NextIdxEnd)
2170 Записывает в UnvalidatedStructArrays.Num значение 0
```

<a id="sym-1243354"></a>

## UE::GC::FStructBatcher::DrainStructArraysFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2175 · function

```
FORCENOINLINE void UE::GC::FStructBatcher::DrainStructArraysFull()
```

AST · строки 2175–2175

```
2175 Вызывает DrainStructArrays(UnvalidatedStructArrays.Max())
```

<a id="sym-1243355"></a>

## UE::GC::FStructBatcher::DrainSparseStructArraysFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2176 · function

```
FORCENOINLINE void UE::GC::FStructBatcher::DrainSparseStructArraysFull()
```

AST · строки 2176–2176

```
2176 Вызывает DrainSparseStructArrays(UnvalidatedSparseStructArrays.Max())
```

<a id="sym-1243356"></a>

## UE::GC::PadObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2181 · function

```
void UE::GC::PadObjects(UObject * LastObject,TArrayView<UObject * > Padding)
```

AST · строки 2181–2189

```
2183 Вызывает check(LastObject->IsValidLowLevel())
2185 Перебор — for (UObject*& ObjectPastEnd : Padding)
2187   Записывает в ObjectPastEnd значение LastObject
```

<a id="sym-1243357"></a>

## UE::GC::PadObjectArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2191 · function

```
void UE::GC::PadObjectArray(TArray<UObject * > & Objects)
```

AST · строки 2191–2198

```
2193 Если (int32 Num = Objects.Num())
2195   Вызывает Objects.Reserve(Num + ObjectLookahead)
2196   Вызывает PadObjects(Objects.Last(), MakeArrayView(Objects.GetData() + Num, ObjectLookahead))
```

<a id="sym-1243358"></a>

## UE::GC::PadBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2200 · function

```
void UE::GC::PadBlock(FWorkBlock & Block)
```

AST · строки 2200–2203

```
2202 Вызывает PadObjects(Block.GetObjects().Last(), Block.GetPadding())
```

<a id="sym-1243359"></a>

## UE::GC::FWorkerIndexAllocator::AllocateChecked

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2212 · function

```
int32 UE::GC::FWorkerIndexAllocator::AllocateChecked()
```

AST · строки 2212–2226

```
2214 Цикл с условием — while (true)
2216   Объявляет — uint64 UsedNow = Used.load(std::memory_order_relaxed);
2217   Объявляет — uint64 FreeIndex = FPlatformMath::CountTrailingZeros64(~UsedNow);
2218   Вызывает checkf(FreeIndex < FPageAllocator::NumWorkerCaches, TEXT("Exceeded max active GC worker contexts"))
2220   Объявляет — uint64 Mask = uint64(1) << FreeIndex;
2221   Если ((Used.fetch_or(Mask) & Mask) == 0)
2223     Возвращает static_cast<int32>(FreeIndex)
```

<a id="sym-1243360"></a>

## UE::GC::FWorkerIndexAllocator::FreeChecked

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2228 · function

```
void UE::GC::FWorkerIndexAllocator::FreeChecked(int32 Index)
```

AST · строки 2228–2234

```
2230 Вызывает check(Index >= 0 && Index < FPageAllocator::NumWorkerCaches)
2231 Объявляет — uint64 Mask = uint64(1) << Index;
2232 Объявляет — uint64 Old = Used.fetch_and(~Mask);
2233 Вызывает checkf(Old & Mask, TEXT("Index already freed"))
```

<a id="sym-1243361"></a>

## UE::GC::FWorkerContext::FWorkerContext

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2238 · function

```
UE::GC::FWorkerContext::FWorkerContext()
```

AST · строки 2238–2242

```
2240 Вызывает AllocateWorkerIndex()
2241 Вызывает ObjectsToSerialize.Init()
```

<a id="sym-1243362"></a>

## UE::GC::FWorkerContext::~FWorkerContext

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2244 · function

```
UE::GC::FWorkerContext::~FWorkerContext()
```

Передаёт управление FreeWorkerIndex без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2244–2247

```
2246 Вызывает FreeWorkerIndex()
```

<a id="sym-1243363"></a>

## UE::GC::FWorkerContext::AllocateWorkerIndex

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2249 · function

```
void UE::GC::FWorkerContext::AllocateWorkerIndex()
```

AST · строки 2249–2253

```
2251 Вызывает check(GetWorkerIndex() == INDEX_NONE)
2252 Вызывает ObjectsToSerialize.SetWorkerIndex(GWorkerIndices.AllocateChecked())
```

<a id="sym-1243364"></a>

## UE::GC::FWorkerContext::FreeWorkerIndex

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2255 · function

```
void UE::GC::FWorkerContext::FreeWorkerIndex()
```

AST · строки 2255–2262

```
2257 Если (GetWorkerIndex() != INDEX_NONE)
2259   Вызывает GWorkerIndices.FreeChecked(GetWorkerIndex())
2260   Вызывает ObjectsToSerialize.SetWorkerIndex(INDEX_NONE)
```

<a id="sym-1243365"></a>

## UE::GC::FBoundedWorkstealingQueue::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2276 · function

```
bool UE::GC::FBoundedWorkstealingQueue::Push(FWorkBlock * Block)
```

AST · строки 2276–2294

```
2278 Объявляет — uint64 Item = reinterpret_cast<uint64>(Block);
2279 Вызывает checkSlow(Item != FreeSlot)
2280 Вызывает checkSlow(Item != TakenSlot)
2282 Объявляет — uint32 Idx = (Head + 1) % Capacity;
2283 Объявляет — uint64 Slot = Slots[Idx].load(std::memory_order_acquire);
2285 Если (Slot == FreeSlot)
2287   Вызывает Slots[Idx].store(Item, std::memory_order_release)
2288   Операция — Head++
2289   Вызывает checkSlow(Head % Capacity == Idx)
2290   Возвращает true
2293 Возвращает false
```

<a id="sym-1243366"></a>

## UE::GC::FBoundedWorkstealingQueue::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2297 · function

```
FWorkBlock * UE::GC::FBoundedWorkstealingQueue::Pop()
```

AST · строки 2297–2310

```
2299 Объявляет — uint32 Idx = Head % Capacity;
2300 Объявляет — uint64 Slot = Slots[Idx].load(std::memory_order_acquire);
2302 Если (Slot > TakenSlot && Slots[Idx].compare_exchange_strong(Slot, FreeSlot, std::memory_order_acq_rel))
2304   Операция — Head--
2305   Вызывает checkSlow((Head + 1) % Capacity == Idx)
2306   Возвращает reinterpret_cast<FWorkBlock*>(Slot)
2309 Возвращает nullptr
```

<a id="sym-1243367"></a>

## UE::GC::FBoundedWorkstealingQueue::Steal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2313 · function

```
FWorkBlock * UE::GC::FBoundedWorkstealingQueue::Steal()
```

AST · строки 2313–2337

```
2315 Цикл с условием — while (true)
2317   Объявляет — uint32 IdxVer = Tail.load(std::memory_order_acquire);
2318   Объявляет — uint32 Idx = IdxVer % Capacity;
2319   Объявляет — uint64 Slot = Slots[Idx].load(std::memory_order_acquire);
2321   Если (Slot == FreeSlot)
2323     Возвращает nullptr
2325   Иначе
2325     Если (Slot != TakenSlot && Slots[Idx].compare_exchange_weak(Slot, TakenSlot, std::memory_order_acq_rel))
2327       Если (IdxVer == Tail.load(std::memory_order_acquire))
2329         Объявляет — uint32 Prev = Tail.fetch_add(1, std::memory_order_release);
2330         Вызывает checkSlow(Prev % Capacity == Idx)
2331         Вызывает Slots[Idx].store(FreeSlot, std::memory_order_release)
2332         Возвращает reinterpret_cast<FWorkBlock*>(Slot)
2334       Вызывает Slots[Idx].store(Slot, std::memory_order_release)
```

<a id="sym-1243368"></a>

## UE::GC::FBoundedWorkstealingQueue::CheckEmpty

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2340 · function

```
void UE::GC::FBoundedWorkstealingQueue::CheckEmpty()
```

AST · строки 2340–2346

```
2342 Перебор — for (const AlignedAtomicUint64& Slot : Slots)
2344   Вызывает check(Slot.load() == FreeSlot)
```

<a id="sym-1243369"></a>

## UE::GC::FWorkstealingQueue::Push

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2360 · function

```
void UE::GC::FWorkstealingQueue::Push(FWorkBlock * Block)
```

AST · строки 2360–2366

```
2362 Если (!SharedBlocks.Push(Block))
2364   Вызывает LocalBlocks.Push(Block)
```

<a id="sym-1243370"></a>

## UE::GC::FWorkstealingQueue::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2368 · function

```
FWorkBlock * UE::GC::FWorkstealingQueue::Pop()
```

AST · строки 2368–2385

```
2370 Объявляет — int32 LocalNum = LocalBlocks.Num();
2371 Если (LocalNum == 0)
2373   Возвращает SharedBlocks.Pop()
2377 Объявляет — FWorkBlock* Out = LocalBlocks[--LocalNum];
2378 Цикл с условием — while (LocalNum > 0 && SharedBlocks.Push(LocalBlocks[LocalNum - 1]))
2380   Операция — --LocalNum
2382 Вызывает LocalBlocks.SetNum(LocalNum, EAllowShrinking::No)
2384 Возвращает Out
```

<a id="sym-1243371"></a>

## UE::GC::FWorkstealingQueue::Steal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2387 · function

```
FWorkBlock * UE::GC::FWorkstealingQueue::Steal()
```

Возвращает результат SharedBlocks.Steal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2387–2390

```
2389 Возвращает SharedBlocks.Steal()
```

<a id="sym-1243372"></a>

## UE::GC::FWorkstealingQueue::CheckEmpty

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2392 · function

```
void UE::GC::FWorkstealingQueue::CheckEmpty()
```

AST · строки 2392–2396

```
2394 Вызывает SharedBlocks.CheckEmpty()
2395 Вызывает check(LocalBlocks.IsEmpty())
```

<a id="sym-1243373"></a>

## UE::GC::FWorkstealingManager::Steal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2407 · function

```
FWorkBlock * UE::GC::FWorkstealingManager::Steal(FWorkstealingQueue * Workless)
```

AST · строки 2407–2414

```
2409 Объявляет — PTRINT WorkerPtrDiff = Workless - Queues;
2410 Вызывает checkf(WorkerPtrDiff >= 0 && WorkerPtrDiff < MaxWorkers, TEXT("FWorkstealingQueue not owned by manager"))
2411 Объявляет — int32 WorklessIdx = static_cast<int32>(WorkerPtrDiff);
2413 Возвращает TrySteal(WorklessIdx)
```

<a id="sym-1243374"></a>

## UE::GC::FWorkstealingManager::TrySteal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2416 · function

```
FWorkBlock * UE::GC::FWorkstealingManager::TrySteal(int32 WorklessIdx)
```

AST · строки 2416–2435

```
2418 Цикл — for (int32 Idx = WorklessIdx + 1; Idx < MaxWorkers; ++Idx)
2420   Если (FWorkBlock* Stolen = Queues[Idx].Steal())
2422     Возвращает Stolen
2426 Цикл — for (int32 Idx = 0; Idx < WorklessIdx; ++Idx)
2428   Если (FWorkBlock* Stolen = Queues[Idx].Steal())
2430     Возвращает Stolen
2434 Возвращает nullptr
```

<a id="sym-1243375"></a>

## UE::GC::FWorkBlockifier::AllocateWipBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2442 · function

```
void UE::GC::FWorkBlockifier::AllocateWipBlock()
```

AST · строки 2442–2450

```
2444 Операция — static_assert(sizeof(FWorkBlock) <= FPageAllocator::PageSize, "Block must fit in page");
2445 Операция — static_assert(sizeof(FWorkBlock) >= FPageAllocator::PageSize, "Implement thread local blocks-in-page allocator");
2447 Записывает в Wip значение new (GScratchPages.AllocatePage(WorkerIndex)) FWorkBlock
2448 Записывает в Wip->Previous значение nullptr
2449 Записывает в WipIt значение Wip->Objects
```

<a id="sym-1243376"></a>

## UE::GC::FWorkBlockifier::FreeOwningBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2452 · function

```
void UE::GC::FWorkBlockifier::FreeOwningBlock(UObject * const * BlockObjects)
```

AST · строки 2452–2462

```
2454 Если (BlockObjects)
2456   Объявляет — FWorkBlock* Block = reinterpret_cast<FWorkBlock*>(UPTRINT(BlockObjects) - offsetof(FWorkBlock, Objects));
2457   Вызывает check(UPTRINT(Block) % FPageAllocator::PageSize == 0)
2459   Вызывает Block->~FWorkBlock()
2460   Вызывает GScratchPages.ReturnWorkerPage(WorkerIndex, Block)
```

<a id="sym-1243377"></a>

## UE::GC::FWorkBlockifier::~FWorkBlockifier

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2464 · function

```
UE::GC::FWorkBlockifier::~FWorkBlockifier()
```

AST · строки 2464–2469

```
2466 Вызывает check(IsUnused())
2467 Вызывает Wip->~FWorkBlock()
2468 Вызывает GScratchPages.FreePage(Wip)
```

<a id="sym-1243378"></a>

## UE::GC::FWorkBlockifier::ResetAsyncQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2471 · function

```
void UE::GC::FWorkBlockifier::ResetAsyncQueue()
```

AST · строки 2471–2475

```
2473 Вызывает checkf(PartialNum() == 0, TEXT("Queue not empty"))
2474 Записывает в SyncQueue значение nullptr
```

<a id="sym-1243379"></a>

## UE::GC::FWorkBlockifier::PushFullBlockSync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2477 · function

```
void UE::GC::FWorkBlockifier::PushFullBlockSync()
```

AST · строки 2477–2483

```
2479 Вызывает PadBlock(*Wip)
2480 Записывает в Wip->Previous значение SyncQueue
2481 Записывает в SyncQueue значение Wip
2482 Вызывает AllocateWipBlock()
```

<a id="sym-1243380"></a>

## UE::GC::FWorkBlockifier::PushFullBlockAsync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2484 · function

```
void UE::GC::FWorkBlockifier::PushFullBlockAsync()
```

AST · строки 2484–2489

```
2486 Вызывает PadBlock(*Wip)
2487 Вызывает AsyncQueue->Push(Wip)
2488 Вызывает AllocateWipBlock()
```

<a id="sym-1243381"></a>

## UE::GC::FWorkBlockifier::PopFullBlockSync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2491 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::PopFullBlockSync()
```

AST · строки 2491–2496

```
2493 Объявляет — FWorkBlock* Out = SyncQueue;
2494 Записывает в SyncQueue значение Out ? Out->Previous : nullptr
2495 Возвращает Out
```

<a id="sym-1243382"></a>

## UE::GC::FWorkBlockifier::PopFullBlockAsync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2498 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::PopFullBlockAsync()
```

Возвращает результат AsyncQueue->Pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2498–2501

```
2500 Возвращает AsyncQueue->Pop()
```

<a id="sym-1243383"></a>

## UE::GC::FWorkBlockifier::PopWipBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2503 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::PopWipBlock()
```

AST · строки 2503–2509

```
2505 Вызывает PadObjects(WipIt[-1], MakeArrayView(WipIt, ObjectLookahead))
2506 Объявляет — FWorkBlock* Out = Wip;
2507 Вызывает AllocateWipBlock()
2508 Возвращает Out
```

<a id="sym-1243384"></a>

## UE::GC::FWorkBlockifier::StealAsyncBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2511 · function

```
FWorkBlock * UE::GC::FWorkBlockifier::StealAsyncBlock() const
```

Возвращает результат GWorkstealingManager.Steal с аргументами AsyncQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2511–2514

```
2513 Возвращает GWorkstealingManager.Steal(AsyncQueue)
```

<a id="sym-1243385"></a>

## UE::GC::FAROQueue::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2542 · prototype

```
UE::GC::FAROQueue::UE_NONCOPYABLE(FAROQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243386"></a>

## UE::GC::FAROQueue::FAROQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2543 · prototype

```
UE::GC::FAROQueue::FAROQueue(int32 WorkerIdx)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243396)

<a id="sym-1243387"></a>

## UE::GC::FAROQueue::~FAROQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2544 · prototype

```
UE::GC::FAROQueue::~FAROQueue()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243397)

<a id="sym-1243388"></a>

## UE::GC::FAROQueue::TryPush

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2546 · prototype

```
bool UE::GC::FAROQueue::TryPush(UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243398)

<a id="sym-1243389"></a>

## UE::GC::FAROQueue::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2547 · prototype

```
TArrayView<UObject * > UE::GC::FAROQueue::Pop()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243402)

<a id="sym-1243390"></a>

## UE::GC::FAROQueue::Steal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2548 · prototype

```
TArrayView<UObject * > UE::GC::FAROQueue::Steal()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243403)

<a id="sym-1243391"></a>

## UE::GC::FAROQueue::PopImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2556 · prototype

```
TArrayView<UObject * > UE::GC::FAROQueue::PopImpl()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243401)

<a id="sym-1243392"></a>

## UE::GC::FAROQueueStore::AllocateBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2562 · function

```
FAROBlock * UE::GC::FAROQueueStore::AllocateBlock(int32 WorkerIdx,uint32 & OutIdx)
```

AST · строки 2562–2585

```
2564 Операция — static_assert(sizeof(FAROBlock) == FPageAllocator::PageSize);
2566 Если (bFull.load(std::memory_order_relaxed))
2568   Возвращает nullptr
2571 Объявляет — uint32 BlockIdx = NumBlocks.fetch_add(1, std::memory_order_acq_rel);
2572 Если (BlockIdx >= MaxBlocks)
2574   Вызывает bFull.store(true, std::memory_order_relaxed)
2575   Вызывает NumBlocks.fetch_sub(1, std::memory_order_acq_rel)
2576   Возвращает nullptr
2579 Вызывает check(Blocks[BlockIdx] == nullptr)
2581 Записывает в OutIdx значение BlockIdx * FAROBlock::NumWords
2582 Объявляет — FAROBlock* Block = new (GScratchPages.AllocatePage(WorkerIdx)) FAROBlock;
2583 Записывает в Blocks[BlockIdx] значение Block
2584 Возвращает Block
```

<a id="sym-1243393"></a>

## UE::GC::FAROQueueStore::operator []

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2587 · function

```
UObject * & UE::GC::FAROQueueStore::operator [](uint32 Idx)
```

Границы Ctags · строки 2587–2594

```
2589 Вызывает check(Idx / FAROBlock::NumWords < MaxBlocks)
2590 Вызывает check(Idx % FAROBlock::NumWords < FAROBlock::Capacity)
2591 Вызывает check(Blocks[Idx / FAROBlock::NumWords])
2593 Возвращает Blocks[Idx / FAROBlock::NumWords]->Objects[Idx % FAROBlock::NumWords]
```

<a id="sym-1243394"></a>

## UE::GC::FAROQueueStore::GetFirstIndexInNextBlock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2596 · function

```
uint32 UE::GC::FAROQueueStore::GetFirstIndexInNextBlock(uint32 Idx)
```

AST · строки 2596–2605

```
2598 Вызывает check(Idx / FAROBlock::NumWords < MaxBlocks)
2599 Вызывает check(Idx % FAROBlock::NumWords < FAROBlock::Capacity)
2600 Вызывает check(Blocks[Idx / FAROBlock::NumWords])
2601 Вызывает check(Blocks[Idx / FAROBlock::NumWords]->FirstIndexInNextBlock % FAROBlock::NumWords == 0)
2602 Вызывает check(Blocks[Idx / FAROBlock::NumWords]->FirstIndexInNextBlock / FAROBlock::NumWords < MaxBlocks)
2604 Возвращает Blocks[Idx / FAROBlock::NumWords]->FirstIndexInNextBlock
```

<a id="sym-1243395"></a>

## UE::GC::FAROQueueStore::ReturnAllBlocks

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2607 · function

```
void UE::GC::FAROQueueStore::ReturnAllBlocks()
```

AST · строки 2607–2620

```
2609 Вызывает check(NumBlocks.load() <= MaxBlocks)
2611 Перебор — for (FAROBlock*& Block : MakeArrayView(Blocks, NumBlocks.load()))
2613   Вызывает Block->~FAROBlock()
2614   Вызывает GScratchPages.ReturnSharedPage(Block)
2615   Записывает в Block значение nullptr
2618 Вызывает NumBlocks.store(0)
2619 Вызывает bFull.store(false)
```

<a id="sym-1243396"></a>

## UE::GC::FAROQueue::FAROQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2631 · function

```
UE::GC::FAROQueue::FAROQueue(int32 WorkerIdx)
```

AST · строки 2631–2642

```
2632 Инициализирует — : WorkerIndex(WorkerIdx)
2634 Объявляет — uint32 HeadIdx;
2635 Записывает в HeadBlock значение GAROBlocks.AllocateBlock(WorkerIdx, /* out */ HeadIdx)
2636 Вызывает checkf(HeadBlock, TEXT("One head block per worker must exist during worker setup, " "the assumption MaxWorkers * slow AROs <= MaxBlocks %s with %d slow AROs registered."), (MaxWorkers * GetNumSlowAROs() <= FAROQueueStore::MaxBlocks) ? TEXT("held") : TEXT("failed"), GetNumSlowAROs())
2639 Записывает в HeadBlock->FirstIndexInNextBlock значение ~0u
2640 Вызывает Head.store(HeadIdx, std::memory_order_relaxed)
2641 Вызывает Tail.store(HeadIdx, std::memory_order_relaxed)
```

<a id="sym-1243397"></a>

## UE::GC::FAROQueue::~FAROQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2644 · function

```
UE::GC::FAROQueue::~FAROQueue()
```

AST · строки 2644–2648

```
2646 Вызывает checkf(Head.load() == Tail.load(), TEXT("Failed to flush ARO calls"))
```

<a id="sym-1243398"></a>

## UE::GC::FAROQueue::TryPush

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2650 · function

```
bool UE::GC::FAROQueue::TryPush(UObject * Object)
```

AST · строки 2650–2677

```
2652 Объявляет — uint32 HeadIdx = Head.load(std::memory_order_relaxed);
2653 Объявляет — uint32 ObjectsIdx = HeadIdx % FAROBlock::NumWords;
2654 Вызывает CA_ASSUME(ObjectsIdx < FAROBlock::Capacity)
2655 Записывает в HeadBlock->Objects[ObjectsIdx] значение Object
2656 Операция — ++HeadIdx
2659 Если (HeadIdx % FAROBlock::NumWords == FAROBlock::Capacity)
2661   Объявляет — FAROBlock* OldBlock = HeadBlock;
2662   Объявляет — FAROBlock* NewBlock = GAROBlocks.AllocateBlock(WorkerIndex, /* out */ HeadIdx);
2663   Если (!NewBlock)
2666     Возвращает false
2669   Записывает в HeadBlock значение NewBlock
2670   Записывает в OldBlock->FirstIndexInNextBlock значение HeadIdx
2674 Вызывает Head.store(HeadIdx, std::memory_order_release)
2676 Возвращает true
```

<a id="sym-1243399"></a>

## UE::GC::AcquireFence

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2679 · function

```
void UE::GC::AcquireFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_acquire. Сам вызов записан как отдельная инструкция.

AST · строки 2679–2679

```
2679 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
```

<a id="sym-1243400"></a>

## UE::GC::NoFence

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2680 · function

```
void UE::GC::NoFence()
```

AST · строки 2680–2680

```
2680 Пустое тело функции.
```

<a id="sym-1243401"></a>

## UE::GC::FAROQueue::PopImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2684 · function

```
TArrayView<UObject * > UE::GC::FAROQueue::PopImpl()
```

AST · строки 2684–2730

```
2686 Вызывает check(NumWanted < FAROBlock::Capacity)
2688 Цикл с условием — while (true)
2690   Объявляет — const uint32 HeadNow = Head.load(std::memory_order_relaxed);
2691   Объявляет — const uint32 TailNow = Tail.load(std::memory_order_relaxed);
2693   Если (TailNow >= HeadNow)
2695     Возвращает {}
2699   Объявляет — static constexpr uint32 PageIndexMask = ~(FAROBlock::NumWords - 1);
2700   Объявляет — const uint32 LastInTailBlock = (TailNow & PageIndexMask) + FAROBlock::Capacity - 1;
2701   Объявляет — const uint32 WantedTail = FMath::Min(HeadNow, TailNow + NumWanted);
2704   Вызывает Fence()
2708   Если ((USING_THREAD_SANITISER || USING_INSTRUMENTATION) && Fence == AcquireFence)
2710     Операция — (void) Head.load(std::memory_order_acquire)
2713   Объявляет — UObject** TailData = &GAROBlocks[TailNow];
2714   Объявляет — uint32 ExpectedTail = TailNow;
2715   Если (WantedTail <= LastInTailBlock)
2717     Если (Tail.compare_exchange_weak(ExpectedTail, WantedTail))
2719       Возвращает MakeArrayView(TailData, WantedTail - TailNow)
2722   Иначе
2724     Если (Tail.compare_exchange_weak(ExpectedTail, GAROBlocks.GetFirstIndexInNextBlock(TailNow)))
2726       Возвращает MakeArrayView(TailData, FAROBlock::Capacity - (TailNow % FAROBlock::NumWords))
```

<a id="sym-1243402"></a>

## UE::GC::FAROQueue::Pop

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2732 · function

```
TArrayView<UObject * > UE::GC::FAROQueue::Pop()
```

AST · строки 2732–2732

```
2732 Возвращает PopImpl<NoFence, NumPop<Quantity>>()
```

<a id="sym-1243403"></a>

## UE::GC::FAROQueue::Steal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2733 · function

```
TArrayView<UObject * > UE::GC::FAROQueue::Steal()
```

AST · строки 2733–2733

```
2733 Возвращает PopImpl<AcquireFence, NumPop<Quantity>>()
```

<a id="sym-1243404"></a>

## UE::GC::FSlowAROManager::RegisterImplementation

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2740 · function

```
void UE::GC::FSlowAROManager::RegisterImplementation(ObjectAROFn ARO,EAROFlags Flags)
```

AST с фрагментами · строки 2740–2755

```
2742 Вызывает check(IsInGameThread())
2743 Вызывает check(AROs.Find(ARO) == INDEX_NONE)
2744 Вызывает checkf(AROs.Num() < Capacity, TEXT("Don't register this many slow AROs, memory consumption and work-stealing time increases linearly"))
2746 Объявляет — int32 Idx = AROs.Num();
2747 Вызывает AROs.Add(ARO)
2748 Если (EnumHasAllFlags(Flags, EAROFlags::Unbalanced))
2750   Вызывает UnbalancedAROIndices.Add(Idx)
2753 Операция — static_assert(Capacity <= sizeof(ExtraSlowAROs) * 8);
2754 Обновляет ExtraSlowAROs операцией |= decltype(ExtraSlowAROs) с (EnumHasAllFlags(Flags, EAROFlags::ExtraSlow)) << Idx
```

<a id="sym-1243405"></a>

## UE::GC::FSlowAROManager::FindImplementation

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2757 · function

```
int32 UE::GC::FSlowAROManager::FindImplementation(ObjectAROFn ARO) const
```

Возвращает результат AROs.Find с аргументами ARO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2757–2760

```
2759 Возвращает AROs.Find(ARO)
```

<a id="sym-1243406"></a>

## UE::GC::FSlowAROManager::SetupWorkerQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2762 · function

```
void UE::GC::FSlowAROManager::SetupWorkerQueues(int32 InNumWorkers)
```

AST · строки 2762–2774

```
2764 Вызывает check(AllQueues.IsEmpty())
2765 Записывает в NumWorkers значение InNumWorkers
2766 Вызывает AllQueues.SetNumUninitialized(NumWorkers * AROs.Num())
2767 Цикл — for (int32 AROIdx = 0, NumAROs = AROs.Num(); AROIdx < NumAROs; ++AROIdx)
2769   Цикл — for (int32 WorkerIdx = 0; WorkerIdx < NumWorkers; ++WorkerIdx)
2771     Операция — new (&GetQueue(AROIdx, WorkerIdx)) FAROQueue(WorkerIdx)
```

<a id="sym-1243407"></a>

## UE::GC::FSlowAROManager::CallSync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2776 · function

```
void UE::GC::FSlowAROManager::CallSync(int32 AROIdx,UObject * Object,FReferenceCollector & Collector)
```

AST · строки 2776–2779

```
2778 Объявляет — AROs[AROIdx](Object, Collector);
```

<a id="sym-1243408"></a>

## UE::GC::FSlowAROManager::QueueCall

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2781 · function

```
bool UE::GC::FSlowAROManager::QueueCall(int32 AROIdx,int32 WorkerIdx,UObject * Object)
```

AST · строки 2781–2784

```
2783 Возвращает GetQueue(AROIdx, WorkerIdx).TryPush(Object)
```

<a id="sym-1243409"></a>

## UE::GC::FSlowAROManager::DrainLocalUnbalancedQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2786 · function

```
void UE::GC::FSlowAROManager::DrainLocalUnbalancedQueues(FWorkerContext & Context,FReferenceCollector & Collector)
```

AST · строки 2786–2802

```
2788 Объявляет — const int32 WorkerIdx = Context.GetWorkerIndex();
2789 Перебор — for (uint32 AROIdx : UnbalancedAROIndices)
2791   Объявляет — ObjectAROFn ARO = AROs[AROIdx];
2792   Объявляет — FAROQueue& Queue = GetQueue(AROIdx, WorkerIdx);
2793   Цикл — for (TArrayView<UObject*> Objects = Queue.Pop<FAROQueue::FMany>(); Objects.Num(); Objects = Queue.Pop<FAROQueue::FMany>())
2795     Перебор — for (UObject* Object : Objects)
2797       Записывает в Context.ReferencingObject значение Object
2798       Вызывает ARO(Object, Collector)
```

<a id="sym-1243410"></a>

## UE::GC::FSlowAROManager::ProcessAllQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2804 · function

```
bool UE::GC::FSlowAROManager::ProcessAllQueues(FWorkerContext & Context,FReferenceCollector & Collector)
```

AST · строки 2804–2826

```
2809 Объявляет — bool bStop = false;
2810 Объявляет — uint32 NumCalls = 0;
2811 Объявляет — const uint32 NumAROs = (uint32)AROs.Num();
2813 Объявляет — const double StopTime = FPlatformTime::Seconds() + 0.1/1000;
2814 Цикл — for (uint32 OffsetIdx = (uint32)Context.GetWorkerIndex() % NumAROs, EndOffsetIdx = OffsetIdx + NumAROs; OffsetIdx < EndOffsetIdx && !bStop; ++OffsetIdx)
2816   Объявляет — int32 AROIdx = OffsetIdx - (OffsetIdx >= NumAROs ? NumAROs : 0);
2817   Объявляет — TArrayView<FAROQueue> WorkerQueues = MakeArrayView(&GetQueue(AROIdx, 0), NumWorkers);
2818   Записывает в bStop значение IsExtraSlow(AROIdx) ? ProcessQueues<FAROQueue::FFew >(Context, WorkerQueues, AROs[AROIdx], Collector, NumCalls) : ProcessQueues<FAROQueue::FMany>(Context, WorkerQueues, AROs[AROIdx], Collector, NumCalls)
2822   Записывает в bStop значение bStop || (NumCalls > 0 && FPlatformTime::Seconds() > StopTime)
2825 Возвращает NumCalls > 0
```

<a id="sym-1243411"></a>

## UE::GC::FSlowAROManager::ResetWorkerQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2828 · function

```
void UE::GC::FSlowAROManager::ResetWorkerQueues()
```

AST · строки 2828–2833

```
2830 Вызывает AllQueues.Reset()
2831 Вызывает GAROBlocks.ReturnAllBlocks()
2832 Записывает в NumWorkers значение 0
```

<a id="sym-1243412"></a>

## UE::GC::FSlowAROManager::NumAROs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2835 · function

```
int32 UE::GC::FSlowAROManager::NumAROs() const
```

Возвращает результат AROs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2835–2835

```
2835 Возвращает AROs.Num()
```

<a id="sym-1243413"></a>

## UE::GC::FSlowAROManager::GetQueue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2845 · function

```
FAROQueue & UE::GC::FSlowAROManager::GetQueue(int32 AROIdx,int32 WorkerIdx)
```

Границы Ctags · строки 2845–2850

```
2847 Вызывает check(WorkerIdx < NumWorkers)
2848 Вызывает check(AROIdx < AROs.Num())
2849 Возвращает AllQueues[AROIdx * NumWorkers + WorkerIdx]
```

<a id="sym-1243414"></a>

## UE::GC::FSlowAROManager::ProcessQueues

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2854 · function

```
bool UE::GC::FSlowAROManager::ProcessQueues(FWorkerContext & Context,TArrayView<FAROQueue> WorkerQueues,ObjectAROFn ARO,FReferenceCollector & Collector,uint32 & NumCalls)
```

AST · строки 2854–2862

```
2856 Объявляет — static constexpr uint32 CallLimit = FAROQueue::NumPop<Quantity>;
2857 Объявляет — const int32 WorkerIdx = Context.GetWorkerIndex();
2859 Возвращает ProcessQueuesUsing<&FAROQueue::Pop<Quantity>, CallLimit>(Context, WorkerQueues.Slice(WorkerIdx, 1), ARO, Collector, NumCalls) || ProcessQueuesUsing<&FAROQueue::Steal<Quantity>, CallLimit>(Context, WorkerQueues.RightChop(WorkerIdx + 1), ARO, Collector, NumCalls) || ProcessQueuesUsing<&FAROQueue::Steal<Quantity>, CallLimit>(Context, WorkerQueues.Slice(0, WorkerIdx), ARO, Collector, NumCalls)
```

<a id="sym-1243415"></a>

## UE::GC::FSlowAROManager::ProcessQueuesUsing

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2866 · function

```
bool UE::GC::FSlowAROManager::ProcessQueuesUsing(FWorkerContext & Context,TArrayView<FAROQueue> Queues,ObjectAROFn ARO,FReferenceCollector & Collector,uint32 & NumCalls)
```

AST · строки 2866–2887

```
2868 Перебор — for (FAROQueue& Queue : Queues)
2870   Цикл — for (TArrayView<UObject*> Objects = (Queue.*PopFunc)(); Objects.Num(); Objects = (Queue.*PopFunc)())
2872     Перебор — for (UObject* Object : Objects)
2874       Записывает в Context.ReferencingObject значение Object
2875       Вызывает ARO(Object, Collector)
2878     Обновляет NumCalls операцией += с Objects.Num()
2879     Если (NumCalls >= CallLimit)
2881       Возвращает true
2886 Возвращает false
```

<a id="sym-1243416"></a>

## UE::GC::FSlowAROManager::IsExtraSlow

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2889 · function

```
bool UE::GC::FSlowAROManager::IsExtraSlow(int32 AROIdx) const
```

AST · строки 2889–2889

```
2889 Возвращает !!((ExtraSlowAROs >> AROIdx) & 1u)
```

<a id="sym-1243417"></a>

## UE::GC::TSingleton::Cast

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2900 · function

```
T & UE::GC::TSingleton::Cast()
```

Границы Ctags · строки 2900–2900

```
2900 Возвращает *reinterpret_cast<T*>(Data)
```

<a id="sym-1243418"></a>

## UE::GC::TSingleton::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2903 · function

```
T & UE::GC::TSingleton::Get()
```

Границы Ctags · строки 2903–2926

```
2905 Операция — struct FLifetime { TSingleton& Singleton; FLifetime(TSingleton& S) : Singleton(S) { check(!Singleton.bValid); new (Singleton.Data) T; Singleton.bValid = true; } ~FLifetime() { Singleton.bValid = false; Singleton.Cast().~T(); } }
2923 Объявляет — static FLifetime FunctionStaticLifetime(*this);
2925 Возвращает Cast()
```

<a id="sym-1243419"></a>

## UE::GC::TSingleton::Get::FLifetime::FLifetime

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2909 · function

```
UE::GC::TSingleton::Get::FLifetime::FLifetime(TSingleton & S)
```

AST · строки 2909–2915

```
2910 Инициализирует — : Singleton(S)
2912 Вызывает check(!Singleton.bValid)
2913 Операция — new (Singleton.Data) T
2914 Записывает в Singleton.bValid значение true
```

<a id="sym-1243420"></a>

## UE::GC::TSingleton::Get::FLifetime::~FLifetime

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2917 · function

```
UE::GC::TSingleton::Get::FLifetime::~FLifetime()
```

AST · строки 2917–2921

```
2919 Записывает в Singleton.bValid значение false
2920 Вызывает Singleton.Cast().~T()
```

<a id="sym-1243421"></a>

## UE::GC::TSingleton::GetPostInit

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2928 · function

```
T & UE::GC::TSingleton::GetPostInit()
```

Границы Ctags · строки 2928–2932

```
2930 Вызывает checkf(bValid, TEXT("Must call Get() at least once first"))
2931 Возвращает Cast()
```

<a id="sym-1243422"></a>

## UE::GC::FSlowARO::CallSync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2938 · function

```
void UE::GC::FSlowARO::CallSync(uint32 SlowAROIndex,UObject * Object,FReferenceCollector & Collector)
```

AST · строки 2938–2941

```
2940 Вызывает GSlowARO.GetPostInit().CallSync(SlowAROIndex, Object, Collector)
```

<a id="sym-1243423"></a>

## UE::GC::FSlowARO::TryQueueCall

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2943 · function

```
bool UE::GC::FSlowARO::TryQueueCall(uint32 SlowAROIndex,UObject * Object,FWorkerContext & Context)
```

AST · строки 2943–2955

```
2945 Вызывает check(Object)
2946 Вызывает check(Object->GetClass())
2947 Вызывает checkf(SlowAROIndex < uint32(GSlowARO.GetPostInit().NumAROs()), TEXT("SlowAROIndex out of bounds %d/%d"), SlowAROIndex, GSlowARO.GetPostInit().NumAROs())
2948 Вызывает checkf(SlowAROIndex == GSlowARO.GetPostInit().FindImplementation(Object->GetClass()->CppClassStaticFunctions.GetAddReferencedObjects()), TEXT("Queueing a '%s' named '%s' for slow AddReferenceObjects call, but the class or ARO doesn't match. " "Slow ARO index from schema is %d but found index %d."), *Object->GetClass()->GetFName().ToString(), *Object->GetFName().ToString(), SlowAROIndex, GSlowARO.GetPostInit().FindImplementation(Object->GetClass()->CppClassStaticFunctions.GetAddReferencedObjects()))
2954 Возвращает GSlowARO.GetPostInit().QueueCall(SlowAROIndex, Context.GetWorkerIndex(), Object)
```

<a id="sym-1243424"></a>

## UE::GC::FSlowARO::ProcessUnbalancedCalls

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2957 · function

```
void UE::GC::FSlowARO::ProcessUnbalancedCalls(FWorkerContext & Context,FReferenceCollector & Collector)
```

AST · строки 2957–2960

```
2959 Вызывает GSlowARO.GetPostInit().DrainLocalUnbalancedQueues(Context, Collector)
```

<a id="sym-1243425"></a>

## UE::GC::FSlowARO::ProcessAllCalls

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2961 · function

```
bool UE::GC::FSlowARO::ProcessAllCalls(FWorkerContext & Context,FReferenceCollector & Collector)
```

AST · строки 2961–2964

```
2963 Возвращает GSlowARO.GetPostInit().ProcessAllQueues(Context, Collector)
```

<a id="sym-1243426"></a>

## UE::GC::RegisterSlowImplementation

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2966 · function

```
void UE::GC::RegisterSlowImplementation(ObjectAROFn ARO,EAROFlags Flags)
```

AST · строки 2966–2969

```
2968 Вызывает GSlowARO.Get().RegisterImplementation(ARO, Flags)
```

<a id="sym-1243427"></a>

## UE::GC::FindSlowImplementation

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2971 · function

```
int32 UE::GC::FindSlowImplementation(ObjectAROFn ARO)
```

AST · строки 2971–2974

```
2973 Возвращает GSlowARO.GetPostInit().FindImplementation(ARO)
```

<a id="sym-1243428"></a>

## UE::GC::GetNumSlowAROs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2976 · function

```
int32 UE::GC::GetNumSlowAROs()
```

AST · строки 2976–2979

```
2978 Возвращает GSlowARO.GetPostInit().NumAROs()
```

<a id="sym-1243429"></a>

## UE::GC::KillReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2984 · function

```
void UE::GC::KillReference(UObject * & Object)
```

Выполняет присваивание Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2984–2984

```
2984 Записывает в Object значение nullptr
```

<a id="sym-1243430"></a>

## UE::GC::MakeRemoteHandleReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2986 · function

```
void UE::GC::MakeRemoteHandleReference(UObject * & Object)
```

AST · строки 2986–2991

```
2988 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
2989   Записывает в Object значение reinterpret_cast<UObject*>(FObjectHandle::ConvertToRemoteHandle(Object).Payload)
```

<a id="sym-1243431"></a>

## UE::GC::MayKill

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 2994 · function

```
EKillable UE::GC::MayKill(EOrigin Origin,bool bAllowKill)
```

AST · строки 2994–2998

```
2997 Возвращает (bAllowKill & (IsEliminatingGarbage(Options) || Origin == EOrigin::Blueprint)) ? EKillable::Yes : EKillable::No
```

<a id="sym-1243432"></a>

## UE::GC::TReachabilityProcessor::BeginTimingObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3006 · function

```
void UE::GC::TReachabilityProcessor::BeginTimingObject(UObject * CurrentObject)
```

Передаёт управление UE::GC::GDetailedStats.BeginTimingObject с аргументами CurrentObject. Сам вызов записан как отдельная инструкция.

AST · строки 3006–3009

```
3008 Вызывает UE::GC::GDetailedStats.BeginTimingObject(CurrentObject)
```

<a id="sym-1243433"></a>

## UE::GC::TReachabilityProcessor::UpdateDetailedStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3011 · function

```
void UE::GC::TReachabilityProcessor::UpdateDetailedStats(UObject * CurrentObject)
```

Передаёт управление UE::GC::GDetailedStats.UpdateDetailedStats с аргументами CurrentObject. Сам вызов записан как отдельная инструкция.

AST · строки 3011–3014

```
3013 Вызывает UE::GC::GDetailedStats.UpdateDetailedStats(CurrentObject)
```

<a id="sym-1243434"></a>

## UE::GC::TReachabilityProcessor::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3016 · function

```
void UE::GC::TReachabilityProcessor::LogDetailedStatsSummary()
```

Передаёт управление UE::GC::GDetailedStats.LogDetailedStatsSummary без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3016–3019

```
3018 Вызывает UE::GC::GDetailedStats.LogDetailedStatsSummary()
```

<a id="sym-1243435"></a>

## UE::GC::TReachabilityProcessor::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3021 · function

```
bool UE::GC::TReachabilityProcessor::IsTimeLimitExceeded() const
```

AST · строки 3021–3024

```
3023 Возвращает IsWithIncrementalReachabilityAnalysis() && GReachabilityState.IsTimeLimitExceeded()
```

<a id="sym-1243436"></a>

## UE::GC::TReachabilityProcessor::IsEliminatingGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3028 · function

```
bool UE::GC::TReachabilityProcessor::IsEliminatingGarbage()
```

AST · строки 3028–3028

```
3028 Возвращает !!(Options & EGCOptions::EliminateGarbage)
```

<a id="sym-1243437"></a>

## UE::GC::TReachabilityProcessor::MayKill

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3032 · function

```
EKillable UE::GC::TReachabilityProcessor::MayKill(EOrigin Origin,bool bAllowKill)
```

AST · строки 3032–3032

```
3032 Возвращает UE::GC::MayKill<Options>(Origin, bAllowKill)
```

<a id="sym-1243438"></a>

## UE::GC::TReachabilityProcessor::IsWithIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3034 · function

```
bool UE::GC::TReachabilityProcessor::IsWithIncrementalReachabilityAnalysis()
```

AST · строки 3034–3034

```
3034 Возвращает !!(Options & EGCOptions::IncrementalReachability)
```

<a id="sym-1243439"></a>

## UE::GC::TReachabilityProcessor::ProcessReferenceDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3036 · function

```
void UE::GC::TReachabilityProcessor::ProcessReferenceDirectly(FWorkerContext & Context,FPermanentObjectPoolExtents PermanentPool,const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EKillable Killable)
```

AST · строки 3036–3040

```
3038 Возвращает Killable == EKillable::No ? ProcessReferenceDirectly<EKillable::No >(Context, PermanentPool, ReferencingObject, Object, MemberId) : ProcessReferenceDirectly<EKillable::Yes>(Context, PermanentPool, ReferencingObject, Object, MemberId)
```

<a id="sym-1243440"></a>

## UE::GC::TReachabilityProcessor::DetectGarbageReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3042 · function

```
void UE::GC::TReachabilityProcessor::DetectGarbageReference(FWorkerContext & Context,FReferenceMetadata Metadata)
```

AST · строки 3042–3045

```
3044 Вызывает Context.Stats.TrackPotentialGarbageReference(!IsEliminatingGarbage() && Metadata.Has(KillFlag))
```

<a id="sym-1243441"></a>

## UE::GC::TReachabilityProcessor::ProcessReferenceDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3055 · function

```
void UE::GC::TReachabilityProcessor::ProcessReferenceDirectly(FWorkerContext & Context,FPermanentObjectPoolExtents PermanentPool,const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId)
```

AST · строки 3055–3080

```
3057 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(Object)
3058 Если (ValidateReference(Object, PermanentPool, FReferenceToken(ReferencingObject), MemberId))
3060   Объявляет — const int32 ObjectIndex = GUObjectArray.ObjectToIndex(Object);
3061   Объявляет — FImmutableReference Reference = {Object};
3062   Объявляет — FReferenceMetadata Metadata(ObjectIndex);
3063   Объявляет — bool bKillable = Killable == EKillable::Yes;
3064   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn && Metadata.Has(EInternalObjectFlags::Remote))
3066     Вызывает MakeRemoteHandleReference(Object)
3067     Завершает вызов без значения
3069   Иначе
3069     Если (Metadata.Has(KillFlag) & bKillable)
3071       Вызывает check(ReferencingObject || IsEliminatingGarbage())
3072       Вызывает checkSlow(Metadata.ObjectItem->GetOwnerIndex() <= 0)
3073       Вызывает KillReference(Object)
3074       Завершает вызов без значения
3077   Вызывает DetectGarbageReference(Context, Metadata)
3078   Вызывает HandleValidReference(Context, /*ReferencingObject, */Reference, Metadata)
```

<a id="sym-1243442"></a>

## UE::GC::TReachabilityProcessor::HandleBatchedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3082 · function

```
void UE::GC::TReachabilityProcessor::HandleBatchedReference(FWorkerContext & Context,FResolvedMutableReference Reference,FReferenceMetadata Metadata)
```

AST · строки 3082–3098

```
3084 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(GetObject(Reference))
3085 Если (FRemoteObjectId::RemoteObjectSupportCompiledIn && Metadata.Has(EInternalObjectFlags::Remote))
3087   Вызывает MakeRemoteHandleReference(*Reference.Mutable)
3089 Иначе
3089   Если (Metadata.Has(KillFlag))
3091     Вызывает checkSlow(Metadata.ObjectItem->GetOwnerIndex() <= 0)
3092     Вызывает KillReference(*Reference.Mutable)
3094   Иначе
3096     Вызывает HandleValidReference(Context, Reference, Metadata)
```

<a id="sym-1243443"></a>

## UE::GC::TReachabilityProcessor::HandleBatchedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3100 · function

```
void UE::GC::TReachabilityProcessor::HandleBatchedReference(FWorkerContext & Context,FResolvedRemoteReference Reference,FReferenceMetadata Metadata)
```

AST · строки 3100–3112

```
3102 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(GetObject(Reference))
3103 Если (FRemoteObjectId::RemoteObjectSupportCompiledIn && Metadata.Has(EInternalObjectFlags::Remote))
3105   Вызывает MakeRemoteHandleReference(*Reference.Mutable)
3107 Иначе
3109   Вызывает DetectGarbageReference(Context, Metadata)
3110   Вызывает HandleValidReference(Context, Reference, Metadata)
```

<a id="sym-1243444"></a>

## UE::GC::TReachabilityProcessor::HandleBatchedReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3114 · function

```
void UE::GC::TReachabilityProcessor::HandleBatchedReference(FWorkerContext & Context,FImmutableReference Reference,FReferenceMetadata Metadata)
```

AST · строки 3114–3119

```
3116 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(GetObject(Reference))
3117 Вызывает DetectGarbageReference(Context, Metadata)
3118 Вызывает HandleValidReference(Context, Reference, Metadata)
```

<a id="sym-1243445"></a>

## UE::GC::TReachabilityProcessor::HandleValidReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3121 · function

```
bool UE::GC::TReachabilityProcessor::HandleValidReference(FWorkerContext & Context,FImmutableReference Reference,FReferenceMetadata Metadata)
```

AST · строки 3121–3163

```
3123 Объявляет — using namespace UE::GC::Private;
3125 Если (FGCFlags::MarkAsReachableInterlocked_ForGC(Metadata.ObjectItem))
3128   Вызывает checkSlow(Metadata.ObjectItem->GetOwnerIndex() <= 0)
3130   Если (!Metadata.Has(EInternalObjectFlags::ClusterRoot))
3133     Вызывает Context.ObjectsToSerialize.Add<Options>(Reference.Object)
3135   Иначе
3138     Вызывает MarkReferencedClustersAsReachableThunk<Options>(Metadata.ObjectItem->GetClusterIndex(), Context.ObjectsToSerialize)
3141   Возвращает true
3143 Иначе
3145   Если ((Metadata.ObjectItem->GetOwnerIndex() > 0) & !Metadata.Has(EInternalObjectFlags::ReachableInCluster))
3148     Объявляет — FUObjectItem* RootObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(Metadata.ObjectItem->GetOwnerIndex());
3149     Вызывает checkSlow(RootObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
3151     Если (FGCFlags::ThisThreadAtomicallySetFlag_ForGC(Metadata.ObjectItem, EInternalObjectFlags::ReachableInCluster))
3153       Если (FGCFlags::MarkAsReachableInterlocked_ForGC(RootObjectItem))
3156         Вызывает MarkReferencedClustersAsReachableThunk<Options>(RootObjectItem->GetClusterIndex(), Context.ObjectsToSerialize)
3162 Возвращает false
```

<a id="sym-1243446"></a>

## UE::GC::TBatchDispatcher::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3193 · prototype

```
UE::GC::TBatchDispatcher::UE_NONCOPYABLE(TBatchDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243447"></a>

## UE::GC::TBatchDispatcher::TBatchDispatcher

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3194 · function

```
UE::GC::TBatchDispatcher::TBatchDispatcher(FWorkerContext & InContext,FReferenceCollector & InCollector)
```

AST · строки 3194–3201

```
3195 Инициализирует — : Context(InContext) , Collector(InCollector) , KillableBatcher(InContext) , ImmutableBatcher(InContext) , RemoteHandleBatcher(InContext) , StructBatcher(InContext)
3201 Пустое тело функции.
```

<a id="sym-1243448"></a>

## UE::GC::TBatchDispatcher::HandleReferenceDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3205 · function

```
FORCENOINLINE void UE::GC::TBatchDispatcher::HandleReferenceDirectly(const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EKillable Killable)
```

AST · строки 3205–3209

```
3207 Вызывает ProcessorType::ProcessReferenceDirectly(Context, PermanentPool, ReferencingObject, Object, MemberId, Killable)
3208 Вызывает Context.Stats.AddReferences(1)
```

<a id="sym-1243449"></a>

## UE::GC::TBatchDispatcher::HandleReferenceDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3211 · function

```
void UE::GC::TBatchDispatcher::HandleReferenceDirectly(const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 3211–3214

```
3213 Вызывает HandleReferenceDirectly(ReferencingObject, Object, MemberId, ProcessorType::MayKill(Origin, bAllowReferenceElimination))
```

<a id="sym-1243450"></a>

## UE::GC::TBatchDispatcher::HandleKillableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3216 · function

```
void UE::GC::TBatchDispatcher::HandleKillableReference(UObject * & Object,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3216–3219

```
3218 Вызывает QueueReference(Context.GetReferencingObject(), Object, MemberId, ProcessorType::MayKill(Origin, true))
```

<a id="sym-1243451"></a>

## UE::GC::TBatchDispatcher::HandleImmutableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3221 · function

```
void UE::GC::TBatchDispatcher::HandleImmutableReference(UObject * Object,FMemberId MemberId,EOrigin Origin)
```

Передаёт управление ImmutableBatcher.PushReference с аргументами FImmutableReference{Object}. Сам вызов записан как отдельная инструкция.

AST · строки 3221–3224

```
3223 Вызывает ImmutableBatcher.PushReference(FImmutableReference{Object})
```

<a id="sym-1243452"></a>

## UE::GC::TBatchDispatcher::HandleKillableArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3227 · function

```
void UE::GC::TBatchDispatcher::HandleKillableArray(ArrayType && Array,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3227–3230

```
3229 Вызывает QueueArray(Context.GetReferencingObject(), (ArrayType&&)Array, MemberId, ProcessorType::MayKill(Origin, true))
```

<a id="sym-1243453"></a>

## UE::GC::TBatchDispatcher::HandleKillableReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3232 · function

```
void UE::GC::TBatchDispatcher::HandleKillableReferences(TArrayView<UObject * > Objects,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3232–3235

```
3234 Вызывает QueueReferences(Context.GetReferencingObject(), Objects, MemberId, ProcessorType::MayKill(Origin, true))
```

<a id="sym-1243454"></a>

## UE::GC::TBatchDispatcher::HandleWeakReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3237 · function

```
void UE::GC::TBatchDispatcher::HandleWeakReference(FWeakObjectPtr & WeakPtr,const UObject * ReferencingObject,FMemberId MemberId,EMemberType)
```

AST · строки 3237–3241

```
3239 Объявляет — UObject* WeakObject = WeakPtr.Get(true);
3240 Вызывает HandleReferenceDirectly(ReferencingObject, WeakObject, MemberId, EKillable::No)
```

<a id="sym-1243455"></a>

## UE::GC::TBatchDispatcher::HandleVerseCellDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3244 · function

```
void UE::GC::TBatchDispatcher::HandleVerseCellDirectly(UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3244–3248

```
3246 Вызывает VerseGCMarkStack.Mark(Cell)
3247 Вызывает Context.Stats.AddVerseCells(1)
```

<a id="sym-1243456"></a>

## UE::GC::TBatchDispatcher::HandleVerseValueDirectly

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3250 · function

```
void UE::GC::TBatchDispatcher::HandleVerseValueDirectly(UObject * ReferencingObject,Verse::VValue Value,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3250–3260

```
3252 Если (Verse::VCell* Cell = Value.ExtractCell())
3254   Вызывает HandleVerseCellDirectly(ReferencingObject, Cell, MemberId, Origin)
3256 Иначе
3256   Если (UObject* Object = Value.ExtractUObject())
3258     Вызывает HandleImmutableReference(Object, MemberId, Origin)
```

<a id="sym-1243457"></a>

## UE::GC::TBatchDispatcher::HandleVerseValue

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3262 · function

```
void UE::GC::TBatchDispatcher::HandleVerseValue(Verse::VValue Value,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3262–3265

```
3264 Вызывает HandleVerseValueDirectly(Context.GetReferencingObject(), Value, MemberId, Origin)
```

<a id="sym-1243458"></a>

## UE::GC::TBatchDispatcher::HandleVerseValueArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3267 · function

```
void UE::GC::TBatchDispatcher::HandleVerseValueArray(TArrayView<Verse::VValue> Values,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3267–3273

```
3269 Перебор — for (Verse::VValue Value : Values)
3271   Вызывает HandleVerseValueDirectly(Context.GetReferencingObject(), Value, MemberId, Origin)
```

<a id="sym-1243459"></a>

## UE::GC::TBatchDispatcher::FlushWork

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3275 · function

```
void UE::GC::TBatchDispatcher::FlushWork()
```

AST · строки 3275–3281

```
3277 Если (GIsFrankenGCCollecting)
3279   Вызывает Verse::FHeap::AddExternalMarkStack(MoveTemp(VerseGCMarkStack))
```

<a id="sym-1243460"></a>

## UE::GC::TBatchDispatcher::FlushQueuedReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3284 · function

```
FORCENOINLINE void UE::GC::TBatchDispatcher::FlushQueuedReferences()
```

AST · строки 3284–3289

```
3286 Вызывает KillableBatcher.FlushQueues()
3287 Вызывает ImmutableBatcher.FlushQueues()
3288 Вызывает RemoteHandleBatcher.FlushQueues()
```

<a id="sym-1243461"></a>

## UE::GC::TBatchDispatcher::FlushToStructBlocks

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3291 · function

```
FORCENOINLINE bool UE::GC::TBatchDispatcher::FlushToStructBlocks()
```

AST · строки 3291–3295

```
3293 Вызывает StructBatcher.FlushBoundedQueues()
3294 Возвращает StructBatcher.GetUnboundedQueue().CanPop()
```

<a id="sym-1243462"></a>

## UE::GC::TBatchDispatcher::GetStructBlocks

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3297 · function

```
FStructBlockifier & UE::GC::TBatchDispatcher::GetStructBlocks()
```

Возвращает результат StructBatcher.GetUnboundedQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3297–3300

```
3299 Возвращает StructBatcher.GetUnboundedQueue()
```

<a id="sym-1243463"></a>

## UE::GC::TBatchDispatcher::QueueStructArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3302 · function

```
void UE::GC::TBatchDispatcher::QueueStructArray(FSchemaView Schema,uint8 * Data,int32 Num)
```

Передаёт управление StructBatcher.PushStructArray с аргументами Schema, Data, Num. Сам вызов записан как отдельная инструкция.

AST · строки 3302–3305

```
3304 Вызывает StructBatcher.PushStructArray(Schema, Data, Num)
```

<a id="sym-1243464"></a>

## UE::GC::TBatchDispatcher::QueueSparseStructArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3307 · function

```
void UE::GC::TBatchDispatcher::QueueSparseStructArray(FSchemaView Schema,FScriptSet & Array)
```

Передаёт управление StructBatcher.PushSparseStructArray с аргументами Schema, Array. Сам вызов записан как отдельная инструкция.

AST · строки 3307–3310

```
3309 Вызывает StructBatcher.PushSparseStructArray(Schema, Array)
```

<a id="sym-1243465"></a>

## UE::GC::TBatchDispatcher::QueueReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3314 · function

```
void UE::GC::TBatchDispatcher::QueueReference(const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EKillable Killable)
```

AST · строки 3314–3333

```
3316 Если (Killable == EKillable::Yes)
3318   Вызывает FPlatformMisc::Prefetch(&Object)
3319   Вызывает KillableBatcher.PushReference(FMutableReference{&Object})
3321 Иначе
3321   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn)
3324     Операция — static_assert(!std::is_same_v<decltype(RemoteHandleBatcher), FDummyReferenceBatcher>);
3326     Вызывает FPlatformMisc::Prefetch(&Object)
3327     Вызывает RemoteHandleBatcher.PushReference(FRemoteReference{ &Object })
3329   Иначе
3331     Вызывает ImmutableBatcher.PushReference(FImmutableReference{Object})
```

<a id="sym-1243466"></a>

## UE::GC::TBatchDispatcher::QueueReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3335 · function

```
void UE::GC::TBatchDispatcher::QueueReferences(const UObject * ReferencingObject,TArrayView<UObject * > References,FMemberId MemberId,EKillable Killable)
```

AST · строки 3335–3349

```
3337 Если (Killable == EKillable::Yes)
3339   Вызывает KillableBatcher.PushReferenceView(References)
3341 Иначе
3341   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn)
3343     Вызывает RemoteHandleBatcher.PushReferenceView(References)
3345   Иначе
3347     Вызывает ImmutableBatcher.PushReferenceView(References)
```

<a id="sym-1243467"></a>

## UE::GC::TBatchDispatcher::QueueArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3352 · function

```
void UE::GC::TBatchDispatcher::QueueArray(const UObject * ReferencingObject,ArrayType && Array,FMemberId MemberId,EKillable Killable)
```

AST · строки 3352–3366

```
3354 Если (Killable == EKillable::Yes)
3356   Вызывает KillableBatcher.PushArray((ArrayType&&)Array)
3358 Иначе
3358   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn)
3360     Вызывает RemoteHandleBatcher.PushArray((ArrayType&&)Array)
3362   Иначе
3364     Вызывает ImmutableBatcher.PushArray((ArrayType&&)Array)
```

<a id="sym-1243468"></a>

## UE::GC::TBatchDispatcher::QueueSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3368 · function

```
void UE::GC::TBatchDispatcher::QueueSet(const UObject * ReferencingObject,TSet<UObject * > & Objects,FMemberId MemberId,EKillable Killable)
```

AST · строки 3368–3384

```
3370 Если (FRemoteObjectId::RemoteObjectSupportCompiledIn || Killable == EKillable::Yes)
3372   Перебор — for (UObject*& Object : Objects)
3374     Вызывает QueueReference(ReferencingObject, Object, MemberId, Killable)
3377 Иначе
3379   Перебор — for (UObject*& Object : Objects)
3381     Вызывает QueueReference(ReferencingObject, Object, MemberId, EKillable::No)
```

<a id="sym-1243469"></a>

## UE::GC::TBatchDispatcher::Suspend

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3386 · function

```
void UE::GC::TBatchDispatcher::Suspend()
```

AST · строки 3386–3390

```
3388 Вызывает FlushQueuedReferences()
3389 Записывает в Context.IncrementalStructs значение StructBatcher.Suspend()
```

<a id="sym-1243470"></a>

## UE::GC::TBatchDispatcher::SetDebugSchemaStackMemberId

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3392 · function

```
void UE::GC::TBatchDispatcher::SetDebugSchemaStackMemberId(FMemberId Member)
```

AST · строки 3392–3394

```
3393 Пустое тело функции.
```

<a id="sym-1243471"></a>

## UE::GC::GetContextHistoryReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3400 · function

```
TArray<FGCDirectReference> & UE::GC::GetContextHistoryReferences(FWorkerContext & Context,FReferenceToken Referencer,uint32 Reserve)
```

Границы Ctags · строки 3400–3412

```
3402 Объявляет — TArray<FGCDirectReference>*& DirectReferences = Context.History.FindOrAdd(Referencer);
3403 Если (!DirectReferences)
3405   Записывает в DirectReferences значение new TArray<FGCDirectReference>()
3406   Если (Reserve > 0)
3408     Вызывает DirectReferences->Reserve(Reserve)
3411 Возвращает *DirectReferences
```

<a id="sym-1243472"></a>

## UE::GC::GetReferencerName

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3414 · function

```
FName UE::GC::GetReferencerName(const UObject * Referencer,FMemberId MemberId)
```

AST · строки 3414–3434

```
3416 Если (Referencer != FGCObject::GGCObjectReferencer)
3418   Возвращает GetMemberDebugInfo(Referencer->GetClass()->ReferenceSchema.Get(), MemberId).Name
3420 Иначе
3420   Если (FGCObject::GGCObjectReferencer == Referencer)
3422     Объявляет — FGCObject* SerializingObj = FGCObject::GGCObjectReferencer->GetCurrentlySerializingObject();
3423     Если (SerializingObj)
3425       Возвращает FName(*SerializingObj->GetReferencerName())
3427     Иначе
3429       Объявляет — static const FName NAME_Unknown = FName("Unknown");
3430       Возвращает NAME_Unknown
3433 Возвращает NAME_None
```

<a id="sym-1243473"></a>

## UE::GC::TVerseDebugReachabilityVisitor::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3443 · prototype

```
UE::GC::TVerseDebugReachabilityVisitor::UE_NONCOPYABLE(TVerseDebugReachabilityVisitor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243474"></a>

## UE::GC::TVerseDebugReachabilityVisitor::TVerseDebugReachabilityVisitor

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3445 · function

```
UE::GC::TVerseDebugReachabilityVisitor::TVerseDebugReachabilityVisitor(FWorkerContext & InContext,bool bInTrackHistory,const FPermanentObjectPoolExtents & InPermanentPool,Verse::FMarkStack & InMarkStack)
```

AST · строки 3445–3451

```
3446 Инициализирует — : Context(InContext) , PermanentPool(InPermanentPool) , MarkStack(InMarkStack) , bTrackHistory(bInTrackHistory)
3450 Пустое тело функции.
```

<a id="sym-1243475"></a>

## UE::GC::TVerseDebugReachabilityVisitor::VisitNonNull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3453 · function

```
void UE::GC::TVerseDebugReachabilityVisitor::VisitNonNull(Verse::VCell * InCell,const TCHAR * ElementName)
```

AST · строки 3453–3465

```
3455 Вызывает Context.Stats.AddVerseCells(1)
3456 Если (MarkStack.TryMarkNonNull(InCell) && bTrackHistory)
3458   Объявляет — Verse::FAbstractVisitor::FReferrerContext* VisitorContext = GetContext();
3459   Если (VisitorContext != nullptr && VisitorContext->GetReferrer().IsVerseCell())
3461     Объявляет — const Verse::VCell* Referencer = VisitorContext->GetReferrer().AsVerseCell();
3462     Вызывает GetContextHistoryReferences(Context, FReferenceToken(Referencer), 0).Add(FGCDirectReference(InCell, FName(ElementName)))
```

<a id="sym-1243476"></a>

## UE::GC::TVerseDebugReachabilityVisitor::VisitNonNull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3467 · function

```
void UE::GC::TVerseDebugReachabilityVisitor::VisitNonNull(UObject * InObject,const TCHAR * ElementName)
```

AST · строки 3467–3484

```
3469 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(InObject)
3470 Объявляет — Verse::FAbstractVisitor::FReferrerContext* VisitorContext = GetContext();
3471 Объявляет — const Verse::VCell* Referencer = VisitorContext != nullptr && VisitorContext->GetReferrer().IsVerseCell() ? VisitorContext->GetReferrer().AsVerseCell() : nullptr;
3472 Если (ValidateReference(InObject, PermanentPool, FReferenceToken(Referencer), FMemberId(0)))
3474   Объявляет — FReferenceMetadata Metadata(GUObjectArray.ObjectToIndex(InObject));
3475   Объявляет — bool bReachedFirst = TReachabilityProcessor<Options>::HandleValidReference(Context, FImmutableReference{ InObject }, Metadata);
3476   Если (bReachedFirst && bTrackHistory)
3478     Если (Referencer != nullptr)
3480       Вызывает GetContextHistoryReferences(Context, FReferenceToken(Referencer), 0).Add(FGCDirectReference(InObject, FName(ElementName)))
```

<a id="sym-1243477"></a>

## UE::GC::TVerseDebugReachabilityVisitor::VisitAuxNonNull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3486 · function

```
void UE::GC::TVerseDebugReachabilityVisitor::VisitAuxNonNull(void * InAux,const TCHAR * ElementName)
```

Передаёт управление MarkStack.MarkAuxNonNull с аргументами InAux. Сам вызов записан как отдельная инструкция.

AST · строки 3486–3489

```
3488 Вызывает MarkStack.MarkAuxNonNull(InAux)
```

<a id="sym-1243478"></a>

## UE::GC::TVerseDebugReachabilityVisitor::IsMarked

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3491 · function

```
bool UE::GC::TVerseDebugReachabilityVisitor::IsMarked(Verse::VCell * InCell,const TCHAR *)
```

Возвращает результат Verse::FHeap::IsMarked с аргументами InCell. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3491–3494

```
3493 Возвращает Verse::FHeap::IsMarked(InCell)
```

<a id="sym-1243479"></a>

## UE::GC::TVerseDebugReachabilityVisitor::ReportNativeBytes

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3496 · function

```
void UE::GC::TVerseDebugReachabilityVisitor::ReportNativeBytes(size_t Bytes)
```

Передаёт управление MarkStack.ReportNativeBytes с аргументами Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 3496–3499

```
3498 Вызывает MarkStack.ReportNativeBytes(Bytes)
```

<a id="sym-1243480"></a>

## UE::GC::TVerseDebugReachabilityVisitor::MarkNativeStructAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3501 · function

```
void UE::GC::TVerseDebugReachabilityVisitor::MarkNativeStructAsReachable(Verse::VNativeStruct * NativeStruct)
```

Передаёт управление UE::GC::MarkNativeStructAsReachable с аргументами NativeStruct. Сам вызов записан как отдельная инструкция.

AST · строки 3501–3504

```
3503 Вызывает UE::GC::MarkNativeStructAsReachable(NativeStruct)
```

<a id="sym-1243481"></a>

## UE::GC::TReachabilityCollectorBase::MayKill

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3523 · function

```
EKillable UE::GC::TReachabilityCollectorBase::MayKill() const
```

AST · строки 3523–3523

```
3523 Возвращает UE::GC::MayKill<Options>(CurrentOrigin, bAllowEliminatingReferences)
```

<a id="sym-1243482"></a>

## UE::GC::TReachabilityCollectorBase::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3526 · function

```
bool UE::GC::TReachabilityCollectorBase::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3526–3526

```
3526 Возвращает false
```

<a id="sym-1243483"></a>

## UE::GC::TReachabilityCollectorBase::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3527 · function

```
bool UE::GC::TReachabilityCollectorBase::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3527–3527

```
3527 Возвращает false
```

<a id="sym-1243484"></a>

## UE::GC::TReachabilityCollectorBase::NeedsInitialReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3528 · function

```
bool UE::GC::TReachabilityCollectorBase::NeedsInitialReferences() const
```

AST · строки 3528–3533

```
3532 Возвращает !IsParallel(Options)
```

<a id="sym-1243485"></a>

## UE::GC::TReachabilityCollectorBase::AllowEliminatingReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3534 · function

```
void UE::GC::TReachabilityCollectorBase::AllowEliminatingReferences(bool bAllow)
```

Выполняет присваивание bAllowEliminatingReferences из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3534–3534

```
3534 Записывает в bAllowEliminatingReferences значение bAllow
```

<a id="sym-1243486"></a>

## UE::GC::TReachabilityCollectorBase::SetIsProcessingNativeReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3536 · function

```
void UE::GC::TReachabilityCollectorBase::SetIsProcessingNativeReferences(bool bIsNative)
```

AST · строки 3536–3539

```
3538 Записывает в CurrentOrigin значение bIsNative ? EOrigin::Other : EOrigin::Blueprint
```

<a id="sym-1243487"></a>

## UE::GC::TReachabilityCollectorBase::NeedsPropertyReferencer

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3541 · function

```
bool UE::GC::TReachabilityCollectorBase::NeedsPropertyReferencer() const
```

AST · строки 3541–3541

```
3541 Возвращает ENABLE_GC_OBJECT_CHECKS
```

<a id="sym-1243488"></a>

## UE::GC::GetDispatcher

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3554 · function

```
DispatcherType & UE::GC::GetDispatcher(TReachabilityCollector<Options> & Collector,ProcessorType &,FWorkerContext &)
```

Границы Ctags · строки 3554–3554

```
3554 Возвращает Collector.Dispatcher
```

<a id="sym-1243489"></a>

## UE::GC::TReachabilityCollector::TReachabilityCollector

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3557 · function

```
UE::GC::TReachabilityCollector::TReachabilityCollector(ProcessorType &,FWorkerContext & Context)
```

AST · строки 3557–3557

```
3557 Инициализирует — : Dispatcher(Context, *this)
3557 Пустое тело функции.
```

<a id="sym-1243490"></a>

## UE::GC::TReachabilityCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3559 · prototype

```
void UE::GC::TReachabilityCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243527)

<a id="sym-1243491"></a>

## UE::GC::TReachabilityCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3560 · prototype

```
void UE::GC::TReachabilityCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243528)

<a id="sym-1243492"></a>

## UE::GC::TReachabilityCollector::HandleVCellReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3562 · prototype

```
void UE::GC::TReachabilityCollector::HandleVCellReference(Verse::VCell * InCell,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243529)

<a id="sym-1243493"></a>

## UE::GC::TReachabilityCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3565 · function

```
void UE::GC::TReachabilityCollector::AddStableReference(UObject ** Object)
```

AST · строки 3565–3568

```
3567 Вызывает Dispatcher.QueueReference(Dispatcher.Context.GetReferencingObject(), *Object, EMemberlessId::Collector, MayKill())
```

<a id="sym-1243494"></a>

## UE::GC::TReachabilityCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3570 · function

```
void UE::GC::TReachabilityCollector::AddStableReferenceArray(TArray<UObject * > * Objects)
```

AST · строки 3570–3573

```
3572 Вызывает Dispatcher.QueueArray(Dispatcher.Context.GetReferencingObject(), *Objects, EMemberlessId::Collector, MayKill())
```

<a id="sym-1243495"></a>

## UE::GC::TReachabilityCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3575 · function

```
void UE::GC::TReachabilityCollector::AddStableReferenceSet(TSet<UObject * > * Objects)
```

AST · строки 3575–3578

```
3577 Вызывает Dispatcher.QueueSet(Dispatcher.Context.GetReferencingObject(), *Objects, EMemberlessId::Collector, MayKill())
```

<a id="sym-1243496"></a>

## UE::GC::TReachabilityCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3580 · function

```
void UE::GC::TReachabilityCollector::AddStableReference(TObjectPtr<UObject> * Object)
```

AST · строки 3580–3583

```
3582 Вызывает Dispatcher.QueueReference(Dispatcher.Context.GetReferencingObject(), UE::Core::Private::Unsafe::Decay(*Object), ETokenlessId::Collector, MayKill())
```

<a id="sym-1243497"></a>

## UE::GC::TReachabilityCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3585 · function

```
void UE::GC::TReachabilityCollector::AddStableReferenceArray(TArray<TObjectPtr<UObject>> * Objects)
```

AST · строки 3585–3588

```
3587 Вызывает Dispatcher.QueueArray(Dispatcher.Context.GetReferencingObject(), UE::Core::Private::Unsafe::Decay(*Objects), ETokenlessId::Collector, MayKill())
```

<a id="sym-1243498"></a>

## UE::GC::TReachabilityCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3590 · function

```
void UE::GC::TReachabilityCollector::AddStableReferenceSet(TSet<TObjectPtr<UObject>> * Objects)
```

AST · строки 3590–3594

```
3593 Вызывает Dispatcher.QueueSet(Dispatcher.Context.GetReferencingObject(), UE::Core::Private::Unsafe::Decay(*Objects), ETokenlessId::Collector, MayKill())
```

<a id="sym-1243499"></a>

## UE::GC::TReachabilityCollector::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3596 · function

```
bool UE::GC::TReachabilityCollector::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

AST · строки 3596–3600

```
3598 Вызывает Dispatcher.Context.WeakReferences.Add({ *WeakReference, WeakReference, ReferenceOwner })
3599 Возвращает true
```

<a id="sym-1243500"></a>

## UE::GC::TDebugReachabilityProcessor::BeginTimingObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3613 · function

```
void UE::GC::TDebugReachabilityProcessor::BeginTimingObject(UObject * CurrentObject)
```

Передаёт управление UE::GC::GDetailedStats.BeginTimingObject с аргументами CurrentObject. Сам вызов записан как отдельная инструкция.

AST · строки 3613–3616

```
3615 Вызывает UE::GC::GDetailedStats.BeginTimingObject(CurrentObject)
```

<a id="sym-1243501"></a>

## UE::GC::TDebugReachabilityProcessor::UpdateDetailedStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3618 · function

```
void UE::GC::TDebugReachabilityProcessor::UpdateDetailedStats(UObject * CurrentObject)
```

Передаёт управление UE::GC::GDetailedStats.UpdateDetailedStats с аргументами CurrentObject. Сам вызов записан как отдельная инструкция.

AST · строки 3618–3621

```
3620 Вызывает UE::GC::GDetailedStats.UpdateDetailedStats(CurrentObject)
```

<a id="sym-1243502"></a>

## UE::GC::TDebugReachabilityProcessor::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3623 · function

```
void UE::GC::TDebugReachabilityProcessor::LogDetailedStatsSummary()
```

Передаёт управление UE::GC::GDetailedStats.LogDetailedStatsSummary без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3623–3626

```
3625 Вызывает UE::GC::GDetailedStats.LogDetailedStatsSummary()
```

<a id="sym-1243503"></a>

## UE::GC::TDebugReachabilityProcessor::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3628 · function

```
bool UE::GC::TDebugReachabilityProcessor::IsTimeLimitExceeded() const
```

AST · строки 3628–3635

```
3630 Если (IsWithIncrementalReachabilityAnalysis() && bTrackHistory && !bTrackGarbage)
3632   Возвращает GReachabilityState.IsTimeLimitExceeded()
3634 Возвращает false
```

<a id="sym-1243504"></a>

## UE::GC::TDebugReachabilityProcessor::IsWithIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3639 · function

```
bool UE::GC::TDebugReachabilityProcessor::IsWithIncrementalReachabilityAnalysis()
```

AST · строки 3639–3639

```
3639 Возвращает !!(Options & EGCOptions::IncrementalReachability)
```

<a id="sym-1243505"></a>

## UE::GC::TDebugReachabilityProcessor::TDebugReachabilityProcessor

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3641 · function

```
UE::GC::TDebugReachabilityProcessor::TDebugReachabilityProcessor()
```

AST · строки 3641–3645

```
3642 Инициализирует — : bTrackGarbage(GGarbageReferenceTrackingEnabled != 0) , bTrackHistory(FGCHistory::Get().IsActive()) , bForceEnable(GForceEnableDebugGCProcessor != 0)
3645 Пустое тело функции.
```

<a id="sym-1243506"></a>

## UE::GC::TDebugReachabilityProcessor::TracksHistory

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3647 · function

```
bool UE::GC::TDebugReachabilityProcessor::TracksHistory() const
```

AST · строки 3647–3647

```
3647 Возвращает bTrackHistory
```

<a id="sym-1243507"></a>

## UE::GC::TDebugReachabilityProcessor::TracksGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3648 · function

```
bool UE::GC::TDebugReachabilityProcessor::TracksGarbage() const
```

AST · строки 3648–3648

```
3648 Возвращает bTrackGarbage
```

<a id="sym-1243508"></a>

## UE::GC::TDebugReachabilityProcessor::IsForceEnabled

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3649 · function

```
bool UE::GC::TDebugReachabilityProcessor::IsForceEnabled() const
```

AST · строки 3649–3649

```
3649 Возвращает bForceEnable
```

<a id="sym-1243509"></a>

## UE::GC::TDebugReachabilityProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3651 · function

```
FORCENOINLINE void UE::GC::TDebugReachabilityProcessor::HandleTokenStreamObjectReference(FWorkerContext & Context,const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 3651–3685

```
3653 Вызывает UE::GC::GDetailedStats.IncreaseObjectRefStats(Object)
3654 Если (ValidateReference(Object, PermanentPool, FReferenceToken(ReferencingObject), MemberId))
3656   Объявляет — FReferenceMetadata Metadata(GUObjectArray.ObjectToIndex(Object));
3657   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn && Metadata.Has(EInternalObjectFlags::Remote))
3659     Вызывает MakeRemoteHandleReference(Object)
3660     Завершает вызов без значения
3662   Иначе
3662     Если (bAllowReferenceElimination & Metadata.Has(TReachabilityProcessor<Options>::KillFlag))
3664       Если (MayKill<Options>(Origin, bAllowReferenceElimination) == EKillable::Yes)
3666         Вызывает check(IsEliminatingGarbage(Options) || ReferencingObject)
3667         Вызывает checkSlow(Metadata.ObjectItem->GetOwnerIndex() <= 0)
3668         Вызывает KillReference(Object)
3669         Завершает вызов без значения
3671       Иначе
3671         Если (!IsEliminatingGarbage(Options) && bTrackGarbage)
3673           Вызывает check(Origin == EOrigin::Other)
3674           Вызывает HandleGarbageReference(Context, ReferencingObject, Object, MemberId)
3678   Объявляет — bool bReachedFirst = TReachabilityProcessor<Options>::HandleValidReference(Context, FImmutableReference{Object}, Metadata);
3680   Если (bReachedFirst && bTrackHistory)
3682     Вызывает HandleHistoryReference(Context, ReferencingObject, Object, MemberId)
```

<a id="sym-1243510"></a>

## UE::GC::TDebugReachabilityProcessor::HandleTokenStreamVerseCellReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3688 · function

```
void UE::GC::TDebugReachabilityProcessor::HandleTokenStreamVerseCellReference(FWorkerContext & Context,UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin)
```

AST · строки 3688–3709

```
3690 Если (GIsFrankenGCCollecting)
3692   Если (bTrackHistory)
3694     Вызывает HandleHistoryReference(Context, ReferencingObject, Cell, MemberId)
3696   Объявляет — Verse::FMarkStack MarkStack;
3697   Вызывает MarkStack.Mark(Cell)
3698   Если (MarkStack.Num() > 0)
3700     Операция — using VisitorType = TVerseDebugReachabilityVisitor<Options>;
3701     Объявляет — VisitorType Visitor(Context, bTrackHistory, PermanentPool, MarkStack);
3702     Объявляет — typename VisitorType::FReferrerContext VisitorContext(Visitor, FReferenceToken(ReferencingObject));
3703     Цикл с условием — while (Verse::VCell* LocalCell = MarkStack.Pop())
3705       Вызывает LocalCell->VisitReferences(Visitor)
```

<a id="sym-1243511"></a>

## UE::GC::TDebugReachabilityProcessor::HandleGarbageReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3718 · function

```
FORCENOINLINE void UE::GC::TDebugReachabilityProcessor::HandleGarbageReference(FWorkerContext & Context,const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId)
```

AST · строки 3718–3734

```
3720 Объявляет — const UObject* Referencer = ReferencingObject ? ReferencingObject : Context.GetReferencingObject();
3721 Если (IsValid(Referencer))
3723   Если (Referencer != FGCObject::GGCObjectReferencer)
3725     Объявляет — FName PropertyName = GetMemberDebugInfo(Referencer->GetClass()->ReferenceSchema.Get(), MemberId).Name;
3726     Вызывает Context.GarbageReferences.Add(FGarbageReferenceInfo(Referencer, Object, PropertyName))
3728   Иначе
3730     Объявляет — FGCObject* GCObjectReferencer = FGCObject::GGCObjectReferencer->GetCurrentlySerializingObject();
3731     Вызывает Context.GarbageReferences.Add(FGarbageReferenceInfo(GCObjectReferencer, Object))
```

<a id="sym-1243512"></a>

## UE::GC::TDebugReachabilityProcessor::HandleHistoryReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3736 · function

```
FORCENOINLINE void UE::GC::TDebugReachabilityProcessor::HandleHistoryReference(FWorkerContext & Context,const UObject * ReferencingObject,UObject * & Object,FMemberId MemberId)
```

AST · строки 3736–3741

```
3738 Объявляет — const UObject* Referencer = ReferencingObject ? ReferencingObject : Context.GetReferencingObject();
3739 Объявляет — FGCDirectReference Ref(Object, GetReferencerName(Referencer, MemberId));
3740 Вызывает GetContextHistoryReferences(Context, FReferenceToken(Referencer), 0).Add(Ref)
```

<a id="sym-1243513"></a>

## UE::GC::TDebugReachabilityProcessor::HandleHistoryReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3743 · function

```
FORCENOINLINE void UE::GC::TDebugReachabilityProcessor::HandleHistoryReference(FWorkerContext & Context,const UObject * ReferencingObject,::Verse::VCell * Cell,FMemberId MemberId)
```

AST · строки 3743–3748

```
3745 Объявляет — const UObject* Referencer = ReferencingObject ? ReferencingObject : Context.GetReferencingObject();
3746 Объявляет — FGCDirectReference Ref(Cell, GetReferencerName(Referencer, MemberId));
3747 Вызывает GetContextHistoryReferences(Context, FReferenceToken(Referencer), 0).Add(Ref)
```

<a id="sym-1243514"></a>

## UE::GC::TDebugReachabilityCollector::TDebugReachabilityCollector

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3762 · function

```
UE::GC::TDebugReachabilityCollector::TDebugReachabilityCollector(ProcessorType & InProcessor,FWorkerContext & InContext)
```

AST · строки 3762–3762

```
3762 Инициализирует — : Processor(InProcessor), Context(InContext)
3762 Пустое тело функции.
```

<a id="sym-1243515"></a>

## UE::GC::TDebugReachabilityCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3764 · function

```
void UE::GC::TDebugReachabilityCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3764–3778

```
3766 Ветка препроцессора — #if ENABLE_GC_OBJECT_CHECKS
3767   Если (Object && !Object->IsValidLowLevelFast())
3769     Вызывает UE_LOGF(LogGarbage, Fatal, "Invalid object in GC: 0x%016llx, ReferencingObject: %ls, ReferencingProperty: %ls", (int64)(PTRINT)Object, ReferencingObject ? *ReferencingObject->GetFullName() : TEXT("NULL"), ReferencingProperty ? *ReferencingProperty->GetFullName() : TEXT("NULL"))
3776 Вызывает Processor.HandleTokenStreamObjectReference(Context, ReferencingObject, Object, EMemberlessId::Collector, CurrentOrigin, bAllowEliminatingReferences)
3777 Вызывает Context.Stats.AddReferences(1)
```

<a id="sym-1243516"></a>

## UE::GC::TDebugReachabilityCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3780 · function

```
void UE::GC::TDebugReachabilityCollector::HandleObjectReferences(UObject ** Objects,int32 Num,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3780–3786

```
3782 Перебор — for (UObject*& Object : MakeArrayView(Objects, Num))
3784   Вызывает HandleObjectReference(Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1243517"></a>

## UE::GC::TDebugReachabilityCollector::HandleVCellReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3789 · function

```
void UE::GC::TDebugReachabilityCollector::HandleVCellReference(Verse::VCell * Cell,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3789–3793

```
3791 Вызывает Processor.HandleTokenStreamVerseCellReference(Context, const_cast<UObject*>(ReferencingObject), Cell, EMemberlessId::Collector, CurrentOrigin)
3792 Вызывает Context.Stats.AddVerseCells(1)
```

<a id="sym-1243518"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3796 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReference(UObject ** Object)
```

AST · строки 3796–3799

```
3798 Вызывает HandleObjectReference(*Object, Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243519"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3801 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReferenceArray(TArray<UObject * > * Objects)
```

AST · строки 3801–3807

```
3803 Перебор — for (UObject*& Object : *Objects)
3805   Вызывает HandleObjectReference(Object, Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243520"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3809 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReferenceSet(TSet<UObject * > * Objects)
```

AST · строки 3809–3815

```
3811 Перебор — for (UObject*& Object : *Objects)
3813   Вызывает HandleObjectReference(Object, Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243521"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3817 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReference(TObjectPtr<UObject> * Object)
```

AST · строки 3817–3820

```
3819 Вызывает HandleObjectReference(UE::Core::Private::Unsafe::Decay(*Object), Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243522"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3822 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReferenceArray(TArray<TObjectPtr<UObject>> * Objects)
```

AST · строки 3822–3828

```
3824 Перебор — for (TObjectPtr<UObject>& Object : *Objects)
3826   Вызывает HandleObjectReference(UE::Core::Private::Unsafe::Decay(Object), Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243523"></a>

## UE::GC::TDebugReachabilityCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3830 · function

```
void UE::GC::TDebugReachabilityCollector::AddStableReferenceSet(TSet<TObjectPtr<UObject>> * Objects)
```

AST · строки 3830–3836

```
3832 Перебор — for (TObjectPtr<UObject>& Object : *Objects)
3834   Вызывает HandleObjectReference(UE::Core::Private::Unsafe::Decay(Object), Context.GetReferencingObject(), nullptr)
```

<a id="sym-1243524"></a>

## UE::GC::TDebugReachabilityCollector::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3838 · function

```
bool UE::GC::TDebugReachabilityCollector::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

AST · строки 3838–3842

```
3840 Вызывает Context.WeakReferences.Add({ *WeakReference, WeakReference, ReferenceOwner })
3841 Возвращает true
```

<a id="sym-1243525"></a>

## UE::GC::FDebugSchemaStackNode::ToString

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3847 · function

```
FString UE::GC::FDebugSchemaStackNode::ToString() const
```

AST · строки 3847–3865

```
3849 Объявляет — FString Result;
3850 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3851   Цикл — for (const FDebugSchemaStackNode* Node = this; Node; Node = Node->Prev)
3853     Объявляет — FMemberInfo MemberInfo = GetMemberDebugInfo(Node->Schema, Node->Member);
3854     Объявляет — FString MemberInfoString = FString::Printf(TEXT("%s (0x%x)"), *MemberInfo.Name.GetPlainNameString(), MemberInfo.Offset);
3855     Если (!Result.IsEmpty())
3857       Обновляет MemberInfoString операцией += с TEXT(" -> ")
3859     Записывает в Result значение MemberInfoString + Result
3861   Ветка препроцессора — #else
3862     Обновляет Result операцией += с TEXT("Unknown")
3864 Возвращает Result
```

<a id="sym-1243526"></a>

## UE::GC::CheckReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3867 · function

```
void UE::GC::CheckReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3867–3878

```
3869 Ветка препроцессора — #if ENABLE_GC_OBJECT_CHECKS
3870   Если (Object && !Object->IsValidLowLevelFast())
3872     Вызывает UE_LOGF(LogGarbage, Fatal, "Invalid object in GC: 0x%016llx, ReferencingObject: %ls, ReferencingProperty: %ls", (int64)(PTRINT)Object, ReferencingObject ? *ReferencingObject->GetFullName() : TEXT("NULL"), ReferencingProperty ? *ReferencingProperty->GetFullName() : TEXT("NULL"))
```

<a id="sym-1243527"></a>

## UE::GC::TReachabilityCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3881 · function

```
void UE::GC::TReachabilityCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3881–3885

```
3883 Вызывает CheckReference(Object, ReferencingObject, ReferencingProperty)
3884 Вызывает Dispatcher.HandleReferenceDirectly(ReferencingObject, Object, EMemberlessId::Collector, MayKill())
```

<a id="sym-1243528"></a>

## UE::GC::TReachabilityCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3888 · function

```
void UE::GC::TReachabilityCollector::HandleObjectReferences(UObject ** InObjects,int32 ObjectNum,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3888–3907

```
3890 Если (ObjectNum == 0)
3892   Завершает вызов без значения
3895 Объявляет — EKillable Killable = MayKill();
3897 Объявляет — TArrayView<UObject*> Objects(InObjects, ObjectNum);
3898 Перебор — for (UObject*& Object : Objects)
3900   Вызывает CheckReference(Object, ReferencingObject, ReferencingProperty)
3903 Перебор — for (UObject*& Object : Objects)
3905   Вызывает Dispatcher.HandleReferenceDirectly(ReferencingObject, Object, EMemberlessId::Collector, Killable)
```

<a id="sym-1243529"></a>

## UE::GC::TReachabilityCollector::HandleVCellReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3911 · function

```
void UE::GC::TReachabilityCollector::HandleVCellReference(Verse::VCell * Cell,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3911–3914

```
3913 Вызывает Dispatcher.HandleVerseCellDirectly(const_cast<UObject*>(ReferencingObject), Cell, EMemberlessId::Collector, this->CurrentOrigin)
```

<a id="sym-1243530"></a>

## UE::GC::TFastReferenceCollector::ProcessStructs

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3920 · function

```
void UE::GC::TFastReferenceCollector::ProcessStructs(DispatcherType & Dispatcher)
```

AST с фрагментами · строки 3920–3965

```
3922 Если (DispatcherType::bBatching)
3924   Вызывает check(Dispatcher.GetStructBlocks().CanPop())
3925   Объявляет — FStructBlockifier& Blocks = Dispatcher.GetStructBlocks();
3926   Записывает в Dispatcher.Context.ReferencingObject значение nullptr
3928   Тело цикла — do
3930     Объявляет — int32 Num;
3931     Объявляет — FStructArrayBlock* Block = Blocks.PopBlock(/* out */ Num);
3932     Операция — ON_SCOPE_EXIT{ Blocks.FreeBlock(Block); }
3933     Объявляет — FStructArray* ArrayIt = Block->Data;
3934     Объявляет — FStructArray* ArrayEnd = ArrayIt + Num;
3936     Цикл — for (int32 PrefetchIdx = 0; PrefetchIdx < FStructArrayBlock::Lookahead; ++PrefetchIdx)
3938       Вызывает FPlatformMisc::Prefetch(ArrayIt[PrefetchIdx].Data)
3940     Вызывает FPlatformMisc::Prefetch(ArrayIt[0].Schema.GetWords())
3942     Тело цикла — do
3944       Вызывает FPlatformMisc::Prefetch(ArrayIt[FStructArrayBlock::Lookahead].Data)
3945       Вызывает FPlatformMisc::Prefetch(ArrayIt[1].Schema.GetWords())
3947       Объявляет — const FStructArray AoS = *ArrayIt;
3948       Вызывает check(AoS.Num > 0)
3949       Вызывает CheckValid(AoS.Schema)
3950       Вызывает check(AoS.Stride == AoS.Schema.GetStructStride())
3951       Объявляет — uint8* StructIt = AoS.Data;
3952       Объявляет — uint8* StructEnd = AoS.Data + AoS.Num * AoS.Stride;
3953       Объявляет — typename DispatcherType::SchemaStackScopeType SchemaStack(Dispatcher.Context, AoS.Schema);
3954       Тело цикла — do
3956         Вызывает Private::VisitMembers(Dispatcher, AoS.Schema, StructIt, 0)
3957         Обновляет StructIt операцией += с AoS.Stride
3954       Условие продолжения — (StructIt != StructEnd)
3942     Условие продолжения — (++ArrayIt != ArrayEnd)
3928   Условие продолжения — (Blocks.CanPop() || Dispatcher.FlushToStructBlocks())
```

<a id="sym-1243531"></a>

## ShutdownGarbageCollection

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3971 · function

```
AUTORTFM_DISABLE void ShutdownGarbageCollection()
```

AST · строки 3971–3977

```
3973 Вызывает UE::GC::FContextPoolScope().Cleanup()
3974 Ветка препроцессора — #if ENABLE_GC_HISTORY
3975   Вызывает FGCHistory::Get().Cleanup()
```

<a id="sym-1243532"></a>

## FReferenceFinder::FReferenceFinder

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 3980 · function

```
FReferenceFinder::FReferenceFinder(TArray<UObject * > & InObjectArray,UObject * InOuter,bool bInRequireDirectOuter,bool bInShouldIgnoreArchetype,bool bInSerializeRecursively,bool bInShouldIgnoreTransient)
```

AST · строки 3980–4000

```
3981 Инициализирует — : ObjectArray(InObjectArray) , LimitOuter(InOuter) , SerializedProperty(nullptr) , bRequireDirectOuter(bInRequireDirectOuter) , bShouldIgnoreArchetype(bInShouldIgnoreArchetype) , bSerializeRecursively(false) , bShouldIgnoreTransient(bInShouldIgnoreTransient)
3989 Вызывает ObjectSet.Append(MakeArrayView(const_cast<const UObject**>(ObjectArray.GetData()), ObjectArray.Num()))
3990 Записывает в bSerializeRecursively значение bInSerializeRecursively && LimitOuter != NULL
3991 Если (InOuter)
3994   Объявляет — auto OuterLinker = InOuter->GetLinker();
3995   Если (OuterLinker)
3997     Записывает в SerializedProperty значение OuterLinker->GetSerializedProperty()
```

<a id="sym-1243533"></a>

## FReferenceFinder::~FReferenceFinder

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4002 · prototype

```
FReferenceFinder::~FReferenceFinder()
```

Явное объявление · строки 4002–4002

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243534"></a>

## FReferenceFinder::FindReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4004 · function

```
void FReferenceFinder::FindReferences(UObject * Object,UObject * InReferencingObject,FProperty * InReferencingProperty)
```

AST · строки 4004–4013

```
4006 Вызывает check(Object != NULL)
4008 Если (!Object->GetClass()->IsChildOf(UClass::StaticClass()))
4010   Вызывает AddPropertyReferences(Object->GetClass(), Object, InReferencingObject)
4012 Вызывает Object->CallAddReferencedObjects(*this)
```

<a id="sym-1243535"></a>

## FReferenceFinder::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4015 · function

```
void FReferenceFinder::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 4015–4040

```
4018 Если ( InObject != NULL )
4020   Если ( LimitOuter == NULL || (InObject->GetOuter() == LimitOuter || (!bRequireDirectOuter && InObject->IsIn(LimitOuter))) )
4023     Объявляет — UObject* Object = const_cast<UObject*>(InObject);
4025     Объявляет — bool bAlreadyExists;
4026     Вызывает ObjectSet.Add(Object, &bAlreadyExists)
4027     Если (!bAlreadyExists)
4029       Вызывает check(Object->IsValidLowLevel())
4030       Вызывает ObjectArray.Add(Object)
4033       Если (bSerializeRecursively)
4035         Вызывает FindReferences(Object, const_cast<UObject*>(InReferencingObject), const_cast<FProperty*>(InReferencingProperty))
```

<a id="sym-1243536"></a>

## UE::GC::RelinquishVerseHeapAccess

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4052 · function

```
AUTORTFM_DISABLE Verse::FIOContext UE::GC::RelinquishVerseHeapAccess(Verse::FRunningContext RunningContext)
```

Границы Ctags · строки 4052–4057

```
4054 Объявляет — Verse::FIOContext Context = RunningContext.RelinquishAccessForManualStackScanning();
4055 Вызывает Context.SetIsInManuallyEmptyStack(true)
4056 Возвращает Context
```

<a id="sym-1243537"></a>

## UE::GC::AcquireVerseHeapAccess

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4059 · function

```
AUTORTFM_DISABLE Verse::FRunningContext UE::GC::AcquireVerseHeapAccess(Verse::FIOContext Context)
```

Границы Ctags · строки 4059–4063

```
4061 Вызывает Context.SetIsInManuallyEmptyStack(false)
4062 Возвращает Context.AcquireAccessForManualStackScanning()
```

<a id="sym-1243538"></a>

## UE::GC::UpdateFrankenGCMode

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4065 · function

```
AUTORTFM_DISABLE bool UE::GC::UpdateFrankenGCMode()
```

AST · строки 4065–4086

```
4067 Объявляет — bool bNewState = GEnableFrankenGC;
4068 Если (bFrankenGCEnabled != bNewState)
4070   Записывает в bFrankenGCEnabled значение bNewState
4071   Если (bFrankenGCEnabled)
4073     Объявляет — Verse::FRunningContext RunningContext = Verse::FRunningContextPromise{};
4074     Объявляет — Verse::FIOContext Context = RelinquishVerseHeapAccess(RunningContext);
4076     Вызывает Verse::FHeap::EnableExternalControl(Context)
4078     Вызывает AcquireVerseHeapAccess(Context)
4080   Иначе
4082     Вызывает Verse::FHeap::DisableExternalControl()
4085 Возвращает bFrankenGCEnabled
```

<a id="sym-1243539"></a>

## UE::GC::IsFrankenGCEnabled

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4088 · function

```
bool UE::GC::IsFrankenGCEnabled()
```

AST · строки 4088–4091

```
4090 Возвращает GEnableFrankenGC
```

<a id="sym-1243540"></a>

## UE::GC::EnableFrankenGCMode

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4093 · function

```
void UE::GC::EnableFrankenGCMode(bool bEnable)
```

AST · строки 4093–4097

```
4095 Записывает в GEnableFrankenGC значение bEnable
4096 Вызывает UpdateFrankenGCMode()
```

<a id="sym-1243541"></a>

## UE::GC::ShouldFrankenGCRun

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4099 · function

```
bool UE::GC::ShouldFrankenGCRun()
```

AST · строки 4099–4102

```
4101 Возвращает UpdateFrankenGCMode() && Verse::FHeap::IsGCStartPendingExternalSignal()
```

<a id="sym-1243542"></a>

## UE::GC::StartVerseGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4105 · function

```
AUTORTFM_DISABLE void UE::GC::StartVerseGC()
```

AST · строки 4105–4116

```
4107 Вызывает ensure(!bInFrankenGCStartStop && !GIsFrankenGCCollecting)
4108 Записывает в bInFrankenGCStartStop значение true
4109 Записывает в GIsFrankenGCCollecting значение UpdateFrankenGCMode()
4110 Если (GIsFrankenGCCollecting)
4112   Объявляет — Verse::FIOContext Context = Verse::FIOContextPromise{};
4113   Вызывает Verse::FHeap::ExternallySynchronouslyStartGC(Context)
4114   Записывает в VerseCycleRequest значение Verse::FHeap::StartCollectingIfNotCollecting()
```

<a id="sym-1243543"></a>

## UE::GC::StopVerseGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4119 · function

```
AUTORTFM_DISABLE void UE::GC::StopVerseGC()
```

AST · строки 4119–4131

```
4121 Вызывает ensure(bInFrankenGCStartStop)
4122 Записывает в bInFrankenGCStartStop значение false
4123 Если (GIsFrankenGCCollecting)
4125   Объявляет — Verse::FIOContext Context = Verse::FIOContextPromise{};
4126   Вызывает Verse::FHeap::ExternallySynchronouslyTerminateGC(Context)
4127   Вызывает VerseCycleRequest.Wait(Context)
4129   Записывает в GIsFrankenGCCollecting значение false
```

<a id="sym-1243544"></a>

## UE::GC::FRealtimeGC::BeginInitialReferenceCollection

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4162 · function

```
void UE::GC::FRealtimeGC::BeginInitialReferenceCollection(EGCOptions Options)
```

AST · строки 4162–4171

```
4164 Вызывает InitialReferences.Reset()
4166 Если (IsParallel(Options))
4168   Записывает в InitialCollection значение UE::Tasks::Launch(TEXT("CollectInitialReferences"), [&] () { FGCObject::GGCObjectReferencer->AddInitialReferences(InitialReferences); })
```

<a id="sym-1243545"></a>

## UE::GC::FRealtimeGC::BeginInitialReferenceCollection::__anonecbdfbc70402

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4169 · function

```
UE::GC::FRealtimeGC::BeginInitialReferenceCollection::__anonecbdfbc70402()
```

Лямбда AST · строки 4169–4169

```
4169 Захват лямбды — [&]
4169 Вызывает FGCObject::GGCObjectReferencer->AddInitialReferences(InitialReferences)
```

<a id="sym-1243546"></a>

## UE::GC::FRealtimeGC::GetInitialReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4173 · function

```
TConstArrayView<UObject ** > UE::GC::FRealtimeGC::GetInitialReferences(EGCOptions Options)
```

AST · строки 4173–4186

```
4175 Объявляет — const double StartTime = FPlatformTime::Seconds();
4176 Если (IsParallel(Options))
4178   Вызывает InitialCollection.Wait()
4183 Обновляет GGCStats.InitialReferenceCollectionTime операцией += с FPlatformTime::Seconds() - StartTime
4185 Возвращает InitialReferences
```

<a id="sym-1243547"></a>

## UE::GC::FRealtimeGC::CollectReferencesForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4189 · function

```
void UE::GC::FRealtimeGC::CollectReferencesForGC(ProcessorType & Processor,UE::GC::FWorkerContext & Context)
```

AST · строки 4189–4215

```
4191 Операция — using FastReferenceCollector = TFastReferenceCollector<ProcessorType, CollectorType>;
4193 Если (IsParallel(ProcessorType::Options))
4195   Вызывает ProcessAsync([](void* P, FWorkerContext& C) { FastReferenceCollector(*reinterpret_cast<ProcessorType*>(P)).ProcessObjectArray(C); }, &Processor, Context)
4197 Иначе
4199   Если (!GReachabilityState.IsSuspended())
4201     Вызывает GReachabilityState.SetupWorkers(1)
4202     Записывает в GReachabilityState.GetContextArray()[0] значение &Context
4205   Вызывает FastReferenceCollector(Processor).ProcessObjectArray(Context)
4207   Вызывает Context.ResetInitialObjects()
4208   Записывает в Context.InitialNativeReferences значение TConstArrayView<UObject**>()
4209   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
4210     Вызывает Context.ResetInitialNativeStructs()
4213   Вызывает GReachabilityState.CheckIfAnyContextIsSuspended()
```

<a id="sym-1243548"></a>

## UE::GC::FRealtimeGC::CollectReferencesForGC::__anonecbdfbc70502

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4195 · function

```
UE::GC::FRealtimeGC::CollectReferencesForGC::__anonecbdfbc70502(void* P, FWorkerContext& C)
```

Лямбда AST · строки 4195–4195

```
4195 Захват лямбды — []
4195 Вызывает FastReferenceCollector(*reinterpret_cast<ProcessorType*>(P)).ProcessObjectArray(C)
```

<a id="sym-1243549"></a>

## UE::GC::FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4218 · function

```
AUTORTFM_DISABLE void UE::GC::FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal(FWorkerContext & Context)
```

AST · строки 4218–4235

```
4220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PerformReachabilityAnalysisOnObjectsInternal)
4222 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4223   Объявляет — TDebugReachabilityProcessor<Options> DebugProcessor;
4224   Если (DebugProcessor.IsForceEnabled() | //-V792 DebugProcessor.TracksHistory() | DebugProcessor.TracksGarbage() & Stats.bFoundGarbageRef)
4228     Вызывает CollectReferencesForGC<TDebugReachabilityCollector<Options>>(DebugProcessor, Context)
4229     Завершает вызов без значения
4233 Объявляет — TReachabilityProcessor<Options> Processor;
4234 Вызывает CollectReferencesForGC<TReachabilityCollector<Options>>(Processor, Context)
```

<a id="sym-1243550"></a>

## UE::GC::FRealtimeGC::GetGCFunctionIndex

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4238 · function

```
int32 UE::GC::FRealtimeGC::GetGCFunctionIndex(EGCOptions InOptions)
```

AST · строки 4238–4243

```
4240 Возвращает (!!(InOptions & EGCOptions::Parallel)) | (!!(InOptions & EGCOptions::EliminateGarbage) << 1) | (!!(InOptions & EGCOptions::IncrementalReachability) << 2)
```

<a id="sym-1243551"></a>

## UE::GC::FRealtimeGC::FRealtimeGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4247 · function

```
UE::GC::FRealtimeGC::FRealtimeGC()
```

AST · строки 4247–4262

```
4249 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::None)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::None | EGCOptions::None>
4250 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::Parallel | EGCOptions::None)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::Parallel | EGCOptions::None>
4252 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::None | EGCOptions::EliminateGarbage)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::None | EGCOptions::EliminateGarbage>
4253 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::Parallel | EGCOptions::EliminateGarbage)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::Parallel | EGCOptions::EliminateGarbage>
4255 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::None | EGCOptions::IncrementalReachability)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::None | EGCOptions::IncrementalReachability>
4256 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::Parallel | EGCOptions::IncrementalReachability)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::Parallel | EGCOptions::IncrementalReachability>
4258 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::EliminateGarbage | EGCOptions::IncrementalReachability)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::None | EGCOptions::EliminateGarbage | EGCOptions::IncrementalReachability>
4259 Записывает в ReachabilityAnalysisFunctions[GetGCFunctionIndex(EGCOptions::Parallel | EGCOptions::EliminateGarbage | EGCOptions::IncrementalReachability)] значение &FRealtimeGC::PerformReachabilityAnalysisOnObjectsInternal<EGCOptions::Parallel | EGCOptions::EliminateGarbage | EGCOptions::IncrementalReachability>
4261 Вызывает FGCObject::StaticInit()
```

<a id="sym-1243552"></a>

## UE::GC::FRealtimeGC::FMarkClustersArrays::Reserve

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4269 · function

```
bool UE::GC::FRealtimeGC::FMarkClustersArrays::Reserve(const TArray<TGatherIterator<FMarkClustersArrays>,TInlineAllocator<32>> & InGatherResults,FMarkClustersArrays & OutCombinedResults)
```

AST · строки 4269–4281

```
4271 Объявляет — int32 NumKeepClusters = 0;
4272 Объявляет — int32 NumClustersToDissolve = 0;
4273 Перебор — for (const TGatherIterator<FMarkClustersArrays>& It : InGatherResults)
4275   Обновляет NumKeepClusters операцией += с It.Payload.KeepClusters.Num()
4276   Обновляет NumClustersToDissolve операцией += с It.Payload.ClustersToDissolve.Num()
4278 Вызывает OutCombinedResults.KeepClusters.Reserve(OutCombinedResults.KeepClusters.Num() + NumKeepClusters)
4279 Вызывает OutCombinedResults.ClustersToDissolve.Reserve(OutCombinedResults.ClustersToDissolve.Num() + NumClustersToDissolve)
4280 Возвращает (NumKeepClusters + NumClustersToDissolve) > 0
```

<a id="sym-1243553"></a>

## UE::GC::FRealtimeGC::FMarkClustersArrays::Num

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4283 · function

```
int32 UE::GC::FRealtimeGC::FMarkClustersArrays::Num(const FMarkClustersArrays & InArrays)
```

AST · строки 4283–4286

```
4285 Возвращает InArrays.KeepClusters.Num() + InArrays.ClustersToDissolve.Num()
```

<a id="sym-1243554"></a>

## UE::GC::FRealtimeGC::FMarkClustersArrays::Append

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4288 · function

```
void UE::GC::FRealtimeGC::FMarkClustersArrays::Append(const FMarkClustersArrays & InSource,FMarkClustersArrays & OutDest)
```

AST · строки 4288–4292

```
4290 Обновляет OutDest.KeepClusters операцией += с InSource.KeepClusters
4291 Обновляет OutDest.ClustersToDissolve операцией += с InSource.ClustersToDissolve
```

<a id="sym-1243555"></a>

## UE::GC::FRealtimeGC::MarkClusteredObjectsAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4295 · function

```
FORCENOINLINE void UE::GC::FRealtimeGC::MarkClusteredObjectsAsReachable(const EGatherOptions Options,TArray<UObject * > & OutRootObjects)
```

AST · строки 4295–4380

```
4297 Объявляет — using namespace UE::GC;
4298 Объявляет — using namespace UE::GC::Private;
4299 Операция — using FMarkClustersState = TThreadedGather<FMarkClustersArrays, FMarkClustersArrays>;
4301 Объявляет — std::atomic<int32> TotalClusteredObjects = 0;
4302 Объявляет — FMarkClustersState GatherClustersState;
4303 Объявляет — TArray<FUObjectCluster>& ClusterArray = GUObjectClusters.GetClustersUnsafe();
4307 Объявляет — const int32 NumThreads = !!(Options & EGatherOptions::Parallel) ? FMath::Min(GetNumCollectReferenceWorkers(), (ClusterArray.Num() + 1) / 2) : 1;
4308 Вызывает GatherClustersState.Start(Options, ClusterArray.Num(), /* FirstIndex = */ 0, NumThreads)
4309 Объявляет — FMarkClustersState::FThreadIterators& ThreadIterators = GatherClustersState.GetThreadIterators();
4311 Вызывает ParallelFor(TEXT("GC.MarkClusteredObjectsAsReachable"), GatherClustersState.NumWorkerThreads(), 1, [&ThreadIterators, &ClusterArray, &TotalClusteredObjects](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask); FMarkClustersState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; int32 ThisThreadClusteredObjects = 0; while (ThreadState.Index <= ThreadState.LastIndex) { int32 ClusterIndex = ThreadState.Index++; FUObjectCluster& Cluster = ClusterArray[ClusterIndex]; if (Cluster.RootIndex >= 0) { ThisThreadClusteredObjects += Cluster.Objects.Num(); FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Cluster.RootIndex]; if (!RootItem->IsGarbage()) { bool bKeepCluster = RootItem->HasAnyFlags(EInternalObjectFlags_RootFlags) || RootItem->GetRefCount() > 0; if (bKeepCluster) { FGCFlags::FastMarkAsReachableInterlocked_ForGC(RootItem); ThreadState.Payload.KeepClusters.Add(RootItem); } for (int32 ObjectIndex : Cluster.Objects) { FUObjectItem* ClusteredItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex]; FGCFlags::FastMarkAsReachableAndClearReachableInClusterInterlocked_ForGC(ClusteredItem); if (!bKeepCluster && (ClusteredItem->HasAnyFlags(EInternalObjectFlags_RootFlags) || ClusteredItem->GetRefCount() > 0)) { ThreadState.Payload.KeepClusters.Add(RootItem); bKeepCluster = true; } } } else { ThreadState.Payload.ClustersToDissolve.Add(RootItem); } } } TotalClusteredObjects += ThisThreadClusteredObjects; }, (GatherClustersState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
4357 Объявляет — FMarkClustersArrays MarkClustersResults;
4358 Вызывает GatherClustersState.Finish(MarkClustersResults)
4360 Перебор — for (FUObjectItem* ObjectItem : MarkClustersResults.ClustersToDissolve)
4364   Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
4366     Вызывает GUObjectClusters.DissolveClusterAndMarkObjectsAsUnreachable(ObjectItem)
4367     Вызывает GUObjectClusters.SetClustersNeedDissolving()
4371 Перебор — for (FUObjectItem* ObjectItem : MarkClustersResults.KeepClusters)
4373   Вызывает checkSlow(ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
4376   Вызывает MarkReferencedClustersAsReachable<EGCOptions::None>(ObjectItem->GetClusterIndex(), OutRootObjects)
4379 Записывает в GGCStats.NumClusteredObjects значение TotalClusteredObjects.load(std::memory_order_acquire)
```

<a id="sym-1243556"></a>

## UE::GC::FRealtimeGC::MarkClusteredObjectsAsReachable::__anonecbdfbc70602

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4312 · function

```
UE::GC::FRealtimeGC::MarkClusteredObjectsAsReachable::__anonecbdfbc70602(int32 ThreadIndex)
```

Лямбда AST · строки 4312–4355

```
4311 Захват лямбды — [&ThreadIterators, &ClusterArray, &TotalClusteredObjects]
4313 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask)
4314 Объявляет — FMarkClustersState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
4315 Объявляет — int32 ThisThreadClusteredObjects = 0;
4317 Цикл с условием — while (ThreadState.Index <= ThreadState.LastIndex)
4319   Объявляет — int32 ClusterIndex = ThreadState.Index++;
4320   Объявляет — FUObjectCluster& Cluster = ClusterArray[ClusterIndex];
4321   Если (Cluster.RootIndex >= 0)
4323     Обновляет ThisThreadClusteredObjects операцией += с Cluster.Objects.Num()
4325     Объявляет — FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Cluster.RootIndex];
4326     Если (!RootItem->IsGarbage())
4328       Объявляет — bool bKeepCluster = RootItem->HasAnyFlags(EInternalObjectFlags_RootFlags) || RootItem->GetRefCount() > 0;
4329       Если (bKeepCluster)
4331         Вызывает FGCFlags::FastMarkAsReachableInterlocked_ForGC(RootItem)
4332         Вызывает ThreadState.Payload.KeepClusters.Add(RootItem)
4335       Перебор — for (int32 ObjectIndex : Cluster.Objects)
4337         Объявляет — FUObjectItem* ClusteredItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex];
4339         Вызывает FGCFlags::FastMarkAsReachableAndClearReachableInClusterInterlocked_ForGC(ClusteredItem)
4341         Если (!bKeepCluster && (ClusteredItem->HasAnyFlags(EInternalObjectFlags_RootFlags) || ClusteredItem->GetRefCount() > 0))
4343           Вызывает ThreadState.Payload.KeepClusters.Add(RootItem)
4344           Записывает в bKeepCluster значение true
4348     Иначе
4350       Вызывает ThreadState.Payload.ClustersToDissolve.Add(RootItem)
4354 Обновляет TotalClusteredObjects операцией += с ThisThreadClusteredObjects
```

<a id="sym-1243557"></a>

## UE::GC::FRealtimeGC::MarkRootObjectsAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4382 · function

```
FORCENOINLINE void UE::GC::FRealtimeGC::MarkRootObjectsAsReachable(const EGatherOptions Options,const EObjectFlags KeepFlags,TArray<UObject * > & OutRootObjects)
```

AST с фрагментами · строки 4382–4460

```
4384 Объявляет — using namespace UE::GC;
4385 Объявляет — using namespace UE::GC::Private;
4386 Операция — using FMarkRootsState = TThreadedGather<TArray<UObject*>>;
4388 Объявляет — FMarkRootsState MarkRootsState;
4391 Вызывает GRootsMutex.Lock()
4392 Вызывает ProcessDirtyRootsNoLock()
4393 Объявляет — TArray<int32> RootsArray(GRoots.Array());
4394 Вызывает GRootsMutex.Unlock()
4395 Вызывает MarkRootsState.Start(Options, RootsArray.Num())
4396 Объявляет — FMarkRootsState::FThreadIterators& ThreadIterators = MarkRootsState.GetThreadIterators();
4398 Вызывает ParallelFor(TEXT("GC.MarkRootObjectsAsReachable"), MarkRootsState.NumWorkerThreads(), 1, [&ThreadIterators, &RootsArray](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask); FMarkRootsState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; while (ThreadState.Index <= ThreadState.LastIndex) { FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[RootsArray[ThreadState.Index++]]; UObject* Object = static_cast<UObject*>(RootItem->GetObject()); // IsValidLowLevel is extremely slow in this loop so only do it in debug checkSlow(Object->IsValidLowLevel()); #if DO_GUARD_SLOW // We cannot mark Root objects as Garbage. checkCode(if (RootItem->HasAllFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::RootSet)) { UE_LOGF(LogGarbage, Fatal, "Object %ls is part of root set though has been marked as Garbage!", *Object->GetFullName()); }); #endif FGCFlags::FastMarkAsReachableInterlocked_ForGC(RootItem); ThreadState.Payload.Add(Object); } }, (MarkRootsState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
4421 Операция — using FMarkObjectsState = TThreadedGather<TArray<UObject*>>;
4422 Объявляет — FMarkObjectsState MarkObjectsState;
4425 Если (KeepFlags != RF_NoFlags)
4427   Вызывает MarkObjectsState.Start(Options, GUObjectArray.GetObjectArrayNum(), GUObjectArray.GetFirstGCIndex())
4429   Объявляет — FMarkObjectsState::FThreadIterators& ThreadIterators = MarkObjectsState.GetThreadIterators();
4430   Вызывает ParallelFor(TEXT("GC.SlowMarkObjectAsReachable"), MarkObjectsState.NumWorkerThreads(), 1, [&ThreadIterators, &KeepFlags](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask); FMarkObjectsState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; const bool bWithGarbageElimination = UObject::IsGarbageEliminationEnabled(); while (ThreadState.Index <= ThreadState.LastIndex) { FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ThreadState.Index++]; UObject* Object = static_cast<UObject*>(ObjectItem->GetObject()); if (Object && !ObjectItem->HasAnyFlags(EInternalObjectFlags_RootFlags) && // It may be counter intuitive to reject roots but these are tracked with GRoots and have already been marked and added !(bWithGarbageElimination && ObjectItem->IsGarbage()) && Object->HasAnyFlags(KeepFlags)) // Garbage elimination works regardless of KeepFlags { // IsValidLowLevel is extremely slow in this loop so only do it in debug checkSlow(Object->IsValidLowLevel()); FGCFlags::FastMarkAsReachableInterlocked_ForGC(ObjectItem); ThreadState.Payload.Add(Object); } } }, (MarkObjectsState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
4455 Вызывает OutRootObjects.Reserve(OutRootObjects.Num() + MarkRootsState.NumGathered() + MarkObjectsState.NumGathered() + ObjectLookahead)
4456 Вызывает MarkRootsState.Finish(OutRootObjects)
4457 Вызывает MarkObjectsState.Finish(OutRootObjects)
4459 Записывает в GGCStats.NumRoots значение OutRootObjects.Num()
```

<a id="sym-1243558"></a>

## UE::GC::FRealtimeGC::MarkRootObjectsAsReachable::__anonecbdfbc70702

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4399 · function

```
UE::GC::FRealtimeGC::MarkRootObjectsAsReachable::__anonecbdfbc70702(int32 ThreadIndex)
```

Лямбда AST с фрагментами · строки 4399–4418

```
4398 Захват лямбды — [&ThreadIterators, &RootsArray]
4400 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask)
4401 Объявляет — FMarkRootsState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
4403 Цикл с условием — while (ThreadState.Index <= ThreadState.LastIndex)
4405   Объявляет — FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[RootsArray[ThreadState.Index++]];
4406   Объявляет — UObject* Object = static_cast<UObject*>(RootItem->GetObject());
4409   Вызывает checkSlow(Object->IsValidLowLevel())
4410   Ветка препроцессора — #if DO_GUARD_SLOW
4412     Вызывает checkCode(if (RootItem->HasAllFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::RootSet)) { UE_LOGF(LogGarbage, Fatal, "Object %ls is part of root set though has been marked as Garbage!", *Object->GetFullName()); })
4415   Вызывает FGCFlags::FastMarkAsReachableInterlocked_ForGC(RootItem)
4416   Вызывает ThreadState.Payload.Add(Object)
```

<a id="sym-1243559"></a>

## UE::GC::FRealtimeGC::MarkRootObjectsAsReachable::__anonecbdfbc70802

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4431 · function

```
UE::GC::FRealtimeGC::MarkRootObjectsAsReachable::__anonecbdfbc70802(int32 ThreadIndex)
```

Лямбда AST · строки 4431–4451

```
4430 Захват лямбды — [&ThreadIterators, &KeepFlags]
4432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MarkClusteredObjectsAsReachableTask)
4433 Объявляет — FMarkObjectsState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
4434 Объявляет — const bool bWithGarbageElimination = UObject::IsGarbageEliminationEnabled();
4436 Цикл с условием — while (ThreadState.Index <= ThreadState.LastIndex)
4438   Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ThreadState.Index++];
4439   Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
4440   Если (Object && !ObjectItem->HasAnyFlags(EInternalObjectFlags_RootFlags) && // It may be counter intuitive to reject roots but these are tracked with GRoots and have already been marked and added !(bWithGarbageElimination && ObjectItem->IsGarbage()) && Object->HasAnyFlags(KeepFlags))
4445     Вызывает checkSlow(Object->IsValidLowLevel())
4447     Вызывает FGCFlags::FastMarkAsReachableInterlocked_ForGC(ObjectItem)
4448     Вызывает ThreadState.Payload.Add(Object)
```

<a id="sym-1243560"></a>

## UE::GC::FRealtimeGC::ResetReachabilityFlags

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4462 · function

```
void UE::GC::FRealtimeGC::ResetReachabilityFlags(const EGatherOptions Options)
```

AST · строки 4462–4490

```
4464 Объявляет — using namespace UE::GC;
4465 Объявляет — using namespace UE::GC::Private;
4467 Операция — using FMarkObjectsState = TThreadedGather<TArray<UObject*>>;
4468 Объявляет — FMarkObjectsState MarkObjectsState;
4470 Вызывает MarkObjectsState.Start(Options, GUObjectArray.GetObjectArrayNum(), GUObjectArray.GetFirstGCIndex())
4473 Объявляет — FMarkObjectsState::FThreadIterators& ThreadIterators = MarkObjectsState.GetThreadIterators();
4474 Вызывает ParallelFor(TEXT("GC.ResetReachabilityFlags"), MarkObjectsState.NumWorkerThreads(), 1, [&ThreadIterators](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(ResetReachabilityFlagsTask); FMarkObjectsState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; for (; ThreadState.Index <= ThreadState.LastIndex; ++ThreadState.Index) { FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ThreadState.Index]; if (ObjectItem->GetObject()) { FGCFlags::SetMaybeUnreachable_ForGC(ObjectItem); } } }, (MarkObjectsState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
4488 Объявляет — TArray<UObject*> Unused;
4489 Вызывает MarkObjectsState.Finish(Unused)
```

<a id="sym-1243561"></a>

## UE::GC::FRealtimeGC::ResetReachabilityFlags::__anonecbdfbc70902

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4475 · function

```
UE::GC::FRealtimeGC::ResetReachabilityFlags::__anonecbdfbc70902(int32 ThreadIndex)
```

Лямбда AST · строки 4475–4486

```
4474 Захват лямбды — [&ThreadIterators]
4476 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResetReachabilityFlagsTask)
4477 Объявляет — FMarkObjectsState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
4478 Цикл — for (; ThreadState.Index <= ThreadState.LastIndex; ++ThreadState.Index)
4480   Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ThreadState.Index];
4481   Если (ObjectItem->GetObject())
4483     Вызывает FGCFlags::SetMaybeUnreachable_ForGC(ObjectItem)
```

<a id="sym-1243562"></a>

## UE::GC::FRealtimeGC::MarkObjectsAsUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4495 · function

```
FORCENOINLINE void UE::GC::FRealtimeGC::MarkObjectsAsUnreachable(const EObjectFlags KeepFlags)
```

AST · строки 4495–4522

```
4497 Объявляет — using namespace UE::GC;
4498 Объявляет — using namespace UE::GC::Private;
4500 Объявляет — EGatherOptions GatherOptions = GetObjectGatherOptions();
4503 Если (const bool bInitialMark = !Stats.bFoundGarbageRef)
4506   Вызывает FGCFlags::SwapReachableAndMaybeUnreachable()
4508 Иначе
4512   Вызывает ResetReachabilityFlags(GatherOptions)
4516 Вызывает GObjectCountDuringLastMarkPhase.Set(GUObjectArray.GetObjectArrayNumMinusAvailable() - GUObjectArray.GetFirstGCIndex())
4520 Вызывает MarkClusteredObjectsAsReachable(GatherOptions, InitialObjects)
4521 Вызывает MarkRootObjectsAsReachable(GatherOptions, KeepFlags, InitialObjects)
```

<a id="sym-1243563"></a>

## UE::GC::FRealtimeGC::ConditionallyAddBarrierReferencesToHistory

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4526 · function

```
void UE::GC::FRealtimeGC::ConditionallyAddBarrierReferencesToHistory(FWorkerContext & Context)
```

AST · строки 4526–4540

```
4528 Ветка препроцессора — #if !UE_BUILD_SHIPPING && ENABLE_GC_HISTORY
4529   Если (FGCHistory::Get().IsActive())
4531     Объявляет — static const FName NAME_Barrier = FName("Barrier");
4533     Объявляет — TArray<FGCDirectReference>& DirectReferences = GetContextHistoryReferences(Context, FReferenceToken(FGCHistory::Get().GetBarrierObject()), InitialObjects.Num());
4534     Перебор — for (UObject* BarrierObject : InitialObjects)
4536       Вызывает DirectReferences.Add(FGCDirectReference(BarrierObject, NAME_Barrier))
```

<a id="sym-1243564"></a>

## UE::GC::FRealtimeGC::StartReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4542 · function

```
void UE::GC::FRealtimeGC::StartReachabilityAnalysis(EObjectFlags KeepFlags,const EGCOptions Options)
```

AST · строки 4542–4570

```
4544 Вызывает BeginInitialReferenceCollection(Options)
4547 Вызывает GObjectCountDuringLastMarkPhase.Reset()
4549 Вызывает InitialObjects.Reset()
4550 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
4551   Вызывает InitialNativeStructs.Reset()
4555 Если (FPlatformProperties::RequiresCookedData() && GUObjectArray.IsDisregardForGC(FGCObject::GGCObjectReferencer))
4557   Вызывает InitialObjects.Add(FGCObject::GGCObjectReferencer)
4561 Объявляет — const double StartTime = FPlatformTime::Seconds();
4562 Вызывает MarkObjectsAsUnreachable(KeepFlags)
4563 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
4564 Если (!Stats.bFoundGarbageRef)
4566   Записывает в GGCStats.MarkObjectsAsUnreachableTime значение ElapsedTime
4568 Вызывает UE_LOGF(LogGarbage, Verbose, "%f ms for MarkObjectsAsUnreachable Phase (%d Objects To Serialize)", ElapsedTime * 1000, InitialObjects.Num())
```

<a id="sym-1243565"></a>

## UE::GC::FRealtimeGC::PerformReachabilityAnalysisPass

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4572 · function

```
void UE::GC::FRealtimeGC::PerformReachabilityAnalysisPass(const EGCOptions Options)
```

AST · строки 4572–4634

```
4574 Объявляет — FContextPoolScope Pool;
4575 Объявляет — FWorkerContext* Context = nullptr;
4577 Если (!GReachabilityState.IsSuspended())
4579   Записывает в Context значение Pool.AllocateFromPool()
4580   Записывает в Context->InitialNativeReferences значение GetInitialReferences(Options)
4582 Иначе
4584   Записывает в Context значение GReachabilityState.GetContextArray()[0]
4585   Записывает в Context->bDidWork значение false
4586   Вызывает InitialObjects.Reset()
4587   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
4588     Вызывает InitialNativeStructs.Reset()
4592 Если (!Private::GReachableObjects.IsEmpty())
4595   Вызывает Private::GReachableObjects.PopAllAndEmpty(InitialObjects)
4596   Обновляет GGCStats.NumBarrierObjects операцией += с InitialObjects.Num()
4597   Вызывает UE_LOGF(LogGarbage, Verbose, "Adding %d object(s) marker by GC barrier to the list of objects to process", InitialObjects.Num())
4598   Вызывает ConditionallyAddBarrierReferencesToHistory(*Context)
4600 Если (!Private::GReachableClusters.IsEmpty())
4603   Объявляет — TArray<FUObjectItem*> KeepClusterRefs;
4604   Вызывает Private::GReachableClusters.PopAllAndEmpty(KeepClusterRefs)
4605   Перебор — for (FUObjectItem* ObjectItem : KeepClusterRefs)
4608     Вызывает MarkReferencedClustersAsReachable<EGCOptions::None>(ObjectItem->GetClusterIndex(), InitialObjects)
4611 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
4612   Если (!Private::GReachableNativeStructs.IsEmpty())
4615     Вызывает V_DIE_UNLESS(GIsFrankenGCCollecting)
4616     Вызывает Private::GReachableNativeStructs.PopAllAndEmpty(InitialNativeStructs)
4620 Вызывает Context->SetInitialObjectsUnpadded(InitialObjects)
4621 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
4622   Вызывает Context->SetInitialNativeStructs(InitialNativeStructs)
4625 Вызывает PerformReachabilityAnalysisOnObjects(Context, Options)
4627 Если (!GReachabilityState.IsSuspended())
4629   Вызывает GReachabilityState.ResetWorkers()
4630   Вызывает Stats.AddStats(Context->Stats)
4631   Вызывает GReachabilityState.UpdateStats(Context->Stats)
4632   Вызывает Pool.ReturnToPool(Context)
```

<a id="sym-1243566"></a>

## UE::GC::FRealtimeGC::PerformReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4643 · function

```
void UE::GC::FRealtimeGC::PerformReachabilityAnalysis(EObjectFlags KeepFlags,const EGCOptions Options)
```

AST с фрагментами · строки 4643–4704

```
4645 Вызывает LLM_SCOPE(ELLMTag::GC)
4647 Объявляет — const bool bIsGarbageTracking = !GReachabilityState.IsSuspended() && Stats.bFoundGarbageRef;
4649 Если (!GReachabilityState.IsSuspended())
4651   Вызывает StartReachabilityAnalysis(KeepFlags, Options)
4653   Вызывает StartVerseGC()
4657 Объявляет — const double StartTime = FPlatformTime::Seconds();
4659 Цикл с условием — while (true)
4661   Вызывает PerformReachabilityAnalysisPass(Options)
4663   Если (GReachabilityState.IsSuspended())
4668     Если (EnumHasAnyFlags(Options, EGCOptions::IncrementalReachability) && GReachabilityState.IsTimeLimitExceeded())
4670       Выходит из ближайшего цикла или switch — break;
4673   Иначе
4673     Если (Private::GReachableObjects.IsEmpty() && Private::GReachableClusters.IsEmpty() #if WITH_VERSE_VM || defined(__INTELLISENSE__) && Private::GReachableNativeStructs.IsEmpty() #endif )
4682       Вызывает StopVerseGC()
4683       Выходит из ближайшего цикла или switch — break;
4687 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
4688 Если (!bIsGarbageTracking)
4690   Обновляет GGCStats.ReferenceCollectionTime операцией += с ElapsedTime
4692 Вызывает UE_LOGF(LogGarbage, Verbose, "%f ms for Reachability Analysis", ElapsedTime * 1000)
4695 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Allowing external systems to add object roots. This can't be done through AddReferencedObjects // because it may require tracing objects (via FGarbageCollectionTracer) multiple times if (!GReachabilityState.IsSuspended())
4700 Объявляет — const double StartTime = FPlatformTime::Seconds();
4701 Обновляет GGCStats.TraceExternalRootsTime операцией += с FPlatformTime::Seconds() - StartTime
4703 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1243567"></a>

## UE::GC::FRealtimeGC::PerformReachabilityAnalysisOnObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4706 · function

```
void UE::GC::FRealtimeGC::PerformReachabilityAnalysisOnObjects(FWorkerContext * Context,EGCOptions Options)
```

AST с фрагментами · строки 4706–4709

```
4708 Вызывает (this->*ReachabilityAnalysisFunctions[GetGCFunctionIndex(Options)])(*Context)
```

<a id="sym-1243568"></a>

## ShouldForceSingleThreadedGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4727 · function

```
bool ShouldForceSingleThreadedGC()
```

AST с фрагментами · строки 4727–4738

```
4731 Объявляет — const bool bForceSingleThreadedGC = !FApp::ShouldUseThreadingForPerformance() || !FPlatformProcess::SupportsMultithreading() || #if PLATFORM_SUPPORTS_MULTITHREADED_GC (FPlatformMisc::NumberOfCores() < 2 || GAllowParallelGC == 0 || PERF_DETAILED_PER_CLASS_GC_STATS);
4734 Операция — #else //PLATFORM_SUPPORTS_MULTITHREADED_GC
4735 Операция — true
4736 Операция — #endif //PLATFORM_SUPPORTS_MULTITHREADED_GC
4737 Возвращает bForceSingleThreadedGC
```

<a id="sym-1243569"></a>

## AcquireGCLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4740 · function

```
void AcquireGCLock()
```

AST · строки 4740–4750

```
4742 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AcquireGCLock)
4743 Объявляет — const double StartTime = FPlatformTime::Seconds();
4744 Вызывает FGCCSyncObject::Get().GCLock()
4745 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
4746 Если (FPlatformProperties::RequiresCookedData() && ElapsedTime > 0.001)
4748   Вызывает UE_LOGF(LogGarbage, Warning, "%f ms for acquiring GC lock", ElapsedTime * 1000)
```

<a id="sym-1243570"></a>

## ReleaseGCLock

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4752 · function

```
void ReleaseGCLock()
```

AST · строки 4752–4755

```
4754 Вызывает FGCCSyncObject::Get().GCUnlock()
```

<a id="sym-1243571"></a>

## IncrementalDestroyGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4757 · prototype

```
bool IncrementalDestroyGarbage(bool bUseTimeLimit,double TimeLimit)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243575)

<a id="sym-1243572"></a>

## IncrementalPurgeGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4768 · function

```
void IncrementalPurgeGarbage(bool bUseTimeLimit,double TimeLimit)
```

AST · строки 4768–4878

```
4770 Объявляет — using namespace UE::GC;
4771 Объявляет — using namespace UE::GC::Private;
4773 Если (GExitPurge)
4775   Записывает в GObjPurgeIsRequired значение true
4776   Вызывает GUObjectArray.DisableDisregardForGC()
4777   Записывает в GObjCurrentPurgeObjectIndexNeedsReset значение true
4780 Если (!GObjPurgeIsRequired && !GObjIncrementalPurgeIsInProgress)
4782   Завершает вызов без значения
4785 Если (AutoRTFM::IsTransactional())
4788   Вызывает UE_LOGF(LogGarbage, Log, "IncrementalPurgeGarbage: skipping garbage collection because an AutoRTFM transaction is active.")
4789   Завершает вызов без значения
4792 Вызывает AutoRTFM::UnreachableIfTransactional()
4794 Вызывает SCOPED_NAMED_EVENT(IncrementalPurgeGarbage, FColor::Red)
4795 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("IncrementalPurgeGarbage"), STAT_IncrementalPurgeGarbage, STATGROUP_GC)
4796 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(GarbageCollection)
4798 Объявляет — bool bCompleted = false;
4800 Объявляет — struct FResetPurgeProgress { bool& bCompletedRef; FResetPurgeProgress(bool& bInCompletedRef) : bCompletedRef(bInCompletedRef) { // Incremental purge is now in progress. GObjIncrementalPurgeIsInProgress = true; } ~FResetPurgeProgress() { if (bCompletedRef) { GObjIncrementalPurgeIsInProgress = false; } } } ResetPurgeProgress(bCompleted);
4820 Если (!GObjPurgeIsRequired)
4822   Вызывает FMemory::Trim()
4823   Записывает в bCompleted значение true
4825 Иначе
4828   Объявляет — TGuardValue GuardIsGarbageCollecting(GIsGarbageCollecting, true);
4831   Записывает в GCStartTime значение FPlatformTime::Seconds()
4832   Объявляет — bool bTimeLimitReached = false;
4834   Если (IsIncrementalUnhashPending())
4836     Записывает в bTimeLimitReached значение UnhashUnreachableObjects(bUseTimeLimit, TimeLimit)
4838     Если (GUnreachableObjectIndex >= GUnreachableObjects.Num())
4840       Вызывает FScopedCBDProfile::DumpProfile()
4844   Если (!bTimeLimitReached)
4846     Записывает в bCompleted значение IncrementalDestroyGarbage(bUseTimeLimit, TimeLimit)
4849   Если (bCompleted)
4853     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastPostPurgeGarbage)
4854     Вызывает FCoreUObjectDelegates::GetPostPurgeGarbageDelegate().Broadcast()
4858   Записывает в bCompleted значение bCompleted && !bUseTimeLimit
4860   Если (bUseTimeLimit)
4863     Обновляет GGCStats.TotalTime операцией += с FPlatformTime::Seconds() - GCStartTime
4866 Записывает в GGCStats.bInProgress значение !bCompleted
4868 Если (bCompleted && bUseTimeLimit)
4871   Вызывает FCoreUObjectDelegates::GarbageCollectComplete.Broadcast()
4872   Если (GDumpGCAnalyticsToLog)
4874     Вызывает GGCStats.DumpToLog()
4876   Вызывает TRACE_END_REGION(TEXT("GarbageCollection"))
```

<a id="sym-1243573"></a>

## IncrementalPurgeGarbage::FResetPurgeProgress::FResetPurgeProgress

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4803 · function

```
IncrementalPurgeGarbage::FResetPurgeProgress::FResetPurgeProgress(bool & bInCompletedRef)
```

AST · строки 4803–4808

```
4804 Инициализирует — : bCompletedRef(bInCompletedRef)
4807 Записывает в GObjIncrementalPurgeIsInProgress значение true
```

<a id="sym-1243574"></a>

## IncrementalPurgeGarbage::FResetPurgeProgress::~FResetPurgeProgress

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4809 · function

```
IncrementalPurgeGarbage::FResetPurgeProgress::~FResetPurgeProgress()
```

AST · строки 4809–4815

```
4811 Если (bCompletedRef)
4813   Записывает в GObjIncrementalPurgeIsInProgress значение false
```

<a id="sym-1243575"></a>

## IncrementalDestroyGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 4913 · function

```
bool IncrementalDestroyGarbage(bool bUseTimeLimit,double TimeLimit)
```

AST с фрагментами · строки 4913–5244

```
4915 Объявляет — using namespace UE::GC::Private;
4917 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IncrementalDestroyGarbage)
4919 Объявляет — bool bCompleted = false;
4920 Объявляет — bool bTimeLimitReached = false;
4923 Объявляет — const double IncrementalDestroyGarbageStartTime = FPlatformTime::Seconds();
4924 Объявляет — double LastTimeoutWarningTime = IncrementalDestroyGarbageStartTime;
4929 Объявляет — const int32 TimeLimitEnforcementGranularityForDestroy = GIncrementalBeginDestroyGranularity;
4932 Объявляет — TGuardValue GuardIsGarbageCollecting(GIsGarbageCollecting, true);
4934 Если ( !GObjFinishDestroyHasBeenRoutedToAllObjects && !bTimeLimitReached )
4936   Вызывает check(GUnreachableObjectIndex >= GUnreachableObjects.Num())
4941   Объявляет — int32 TimeLimitTimePollCounter = 0;
4942   Объявляет — int32 FinishDestroyTimePollCounter = 0;
4944   Если (GObjCurrentPurgeObjectIndexNeedsReset)
4946     Записывает в GObjCurrentPurgeObjectIndex значение 0
4947     Записывает в GObjCurrentPurgeObjectIndexNeedsReset значение false
4951   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalFinishDestroy)
4952   Цикл с условием — while (GObjCurrentPurgeObjectIndex < GUnreachableObjects.Num())
4954     Объявляет — FUObjectItem* ObjectItem = GUnreachableObjects[GObjCurrentPurgeObjectIndex].ObjectItem;
4955     Вызывает checkSlow(ObjectItem)
4959     Вызывает check(!FGCFlags::IsReachable_ForGC(ObjectItem) && FGCFlags::IsMaybeUnreachable_ForGC(ObjectItem))
4960     Если (ObjectItem->IsUnreachable())
4962       Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
4964       Вызывает checkf( Object->HasAnyFlags( RF_BeginDestroyed ) && !Object->HasAnyFlags( RF_FinishDestroyed ), TEXT("Invalid UObject destroy flags: 0x%08X%hs%hs"), Object->GetFlags(), Object->HasAnyFlags( RF_BeginDestroyed ) ? "" : ", RF_BeginDestroyed is not set", Object->HasAnyFlags( RF_FinishDestroyed ) ? ", RF_FinishDestroyed is already set" : "")
4970       Если (Object->IsReadyForFinishDestroy())
4972         Вызывает UE::GC::GDetailedStats.IncPurgeCount(Object)
4974         Вызывает Object->ConditionalFinishDestroy()
4976       Иначе
4984         Вызывает GGCObjectsPendingDestruction.Add(Object)
4985         Операция — GGCObjectsPendingDestructionCount++
4991     Операция — ++GObjCurrentPurgeObjectIndex
4994     Объявляет — const bool bPollTimeLimit = ((TimeLimitTimePollCounter++) % TimeLimitEnforcementGranularityForDestroy == 0);
4995     Если ( bUseTimeLimit && bPollTimeLimit && ((FPlatformTime::Seconds() - GCStartTime) > TimeLimit) )
4997       Записывает в bTimeLimitReached значение true
4998       Выходит из ближайшего цикла или switch — break;
5004   Если (GObjCurrentPurgeObjectIndex >= GUnreachableObjects.Num())
5006     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalFinishDestroyDeferred)
5007     Объявляет — double MaxTimeForFinishDestroy = double(GMaxTimeForFinishDestroyGC);
5008     Объявляет — bool bFinishDestroyTimeExtended = false;
5009     Объявляет — FString FirstObjectNotReadyWhenTimeExtended;
5010     Объявляет — int32 StartObjectsPendingDestructionCount = GGCObjectsPendingDestructionCount;
5014     Объявляет — int32 LastLoopObjectsPendingDestructionCount = GGCObjectsPendingDestructionCount;
5015     Цикл с условием — while( GGCObjectsPendingDestructionCount > 0 )
5019       Если (GAllowSkipDestroyGarbage && GSkipDestroyGarbage.load(std::memory_order_relaxed))
5021         Вызывает UE_LOGF(LogGarbage, Warning, "Not destroying garbage because GAllowSkipDestroyGarbage==1 && GSkipDestroyGarbage==1 (outer loop)")
5022         Выходит из ближайшего цикла или switch — break;
5025       Объявляет — int32 AmortizeSkipDestroyGarbage = 0;
5026       Объявляет — int32 CurPendingObjIndex = 0;
5027       Цикл с условием — while (CurPendingObjIndex < GGCObjectsPendingDestructionCount)
5031         Если (GAllowSkipDestroyGarbage && ((AmortizeSkipDestroyGarbage++ % 100) == 0) && GSkipDestroyGarbage.load(std::memory_order_relaxed))
5033           Вызывает UE_LOGF(LogGarbage, Warning, "Not destroying garbage because GAllowSkipDestroyGarbage==1 && GSkipDestroyGarbage==1 (per obj loop)")
5034           Выходит из ближайшего цикла или switch — break;
5038         Объявляет — UObject* Object = GGCObjectsPendingDestruction[ CurPendingObjIndex ];
5041         Вызывает check( Object != nullptr && Object->IsUnreachable() )
5044         Вызывает checkf( Object->HasAnyFlags( RF_BeginDestroyed ) && !Object->HasAnyFlags( RF_FinishDestroyed ), TEXT("Invalid UObject destroy flags: 0x%08X%hs%hs"), Object->GetFlags(), Object->HasAnyFlags( RF_BeginDestroyed ) ? "" : ", RF_BeginDestroyed is not set", Object->HasAnyFlags( RF_FinishDestroyed ) ? ", RF_FinishDestroyed is already set" : "")
5050         Если ( Object->IsReadyForFinishDestroy() )
5052           Вызывает UE::GC::GDetailedStats.IncPurgeCount(Object)
5054           Вызывает Object->ConditionalFinishDestroy()
5060           Записывает в GGCObjectsPendingDestruction[ CurPendingObjIndex ] значение GGCObjectsPendingDestruction[ GGCObjectsPendingDestructionCount - 1 ]
5063           Операция — GGCObjectsPendingDestructionCount--
5066         Иначе
5069           Операция — CurPendingObjIndex++
5073         Объявляет — const bool bPollTimeLimit = ((TimeLimitTimePollCounter++) % TimeLimitEnforcementGranularityForDestroy == 0);
5074         Если ( bUseTimeLimit && bPollTimeLimit && ((FPlatformTime::Seconds() - GCStartTime) > TimeLimit) )
5076           Записывает в bTimeLimitReached значение true
5077           Выходит из ближайшего цикла или switch — break;
5081       Если ( bUseTimeLimit )
5086         Выходит из ближайшего цикла или switch — break;
5088       Иначе
5088         Если ( GGCObjectsPendingDestructionCount > 0 )
5090           Если (FPlatformProperties::RequiresCookedData())
5092             Объявляет — const bool bPollTimeLimit = ((FinishDestroyTimePollCounter++) % TimeLimitEnforcementGranularityForDestroy == 0);
5093             Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_ANDROID
5094               Если (bPollTimeLimit && !bFinishDestroyTimeExtended && (FPlatformTime::Seconds() - GCStartTime) > MaxTimeForFinishDestroy )
5096                 Записывает в MaxTimeForFinishDestroy значение GAdditionalFinishDestroyTimeGC
5097                 Записывает в bFinishDestroyTimeExtended значение true
5098                 Ветка препроцессора — #if USE_HITCH_DETECTION
5099                   Записывает в GHitchDetected значение true
5101                 Записывает в FirstObjectNotReadyWhenTimeExtended значение GetFullNameSafe(GGCObjectsPendingDestruction[0])
5103               Фрагмент с неоднозначным синтаксисом — else
5106             Если (LastLoopObjectsPendingDestructionCount == GGCObjectsPendingDestructionCount && bPollTimeLimit && ((FPlatformTime::Seconds() - LastTimeoutWarningTime) > MaxTimeForFinishDestroy))
5109               Записывает в LastTimeoutWarningTime значение FPlatformTime::Seconds()
5110               Если (GEnableTimeoutOnPendingDestroyedObjectGC)
5112                 Вызывает UE_LOGF(LogGarbage, Warning, "Spent more than %.2fs on routing FinishDestroy to objects (objects in queue: %d)", MaxTimeForFinishDestroy, GGCObjectsPendingDestructionCount)
5113                 Объявляет — UObject* LastObjectNotReadyForFinishDestroy = nullptr;
5115                 Объявляет — int32 NonReadyObjectIndex = 0;
5116                 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < GGCObjectsPendingDestructionCount; ++ObjectIndex)
5118                   Объявляет — UObject* Obj = GGCObjectsPendingDestruction[ObjectIndex];
5119                   Объявляет — bool bReady = Obj->IsReadyForFinishDestroy();
5120                   Если (!bReady)
5122                     Если (NonReadyObjectIndex == GMaxFinishDestroyTimeoutObjectsToLog)
5124                       Записывает в LastObjectNotReadyForFinishDestroy значение Obj
5125                       Выходит из ближайшего цикла или switch — break;
5127                     Вызывает UE_LOGF(LogGarbage, Warning, "  [%d]: %ls", ObjectIndex, *GetFullNameSafe(Obj))
5128                     Операция — ++NonReadyObjectIndex
5134                 Если (LastObjectNotReadyForFinishDestroy != nullptr)
5138                   Вызывает UE_LOGF(LogGarbage, Warning, "Spent too much time waiting for FinishDestroy for %d object(s) (last object: %ls), check log for details", GGCObjectsPendingDestructionCount, *GetFullNameSafe(LastObjectNotReadyForFinishDestroy))
5141                   Если (LastObjectNotReadyForFinishDestroy)
5143                     Если (GAllowSkipDestroyGarbage && GSkipDestroyGarbage.load(std::memory_order_relaxed))
5145                       Вызывает UE_LOGF(LogGarbage, Warning, "Not crashing because GAllowSkipDestroyGarbage==1 and GSkipDestroyGarbage==1")
5146                       Выходит из ближайшего цикла или switch — break;
5148                     Вызывает LastObjectNotReadyForFinishDestroy->AbortInsideMemberFunction()
5152               Иначе
5152                 Если (!GWarningTimeOutHasBeenDisplayedGC)
5154                   Вызывает UE_LOGF(LogGarbage, Warning, "Spent more than %.2fs on routing FinishDestroy to objects (objects in queue: %d) - Skipping FATAL - GC Time out is disabled", MaxTimeForFinishDestroy, GGCObjectsPendingDestructionCount)
5155                   Записывает в GWarningTimeOutHasBeenDisplayedGC значение true
5160           Вызывает FPlatformProcess::Sleep( 0 )
5163       Записывает в LastLoopObjectsPendingDestructionCount значение GGCObjectsPendingDestructionCount
5167     Если ( GGCObjectsPendingDestructionCount == 0 )
5169       Если (bFinishDestroyTimeExtended)
5171         Объявляет — FString Msg = FString::Printf(TEXT("Additional time was required to finish routing FinishDestroy, spent %.2fs on routing FinishDestroy to %d objects. 1st obj not ready: '%s'."), (FPlatformTime::Seconds() - GCStartTime), StartObjectsPendingDestructionCount, *FirstObjectNotReadyWhenTimeExtended);
5172         Вызывает UE_LOGF(LogGarbage, Warning, "%ls", *Msg )
5173         Вызывает FCoreDelegates::OnGCFinishDestroyTimeExtended.Broadcast(Msg)
5177       Вызывает GGCObjectsPendingDestruction.Empty( 256 )
5180       Записывает в GObjFinishDestroyHasBeenRoutedToAllObjects значение true
5181       Записывает в GObjCurrentPurgeObjectIndexNeedsReset значение true
5182       Записывает в GWarningTimeOutHasBeenDisplayedGC значение false
5187 Если (GObjFinishDestroyHasBeenRoutedToAllObjects && !bTimeLimitReached)
5189   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DestroyObjects)
5191   Объявляет — int32 ProcessCount = 0;
5192   Если (GObjCurrentPurgeObjectIndexNeedsReset)
5194     Вызывает GUObjectPurge.Begin()
5196     Записывает в GObjCurrentPurgeObjectIndexNeedsReset значение false
5199   Вызывает GUObjectPurge.DestroyObjects(bUseTimeLimit, TimeLimit, GCStartTime)
5201   Если (GUObjectPurge.IsFinished())
5203     Ветка препроцессора — #if VERIFY_DISREGARD_GC_ASSUMPTIONS
5204       Если (GVerifyObjectsDestroyed)
5206         Вызывает GUObjectPurge.VerifyAllObjectsDestroyed()
5210     Записывает в bCompleted значение true
5212     Записывает в GObjFinishDestroyHasBeenRoutedToAllObjects значение false
5213     Записывает в GObjPurgeIsRequired значение false
5214     Записывает в GObjCurrentPurgeObjectIndexNeedsReset значение true
5218 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - IncrementalDestroyGarbageStartTime;
5219 Обновляет GGCStats.DestroyGarbageTime операцией += с ElapsedTime
5220 Записывает в GGCStats.DestroyGarbageTimeLimit значение TimeLimit
5223 Если (bUseTimeLimit && !bCompleted)
5225   Вызывает UE_LOGF(LogGarbage, Verbose, "%.3f ms for incrementally purging unreachable objects (FinishDestroyed: %d, Destroyed: %d / %d)", ElapsedTime * 1000, GObjCurrentPurgeObjectIndex, GUObjectPurge.GetObjectsDestroyedSinceLastMarkPhase(), GUnreachableObjects.Num())
5231 Иначе
5231   Если (bCompleted)
5233     Объявляет — const int32 PurgedObjectCountSinceLastMarkPhase = GUObjectPurge.GetObjectsDestroyedSinceLastMarkPhase();
5234     Вызывает UE_LOGF(LogGarbage, Log, "GC purged %i objects (%i -> %i) in %.3fms (%d iteration(s))", PurgedObjectCountSinceLastMarkPhase, GObjectCountDuringLastMarkPhase.GetValue(), GObjectCountDuringLastMarkPhase.GetValue() - PurgedObjectCountSinceLastMarkPhase, GGCStats.DestroyGarbageTime.Total * 1000, GGCStats.DestroyGarbageTime.NumIterations)
5239     Вызывает UE::GC::GDetailedStats.LogPurgeStats(PurgedObjectCountSinceLastMarkPhase)
5240     Вызывает GUObjectPurge.ResetObjectsDestroyedSinceLastMarkPhase()
5243 Возвращает bCompleted
```

<a id="sym-1243576"></a>

## IsIncrementalPurgePending

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5251 · function

```
bool IsIncrementalPurgePending()
```

AST · строки 5251–5254

```
5253 Возвращает GObjIncrementalPurgeIsInProgress || GObjPurgeIsRequired
```

<a id="sym-1243577"></a>

## IsGarbageCollectingAndLockingUObjectHashTables

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5256 · function

```
bool IsGarbageCollectingAndLockingUObjectHashTables()
```

AST · строки 5256–5259

```
5258 Возвращает GIsGarbageCollectingAndLockingUObjectHashTables
```

<a id="sym-1243578"></a>

## DissolveUnreachableClusters

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5282 · function

```
AUTORTFM_DISABLE void DissolveUnreachableClusters(UE::GC::EGatherOptions Options)
```

AST · строки 5282–5362

```
5284 Объявляет — const int32 InitialNumClusters = GUObjectClusters.GetNumAllocatedClusters();
5285 Если (!InitialNumClusters)
5288   Завершает вызов без значения
5291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DissolveUnreachableClusters)
5292 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("CollectGarbageInternal.DissolveUnreachableClusters"), STAT_CollectGarbageInternal_DissolveUnreachableClusters, STATGROUP_GC)
5294 Объявляет — const double StartTime = FPlatformTime::Seconds();
5296 Объявляет — using namespace UE::GC;
5297 Объявляет — using namespace UE::GC::Private;
5298 Операция — using FGatherClustersState = TThreadedGather<TArray<int32>>;
5300 Объявляет — std::atomic<int32> TotalClusteredObjects = 0;
5301 Объявляет — FGatherClustersState GatherClustersState;
5302 Объявляет — TArray<FUObjectCluster>& ClusterArray = GUObjectClusters.GetClustersUnsafe();
5306 Объявляет — const int32 NumThreads = !!(Options & EGatherOptions::Parallel) ? FMath::Min(GetNumCollectReferenceWorkers(), (ClusterArray.Num() + 1) / 2) : 1;
5307 Вызывает GatherClustersState.Start(Options, ClusterArray.Num(), /* FirstIndex = */ 0, NumThreads)
5308 Объявляет — FGatherClustersState::FThreadIterators& ThreadIterators = GatherClustersState.GetThreadIterators();
5310 Вызывает ParallelFor(TEXT("GC.DissolveUnreachableClusters"), GatherClustersState.NumWorkerThreads(), 1, [&ThreadIterators, &ClusterArray, &TotalClusteredObjects](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(DissolveUnreachableClustersTask); FGatherClustersState::FIterator& ThreadState = ThreadIterators[ThreadIndex]; int32 ThisThreadClusteredObjects = 0; while (ThreadState.Index <= ThreadState.LastIndex) { int32 ClusterIndex = ThreadState.Index++; FUObjectCluster& Cluster = ClusterArray[ClusterIndex]; if (Cluster.RootIndex >= 0) { FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Cluster.RootIndex]; if (FGCFlags::IsMaybeUnreachable_ForGC(RootItem)) { for (int32 ObjectIndex : Cluster.Objects) { FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex]; if (!ObjectItem->HasAnyFlags(EInternalObjectFlags::ReachableInCluster)) { FGCFlags::SetMaybeUnreachable_ForGC(ObjectItem); ThisThreadClusteredObjects++; } } ThreadState.Payload.Add(ClusterIndex); } } } TotalClusteredObjects += ThisThreadClusteredObjects; }, (GatherClustersState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
5341 Объявляет — TArray<int32> ClustersToDestroy;
5342 Вызывает GatherClustersState.Finish(ClustersToDestroy)
5345 Перебор — for (int32 ClusterIndex : ClustersToDestroy)
5347   Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
5348     Вызывает UE_LOGF(LogGarbage, Log, "Destroying cluster (%d) %ls", ClusterRootItem->GetClusterIndex(), *static_cast<UObject*>(ClusterRootItem->Object)->GetFullName())
5350   Вызывает GUObjectClusters.FreeCluster(ClusterIndex)
5353 Записывает в GGCStats.NumUnreachableClusteredObjects значение TotalClusteredObjects.load(std::memory_order_relaxed)
5354 Записывает в GGCStats.NumDissolvedClusters значение ClustersToDestroy.Num()
5355 Записывает в GGCStats.DissolveUnreachableClustersTime значение FPlatformTime::Seconds() - StartTime
5357 Вызывает UE_LOGF(LogGarbage, Log, "%f ms for Dissolve Unreachable Clusters (%d/%d clusters dissolved containing %d cluster objects)", GGCStats.DissolveUnreachableClustersTime * 1000, GGCStats.NumDissolvedClusters, InitialNumClusters, GGCStats.NumUnreachableClusteredObjects)
```

<a id="sym-1243579"></a>

## DissolveUnreachableClusters::__anonecbdfbc70a02

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5311 · function

```
DissolveUnreachableClusters::__anonecbdfbc70a02(int32 ThreadIndex)
```

Лямбда AST · строки 5311–5339

```
5310 Захват лямбды — [&ThreadIterators, &ClusterArray, &TotalClusteredObjects]
5312 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DissolveUnreachableClustersTask)
5313 Объявляет — FGatherClustersState::FIterator& ThreadState = ThreadIterators[ThreadIndex];
5314 Объявляет — int32 ThisThreadClusteredObjects = 0;
5316 Цикл с условием — while (ThreadState.Index <= ThreadState.LastIndex)
5318   Объявляет — int32 ClusterIndex = ThreadState.Index++;
5319   Объявляет — FUObjectCluster& Cluster = ClusterArray[ClusterIndex];
5320   Если (Cluster.RootIndex >= 0)
5322     Объявляет — FUObjectItem* RootItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Cluster.RootIndex];
5323     Если (FGCFlags::IsMaybeUnreachable_ForGC(RootItem))
5325       Перебор — for (int32 ObjectIndex : Cluster.Objects)
5327         Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex];
5328         Если (!ObjectItem->HasAnyFlags(EInternalObjectFlags::ReachableInCluster))
5330           Вызывает FGCFlags::SetMaybeUnreachable_ForGC(ObjectItem)
5331           Операция — ThisThreadClusteredObjects++
5334       Вызывает ThreadState.Payload.Add(ClusterIndex)
5338 Обновляет TotalClusteredObjects операцией += с ThisThreadClusteredObjects
```

<a id="sym-1243580"></a>

## GatherUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5364 · function

```
bool GatherUnreachableObjects(UE::GC::EGatherOptions Options,double TimeLimit)
```

AST · строки 5364–5476

```
5366 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherUnreachableObjects)
5367 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("CollectGarbageInternal.GatherUnreachableObjects"), STAT_CollectGarbageInternal_GatherUnreachableObjects, STATGROUP_GC)
5369 Объявляет — using namespace UE::GC;
5370 Объявляет — using namespace UE::GC::Private;
5372 Объявляет — const double GatherStartTime = FPlatformTime::Seconds();
5374 Вызывает GUnreachableObjects.Reset()
5375 Записывает в GUnreachableObjectIndex значение 0
5377 Объявляет — FGatherUnreachableObjectsState::FThreadIterators& ThreadIterators = GGatherUnreachableObjectsState.GetThreadIterators();
5378 Если (!GGatherUnreachableObjectsState.IsSuspended())
5380   Объявляет — const int32 FirstIndex = GExitPurge ? 0 : GUObjectArray.GetFirstGCIndex();
5381   Вызывает GGatherUnreachableObjectsState.Start(Options, GUObjectArray.GetObjectArrayNum(), FirstIndex)
5384 Объявляет — std::atomic<int32> TimeLimitExceededFlag = 0;
5388 Вызывает ParallelFor( TEXT("GC.GatherUnreachable"), GGatherUnreachableObjectsState.NumWorkerThreads(), 1, [&ThreadIterators, &GatherStartTime, &TimeLimit, &TimeLimitExceededFlag](int32 ThreadIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(GatherUnreachableObjectsTask); constexpr int32 TimeLimitPollInterval = 10; FTimeSlicer Timer(TimeLimitPollInterval, ThreadIndex * TimeLimitPollInterval, GatherStartTime, TimeLimit, TimeLimitExceededFlag); FGatherUnreachableObjectsState::FIterator& Iterator = ThreadIterators[ThreadIndex]; while (Iterator.Index <= Iterator.LastIndex) { FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Iterator.Index++]; if (FGCFlags::IsMaybeUnreachable_ForGC(ObjectItem)) { checkf(!ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot), TEXT("Unreachable cluster root found. Unreachable clusters should have been dissolved in DissolveUnreachableClusters!")); FGCFlags::SetUnreachable(ObjectItem); Iterator.Payload.Add({ ObjectItem }); } if (Timer.IsTimeLimitExceeded()) { return; } } }, (GGatherUnreachableObjectsState.NumWorkerThreads() == 1) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
5412 Объявляет — const int32 NumGathered = GGatherUnreachableObjectsState.NumGathered();
5413 Объявляет — const int32 NumScanned = GGatherUnreachableObjectsState.NumScanned();
5414 Объявляет — const int32 NumThreads = GGatherUnreachableObjectsState.NumWorkerThreads();
5415 Объявляет — const bool bCompleted = !TimeLimitExceededFlag.load();
5416 Если (bCompleted)
5418   Вызывает GGatherUnreachableObjectsState.Finish(GUnreachableObjects)
5421 Объявляет — const double GatherEndTime = FPlatformTime::Seconds();
5422 Объявляет — const double GatherIterationTime = GatherEndTime - GatherStartTime;
5423 Обновляет GGCStats.GatherUnreachableTime операцией += с GatherIterationTime
5425 Вызывает UE_LOGF(LogGarbage, Log, "%f ms for Gather Unreachable Objects (%d objects collected / %d scanned with %d thread(s))", GatherIterationTime * 1000, NumGathered, NumScanned, NumThreads)
5431 Если (bCompleted)
5433   Записывает в GGCStats.NumUnreachableObjects значение GUnreachableObjects.Num()
5437   Объявляет — const bool bNeedsGCLock = !FGCCSyncObject::Get().IsGCLocked();
5438   Если (bNeedsGCLock)
5440     Вызывает AcquireGCLock()
5443   Объявляет — TArrayView<UE::GC::FUnreachableObject> UnreachableObjectsView(GUnreachableObjects);
5446   Объявляет — const TArrayView<FUObjectItem*>& UnreachableObjectItemsView = *reinterpret_cast<TArrayView<FUObjectItem*>*>(&UnreachableObjectsView);
5447   Вызывает NotifyUnreachableObjects(UnreachableObjectItemsView)
5449   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
5450     Если (!GExitPurge)
5452       Вызывает UE::RemoteObject::Transfer::Private::StoreUnreachableRemoteObjectsToDatabase(UnreachableObjectItemsView)
5456   Если (bNeedsGCLock)
5458     Вызывает ReleaseGCLock()
5461   Объявляет — const double NotifyEndTime = FPlatformTime::Seconds();
5462   Записывает в GGCStats.NotifyUnreachableTime значение NotifyEndTime - GatherEndTime
5464   Ветка препроцессора — #if VERIFY_DISREGARD_GC_ASSUMPTIONS
5465     Если (GVerifyNoUnreachableObjects != 0 && !GExitPurge)
5467       Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("CollectGarbageInternal.VerifyNoUnreachableObjects"), STAT_CollectGarbageInternal_VerifyNoUnreachableObjects, STATGROUP_GC)
5468       Вызывает VerifyNoUnreachableObjects(GUnreachableObjects.Num())
5469       Записывает в GGCStats.VerifyNoUnreachableTime значение FPlatformTime::Seconds() - NotifyEndTime
5475 Возвращает !bCompleted
```

<a id="sym-1243581"></a>

## GatherUnreachableObjects::__anonecbdfbc70b02

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5389 · function

```
GatherUnreachableObjects::__anonecbdfbc70b02(int32 ThreadIndex)
```

Лямбда AST · строки 5389–5410

```
5388 Захват лямбды — [&ThreadIterators, &GatherStartTime, &TimeLimit, &TimeLimitExceededFlag]
5390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherUnreachableObjectsTask)
5391 Объявляет — constexpr int32 TimeLimitPollInterval = 10;
5392 Объявляет — FTimeSlicer Timer(TimeLimitPollInterval, ThreadIndex * TimeLimitPollInterval, GatherStartTime, TimeLimit, TimeLimitExceededFlag);
5393 Объявляет — FGatherUnreachableObjectsState::FIterator& Iterator = ThreadIterators[ThreadIndex];
5395 Цикл с условием — while (Iterator.Index <= Iterator.LastIndex)
5397   Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[Iterator.Index++];
5398   Если (FGCFlags::IsMaybeUnreachable_ForGC(ObjectItem))
5400     Вызывает checkf(!ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot), TEXT("Unreachable cluster root found. Unreachable clusters should have been dissolved in DissolveUnreachableClusters!"))
5401     Вызывает FGCFlags::SetUnreachable(ObjectItem)
5402     Вызывает Iterator.Payload.Add({ ObjectItem })
5405   Если (Timer.IsTimeLimitExceeded())
5407     Завершает вызов без значения
```

<a id="sym-1243582"></a>

## GatherUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5478 · function

```
void GatherUnreachableObjects(bool bForceSingleThreaded)
```

AST · строки 5478–5482

```
5480 Объявляет — using namespace UE::GC;
5481 Вызывает GatherUnreachableObjects(bForceSingleThreaded ? EGatherOptions::None : EGatherOptions::Parallel)
```

<a id="sym-1243583"></a>

## UE::GC::FWeakReferenceEliminator::FWeakReferenceEliminator

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5491 · prototype

```
UE::GC::FWeakReferenceEliminator::FWeakReferenceEliminator()
```

Явное объявление · строки 5491–5491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243584"></a>

## UE::GC::FWeakReferenceEliminator::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5493 · function

```
void UE::GC::FWeakReferenceEliminator::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 5493–5499

```
5495 Если (InObject && UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(InObject))
5497   Записывает в InObject значение nullptr
```

<a id="sym-1243585"></a>

## UE::GC::FWeakReferenceEliminator::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5501 · function

```
bool UE::GC::FWeakReferenceEliminator::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

AST · строки 5501–5508

```
5503 Если (WeakReference && *WeakReference && UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(*WeakReference))
5505   Записывает в *WeakReference значение nullptr
5507 Возвращает true
```

<a id="sym-1243586"></a>

## UE::GC::ClearWeakReferences

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5512 · function

```
void UE::GC::ClearWeakReferences(TConstArrayView<TUniquePtr<FWorkerContext>> Contexts)
```

AST · строки 5512–5553

```
5514 Объявляет — using namespace UE::GC::Private;
5516 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearWeakReferences)
5517 Объявляет — TSet<UObject*> ObjectsThatNeedWeakReferenceClearing;
5518 Перебор — for (const TUniquePtr<FWorkerContext>& Context : Contexts)
5520   Обновляет GGCStats.NumWeakReferencesForClearing операцией += с Context->WeakReferences.Num()
5521   Перебор — for (FWeakReferenceInfo& ReferenceInfo : Context->WeakReferences)
5523     Объявляет — UObject* ReferencedObject = ReferenceInfo.ReferencedObject;
5524     Если (ReferencedObject && FGCFlags::IsMaybeUnreachable_ForGC(ReferencedObject))
5526       Если (bGatheredWithIncrementalReachability)
5531         Вызывает ObjectsThatNeedWeakReferenceClearing.Add(ReferenceInfo.ReferenceOwner)
5533       Иначе
5535         Записывает в *ReferenceInfo.Reference значение nullptr
5539   Вызывает Context->WeakReferences.Reset()
5541 Если (bGatheredWithIncrementalReachability)
5543   Записывает в GGCStats.NumObjectsThatNeedWeakReferenceClearing значение ObjectsThatNeedWeakReferenceClearing.Num()
5544   Объявляет — FWeakReferenceEliminator ReferenceEliminator;
5545   Перебор — for (UObject* Object : ObjectsThatNeedWeakReferenceClearing)
5547     Если (Object && !FGCFlags::IsMaybeUnreachable_ForGC(Object))
5549       Вызывает Object->GetClass()->CallAddReferencedObjects(Object, ReferenceEliminator)
```

<a id="sym-1243587"></a>

## UE::GC::DumpGarbageReferencers

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5555 · function

```
void UE::GC::DumpGarbageReferencers(TConstArrayView<TUniquePtr<FWorkerContext>> Contexts)
```

AST · строки 5555–5625

```
5557 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5558   Если (GGarbageReferenceTrackingEnabled == 0)
5560     Завершает вызов без значения
5565   Если (IsEngineExitRequested())
5567     Перебор — for (const TUniquePtr<FWorkerContext>& Context : Contexts)
5569       Вызывает Context->GarbageReferences.Reset()
5571     Завершает вызов без значения
5575   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
5576   Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
5579   Если (GGarbageReferenceTrackingEnabled == 1 || GGarbageReferenceTrackingEnabled == 3)
5581     Объявляет — int32 NumGarbageReferences = 0;
5582     Перебор — for (const TUniquePtr<FWorkerContext>& Context : Contexts)
5584       Перебор — for (FGarbageReferenceInfo& GarbageReference : Context->GarbageReferences)
5587         Вызывает UE_LOGF(LogGarbage, Warning, "Reachable garbage object: %ls", *GarbageReference.GarbageObject->GetFullName())
5588         Вызывает UE_LOGF(LogGarbage, Warning, "Referenced by:            %ls", *GarbageReference.GetReferencingObjectInfo())
5589         Вызывает UE_LOGF(LogGarbage, Warning, "")
5590         Операция — NumGarbageReferences++
5592       Вызывает Context->GarbageReferences.Reset()
5595     Вызывает UE_CLOGF(GGarbageReferenceTrackingEnabled == 3 && NumGarbageReferences != 0, LogGarbage, Fatal, "Reported %d garbage references", NumGarbageReferences)
5596     Вызывает UE_LOGF(LogGarbage, Log, "Reported %d garbage references", NumGarbageReferences)
5599   Иначе
5599     Если (GGarbageReferenceTrackingEnabled == 2)
5601       Операция — typedef TPair<void*, FName> FKey;
5602       Объявляет — TSet<FKey> Seen;
5603       Объявляет — int32 TotalGarbageReferences = 0, ReportedGarbageReferences = 0;
5604       Перебор — for (const TUniquePtr<FWorkerContext>& Context : Contexts)
5606         Перебор — for (FGarbageReferenceInfo& GarbageReference : Context->GarbageReferences)
5608           Объявляет — FKey Key(GarbageReference.bReferencerUObject ? (void*)GarbageReference.Referencer.Object->GetClass() : (void*) GarbageReference.Referencer.GCObject, GarbageReference.PropertyName);
5609           Если (Seen.Contains(Key) == false)
5612             Вызывает UE_LOGF(LogGarbage, Warning, "Reachable garbage object: %ls", *GarbageReference.GarbageObject->GetFullName())
5613             Вызывает UE_LOGF(LogGarbage, Warning, "Referenced by:            %ls", *GarbageReference.GetReferencingObjectInfo())
5614             Вызывает UE_LOGF(LogGarbage, Warning, "")
5615             Вызывает Seen.Add(Key)
5616             Операция — ReportedGarbageReferences++
5618           Операция — TotalGarbageReferences++
5620         Вызывает Context->GarbageReferences.Reset()
5622       Вызывает UE_LOGF(LogGarbage, Log, "Reported %d/%d garbage references", ReportedGarbageReferences, TotalGarbageReferences)
```

<a id="sym-1243588"></a>

## UE::GC::UpdateGCHistory

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5627 · function

```
void UE::GC::UpdateGCHistory(TConstArrayView<TUniquePtr<FWorkerContext>> Contexts)
```

AST · строки 5627–5641

```
5629 Ветка препроцессора — #if ENABLE_GC_HISTORY
5630   Вызывает FGCHistory::Get().Update(Contexts)
5632   Перебор — for (const TUniquePtr<FWorkerContext>& Context : Contexts)
5634     Перебор — for (TPair<FReferenceToken, TArray<FGCDirectReference>*>& DirectReferenceInfos : Context->History)
5636       Операция — delete DirectReferenceInfos.Value
5638     Вызывает Context->History.Reset()
```

<a id="sym-1243589"></a>

## UE::GC::CollectGarbageImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5644 · prototype

```
AUTORTFM_DISABLE FORCENOINLINE void UE::GC::CollectGarbageImpl(EObjectFlags KeepFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1243590"></a>

## UE::GC::CollectGarbageIncremental

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5646 · function

```
AUTORTFM_DISABLE FORCENOINLINE void UE::GC::CollectGarbageIncremental(EObjectFlags KeepFlags)
```

AST · строки 5646–5654

```
5648 Вызывает SCOPE_TIME_GUARD(TEXT("Collect Garbage Incremental"))
5649 Вызывает SCOPED_NAMED_EVENT(CollectGarbageIncremental, FColor::Red)
5650 Вызывает CSV_EVENT_GLOBAL(TEXT("GC"))
5651 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(GarbageCollection)
5653 Вызывает CollectGarbageImpl<false>(KeepFlags)
```

<a id="sym-1243591"></a>

## UE::GC::CollectGarbageFull

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5656 · function

```
AUTORTFM_DISABLE FORCENOINLINE void UE::GC::CollectGarbageFull(EObjectFlags KeepFlags)
```

AST · строки 5656–5664

```
5658 Вызывает SCOPE_TIME_GUARD(TEXT("Collect Garbage Full"))
5659 Вызывает SCOPED_NAMED_EVENT(CollectGarbageFull, FColor::Red)
5660 Вызывает CSV_EVENT_GLOBAL(TEXT("GC"))
5661 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(GarbageCollectionFull)
5663 Вызывает CollectGarbageImpl<true>(KeepFlags)
```

<a id="sym-1243592"></a>

## UE::GC::CollectGarbageInternal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5666 · function

```
AUTORTFM_DISABLE void UE::GC::CollectGarbageInternal(EObjectFlags KeepFlags,bool bPerformFullPurge)
```

AST · строки 5666–5675

```
5668 Объявляет — const double StartTime = FPlatformTime::Seconds();
5670 Вызывает GReachabilityState.CollectGarbage(KeepFlags, bPerformFullPurge)
5672 Записывает в GTimingInfo.LastGCDuration значение FPlatformTime::Seconds() - StartTime
5674 Вызывает CSV_CUSTOM_STAT(GC, Count, 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1243593"></a>

## UE::GC::GetReferenceCollectorOptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5677 · function

```
EGCOptions UE::GC::GetReferenceCollectorOptions(bool bPerformFullPurge)
```

AST · строки 5677–5687

```
5679 Возвращает // Fall back to single threaded GC if processor count is 1 or parallel GC is disabled // or detailed per class gc stats are enabled (not thread safe) (ShouldForceSingleThreadedGC() ? EGCOptions::None : EGCOptions::Parallel) | // Toggle between Garbage Eliination enabled or disabled (UObjectBaseUtility::IsGarbageEliminationEnabled() ? EGCOptions::EliminateGarbage : EGCOptions::None) | // Toggle between Incremental Reachability enabled or disabled ((GAllowIncrementalReachability && !bPerformFullPurge) ? EGCOptions::IncrementalReachability : EGCOptions::None)
```

<a id="sym-1243594"></a>

## UE::GC::GetObjectGatherOptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5689 · function

```
EGatherOptions UE::GC::GetObjectGatherOptions()
```

AST · строки 5689–5692

```
5691 Возвращает (ShouldForceSingleThreadedGC() ? EGatherOptions::None : EGatherOptions::Parallel)
```

<a id="sym-1243595"></a>

## UE::GC::PreCollectGarbageImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5701 · function

```
AUTORTFM_DISABLE void UE::GC::PreCollectGarbageImpl(EObjectFlags KeepFlags)
```

AST · строки 5701–5824

```
5703 Объявляет — using namespace UE::GC::Private;
5705 Объявляет — const double PreCollectStartTime = FPlatformTime::Seconds();
5707 Вызывает FGCCSyncObject::Get().ResetGCIsWaiting()
5709 Ветка препроцессора — #if defined(WITH_CODE_GUARD_HANDLER) && WITH_CODE_GUARD_HANDLER
5710   Объявляет — void CheckImageIntegrityAtRuntime();
5711   Вызывает CheckImageIntegrityAtRuntime()
5714 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "CollectGarbageInternal" ), STAT_CollectGarbageInternal, STATGROUP_GC )
5715 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, TEXT( "GarbageCollection - Begin" ) )
5716 Вызывает TRACE_BEGIN_REGION(TEXT("GarbageCollection"), TEXT("GarbageCollection"))
5719 Вызывает check(!IsLoading())
5722 Записывает в GNumAttemptsSinceLastGC значение 0
5724 Если (!GIsIncrementalReachabilityPending)
5728   Вызывает ReleaseGCLock()
5731   Если (GFlushStreamingOnGC && IsAsyncLoading())
5733     Вызывает UE_LOGF(LogGarbage, Log, "CollectGarbageInternal() is flushing async loading")
5734     Вызывает FlushAsyncLoading()
5735     Записывает в GGCStats.bFlushedAsyncLoading значение true
5738   Объявляет — UE::RemoteObject::Private::FUnsafeToMigrateScope UnsafeToMigrate;
5740   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastPreGarbageCollect)
5741   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Broadcast()
5744   Если (GFlushStreamingOnGC && IsAsyncLoading())
5746     Вызывает UE_LOGF(LogGarbage, Log, "CollectGarbageInternal() is flushing async loading because PreGarbageCollect triggered new loads")
5747     Вызывает FlushAsyncLoading()
5748     Записывает в GGCStats.bFlushedAsyncLoading значение true
5751   Вызывает AcquireGCLock()
5754 Записывает в GLastGCFrame значение GFrameCounter
5757 Записывает в GIsGarbageCollecting значение true
5759 Если (!GIsIncrementalReachabilityPending)
5761   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastGarbageCollectStarted)
5762   Вызывает FCoreUObjectDelegates::GetGarbageCollectStartedDelegate().Broadcast()
5767 Если (IsIncrementalPurgePending())
5769   Вызывает IncrementalPurgeGarbage(false)
5770   Если (!bPerformFullPurge)
5772     Вызывает FMemory::Trim()
5774   Записывает в GGCStats.bPurgedPreviousGCObjects значение true
5776   Записывает в GGCStats.bInProgress значение true
5780 Вызывает UE_LOGF(LogGarbage, Log, "%ls%lsCollecting garbage%ls", GIsIncrementalReachabilityPending ? TEXT("Resuming ") : TEXT(""), (!bPerformFullPurge && GAllowIncrementalReachability) ? TEXT("Incrementally ") : TEXT(""), IsAsyncLoading() ? TEXT(" while async loading") : TEXT(""))
5786 Записывает в GIsGarbageCollectingAndLockingUObjectHashTables значение true
5787 Вызывает LockUObjectHashTables()
5789 Если (!GIsIncrementalReachabilityPending)
5791   Вызывает check(!GObjIncrementalPurgeIsInProgress)
5792   Вызывает check(!GObjPurgeIsRequired)
5795   Если (!GCreateGCClusters && GUObjectClusters.GetNumAllocatedClusters())
5797     Вызывает GUObjectClusters.DissolveClusters(true)
5800   Ветка препроцессора — #if VERIFY_DISREGARD_GC_ASSUMPTIONS
5802     Объявляет — bool bShouldRandomlyVerifyGCAssumptions = GVerifyGCAssumptionsChance != 0.0 && FMath::FRand() < GVerifyGCAssumptionsChance;
5803     Если (GShouldVerifyGCAssumptions || (bPerformFullPurge && GShouldVerifyGCAssumptionsOnFullPurge) || bShouldRandomlyVerifyGCAssumptions)
5805       Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("CollectGarbageInternal.VerifyGCAssumptions"), STAT_CollectGarbageInternal_VerifyGCAssumptions, STATGROUP_GC)
5806       Объявляет — const double StartTime = FPlatformTime::Seconds();
5807       Если (GUObjectArray.DisregardForGCEnabled())
5809         Вызывает VerifyGCAssumptions()
5811       Если (GUObjectClusters.GetNumAllocatedClusters())
5813         Вызывает VerifyClustersAssumptions()
5815       Вызывает VerifyObjectFlags()
5816       Записывает в GGCStats.VerifyTime значение FPlatformTime::Seconds() - StartTime
5817       Вызывает UE_LOGF(LogGarbage, Log, "%.2f ms for Verify GC Assumptions", GGCStats.VerifyTime * 1000)
5823 Обновляет GGCStats.TotalTime операцией += с FPlatformTime::Seconds() - PreCollectStartTime
```

<a id="sym-1243596"></a>

## UE::GC::CollectGarbageImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5827 · function

```
AUTORTFM_DISABLE void UE::GC::CollectGarbageImpl(EObjectFlags KeepFlags)
```

AST · строки 5827–5839

```
5832 Объявляет — const EGCOptions Options = GetReferenceCollectorOptions(bPerformFullPurge);
5835 Объявляет — FRealtimeGC GC;
5836 Вызывает GC.PerformReachabilityAnalysis(KeepFlags, Options)
```

<a id="sym-1243597"></a>

## UE::GC::PostCollectGarbageImpl

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5842 · function

```
AUTORTFM_DISABLE void UE::GC::PostCollectGarbageImpl(EObjectFlags KeepFlags)
```

AST · строки 5842–5961

```
5844 Объявляет — const double PostCollectStartTime = FPlatformTime::Seconds();
5846 Объявляет — using namespace UE::GC;
5847 Объявляет — using namespace UE::GC::Private;
5849 Если (!GIsIncrementalReachabilityPending)
5851   Объявляет — FContextPoolScope ContextPool;
5852   Объявляет — TConstArrayView<TUniquePtr<FWorkerContext>> AllContexts = ContextPool.PeekFree();
5854   Вызывает UpdateGCHistory(AllContexts)
5857   Если (GUObjectClusters.ClustersNeedDissolving())
5859     Объявляет — const double StartTime = FPlatformTime::Seconds();
5860     Вызывает GUObjectClusters.DissolveClusters()
5861     Вызывает UE_LOGF(LogGarbage, Log, "%f ms for dissolving GC clusters", (FPlatformTime::Seconds() - StartTime) * 1000)
5864   Вызывает DumpGarbageReferencers(AllContexts)
5866   Объявляет — const EGatherOptions GatherOptions = GetObjectGatherOptions();
5867   Вызывает DissolveUnreachableClusters(GatherOptions)
5870   Если (GReachabilityState.GetNumIterations() > 1)
5872     Вызывает ClearWeakReferences<true>(AllContexts)
5874   Иначе
5876     Вызывает ClearWeakReferences<false>(AllContexts)
5879   Если (bPerformFullPurge)
5881     Вызывает ContextPool.Cleanup()
5884   Вызывает GGatherUnreachableObjectsState.Init()
5886   Если (bPerformFullPurge || !GAllowIncrementalGather || !FGCFlags::IsIncrementalGatherUnreachableSupported())
5888     Вызывает GatherUnreachableObjects(GatherOptions, /*TimeLimit =*/ 0.0)
5892 Записывает в GIsGarbageCollectingAndLockingUObjectHashTables значение false
5893 Вызывает UnlockUObjectHashTables()
5898 Вызывает ReleaseGCLock()
5900 Если (!GIsIncrementalReachabilityPending)
5904   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastPostReachabilityAnalysis)
5905   Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Broadcast()
5908   Если (bPerformFullPurge || !GIncrementalBeginDestroyEnabled)
5910     Вызывает UnhashUnreachableObjects(/**bUseTimeLimit = */ false)
5911     Вызывает FScopedCBDProfile::DumpProfile()
5915   Записывает в GObjPurgeIsRequired значение true
5918   Если (bPerformFullPurge)
5920     Вызывает IncrementalPurgeGarbage(false)
5923   Если (bPerformFullPurge)
5925     Вызывает ShrinkUObjectHashTables()
5929   Вызывает DeleteLoaders()
5931   Если (bPerformFullPurge)
5933     Вызывает FMemory::Trim()
5937 Записывает в GIsGarbageCollecting значение false
5939 Если (!GIsIncrementalReachabilityPending)
5942   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastPostGarbageCollect)
5943   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Broadcast()
5946 Объявляет — const double PostCollectEndTime = FPlatformTime::Seconds();
5947 Записывает в GTimingInfo.LastGCTime значение PostCollectEndTime
5948 Обновляет GGCStats.TotalTime операцией += с PostCollectEndTime - PostCollectStartTime
5949 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME(STAT_NamedMarker, TEXT("GarbageCollection - End"))
5951 Если (bPerformFullPurge)
5954   Вызывает FCoreUObjectDelegates::GarbageCollectComplete.Broadcast()
5955   Если (GDumpGCAnalyticsToLog)
5957     Вызывает GGCStats.DumpToLog()
5959   Вызывает TRACE_END_REGION(TEXT("GarbageCollection"))
```

<a id="sym-1243598"></a>

## UE::GC::FReachabilityAnalysisState::CollectGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5963 · function

```
void UE::GC::FReachabilityAnalysisState::CollectGarbage(EObjectFlags KeepFlags,bool bFullPurge)
```

AST · строки 5963–5985

```
5965 Объявляет — using namespace UE::GC::Private;
5967 Если (GIsIncrementalReachabilityPending)
5971   Записывает в bPerformFullPurge значение true
5972   Вызывает PerformReachabilityAnalysisAndConditionallyPurgeGarbage(/*bReachabilityUsingTimeLimit =*/ false)
5974   Вызывает checkf(!GIsIncrementalReachabilityPending, TEXT("Flushing incremental reachability analysis did not complete properly"))
5977   Вызывает AcquireGCLock()
5980 Записывает в ObjectKeepFlags значение KeepFlags
5981 Записывает в bPerformFullPurge значение bFullPurge
5983 Объявляет — const bool bReachabilityUsingTimeLimit = !bFullPurge && GAllowIncrementalReachability;
5984 Вызывает PerformReachabilityAnalysisAndConditionallyPurgeGarbage(bReachabilityUsingTimeLimit)
```

<a id="sym-1243599"></a>

## UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysisAndConditionallyPurgeGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 5987 · function

```
void UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysisAndConditionallyPurgeGarbage(bool bReachabilityUsingTimeLimit)
```

AST · строки 5987–6130

```
5989 Объявляет — using namespace UE::GC::Private;
5991 Вызывает LLM_SCOPE(ELLMTag::GC)
5993 Если (!GIsIncrementalReachabilityPending)
5995   Записывает в GGCStats значение UE::GC::Private::FStats()
5996   Записывает в GGCStats.bInProgress значение true
5997   Записывает в GGCStats.bStartedAsFullPurge значение bPerformFullPurge
5998   Записывает в GGCStats.NumObjects значение GUObjectArray.GetObjectArrayNumMinusAvailable() - GUObjectArray.GetFirstGCIndex()
5999   Записывает в GGCStats.NumClusters значение GUObjectClusters.GetNumAllocatedClusters()
6000   Записывает в GGCStats.ReachabilityTimeLimit значение GetReachabilityAnalysisTimeLimit()
6002 Записывает в GGCStats.bFinishedAsFullPurge значение bPerformFullPurge
6004 Если (bPerformFullPurge)
6006   Вызывает UE::GC::PreCollectGarbageImpl<true>(ObjectKeepFlags)
6008 Иначе
6010   Вызывает UE::GC::PreCollectGarbageImpl<false>(ObjectKeepFlags)
6013 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
6015   Объявляет — Verse::FRunningContext RunningContext = Verse::FRunningContextPromise{};
6016   Объявляет — Verse::FIOContext Context = RelinquishVerseHeapAccess(RunningContext);
6019 Объявляет — const bool bForceNonIncrementalReachability = !GIsIncrementalReachabilityPending && (bPerformFullPurge || !GAllowIncrementalReachability);
6026 Объявляет — const double ReferenceProcessingStartTime = FPlatformTime::Seconds();
6029 Если (IterationStartTime == 0.0)
6031   Записывает в IterationStartTime значение ReferenceProcessingStartTime
6032   Записывает в IterationTimeLimit значение bReachabilityUsingTimeLimit ? GIncrementalReachabilityTimeLimit : 0.0
6035 Вызывает SCOPED_NAMED_EVENT(FRealtimeGC_PerformReachabilityAnalysis, FColor::Red)
6036 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FRealtimeGC::PerformReachabilityAnalysis"), STAT_FArchiveRealtimeGC_PerformReachabilityAnalysis, STATGROUP_GC)
6038 Если (bForceNonIncrementalReachability)
6040   Записывает в IncrementalMarkPhaseTotalTime значение 0.0
6041   Записывает в ReferenceProcessingTotalTime значение 0.0
6042   Вызывает PerformReachabilityAnalysis()
6044 Иначе
6046   Если (!GIsIncrementalReachabilityPending)
6048     Записывает в ReferenceProcessingTotalTime значение 0.0
6049     Записывает в IncrementalMarkPhaseTotalTime значение 0.0
6052   Вызывает PerformReachabilityAnalysis()
6055 Записывает в GIsIncrementalReachabilityPending значение GReachabilityState.IsSuspended()
6057 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
6058 Объявляет — const double ReferenceProcessingElapsedTime = CurrentTime - ReferenceProcessingStartTime;
6059 Объявляет — const double ElapsedTime = CurrentTime - IterationStartTime;
6060 Обновляет ReferenceProcessingTotalTime операцией += с ReferenceProcessingElapsedTime
6061 Обновляет IncrementalMarkPhaseTotalTime операцией += с ElapsedTime
6063 Обновляет GGCStats.ReachabilityTime операцией += с ReferenceProcessingElapsedTime
6064 Обновляет GGCStats.TotalTime операцией += с ReferenceProcessingElapsedTime
6066 Если (UE_LOG_ACTIVE(LogGarbage, Log))
6068   Если (GIsIncrementalReachabilityPending)
6070     Объявляет — const double SuspendLatency = FMath::Max(0.0, CurrentTime - (IterationStartTime + IterationTimeLimit));
6071     Вызывает UE_LOGF(LogGarbage, Log, "GC Reachability iteration time: %.2f ms (%.2f ms on reference traversal, latency: %.3f ms)", ElapsedTime * 1000, ReferenceProcessingElapsedTime * 1000, SuspendLatency * 1000.0)
6073   Иначе
6075     Объявляет — const double ReferenceProcessingTotalTimeMs = ReferenceProcessingTotalTime * 1000;
6076     Объявляет — const double IncrementalMarkPhaseTotalTimeMs = IncrementalMarkPhaseTotalTime * 1000;
6077     Вызывает UE_LOGF(LogGarbage, Log, "GC Reachability Analysis total time: %.2f ms (%.2f ms on reference traversal)", IncrementalMarkPhaseTotalTimeMs, ReferenceProcessingTotalTimeMs)
6078     Объявляет — FString ExtraDetail;
6079     Ветка препроцессора — #if WITH_VERSE_VM
6080       Записывает в ExtraDetail значение FString::Printf(TEXT("and %d Verse cells"), Stats.NumVerseCells)
6082     Вызывает UE_LOGF(LogGarbage, Log, "%.2f ms for %lsGC - %d refs/ms while processing %d references from %d objects %ls with %d clusters", IncrementalMarkPhaseTotalTimeMs, bForceNonIncrementalReachability ? TEXT("") : TEXT("Incremental "), (int32)(Stats.NumReferences / ReferenceProcessingTotalTimeMs), Stats.NumReferences, Stats.NumObjects, *ExtraDetail, GUObjectClusters.GetNumAllocatedClusters())
6095 Записывает в IterationTimeLimit значение 0.0
6096 Записывает в IterationStartTime значение 0.0
6099 Если (!GIsIncrementalReachabilityPending && Stats.bFoundGarbageRef && GGarbageReferenceTrackingEnabled > 0)
6101   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(GarbageCollectionDebug)
6102   Вызывает SCOPED_NAMED_EVENT(FRealtimeGC_PerformReachabilityAnalysisRerun, FColor::Orange)
6103   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FRealtimeGC::PerformReachabilityAnalysisRerun"), STAT_FArchiveRealtimeGC_PerformReachabilityAnalysisRerun, STATGROUP_GC)
6104   Объявляет — const double StartTime = FPlatformTime::Seconds();
6106   Объявляет — TGuardValue<bool> GuardReachabilityUsingTimeLimit(bReachabilityUsingTimeLimit, false);
6107   Объявляет — FRealtimeGC GC;
6108   Записывает в GC.Stats значение Stats
6109   Вызывает GC.PerformReachabilityAnalysis(ObjectKeepFlags, GetReferenceCollectorOptions(bPerformFullPurge))
6111   Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
6112   Записывает в GGCStats.GarbageTrackingTime значение ElapsedTime
6113   Обновляет GGCStats.TotalTime операцией += с ElapsedTime
6114   Вызывает UE_LOGF(LogGarbage, Log, "%.2f ms for GC rerun to track garbage references (gc.GarbageReferenceTrackingEnabled=%d)", ElapsedTime * 1000, GGarbageReferenceTrackingEnabled)
6118 Если (bPerformFullPurge)
6120   Вызывает UE::GC::PostCollectGarbageImpl<true>(ObjectKeepFlags)
6122 Иначе
6124   Вызывает UE::GC::PostCollectGarbageImpl<false>(ObjectKeepFlags)
6127 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
6128   Вызывает AcquireVerseHeapAccess(Context)
```

<a id="sym-1243600"></a>

## UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6132 · function

```
void UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysis()
```

AST · строки 6132–6156

```
6134 Если (!bIsSuspended)
6136   Вызывает Init()
6137   Записывает в NumRechabilityIterationsToSkip значение FMath::Max(0, GDelayReachabilityIterations)
6140 Если (bPerformFullPurge)
6142   Вызывает UE::GC::CollectGarbageFull(ObjectKeepFlags)
6144 Иначе
6144   Если (NumRechabilityIterationsToSkip == 0 || // Delay reachability analysis by NumRechabilityIterationsToSkip (if desired) !bIsSuspended || // but only but only after the first iteration (which also does MarkObjectsAsUnreachable) IterationTimeLimit <= 0.0f)
6148     Вызывает UE::GC::CollectGarbageIncremental(ObjectKeepFlags)
6150   Иначе
6152     Операция — --NumRechabilityIterationsToSkip
6155 Вызывает FinishIteration()
```

<a id="sym-1243601"></a>

## SetIncrementalReachabilityAnalysisEnabled

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6160 · function

```
void SetIncrementalReachabilityAnalysisEnabled(bool bEnabled)
```

Выполняет присваивание GAllowIncrementalReachability из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6160–6163

```
6162 Записывает в GAllowIncrementalReachability значение bEnabled
```

<a id="sym-1243602"></a>

## GetIncrementalReachabilityAnalysisEnabled

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6165 · function

```
bool GetIncrementalReachabilityAnalysisEnabled()
```

AST · строки 6165–6168

```
6167 Возвращает !!GAllowIncrementalReachability
```

<a id="sym-1243603"></a>

## SetReachabilityAnalysisTimeLimit

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6170 · function

```
void SetReachabilityAnalysisTimeLimit(float TimeLimitSeconds)
```

Выполняет присваивание GIncrementalReachabilityTimeLimit из TimeLimitSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6170–6173

```
6172 Записывает в GIncrementalReachabilityTimeLimit значение TimeLimitSeconds
```

<a id="sym-1243604"></a>

## GetReachabilityAnalysisTimeLimit

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6175 · function

```
float GetReachabilityAnalysisTimeLimit()
```

AST · строки 6175–6178

```
6177 Возвращает GIncrementalReachabilityTimeLimit
```

<a id="sym-1243605"></a>

## IsIncrementalReachabilityAnalysisPending

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6180 · function

```
bool IsIncrementalReachabilityAnalysisPending()
```

AST · строки 6180–6183

```
6182 Возвращает UE::GC::GIsIncrementalReachabilityPending
```

<a id="sym-1243606"></a>

## PerformIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6185 · function

```
void PerformIncrementalReachabilityAnalysis(double TimeLimit)
```

AST · строки 6185–6205

```
6187 Если (AutoRTFM::IsTransactional())
6190   Вызывает UE_LOGF(LogGarbage, Log, "PerformIncrementalReachabilityAnalysis: skipping garbage collection because an AutoRTFM transaction is active.")
6191   Завершает вызов без значения
6194 Вызывает AutoRTFM::UnreachableIfTransactional()
6196 Вызывает checkf(UE::GC::GIsIncrementalReachabilityPending, TEXT("Incremental reachability must be pending to perform its next iteration"))
6199 Объявляет — const bool bUsingTimeLimit = TimeLimit > 0.0;
6200 Вызывает UE::GC::GReachabilityState.StartTimer(bUsingTimeLimit ? TimeLimit : 0.0)
6201 Вызывает AcquireGCLock()
6202 Вызывает UE::GC::GReachabilityState.PerformReachabilityAnalysisAndConditionallyPurgeGarbage(bUsingTimeLimit)
6204 Вызывает checkf(bUsingTimeLimit || !UE::GC::GIsIncrementalReachabilityPending, TEXT("Incremental Reachability is still pending after completing the previous iteration without time limit."))
```

<a id="sym-1243607"></a>

## FinalizeIncrementalReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6207 · function

```
void FinalizeIncrementalReachabilityAnalysis()
```

AST · строки 6207–6213

```
6209 Если (IsIncrementalReachabilityAnalysisPending())
6211   Вызывает PerformIncrementalReachabilityAnalysis(0.0)
```

<a id="sym-1243608"></a>

## UE::GC::Private::GetGarbageCollectionStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6217 · function

```
UE::GC::Private::FStats UE::GC::Private::GetGarbageCollectionStats()
```

AST · строки 6217–6220

```
6219 Возвращает GGCStats
```

<a id="sym-1243609"></a>

## FGarbageReferenceInfo::GetReferencingObjectInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6223 · function

```
FString FGarbageReferenceInfo::GetReferencingObjectInfo() const
```

AST · строки 6223–6238

```
6225 Если (bReferencerUObject)
6227   Возвращает FString::Printf(TEXT("%s->%s"), *Referencer.Object->GetFullName(), PropertyName != NAME_None ? *PropertyName.ToString() : TEXT("AddRereferencedObjects") )
6232 Иначе
6234   Возвращает FString::Printf(TEXT("%s->AddRereferencedObjects"), Referencer.GCObject ? *Referencer.GCObject->GetReferencerName() : TEXT("Unknown") )
```

<a id="sym-1243610"></a>

## GetLastGCTime

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6240 · function

```
double GetLastGCTime()
```

AST · строки 6240–6243

```
6242 Возвращает GTimingInfo.LastGCTime
```

<a id="sym-1243611"></a>

## GetLastGCDuration

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6245 · function

```
double GetLastGCDuration()
```

AST · строки 6245–6248

```
6247 Возвращает GTimingInfo.LastGCDuration
```

<a id="sym-1243612"></a>

## IsIncrementalUnhashPending

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6250 · function

```
bool IsIncrementalUnhashPending()
```

AST · строки 6250–6253

```
6252 Возвращает GUnreachableObjectIndex < GUnreachableObjects.Num() || UE::GC::Private::GGatherUnreachableObjectsState.IsPending()
```

<a id="sym-1243613"></a>

## UnhashUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6255 · function

```
bool UnhashUnreachableObjects(bool bUseTimeLimit,double TimeLimit)
```

AST · строки 6255–6364

```
6257 Объявляет — using namespace UE::GC;
6258 Объявляет — using namespace UE::GC::Private;
6260 Объявляет — bool bTimeLimitReached = false;
6262 Если (AutoRTFM::IsTransactional())
6265   Вызывает UE_LOGF(LogGarbage, Log, "UnhashUnreachableObjects: skipping garbage collection because an AutoRTFM transaction is active.")
6266   Возвращает bTimeLimitReached
6269 Вызывает AutoRTFM::UnreachableIfTransactional()
6271 Если (GGatherUnreachableObjectsState.IsPending())
6274   Объявляет — const EGatherOptions GatherOptions = GetObjectGatherOptions();
6275   Объявляет — const double GatherTimeLimit = GIncrementalGatherTimeLimit > 0.0f ? GIncrementalGatherTimeLimit : TimeLimit;
6276   Записывает в bTimeLimitReached значение GatherUnreachableObjects(GatherOptions, bUseTimeLimit ? GatherTimeLimit : 0.0)
6277   Если (!bTimeLimitReached)
6279     Если (bUseTimeLimit)
6281       Обновляет TimeLimit операцией -= с FMath::Min(TimeLimit, FPlatformTime::Seconds() - GCStartTime)
6284   Иначе
6286     Возвращает bTimeLimitReached
6290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnhashUnreachableObjects)
6291 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UnhashUnreachableObjects"), STAT_UnhashUnreachableObjects, STATGROUP_GC)
6293 Объявляет — TGuardValue GuardObjUnhashUnreachableIsInProgress(GObjUnhashUnreachableIsInProgress, true);
6296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastGarbageCollectConditionalBeginDestroy)
6297 Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.Broadcast()
6301 Объявляет — const double StartTime = FPlatformTime::Seconds();
6302 Объявляет — double LastPollTime = 0.0;
6303 Объявляет — const int32 TimeLimitEnforcementGranularityForBeginDestroy = 10;
6304 Объявляет — int32 TimePollCounter = 0;
6305 Объявляет — const bool bFirstIteration = (GUnreachableObjectIndex == 0);
6308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginDestroy)
6309 Цикл с условием — while (GUnreachableObjectIndex < GUnreachableObjects.Num())
6313   Объявляет — FUObjectItem* ObjectItem = GUnreachableObjects[GUnreachableObjectIndex++].ObjectItem;
6315   Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
6316   Объявляет — FScopedCBDProfile Profile(Object);
6318   Вызывает Object->ConditionalBeginDestroy()
6321   Объявляет — const bool bPollTimeLimit = ((TimePollCounter++) % TimeLimitEnforcementGranularityForBeginDestroy == 0);
6322   Если (bUseTimeLimit & bPollTimeLimit)
6324     Записывает в LastPollTime значение FPlatformTime::Seconds()
6325     Если ((LastPollTime - StartTime) > TimeLimit)
6327       Выходит из ближайшего цикла или switch — break;
6333 Записывает в bTimeLimitReached значение (GUnreachableObjectIndex < GUnreachableObjects.Num())
6335 Объявляет — const double ElapsedTime = (LastPollTime == 0.0 ? FPlatformTime::Seconds() : LastPollTime) - StartTime;
6336 Обновляет GGCStats.UnhashingTime операцией += с ElapsedTime
6337 Записывает в GGCStats.UnhashingTimeLimit значение TimeLimit
6339 Если (!bUseTimeLimit)
6341   Вызывает UE_LOGF(LogGarbage, Log, "%f ms for %lsunhashing unreachable objects (%d objects unhashed)", ElapsedTime * 1000, bUseTimeLimit ? TEXT("incrementally ") : TEXT(""), GUnreachableObjects.Num())
6346 Иначе
6346   Если (!bTimeLimitReached)
6349     Вызывает UE_LOGF(LogGarbage, Log, "Finished unhashing unreachable objects (%d objects unhashed).", GUnreachableObjects.Num())
6351   Иначе
6351     Если (bFirstIteration)
6354       Вызывает UE_LOGF(LogGarbage, Log, "Starting unhashing unreachable objects (%d objects to unhash).", GUnreachableObjects.Num())
6358 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadCastPostGarbageCollectConditionalBeginDestroy)
6359 Вызывает FCoreUObjectDelegates::PostGarbageCollectConditionalBeginDestroy.Broadcast()
6363 Возвращает bTimeLimitReached
```

<a id="sym-1243614"></a>

## CollectGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6366 · function

```
void CollectGarbage(EObjectFlags KeepFlags,bool bPerformFullPurge)
```

AST · строки 6366–6391

```
6368 Если (GIsInitialLoad)
6371   Вызывает UE_LOGF(LogGarbage, Log, "Skipping CollectGarbage() call during initial load. It's not safe.")
6372   Завершает вызов без значения
6375 Если (AutoRTFM::IsTransactional())
6378   Вызывает UE_LOGF(LogGarbage, Log, "TryCollectGarbage: skipping garbage collection because an AutoRTFM transaction is active.")
6379   Завершает вызов без значения
6382 Вызывает AutoRTFM::UnreachableIfTransactional()
6385 Вызывает AcquireGCLock()
6388 Вызывает UE::GC::CollectGarbageInternal(KeepFlags, bPerformFullPurge)
```

<a id="sym-1243615"></a>

## TryCollectGarbage

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6393 · function

```
bool TryCollectGarbage(EObjectFlags KeepFlags,bool bPerformFullPurge)
```

AST · строки 6393–6439

```
6395 Если (GIsInitialLoad)
6398   Вызывает UE_LOGF(LogGarbage, Log, "Skipping TryCollectGarbage() call during initial load. It's not safe.")
6399   Возвращает false
6402 Если (AutoRTFM::IsTransactional())
6405   Вызывает UE_LOGF(LogGarbage, Log, "TryCollectGarbage: skipping garbage collection because an AutoRTFM transaction is active.")
6406   Возвращает false
6409 Вызывает AutoRTFM::UnreachableIfTransactional()
6412 Если (UE::GC::GIsIncrementalReachabilityPending)
6415   Вызывает AcquireGCLock()
6417 Иначе
6417   Если (!FGCCSyncObject::Get().TryGCLock())
6419     Если (GNumRetriesBeforeForcingGC > 0 && GNumAttemptsSinceLastGC > GNumRetriesBeforeForcingGC)
6422       Вызывает UE_LOGF(LogGarbage, Warning, "TryCollectGarbage: forcing GC after %d skipped attempts.", GNumAttemptsSinceLastGC)
6423       Записывает в GNumAttemptsSinceLastGC значение 0
6424       Вызывает AcquireGCLock()
6426     Иначе
6428       Операция — ++GNumAttemptsSinceLastGC
6429       Возвращает false
6434 Вызывает UE::GC::CollectGarbageInternal(KeepFlags, bPerformFullPurge)
6438 Возвращает true
```

<a id="sym-1243616"></a>

## PurgeAllUObjectsOnExit

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6444 · function

```
AUTORTFM_DISABLE void PurgeAllUObjectsOnExit()
```

AST с фрагментами · строки 6444–6550

```
6446 Объявляет — using namespace UE::GC::Private;
6449 Если (GUObjectArray.IsOpenForDisregardForGC())
6451   Вызывает GUObjectArray.CloseDisregardForGC()
6455 Вызывает FinalizeIncrementalReachabilityAnalysis()
6458 Если (IsIncrementalPurgePending())
6460   Вызывает IncrementalPurgeGarbage(false)
6464 Вызывает AcquireGCLock()
6467 Вызывает GUObjectClusters.DissolveClusters(true)
6470 Объявляет — extern FThreadSafeCounter GObjectCountDuringLastMarkPhase;
6471 Вызывает GObjectCountDuringLastMarkPhase.Reset()
6480 Цикл — for (FRawObjectIterator It; It; ++It)
6483   Вызывает GObjectCountDuringLastMarkPhase.Increment()
6485   Объявляет — FUObjectItem* ObjItem = *It;
6486   Вызывает checkSlow(ObjItem)
6487   Объявляет — UObject* Obj = static_cast<UObject*>(ObjItem->GetObject());
6488   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
6490     Если (Obj && !ObjItem->HasAnyFlags(EInternalObjectFlags::Native))
6492       Если (Obj)
6492         Операция — 
6496   Если (!Obj->IsA<UField>())
6499     Вызывает UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(ObjItem)
6501   Иначе
6503     Вызывает UE::GC::Private::FGCFlags::ClearMaybeUnreachable_ForGC(ObjItem)
6509 Записывает в GExitPurge значение true
6515 Вызывает GatherUnreachableObjects(false)
6516 Вызывает IncrementalPurgeGarbage(false)
6519 Вызывает GObjectCountDuringLastMarkPhase.Reset()
6522 Цикл — for (FRawObjectIterator It; It; ++It)
6524   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
6526     Если (It->HasAnyFlags(EInternalObjectFlags::Native))
6528       Переходит к следующей итерации — continue;
6532   Вызывает GObjectCountDuringLastMarkPhase.Increment()
6535   Вызывает UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(*It)
6538 Вызывает GatherUnreachableObjects(false)
6539 Вызывает IncrementalPurgeGarbage(false)
6544 Объявляет — UE::TUniqueLock RootsLock(GRootsMutex);
6545 Вызывает ProcessDirtyRootsNoLock()
6546 Вызывает GRoots.Empty()
6549 Вызывает ReleaseGCLock()
```

<a id="sym-1243617"></a>

## UE::GC::Private::CalledSuperARO

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6553 · function

```
bool & UE::GC::Private::CalledSuperARO()
```

Границы Ctags · строки 6553–6557

```
6555 Объявляет — static thread_local bool bCalledSuperARO = false;
6556 Возвращает bCalledSuperARO
```

<a id="sym-1243618"></a>

## UObject::CallAddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6560 · function

```
void UObject::CallAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 6560–6573

```
6562 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6563   Объявляет — bool& bCalledSuperARO = UE::GC::Private::CalledSuperARO();
6564   Объявляет — TGuardValue<bool> CalledSuperAROScope(bCalledSuperARO, false);
6565   Вызывает GetClass()->CallAddReferencedObjects(this, Collector)
6566   Если (!bCalledSuperARO)
6568     Вызывает UE_LOGF(LogGarbage, Warning, "Class %ls or a super class did not call Super::AddReferencedObjects", *GetClass()->GetName())
6570   Ветка препроцессора — #else
6571     Вызывает GetClass()->CallAddReferencedObjects(this, Collector)
```

<a id="sym-1243619"></a>

## UObject::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6575 · function

```
void UObject::AddReferencedObjects(UObject * This,FReferenceCollector & Collector)
```

AST · строки 6575–6583

```
6577 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6578   Записывает в UE::GC::Private::CalledSuperARO() значение true
6579   Вызывает UE::FPropertyBagRepository::Get().AddReferencedInstanceDataObject(This, Collector)
6580   Ветка препроцессора — #else
```

<a id="sym-1243620"></a>

## MarkObjectItemAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6586 · function

```
void MarkObjectItemAsReachable(FUObjectItem * ObjectItem)
```

AST с фрагментами · строки 6586–6615

```
6588 Объявляет — using namespace UE::GC;
6589 Объявляет — using namespace UE::GC::Private;
6591 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
6592   Если (bIsVerse)
6595     Вызывает checkf(GIsFrankenGCCollecting, TEXT("%s is marked as MaybeUnreachable but Reachability Analysis is not in progress"), *static_cast<UObject*>(ObjectItem->GetObject())->GetFullName())
6597   Фрагмент с неоднозначным синтаксисом — else
6600 Вызывает checkf(GIsIncrementalReachabilityPending, TEXT("%s is marked as MaybeUnreachable but Incremental Reachability Analysis is not in progress"), *static_cast<UObject*>(ObjectItem->GetObject())->GetFullName())
6602 Если (FGCFlags::MarkAsReachableInterlocked_ForGC(ObjectItem))
6604   Если (ObjectItem->GetOwnerIndex() >= 0)
6608     Вызывает GReachableObjects.Push(static_cast<UObject*>(ObjectItem->GetObject()))
6610   Иначе
6612     Вызывает GReachableClusters.Push(ObjectItem)
```

<a id="sym-1243621"></a>

## MarkAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6618 · function

```
void MarkAsReachable(const UObjectBase * Obj)
```

AST · строки 6618–6635

```
6620 Объявляет — using namespace UE::GC::Private;
6622 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Obj);
6623 Если (FGCFlags::IsMaybeUnreachable_ForGC(ObjectItem))
6625   Вызывает MarkObjectItemAsReachable<bIsVerse>(ObjectItem)
6627 Иначе
6627   Если (ObjectItem->GetOwnerIndex() > 0)
6629     Объявляет — FUObjectItem* ClusterRootObjectItem = GUObjectArray.IndexToObject(ObjectItem->GetOwnerIndex());
6630     Если (FGCFlags::IsMaybeUnreachable_ForGC(ClusterRootObjectItem))
6632       Вызывает MarkObjectItemAsReachable<bIsVerse>(ClusterRootObjectItem)
```

<a id="sym-1243622"></a>

## UE::GC::MarkNativeStructAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6638 · function

```
void UE::GC::MarkNativeStructAsReachable(Verse::VNativeStruct * NativeStruct)
```

Передаёт управление UE::GC::Private::GReachableNativeStructs.Push с аргументами NativeStruct. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 6638–6641

```
6640 Вызывает UE::GC::Private::GReachableNativeStructs.Push(NativeStruct)
```

<a id="sym-1243623"></a>

## UObjectBase::MarkAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6645 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UObjectBase::MarkAsReachable() const
```

AST · строки 6645–6650

```
6649 Вызывает ::MarkAsReachable</*bIsVerse*/ false>(this)
```

<a id="sym-1243624"></a>

## UObjectBase::AddRef

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6652 · function

```
void UObjectBase::AddRef() const
```

AST · строки 6652–6656

```
6654 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(this);
6655 Вызывает ObjectItem->AddRef()
```

<a id="sym-1243625"></a>

## UObjectBase::ReleaseRef

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6658 · function

```
void UObjectBase::ReleaseRef() const
```

AST · строки 6658–6662

```
6660 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(this);
6661 Вызывает ObjectItem->ReleaseRef()
```

<a id="sym-1243626"></a>

## UObject::VerseMarkAsReachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6667 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UObject::VerseMarkAsReachable() const
```

AST · строки 6667–6670

```
6669 Вызывает ::MarkAsReachable</*bIsVerse*/ true>(this)
```

<a id="sym-1243627"></a>

## FProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6685 · function

```
bool FProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6685–6688

```
6687 Возвращает false
```

<a id="sym-1243628"></a>

## FArrayProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6696 · function

```
bool FArrayProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6696–6700

```
6698 Вызывает check(Inner)
6699 Возвращает Inner->ContainsObjectReference(EncounteredStructProps, InReferenceType)
```

<a id="sym-1243629"></a>

## FMapProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6708 · function

```
bool FMapProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6708–6713

```
6710 Вызывает check(KeyProp)
6711 Вызывает check(ValueProp)
6712 Возвращает KeyProp->ContainsObjectReference(EncounteredStructProps, InReferenceType) || ValueProp->ContainsObjectReference(EncounteredStructProps, InReferenceType)
```

<a id="sym-1243630"></a>

## FSetProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6721 · function

```
bool FSetProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6721–6725

```
6723 Вызывает check(ElementProp)
6724 Возвращает ElementProp->ContainsObjectReference(EncounteredStructProps, InReferenceType)
```

<a id="sym-1243631"></a>

## FStructProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6733 · function

```
bool FStructProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6733–6786

```
6735 Если (EncounteredStructProps.Contains(this))
6737   Возвращает false
6740 Если (!Struct)
6742   Вызывает UE_LOGF(LogGarbage, Warning, "Broken FStructProperty does not have a UStruct: %ls", *GetFullName() )
6743   Возвращает false
6746 Если (EnumHasAnyFlags(InReferenceType, EPropertyObjectReferenceType::Strong) && (Struct->StructFlags & STRUCT_AddStructReferencedObjects))
6748   Возвращает true
6751 Если (Struct->StructFlags & STRUCT_SerializeNative)
6753   Объявляет — UScriptStruct::ICppStructOps* Ops = Struct->GetCppStructOps();
6754   Если (Ops && Ops->HasSerializerObjectReferences(InReferenceType))
6756     Возвращает true
6760 Вызывает EncounteredStructProps.Add(this)
6761 Объявляет — bool bValue = false;
6762 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
6764   Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
6766     Если (It->ContainsObjectReference(EncounteredStructProps, InReferenceType))
6768       Записывает в bValue значение true
6769       Выходит из ближайшего цикла или switch — break;
6772   Ветка препроцессора — #else
6773     Объявляет — FProperty* Property = Struct->PropertyLink;
6774     Цикл с условием — while (Property)
6776       Если (Property->ContainsObjectReference(EncounteredStructProps, InReferenceType))
6778         Записывает в bValue значение true
6779         Выходит из ближайшего цикла или switch — break;
6781       Записывает в Property значение Property->PropertyLinkNext
6784 Вызывает EncounteredStructProps.RemoveSingleSwap(this, EAllowShrinking::No)
6785 Возвращает bValue
```

<a id="sym-1243632"></a>

## FFieldPathProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6788 · function

```
bool FFieldPathProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6788–6791

```
6790 Возвращает !!(InReferenceType & EPropertyObjectReferenceType::Strong)
```

<a id="sym-1243633"></a>

## FDelegateProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6794 · function

```
bool FDelegateProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6794–6797

```
6796 Возвращает !!(InReferenceType & EPropertyObjectReferenceType::Weak)
```

<a id="sym-1243634"></a>

## FMulticastDelegateProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6800 · function

```
bool FMulticastDelegateProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 6800–6803

```
6802 Возвращает !!(InReferenceType & EPropertyObjectReferenceType::Weak)
```

<a id="sym-1243635"></a>

## FOptionalProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6805 · function

```
void FOptionalProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6805–6831

```
6807 Объявляет — using namespace UE::GC;
6808 Если (ValueProperty->ContainsObjectReference(EncounteredStructProps))
6815   Если (ValueProperty->HasIntrusiveUnsetOptionalState())
6817     Вызывает ValueProperty->EmitIntrusiveOptionalReferenceInfo(Schema, BaseOffset + GetOffset_ForGC(), EncounteredStructProps, DebugPath)
6819   Иначе
6823     Объявляет — FSchemaBuilder InnerSchema(ValueProperty->GetSize());
6825     Объявляет — FPropertyStackScope PropertyScope(DebugPath, ValueProperty);
6826     Вызывает ValueProperty->EmitReferenceInfo(InnerSchema, 0, EncounteredStructProps, DebugPath)
6828     Вызывает Schema.Add(DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC(), EMemberType::Optional, InnerSchema.Build()))
```

<a id="sym-1243636"></a>

## FProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6833 · function

```
void FProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6833–6835

```
6834 Пустое тело функции.
```

<a id="sym-1243637"></a>

## FObjectProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6837 · function

```
void FObjectProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6837–6843

```
6839 Цикл — for (int32 Idx = 0, Num = ArrayDim; Idx < Num; ++Idx)
6841   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC() + Idx * sizeof(FObjectPtr), UE::GC::EMemberType::Reference))
```

<a id="sym-1243638"></a>

## FObjectProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6845 · function

```
void FObjectProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

Передаёт управление EmitReferenceInfo с аргументами Schema, BaseOffset, EncounteredStructProps, DebugPath. Сам вызов записан как отдельная инструкция.

AST · строки 6845–6849

```
6848 Вызывает EmitReferenceInfo(Schema, BaseOffset, EncounteredStructProps, DebugPath)
```

<a id="sym-1243639"></a>

## FArrayProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6851 · function

```
void FArrayProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

Передаёт управление EmitReferenceInfo с аргументами Schema, BaseOffset, EncounteredStructProps, DebugPath. Сам вызов записан как отдельная инструкция.

AST · строки 6851–6855

```
6854 Вызывает EmitReferenceInfo(Schema, BaseOffset, EncounteredStructProps, DebugPath)
```

<a id="sym-1243640"></a>

## FMapProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6857 · function

```
void FMapProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

Передаёт управление EmitReferenceInfo с аргументами Schema, BaseOffset, EncounteredStructProps, DebugPath. Сам вызов записан как отдельная инструкция.

AST · строки 6857–6861

```
6860 Вызывает EmitReferenceInfo(Schema, BaseOffset, EncounteredStructProps, DebugPath)
```

<a id="sym-1243641"></a>

## FSetProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6863 · function

```
void FSetProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

Передаёт управление EmitReferenceInfo с аргументами Schema, BaseOffset, EncounteredStructProps, DebugPath. Сам вызов записан как отдельная инструкция.

AST · строки 6863–6867

```
6866 Вызывает EmitReferenceInfo(Schema, BaseOffset, EncounteredStructProps, DebugPath)
```

<a id="sym-1243642"></a>

## FArrayProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6869 · function

```
void FArrayProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6869–6905

```
6871 Объявляет — using namespace UE::GC;
6872 Если (Inner->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong))
6874   Объявляет — bool bUsesFreezableAllocator = EnumHasAnyFlags(ArrayFlags, EArrayPropertyFlags::UsesMemoryImageAllocator);
6875   Объявляет — EMemberType Type = bUsesFreezableAllocator ? EMemberType::FreezableStructArray : EMemberType::StructArray;
6876   Объявляет — FSchemaBuilder InnerSchema(Inner->GetElementSize());
6881   Если ( Inner->IsA(FObjectProperty::StaticClass()) )
6883     Записывает в Type значение bUsesFreezableAllocator ? EMemberType::FreezableReferenceArray : EMemberType::ReferenceArray
6885   Иначе
6885     Если ( Inner->IsA(FInterfaceProperty::StaticClass()) )
6887       Объявляет — FPropertyStackScope PropertyScope(DebugPath, Inner);
6888       Вызывает InnerSchema.Add(UE::GC::DeclareMember(DebugPath, /* offsetof(FScriptInterface, ObjectPointer) */ 0, EMemberType::Reference))
6890     Иначе
6890       Если (Inner->IsA(FFieldPathProperty::StaticClass()))
6892         Записывает в Type значение EMemberType::FieldPathArray
6894       Иначе
6896         Объявляет — FPropertyStackScope PropertyScope(DebugPath, Inner);
6897         Вызывает Inner->EmitReferenceInfo(InnerSchema, 0, EncounteredStructProps, DebugPath)
6899         Вызывает checkf(InnerSchema.NumMembers() > 0, TEXT("%s: Inner GC schema for property %s has no members after returning true from ContainsObjectReference."), *DebugPath.GetPropertyPath(), *Inner->GetName())
6903   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC(), Type, InnerSchema.Build()))
```

<a id="sym-1243643"></a>

## FMapProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6907 · function

```
void FMapProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6907–6924

```
6909 Объявляет — using namespace UE::GC;
6910 Если (ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong))
6912   Объявляет — FSchemaBuilder PairSchema(GetPairStride());
6913   Перебор — for (FProperty* Prop : {KeyProp, ValueProp})
6915     Если (Prop->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong))
6917       Объявляет — FPropertyStackScope PropertyScope(DebugPath, Prop);
6918       Вызывает Prop->EmitReferenceInfo(PairSchema, 0, EncounteredStructProps, DebugPath)
6922   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC(), EMemberType::StructSet, PairSchema.Build()))
```

<a id="sym-1243644"></a>

## FSetProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6926 · function

```
void FSetProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6926–6936

```
6928 Объявляет — using namespace UE::GC;
6929 Если (ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong))
6931   Объявляет — FSchemaBuilder ElementSchema(GetStride());
6932   Объявляет — FPropertyStackScope PropertyScope(DebugPath, ElementProp);
6933   Вызывает ElementProp->EmitReferenceInfo(ElementSchema, 0, EncounteredStructProps, DebugPath)
6934   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC(), EMemberType::StructSet, ElementSchema.Build()))
```

<a id="sym-1243645"></a>

## FStructProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6938 · function

```
void FStructProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6938–6977

```
6940 Объявляет — using namespace UE::GC;
6942 Объявляет — const int32 Offset = BaseOffset + GetOffset_ForGC();
6943 Если (Struct->StructFlags & STRUCT_AddStructReferencedObjects)
6945   Вызывает checkf(Struct->GetCppStructOps()->GetAlignment() >= 8, TEXT("'%s' has AddStructReferencedObjects(), which requires at least 8B alignment "), *Struct->GetPathName())
6946   Объявляет — StructAROFn StructARO = Struct->GetCppStructOps()->AddStructReferencedObjects();
6947   Цикл — for (int32 Idx = 0, Num = ArrayDim; Idx < Num; ++Idx)
6949     Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, Offset + Idx * GetElementSize(), EMemberType::MemberARO, StructARO) )
6954 Объявляет — bool bHasPropertiesWithObjectReferences = false;
6955 Если (Struct->PropertyLink)
6958   Вызывает EncounteredStructProps.Add(this)
6959   Цикл — for (FProperty* Property = Struct->PropertyLink; Property && !bHasPropertiesWithObjectReferences; Property = Property->PropertyLinkNext)
6961     Записывает в bHasPropertiesWithObjectReferences значение Property->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong)
6963   Вызывает EncounteredStructProps.RemoveSingleSwap(this, EAllowShrinking::No)
6967 Если (bHasPropertiesWithObjectReferences)
6969   Цикл — for (int32 Idx = 0, Num = ArrayDim; Idx < Num; ++Idx)
6971     Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
6973       Вызывает Property->EmitReferenceInfo(Schema, Offset + Idx * GetElementSize(), EncounteredStructProps, DebugPath)
```

<a id="sym-1243646"></a>

## FStructProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6979 · function

```
void FStructProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST с фрагментами · строки 6979–6986

```
6981 Вызывает checkf(Struct->GetCppStructOps() && Struct->GetCppStructOps()->IsIntrusiveOptionalSafeForGC(), TEXT("Struct %s contains object references and has an intrusive unset optional state and has not verified that its unset state is safe for GC. ") TEXT("The struct must set WithIntrusiveOptionalSafeForGC in its TStructOpsTypeTraits after ensuring that its object reference fields are nulled in its unset optional state."), *Struct->GetPathName())
6985 Вызывает EmitReferenceInfo(Schema, BaseOffset, EncounteredStructProps, DebugPath)
```

<a id="sym-1243647"></a>

## FInterfaceProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6988 · function

```
void FInterfaceProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6988–6995

```
6990 Объявляет — const int32 Offset = BaseOffset + GetOffset_ForGC();
6991 Цикл — for (int32 Idx = 0, Num = ArrayDim; Idx < Num; ++Idx)
6993   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, Offset + Idx * sizeof(FScriptInterface), UE::GC::EMemberType::Reference) )
```

<a id="sym-1243648"></a>

## FFieldPathProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 6997 · function

```
void FFieldPathProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 6997–7005

```
6999 Операция — static_assert(sizeof(FFieldPath) == sizeof(TFieldPath<FProperty>), "TFieldPath should have the same size as the underlying FFieldPath");
7000 Объявляет — const int32 Offset = BaseOffset + GetOffset_ForGC();
7001 Цикл — for (int32 Idx = 0, Num = ArrayDim; Idx < Num; ++Idx)
7003   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, Offset + Idx * sizeof(FFieldPath), UE::GC::EMemberType::FieldPath))
```

<a id="sym-1243649"></a>

## FOptionalProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7007 · function

```
bool FOptionalProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

Возвращает результат ValueProperty->ContainsObjectReference с аргументами EncounteredStructProps, InReferenceType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7007–7010

```
7009 Возвращает ValueProperty->ContainsObjectReference(EncounteredStructProps, InReferenceType)
```

<a id="sym-1243650"></a>

## UClass::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7015 · function

```
void UClass::AssembleReferenceTokenStream(bool bForce)
```

AST · строки 7015–7030

```
7017 Вызывает LLM_SCOPE(ELLMTag::GC)
7019 Вызывает UE_CLOGF(!IsInGameThread() && !IsGarbageCollectionLocked(), LogGarbage, Fatal, "AssembleReferenceTokenStream for %ls called on a non-game thread while GC is not locked.", *GetFullName())
7021 Если (ClassFlags & CLASS_Native)
7023   Вызывает AssembleReferenceTokenStreamInternal(bForce)
7025 Иначе
7027   Объявляет — FScopeLock NonNativeLock(&GAssembleSchemaLock);
7028   Вызывает AssembleReferenceTokenStreamInternal(bForce)
```

<a id="sym-1243651"></a>

## GetARO

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7032 · function

```
UE::GC::ObjectAROFn GetARO(UClass * Class)
```

AST · строки 7032–7041

```
7034 Объявляет — UE::GC::ObjectAROFn ARO = Class->CppClassStaticFunctions.GetAddReferencedObjects();
7035 Вызывает check(ARO != nullptr)
7036 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7037   Возвращает ARO != &UObject::AddReferencedObjects || UE::IsInstanceDataObjectSupportEnabledForGC(Class) ? ARO : nullptr
7038   Ветка препроцессора — #else
7039     Возвращает ARO != &UObject::AddReferencedObjects ? ARO : nullptr
```

<a id="sym-1243652"></a>

## UClass::AssembleReferenceTokenStreamInternal

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7043 · function

```
void UClass::AssembleReferenceTokenStreamInternal(bool bForce)
```

AST · строки 7043–7097

```
7045 Объявляет — using namespace UE::GC;
7047 Если (!HasAnyClassFlags(CLASS_TokenStreamAssembled) || bForce)
7049   Если (bForce)
7051     Обновляет ClassFlags операцией &= с ~CLASS_TokenStreamAssembled
7055   Объявляет — int32 StartOffset = -GetPropertiesStartOffset();
7057   Объявляет — FSchemaBuilder Schema(/* don't store sizeof(class) to enable super class schema reuse */ 0);
7058   Объявляет — FSchemaView SuperSchema;
7059   Если (UClass* SuperClass = GetSuperClass())
7061     Вызывает SuperClass->AssembleReferenceTokenStreamInternal()
7062     Записывает в SuperSchema значение SuperClass->ReferenceSchema.Get()
7063     Вызывает Schema.Append(SuperSchema, StartOffset - (-SuperClass->GetPropertiesStartOffset()))
7065   Объявляет — const int32 NumSuperMembers = Schema.NumMembers();
7068   Объявляет — FPropertyStack DebugPath;
7069   Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
7072   Цикл — for (TFieldIterator<FProperty> It(this, EFieldIteratorFlags::ExcludeSuper); It; ++It)
7074     Объявляет — FProperty* Property = *It;
7075     Объявляет — FPropertyStackScope PropertyScope(DebugPath, Property);
7076     Вызывает Property->EmitReferenceInfo(Schema, StartOffset, EncounteredStructProps, DebugPath)
7080   Если (ClassFlags & CLASS_Intrinsic)
7082     Вызывает Schema.Append(UE::GC::GetIntrinsicSchema(this), 0)
7088   Объявляет — EOrigin Origin = GetClass()->HasAnyClassFlags(CLASS_NeedsDeferredDependencyLoading) ? EOrigin::Blueprint : EOrigin::Other;
7090   Объявляет — bool bReuseSuper = Schema.NumMembers() == NumSuperMembers && NumSuperMembers > 0 && GetARO(this) == GetARO(GetSuperClass());
7091   Объявляет — FSchemaView View(bReuseSuper ? SuperSchema : Schema.Build(GetARO(this)), Origin);
7092   Вызывает ReferenceSchema.Set(View)
7094   Вызывает checkf(!HasAnyClassFlags(CLASS_TokenStreamAssembled), TEXT("GC schema already assembled for class '%s'"), *GetPathName())
7095   Обновляет ClassFlags операцией |= с CLASS_TokenStreamAssembled
```

<a id="sym-1243653"></a>

## UE::GC::DumpMemoryStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7104 · function

```
AUTORTFM_OPEN void UE::GC::DumpMemoryStats(FOutputDevice & OutputDevice)
```

AST · строки 7104–7125

```
7106 Объявляет — FContextPoolScope Pool;
7107 Объявляет — uint32 TotalWeakCapacity = 0;
7108 Объявляет — uint32 NumContexts = Pool.PeekFree().Num();
7109 Перебор — for (const TUniquePtr<FWorkerContext>& Context : Pool.PeekFree())
7111   Обновляет TotalWeakCapacity операцией += с Context->WeakReferences.Max()
7114 Объявляет — uint32 NumSchemaWords = 0;
7115 Объявляет — uint32 NumSchemas = CountSchemas(NumSchemaWords);
7116 Объявляет — uint32 SchemaKB = (NumSchemas * sizeof(FSchemaHeader) + NumSchemaWords * 8) / 1024;
7117 Объявляет — uint32 ContextsKB = (NumContexts * sizeof(FWorkerContext) + TotalWeakCapacity * sizeof(UObject**))/1024;
7118 Объявляет — uint32 ScratchKB = static_cast<int32>(GScratchPages.CountBytes() / 1024);
7119 Объявляет — uint32 GlobalsKB = (sizeof(GScratchPages) + sizeof(GAROBlocks) + sizeof(GWorkstealingManager) + sizeof(GSlowARO)) / 1024;
7121 Объявляет — uint32 TotalKB = ContextsKB + ScratchKB + GlobalsKB + SchemaKB;
7123 Вызывает OutputDevice.Logf(TEXT("GC mem usage: %dKB total, %dKB scratch, %dKB for %d contexts and %dKB globals (code size) and %dKB for %d schemas"), TotalKB, ScratchKB, ContextsKB, NumContexts, GlobalsKB, SchemaKB, NumSchemas)
```

<a id="sym-1243654"></a>

## UE::GC::FWorkCoordinator::FWorkCoordinator

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7152 · function

```
UE::GC::FWorkCoordinator::FWorkCoordinator(TArrayView<FWorkerContext * > InContexts,int32 NumTaskgraphWorkers)
```

AST · строки 7152–7160

```
7153 Инициализирует — : Contexts(reinterpret_cast<FStealableContext*>(FMemory::Malloc(sizeof(FStealableContext) * InContexts.Num())), InContexts.Num()) , NumStopDirectly(NumTaskgraphWorkers > MaxWorkers ? 0 : 1 + (InContexts.Num() > 5))
7156 Перебор — for (FStealableContext& Context : Contexts)
7158   Вызывает Context.store(InContexts[UE_PTRDIFF_TO_INT32(&Context - Contexts.GetData())], std::memory_order_relaxed)
```

<a id="sym-1243655"></a>

## UE::GC::FWorkCoordinator::~FWorkCoordinator

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7162 · function

```
UE::GC::FWorkCoordinator::~FWorkCoordinator()
```

AST · строки 7162–7171

```
7164 Вызывает check(NumUsedContexts == Contexts.Num())
7165 Перебор — for (FStealableContext& Context : Contexts)
7167   Вызывает check(Context.load(std::memory_order_relaxed) == nullptr)
7170 Вызывает FMemory::Free(Contexts.GetData())
```

<a id="sym-1243656"></a>

## UE::GC::FWorkCoordinator::TryStartWorking

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7175 · function

```
FWorkerContext * UE::GC::FWorkCoordinator::TryStartWorking(int32 WorkerIndex)
```

AST · строки 7175–7184

```
7177 Если (FWorkerContext* Out = Contexts[WorkerIndex].exchange(nullptr))
7179   Операция — ++NumUsedContexts
7180   Возвращает Out
7183 Возвращает nullptr
```

<a id="sym-1243657"></a>

## UE::GC::FWorkCoordinator::StealContext

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7187 · function

```
FWorkerContext * UE::GC::FWorkCoordinator::StealContext()
```

AST · строки 7187–7205

```
7189 Если (NumUsedContexts.load(std::memory_order_relaxed) < Contexts.Num())
7191   Перебор — for (FStealableContext& Context : Contexts)
7193     Если (FWorkerContext* Out = Context.exchange(nullptr))
7195       Операция — ++NumUsedContexts
7196       Операция — ++NumWorkless
7197       Операция — ++NumStopped
7198       Операция — --NumStopDirectly
7199       Возвращает Out
7204 Возвращает nullptr
```

<a id="sym-1243658"></a>

## UE::GC::FWorkCoordinator::ReportOutOfWork

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7210 · function

```
bool UE::GC::FWorkCoordinator::ReportOutOfWork()
```

AST · строки 7210–7222

```
7212 Операция — ++NumWorkless
7215 Если (IsInGameThread() || --NumStopDirectly < 0)
7217   Возвращает true
7220 Операция — ++NumStopped
7221 Возвращает false
```

<a id="sym-1243659"></a>

## UE::GC::FWorkCoordinator::ReportBackToWork

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7225 · function

```
void UE::GC::FWorkCoordinator::ReportBackToWork()
```

AST · строки 7225–7228

```
7227 Операция — --NumWorkless
```

<a id="sym-1243660"></a>

## UE::GC::FWorkCoordinator::KeepSpinning

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7236 · function

```
bool UE::GC::FWorkCoordinator::KeepSpinning()
```

AST · строки 7236–7245

```
7238 Если (NumWorkless.load(std::memory_order_acquire) < Contexts.Num())
7240   Возвращает true
7243 Операция — ++NumStopped
7244 Возвращает false
```

<a id="sym-1243661"></a>

## UE::GC::FWorkCoordinator::Suspend

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7247 · function

```
void UE::GC::FWorkCoordinator::Suspend()
```

AST · строки 7247–7250

```
7249 Операция — ++NumStopped
```

<a id="sym-1243662"></a>

## UE::GC::FWorkCoordinator::SpinUntilAllStopped

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7252 · function

```
FORCENOINLINE void UE::GC::FWorkCoordinator::SpinUntilAllStopped()
```

AST · строки 7252–7258

```
7254 Цикл с условием — while (NumStopped.load() < Contexts.Num())
7256   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1243663"></a>

## UE::GC::SuspendWork

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7261 · function

```
void UE::GC::SuspendWork(FWorkerContext & Context)
```

AST · строки 7261–7268

```
7263 Записывает в Context.bIsSuspended значение true
7264 Если (Context.Coordinator)
7266   Вызывает Context.Coordinator->Suspend()
```

<a id="sym-1243664"></a>

## UE::GC::StealWork

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7270 · function

```
ELoot UE::GC::StealWork(FWorkerContext & Context,FReferenceCollector & Collector,FWorkBlock * & OutBlock,EGCOptions Options)
```

AST · строки 7270–7317

```
7272 Объявляет — FWorkBlockifier& RemainingObjects = Context.ObjectsToSerialize;
7273 Объявляет — FWorkCoordinator& Tailspin = *Context.Coordinator;
7275 Если (OutBlock = RemainingObjects.StealFullBlock(); OutBlock)
7277   Возвращает ELoot::Block
7279 Иначе
7279   Если (FSlowARO::ProcessAllCalls(Context, Collector))
7281     Возвращает ELoot::ARO
7283   Иначе
7283     Если (!(Options & EGCOptions::IncrementalReachability))
7285       Если (FWorkerContext* StolenContext = Tailspin.StealContext())
7287         Записывает в Context.InitialNativeReferences значение StolenContext->InitialNativeReferences
7288         Вызывает Context.SetInitialObjectsPrepadded(StolenContext->GetInitialObjects())
7289         Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
7290           Вызывает Context.SetInitialNativeStructs(StolenContext->GetInitialNativeStructs())
7292         Возвращает ELoot::Context
7295 Если (Tailspin.ReportOutOfWork())
7297   Цикл с условием — while (Tailspin.KeepSpinning())
7299     Вызывает FPlatformProcess::Yield()
7301     Записывает в OutBlock значение RemainingObjects.StealFullBlock()
7302     Если (OutBlock || FSlowARO::ProcessAllCalls(Context, Collector))
7304       Вызывает Tailspin.ReportBackToWork()
7305       Возвращает OutBlock ? ELoot::Block : ELoot::ARO
7308     Если (GReachabilityState.IsTimeLimitExceeded())
7310       Вызывает SuspendWork(Context)
7311       Выходит из ближайшего цикла или switch — break;
7316 Возвращает ELoot::Nothing
```

<a id="sym-1243665"></a>

## UE::GC::InitializeAsyncProcessingContexts

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7319 · function

```
AUTORTFM_DISABLE TArrayView<FWorkerContext * > UE::GC::InitializeAsyncProcessingContexts(FWorkerContext & InContext)
```

AST · строки 7319–7385

```
7321 Объявляет — TArrayView<FWorkerContext*> Contexts;
7323 Если (!GReachabilityState.IsSuspended())
7325   Объявляет — FContextPoolScope ContextPool;
7327   Вызывает checkf(InContext.ObjectsToSerialize.IsUnused(), TEXT("Use InitialObjects instead, ObjectsToSerialize.Add() may only be called during reference processing"))
7328   Вызывает check(InContext.Stats.NumObjects == 0 && InContext.Stats.NumReferences == 0 && InContext.Stats.bFoundGarbageRef == false)
7330   Объявляет — const int32 NumTaskgraphWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
7331   Объявляет — const int32 NumWorkers = FMath::Clamp(NumTaskgraphWorkers, 1, MaxWorkers);
7333   Вызывает GReachabilityState.SetupWorkers(NumWorkers)
7336   Вызывает checkf(ContextPool.NumAllocated() == 1, TEXT("Other contexts forbidden during parallel reference collection. Work-stealing from all live contexts. "))
7338   Записывает в Contexts значение MakeArrayView(GReachabilityState.GetContextArray(), GReachabilityState.GetNumWorkers())
7339   Записывает в Contexts[0] значение &InContext
7340   Перебор — for (FWorkerContext*& Context : Contexts.RightChop(1))
7342     Записывает в Context значение ContextPool.AllocateFromPool()
7345   Вызывает GSlowARO.GetPostInit().SetupWorkerQueues(NumWorkers)
7348   Перебор — for (FWorkerContext* Context : Contexts)
7350     Объявляет — const int32 Idx = Context->GetWorkerIndex();
7351     Вызывает check(Idx >= 0 && Idx < NumWorkers)
7352     Вызывает Context->ObjectsToSerialize.SetAsyncQueue(GWorkstealingManager.Queues[Idx])
7353     Вызывает checkf(!Context->IncrementalStructs.ContainsBatchData(), TEXT("Reachability analysis is done but worker context holds suspended dispatcher state"))
7356 Иначе
7358   Записывает в Contexts значение MakeArrayView(GReachabilityState.GetContextArray(), GReachabilityState.GetNumWorkers())
7361 Объявляет — TConstArrayView<UObject*> InitialObjects = InContext.GetInitialObjects();
7362 Объявляет — TConstArrayView<UObject**> InitialReferences = InContext.InitialNativeReferences;
7363 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
7364   Объявляет — TConstArrayView<Verse::VNativeStruct*> InitialNativeStructs = InContext.GetInitialNativeStructs();
7366 Объявляет — const int32 ObjPerWorker = (InitialObjects.Num() + GReachabilityState.GetNumWorkers() - 1) / GReachabilityState.GetNumWorkers();
7367 Объявляет — const int32 RefPerWorker = (InitialReferences.Num() + GReachabilityState.GetNumWorkers() - 1) / GReachabilityState.GetNumWorkers();
7368 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
7369   Объявляет — const int32 StructPerWorker = (InitialNativeStructs.Num() + GReachabilityState.GetNumWorkers() - 1) / GReachabilityState.GetNumWorkers();
7373 Перебор — for (FWorkerContext* Context : Contexts)
7375   Объявляет — const int32 Idx = Context->GetWorkerIndex();
7377   Вызывает Context->SetInitialObjectsPrepadded(InitialObjects.Mid(Idx * ObjPerWorker, ObjPerWorker))
7378   Записывает в Context->InitialNativeReferences значение InitialReferences.Mid(Idx * RefPerWorker, RefPerWorker)
7379   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
7380     Вызывает Context->SetInitialNativeStructs(InitialNativeStructs.Mid(Idx * StructPerWorker, StructPerWorker))
7384 Возвращает Contexts
```

<a id="sym-1243666"></a>

## UE::GC::ReleaseAsyncProcessingContexts

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7387 · function

```
AUTORTFM_DISABLE void UE::GC::ReleaseAsyncProcessingContexts(FWorkerContext & InContext,TArrayView<FWorkerContext * > Contexts)
```

AST · строки 7387–7406

```
7389 Объявляет — FContextPoolScope ContextPool;
7392 Перебор — for (FWorkerContext* Context : Contexts)
7394   Записывает в Context->Coordinator значение nullptr
7395   Вызывает GWorkstealingManager.Queues[Context->GetWorkerIndex()].CheckEmpty()
7396   Вызывает Context->ObjectsToSerialize.ResetAsyncQueue()
7399 Вызывает GSlowARO.GetPostInit().ResetWorkerQueues()
7401 Перебор — for (FWorkerContext* Context : Contexts.RightChop(1))
7403   Вызывает InContext.Stats.AddStats(Context->Stats)
7404   Вызывает ContextPool.ReturnToPool(Context)
```

<a id="sym-1243667"></a>

## UE::GC::ProcessAsync

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7408 · function

```
void UE::GC::ProcessAsync(void (* ProcessSync)(void *,FWorkerContext &),void * Processor,FWorkerContext & InContext)
```

AST · строки 7408–7488

```
7410 Объявляет — using namespace UE::GC;
7412 Объявляет — TArrayView<FWorkerContext*> Contexts = InitializeAsyncProcessingContexts(InContext);
7414 Объявляет — TSharedRef<FWorkCoordinator> WorkCoordinator = MakeShared<FWorkCoordinator>(Contexts, FTaskGraphInterface::Get().GetNumWorkerThreads());
7415 Перебор — for (FWorkerContext* Context : Contexts)
7417   Записывает в Context->bDidWork значение false
7418   Записывает в Context->Coordinator значение &WorkCoordinator.Get()
7422 Объявляет — TArray<Tasks::TTask<void>> AllWorkerTasks;
7423 Вызывает AllWorkerTasks.Reserve(GReachabilityState.GetNumWorkers() - 1)
7424 Цикл — for (int32 Idx = 1; Idx < GReachabilityState.GetNumWorkers(); ++Idx)
7426   Вызывает AllWorkerTasks.Add(Tasks::Launch(TEXT("CollectReferences"), [=]() { if (FWorkerContext* Context = WorkCoordinator->TryStartWorking(Idx)) { ProcessSync(Processor, *Context); } }))
7436 Если (FWorkerContext* Context = WorkCoordinator->TryStartWorking(0))
7438   Вызывает ProcessSync(Processor, *Context)
7443 Вызывает WorkCoordinator->SpinUntilAllStopped()
7445 Перебор — for (FWorkerContext* Context : Contexts)
7448   Вызывает Context->ResetInitialObjects()
7449   Записывает в Context->InitialNativeReferences значение TConstArrayView<UObject**>()
7450   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
7451     Вызывает Context->ResetInitialNativeStructs()
7455   Если (Context->ObjectsToSerialize.HasWork())
7457     Если (!Context->bDidWork)
7459       Если (GReachabilityState.IsTimeLimitExceeded())
7461         Записывает в Context->bIsSuspended значение true
7463       Иначе
7466         Вызывает WorkCoordinator->TryStartWorking(Context->GetWorkerIndex())
7467         Вызывает ProcessSync(Processor, *Context)
7468         Вызывает checkf(!Context->ObjectsToSerialize.HasWork(), TEXT("GC Context %d was processed but it stil has unfinished work"), Context->GetWorkerIndex())
7471     Вызывает check(GReachabilityState.IsTimeLimitExceeded() || !Context->ObjectsToSerialize.HasWork())
7473   Иначе
7473     Если (!GReachabilityState.IsTimeLimitExceeded())
7476       Записывает в Context->bIsSuspended значение false
7480 Если (!GReachabilityState.CheckIfAnyContextIsSuspended())
7482   Вызывает ReleaseAsyncProcessingContexts(InContext, Contexts)
7487 Вызывает Tasks::Wait(AllWorkerTasks)
```

<a id="sym-1243668"></a>

## UE::GC::ProcessAsync::__anonecbdfbc70c02

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7427 · function

```
UE::GC::ProcessAsync::__anonecbdfbc70c02()
```

Лямбда AST · строки 7427–7432

```
7426 Захват лямбды — [=]
7428 Если (FWorkerContext* Context = WorkCoordinator->TryStartWorking(Idx))
7430   Вызывает ProcessSync(Processor, *Context)
```

<a id="sym-1243669"></a>

## GetNumCollectReferenceWorkers

Source/Runtime/CoreUObject/Private/UObject/GarbageCollection.cpp, строка 7494 · function

```
int32 GetNumCollectReferenceWorkers()
```

AST · строки 7494–7497

```
7496 Возвращает FMath::Clamp(FTaskGraphInterface::Get().GetNumWorkerThreads(), 1, UE::GC::MaxWorkers)
```

<a id="sym-1243670"></a>

## __anonee3d7d990102

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 34 · function

```
__anonee3d7d990102(const TArray<FString>& Args)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — []
35 Объявляет — int64 TotalSize = FGCHistory::Get().GetAllocatedSize();
36 Вызывает UE_LOGF(LogGarbage, Display, "Memory allocated for GC history: %lldb", TotalSize)
```

<a id="sym-1243671"></a>

## __anonee3d7d990202

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 44 · function

```
__anonee3d7d990202(const TArray<FString>& Args)
```

Лямбда AST · строки 44–55

```
43 Захват лямбды — []
45 Если (Args.Num())
47   Объявляет — int32 HistorySize = FMath::Max(0, FCString::Atoi(*Args[0]));
48   Вызывает FGCHistory::Get().SetHistorySize(HistorySize)
49   Вызывает UE_LOGF(LogGarbage, Display, "GC history size changed to: %d", HistorySize)
51 Иначе
53   Вызывает UE_LOGF(LogGarbage, Display, "GC history size currently set to: %d", FGCHistory::Get().GetHistorySize())
```

<a id="sym-1243672"></a>

## FGCHistory::~FGCHistory

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 58 · function

```
FGCHistory::~FGCHistory()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Cleanup()
```

<a id="sym-1243673"></a>

## FGCHistory::Get

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 63 · function

```
FGCHistory & FGCHistory::Get()
```

Границы Ctags · строки 63–67

```
65 Объявляет — static FGCHistory Singleton;
66 Возвращает Singleton
```

<a id="sym-1243674"></a>

## FGCHistory::Cleanup

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 69 · function

```
void FGCHistory::Cleanup(FGCSnapshot & InSnapshot)
```

AST · строки 69–88

```
71 Перебор — for (TPair<FReferenceToken, TArray<FGCDirectReference>*>& DirectReferenceInfos : InSnapshot.DirectReferences)
73   Операция — delete DirectReferenceInfos.Value
75 Вызывает InSnapshot.DirectReferences.Reset()
76 Перебор — for (TPair<const UObject*, FGCObjectInfo*>& ObjectToInfoPair : InSnapshot.ObjectToInfoMap)
78   Операция — delete ObjectToInfoPair.Value
80 Вызывает InSnapshot.ObjectToInfoMap.Reset()
81 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
82   Перебор — for (TPair<const Verse::VCell*, FGCVerseCellInfo*>& VerseCellToInfoPair : InSnapshot.VerseCellToInfoMap)
84     Операция — delete VerseCellToInfoPair.Value
86   Вызывает InSnapshot.VerseCellToInfoMap.Reset()
```

<a id="sym-1243675"></a>

## FGCHistory::Cleanup

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 90 · function

```
void FGCHistory::Cleanup()
```

AST · строки 90–99

```
92 Перебор — for (FGCSnapshot& Snapshot : Snapshots)
94   Вызывает Cleanup(Snapshot)
96 Записывает в GCBarrier значение nullptr
97 Вызывает Snapshots.Empty()
98 Записывает в MostRecentSnapshotIndex значение -1
```

<a id="sym-1243676"></a>

## FGCHistory::SetHistorySize

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 101 · function

```
void FGCHistory::SetHistorySize(int32 HistorySize)
```

AST · строки 101–124

```
103 Если (HistorySize != Snapshots.Num())
105   Вызывает Cleanup()
107   Если (HistorySize > 0)
109     Вызывает Snapshots.AddDefaulted(HistorySize)
112 Если (HistorySize > 0)
114   Если (!GCBarrier)
116     Записывает в GCBarrier значение NewObject<UGCBarrier>(GetTransientPackage(), TEXT("GC_Barrier"), RF_Transient)
117     Вызывает GCBarrier->AddToRoot()
120 Иначе
120   Если (GCBarrier)
122     Вызывает GCBarrier->RemoveFromRoot()
```

<a id="sym-1243677"></a>

## FGCHistory::MergeArrayStructHistory

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 126 · function

```
void FGCHistory::MergeArrayStructHistory(TMap<FReferenceToken,TArray<FGCDirectReference> * > & History,FGCSnapshot & Snapshot)
```

AST · строки 126–142

```
128 Перебор — for (TPair<FReferenceToken, TArray<FGCDirectReference>*>& ReferencePair : History)
130   Объявляет — FReferenceToken Referencer = GetInfoReferenceToken(ReferencePair.Key, Snapshot);
131   Объявляет — TArray<FGCDirectReference>*& DirectReferencesInfoArray = Snapshot.DirectReferences.FindOrAdd(Referencer);
132   Если (!DirectReferencesInfoArray)
134     Записывает в DirectReferencesInfoArray значение new TArray<FGCDirectReference>()
135     Вызывает DirectReferencesInfoArray->Reserve(ReferencePair.Value->Num())
137   Перебор — for (FGCDirectReference& DirectReference : *ReferencePair.Value)
139     Вызывает DirectReferencesInfoArray->Add(FGCDirectReference(GetInfoReferenceToken(DirectReference.Reference, Snapshot), DirectReference.ReferencerName))
```

<a id="sym-1243678"></a>

## FGCHistory::GetInfoReferenceToken

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 144 · function

```
FReferenceToken FGCHistory::GetInfoReferenceToken(FReferenceToken InToken,FGCSnapshot & Snapshot)
```

AST · строки 144–160

```
146 Выбор ветви — switch (InToken.GetType())
148   Ветка EReferenceTokenType::Object
149     Возвращает FReferenceToken(FGCObjectInfo::FindOrAddInfoHelper(InToken.AsObject(), Snapshot.ObjectToInfoMap))
150   Ветка EReferenceTokenType::VerseCell
151   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
152     Возвращает FReferenceToken(FGCVerseCellInfo::FindOrAddInfoHelper(InToken.AsVerseCell(), Snapshot.VerseCellToInfoMap))
153     Ветка препроцессора — #else
154       Вызывает unimplemented()
155       Возвращает InToken
157   Ветка default
158     Возвращает InToken
```

<a id="sym-1243679"></a>

## FGCHistory::Update

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 162 · function

```
void FGCHistory::Update(TConstArrayView<TUniquePtr<UE::GC::FWorkerContext>> Contexts)
```

AST · строки 162–181

```
164 Если (IsActive())
167   Записывает в MostRecentSnapshotIndex значение (MostRecentSnapshotIndex + 1) % Snapshots.Num()
168   Объявляет — FGCSnapshot& CurrentSnapshot = Snapshots[MostRecentSnapshotIndex];
169   Если (CurrentSnapshot.DirectReferences.Num())
172     Вызывает Cleanup(CurrentSnapshot)
176   Перебор — for (const TUniquePtr<UE::GC::FWorkerContext>& Context : Contexts)
178     Вызывает MergeArrayStructHistory(Context->History, CurrentSnapshot)
```

<a id="sym-1243680"></a>

## FGCHistory::GetSnapshot

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 183 · function

```
FGCSnapshot * FGCHistory::GetSnapshot(int32 HistoryLevel)
```

AST · строки 183–207

```
186 Записывает в HistoryLevel значение FMath::Abs(HistoryLevel)
187 Если (HistoryLevel >= Snapshots.Num())
190   Записывает в HistoryLevel значение (Snapshots.Num() - 1)
192 Объявляет — int32 SnapshotIndex = MostRecentSnapshotIndex - HistoryLevel;
193 Если (SnapshotIndex < 0)
196   Обновляет SnapshotIndex операцией += с Snapshots.Num()
198 Если (SnapshotIndex >= 0 && SnapshotIndex < Snapshots.Num() && Snapshots[SnapshotIndex].ObjectToInfoMap.Num())
200   Возвращает &Snapshots[SnapshotIndex]
202 Иначе
205   Возвращает nullptr
```

<a id="sym-1243681"></a>

## FGCHistory::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 209 · function

```
int64 FGCHistory::GetAllocatedSize() const
```

AST · строки 209–217

```
211 Объявляет — int64 TotalSize = Snapshots.GetAllocatedSize();
212 Перебор — for (const FGCSnapshot& Snapshot : Snapshots)
214   Обновляет TotalSize операцией += с Snapshot.GetAllocatedSize()
216 Возвращает TotalSize
```

<a id="sym-1243682"></a>

## FGCSnapshot::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionHistory.cpp, строка 219 · function

```
int64 FGCSnapshot::GetAllocatedSize() const
```

AST · строки 219–232

```
221 Объявляет — int64 TotalSize = ObjectToInfoMap.GetAllocatedSize() + ObjectToInfoMap.Num() * sizeof(FGCObjectInfo);
222 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
223   Обновляет TotalSize операцией += с VerseCellToInfoMap.GetAllocatedSize() + VerseCellToInfoMap.Num() * sizeof(FGCVerseCellInfo)
226 Обновляет TotalSize операцией += с DirectReferences.GetAllocatedSize()
227 Перебор — for (const TPair<FReferenceToken, TArray<FGCDirectReference>*>& ReferencePair : DirectReferences)
229   Обновляет TotalSize операцией += с ReferencePair.Value->GetAllocatedSize()
231 Возвращает TotalSize
```

<a id="sym-1243683"></a>

## IsGarbageCollectionWaiting

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternal.h, строка 20 · function

```
bool IsGarbageCollectionWaiting()
```

Возвращает результат GGCSingleton->IsGCWaiting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GGCSingleton->IsGCWaiting()
```

<a id="sym-1243684"></a>

## UE::GC::Private::FGCFlags::SetUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 34 · function

```
void UE::GC::Private::FGCFlags::SetUnreachable(FUObjectItem * ObjectItem)
```

Передаёт управление ObjectItem->AtomicallySetFlag_ForGC с аргументами EInternalObjectFlags::Unreachable. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает ObjectItem->AtomicallySetFlag_ForGC(EInternalObjectFlags::Unreachable)
```

<a id="sym-1243685"></a>

## UE::GC::Private::FGCFlags::SetReachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 39 · function

```
void UE::GC::Private::FGCFlags::SetReachable_ForGC(FUObjectItem * ObjectItem)
```

Передаёт управление ObjectItem->AtomicallySetFlag_ForGC с аргументами ReachableObjectFlag. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ObjectItem->AtomicallySetFlag_ForGC(ReachableObjectFlag)
```

<a id="sym-1243686"></a>

## UE::GC::Private::FGCFlags::IsReachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 44 · function

```
bool UE::GC::Private::FGCFlags::IsReachable_ForGC(const FUObjectItem * ObjectItem)
```

AST · строки 44–47

```
46 Возвращает !!(ObjectItem->GetFlagsInternal() & int32(ReachableObjectFlag))
```

<a id="sym-1243687"></a>

## UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 49 · function

```
void UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(FUObjectItem * ObjectItem)
```

AST · строки 49–53

```
51 Вызывает ObjectItem->AtomicallyClearFlag_ForGC(ReachableObjectFlag)
52 Вызывает ObjectItem->AtomicallySetFlag_ForGC(MaybeUnreachableObjectFlag)
```

<a id="sym-1243688"></a>

## UE::GC::Private::FGCFlags::ClearMaybeUnreachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 55 · function

```
void UE::GC::Private::FGCFlags::ClearMaybeUnreachable_ForGC(FUObjectItem * ObjectItem)
```

AST · строки 55–59

```
57 Вызывает ObjectItem->AtomicallyClearFlag_ForGC(MaybeUnreachableObjectFlag)
58 Вызывает ObjectItem->AtomicallySetFlag_ForGC(ReachableObjectFlag)
```

<a id="sym-1243689"></a>

## UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 61 · function

```
bool UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(const FUObjectItem * ObjectItem)
```

AST · строки 61–64

```
63 Возвращает !!(ObjectItem->GetFlagsInternal() & int32(MaybeUnreachableObjectFlag))
```

<a id="sym-1243690"></a>

## UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 66 · function

```
bool UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(const UObject * Object)
```

AST · строки 66–70

```
68 Объявляет — const FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(GUObjectArray.ObjectToIndex(Object));
69 Возвращает IsMaybeUnreachable_ForGC(ObjectItem)
```

<a id="sym-1243691"></a>

## UE::GC::Private::FGCFlags::ThisThreadAtomicallyClearedRFUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 72 · function

```
bool UE::GC::Private::FGCFlags::ThisThreadAtomicallyClearedRFUnreachable(FUObjectItem * ObjectItem)
```

Возвращает результат ObjectItem->AtomicallyClearFlag_ForGC с аргументами EInternalObjectFlags::Unreachable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ObjectItem->AtomicallyClearFlag_ForGC(EInternalObjectFlags::Unreachable)
```

<a id="sym-1243692"></a>

## UE::GC::Private::FGCFlags::ThisThreadAtomicallySetFlag_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 77 · function

```
bool UE::GC::Private::FGCFlags::ThisThreadAtomicallySetFlag_ForGC(FUObjectItem * ObjectItem,EInternalObjectFlags Flag)
```

Возвращает результат ObjectItem->AtomicallySetFlag_ForGC с аргументами Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ObjectItem->AtomicallySetFlag_ForGC(Flag)
```

<a id="sym-1243693"></a>

## UE::GC::Private::FGCFlags::ThisThreadAtomicallyClearedFlag_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 82 · function

```
bool UE::GC::Private::FGCFlags::ThisThreadAtomicallyClearedFlag_ForGC(FUObjectItem * ObjectItem,EInternalObjectFlags Flag)
```

Возвращает результат ObjectItem->AtomicallyClearFlag_ForGC с аргументами Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ObjectItem->AtomicallyClearFlag_ForGC(Flag)
```

<a id="sym-1243694"></a>

## UE::GC::Private::FGCFlags::FastMarkAsReachableInterlocked_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 87 · function

```
void UE::GC::Private::FGCFlags::FastMarkAsReachableInterlocked_ForGC(FUObjectItem * ObjectItem)
```

AST · строки 87–91

```
89 Вызывает FPlatformAtomics::InterlockedAnd(&ObjectItem->FlagsAndRefCount, ~(int64(MaybeUnreachableObjectFlag) << 32))
90 Вызывает FPlatformAtomics::InterlockedOr(&ObjectItem->FlagsAndRefCount, int64(ReachableObjectFlag) << 32)
```

<a id="sym-1243695"></a>

## UE::GC::Private::FGCFlags::FastMarkAsReachableAndClearReachableInClusterInterlocked_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 93 · function

```
void UE::GC::Private::FGCFlags::FastMarkAsReachableAndClearReachableInClusterInterlocked_ForGC(FUObjectItem * ObjectItem)
```

AST · строки 93–97

```
95 Вызывает FPlatformAtomics::InterlockedAnd(&ObjectItem->FlagsAndRefCount, ~(int64(MaybeUnreachableObjectFlag | EInternalObjectFlags::ReachableInCluster) << 32))
96 Вызывает FPlatformAtomics::InterlockedOr(&ObjectItem->FlagsAndRefCount, int64(ReachableObjectFlag) << 32)
```

<a id="sym-1243696"></a>

## UE::GC::Private::FGCFlags::MarkAsReachableInterlocked_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 99 · function

```
bool UE::GC::Private::FGCFlags::MarkAsReachableInterlocked_ForGC(FUObjectItem * ObjectItem)
```

AST · строки 99–109

```
101 Объявляет — const int32 FlagToClear = int32(MaybeUnreachableObjectFlag);
102 Если (ObjectItem->GetFlagsInternal() & FlagToClear)
104   Объявляет — int64 Old = FPlatformAtomics::InterlockedAnd(&ObjectItem->FlagsAndRefCount, ~((int64)FlagToClear << 32));
105   Вызывает FPlatformAtomics::InterlockedOr(&ObjectItem->FlagsAndRefCount, int64(ReachableObjectFlag) << 32)
106   Возвращает FUObjectItem::GetFlagsInternal(Old) & FlagToClear
108 Возвращает false
```

<a id="sym-1243697"></a>

## UE::GC::Private::FGCFlags::OffsetOfFlags_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 111 · function

```
::size_t UE::GC::Private::FGCFlags::OffsetOfFlags_ForGC()
```

Возвращает результат offsetof с аргументами FUObjectItem, FlagsAndRefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает offsetof(FUObjectItem, FlagsAndRefCount)
```

<a id="sym-1243698"></a>

## UE::GC::Private::FGCFlags::SwapReachableAndMaybeUnreachable

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 116 · function

```
void UE::GC::Private::FGCFlags::SwapReachableAndMaybeUnreachable()
```

AST · строки 116–123

```
120 Вызывает GUObjectArray.LockInternalArray()
121 Вызывает Swap(ReachableObjectFlag, MaybeUnreachableObjectFlag)
122 Вызывает GUObjectArray.UnlockInternalArray()
```

<a id="sym-1243699"></a>

## UE::GC::Private::FGCFlags::GetReachableFlagValue_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 125 · function

```
EInternalObjectFlags UE::GC::Private::FGCFlags::GetReachableFlagValue_ForGC()
```

AST · строки 125–128

```
127 Возвращает ReachableObjectFlag
```

<a id="sym-1243700"></a>

## UE::GC::Private::FGCFlags::GetMaybeUnreachableFlagValue_ForGC

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 130 · function

```
EInternalObjectFlags UE::GC::Private::FGCFlags::GetMaybeUnreachableFlagValue_ForGC()
```

AST · строки 130–133

```
132 Возвращает MaybeUnreachableObjectFlag
```

<a id="sym-1243701"></a>

## UE::GC::Private::FGCFlags::IsIncrementalGatherUnreachableSupported

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionInternalFlags.h, строка 135 · function

```
bool UE::GC::Private::FGCFlags::IsIncrementalGatherUnreachableSupported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-1243702"></a>

## UE::GC::ToBit

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 18 · function

```
uint32 UE::GC::ToBit(EMemberType Type)
```

AST · строки 18–18

```
18 Возвращает 1u << static_cast<uint32>(Type)
```

<a id="sym-1243703"></a>

## UE::GC::IsIn

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 28 · function

```
bool UE::GC::IsIn(EMemberType Type)
```

AST · строки 28–31

```
30 Возвращает !!(Types & ToBit(Type))
```

<a id="sym-1243704"></a>

## UE::GC::ToInt

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 33 · function

```
uint8 UE::GC::ToInt(EMemberType Type)
```

AST · строки 33–37

```
35 Вызывает check((uint8)Type < MemberTypeCount)
36 Возвращает (uint8)Type
```

<a id="sym-1243705"></a>

## UE::GC::ToName

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 39 · function

```
FName UE::GC::ToName(EMemberType Type)
```

AST · строки 39–73

```
41 Операция — struct FMemberTypeNames { FMemberTypeNames() { Names[(uint8)EMemberType::Stop] = "Stop"; Names[(uint8)EMemberType::Jump] = "Jump"; Names[(uint8)EMemberType::Reference] = "Reference"; Names[(uint8)EMemberType::ReferenceArray] = "ReferenceArray"; Names[(uint8)EMemberType::StructArray] = "StructArray"; Names[(uint8)EMemberType::StridedArray] = "StridedArray"; Names[(uint8)EMemberType::StructSet] = "StructSet"; Names[(uint8)EMemberType::FieldPath] = "FieldPath"; Names[(uint8)EMemberType::FieldPathArray] = "FieldPathArray"; Names[(uint8)EMemberType::FreezableReferenceArray] = "FreezableReferenceArray"; Names[(uint8)EMemberType::FreezableStructArray] = "FreezableStructArray"; Names[(uint8)EMemberType::Optional] = "Optional"; Names[(uint8)EMemberType::DynamicallyTypedValue] = "DynamicallyTypedValue"; Names[(uint8)EMemberType::ARO] = "ARO"; Names[(uint8)EMemberType::SlowARO] = "SlowARO"; Names[(uint8)EMemberType::MemberARO] = "MemberARO"; #if WITH_VERSE_VM || defined(__INTELLISENSE__) Names[(uint8)EMemberType::VerseValue] = "VerseValue"; Names[(uint8)EMemberType::VerseValueArray] = "VerseValueArray"; #endif } FName Names[MemberTypeCount]; }
70 Объявляет — static FMemberTypeNames MemberTypes;
71 Вызывает check(!MemberTypes.Names[ToInt(Type)].IsNone())
72 Возвращает MemberTypes.Names[ToInt(Type)]
```

<a id="sym-1243706"></a>

## UE::GC::ToName::FMemberTypeNames::FMemberTypeNames

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 43 · function

```
UE::GC::ToName::FMemberTypeNames::FMemberTypeNames()
```

AST · строки 43–65

```
45 Записывает в Names[(uint8)EMemberType::Stop] значение "Stop"
46 Записывает в Names[(uint8)EMemberType::Jump] значение "Jump"
47 Записывает в Names[(uint8)EMemberType::Reference] значение "Reference"
48 Записывает в Names[(uint8)EMemberType::ReferenceArray] значение "ReferenceArray"
49 Записывает в Names[(uint8)EMemberType::StructArray] значение "StructArray"
50 Записывает в Names[(uint8)EMemberType::StridedArray] значение "StridedArray"
51 Записывает в Names[(uint8)EMemberType::StructSet] значение "StructSet"
52 Записывает в Names[(uint8)EMemberType::FieldPath] значение "FieldPath"
53 Записывает в Names[(uint8)EMemberType::FieldPathArray] значение "FieldPathArray"
54 Записывает в Names[(uint8)EMemberType::FreezableReferenceArray] значение "FreezableReferenceArray"
55 Записывает в Names[(uint8)EMemberType::FreezableStructArray] значение "FreezableStructArray"
56 Записывает в Names[(uint8)EMemberType::Optional] значение "Optional"
57 Записывает в Names[(uint8)EMemberType::DynamicallyTypedValue] значение "DynamicallyTypedValue"
58 Записывает в Names[(uint8)EMemberType::ARO] значение "ARO"
59 Записывает в Names[(uint8)EMemberType::SlowARO] значение "SlowARO"
60 Записывает в Names[(uint8)EMemberType::MemberARO] значение "MemberARO"
61 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
62   Записывает в Names[(uint8)EMemberType::VerseValue] значение "VerseValue"
63   Записывает в Names[(uint8)EMemberType::VerseValueArray] значение "VerseValueArray"
```

<a id="sym-1243707"></a>

## UE::GC::IsSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 79 · function

```
bool UE::GC::IsSet(FMemberWord Word)
```

AST · строки 79–82

```
81 Возвращает !!reinterpret_cast<const uint64&>(Word)
```

<a id="sym-1243708"></a>

## UE::GC::ToWord

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 84 · function

```
FMemberWord UE::GC::ToWord(ObjectAROFn In)
```

AST · строки 84–89

```
86 Объявляет — FMemberWord Out;
87 Записывает в Out.ObjectARO значение In
88 Возвращает Out
```

<a id="sym-1243709"></a>

## UE::GC::FSchemaView::GetHeader

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 93 · function

```
FSchemaHeader & UE::GC::FSchemaView::GetHeader()
```

Границы Ctags · строки 93–97

```
95 Вызывает check(GetWords())
96 Возвращает *(reinterpret_cast<FSchemaHeader*>(Handle & ~OriginBit) - 1)
```

<a id="sym-1243710"></a>

## UE::GC::FSchemaView::TryGetHeader

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 99 · function

```
FSchemaHeader * UE::GC::FSchemaView::TryGetHeader()
```

AST · строки 99–102

```
101 Возвращает IsEmpty() ? nullptr : &GetHeader()
```

<a id="sym-1243711"></a>

## UE::GC::VisitInnerSchemas

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 107 · function

```
void UE::GC::VisitInnerSchemas(FSchemaView Schema,Fn Visitor)
```

AST · строки 107–130

```
109 Вызывает check(!Schema.IsEmpty())
110 Объявляет — const FMemberWord* WordIt = Schema.GetWords();
111 Цикл с условием — while (true)
113   Объявляет — FMemberWord Word = *WordIt++;
114   Перебор — for (Private::FMemberUnpacked Member : Word.Members)
116     Если (IsIn<StopTypes>(Member.Type))
118       Завершает вызов без значения
120     Иначе
120       Если (IsIn<ExtraWordTypes>(Member.Type))
122         Объявляет — FMemberWord ExtraWord = *WordIt++;
123         Если (IsIn<InnerSchemaTypes>(Member.Type))
125           Вызывает Visitor(ExtraWord.InnerSchema)
```

<a id="sym-1243712"></a>

## UE::GC::AddSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 132 · function

```
void UE::GC::AddSchemaReference(FSchemaView Schema)
```

AST · строки 132–135

```
134 Вызывает Schema.GetHeader().RefCount.fetch_add(1)
```

<a id="sym-1243713"></a>

## UE::GC::DropSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 137 · function

```
void UE::GC::DropSchemaReference(FSchemaView Schema)
```

AST · строки 137–145

```
139 Объявляет — FSchemaHeader& Header = Schema.GetHeader();
140 Если (Header.RefCount.fetch_sub(1) == 1)
142   Вызывает VisitInnerSchemas(Schema, &DropSchemaReference)
143   Вызывает FMemory::Free(&Header)
```

<a id="sym-1243714"></a>

## UE::GC::TryAddSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 147 · function

```
void UE::GC::TryAddSchemaReference(FSchemaView Schema)
```

AST · строки 147–153

```
149 Если (!Schema.IsEmpty())
151   Вызывает AddSchemaReference(Schema)
```

<a id="sym-1243715"></a>

## UE::GC::TryDropSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 155 · function

```
void UE::GC::TryDropSchemaReference(FSchemaView Schema)
```

AST · строки 155–161

```
157 Если (!Schema.IsEmpty())
159   Вызывает DropSchemaReference(Schema)
```

<a id="sym-1243716"></a>

## UE::GC::TryAddSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 163 · function

```
void UE::GC::TryAddSchemaReference(FMemberDeclaration & Member)
```

AST · строки 163–169

```
165 Если (IsIn<InnerSchemaTypes>(Member.Type))
167   Вызывает AddSchemaReference(Member.ExtraWord.InnerSchema)
```

<a id="sym-1243717"></a>

## UE::GC::TryDropSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 171 · function

```
void UE::GC::TryDropSchemaReference(FMemberDeclaration & Member)
```

AST · строки 171–177

```
173 Если (IsIn<InnerSchemaTypes>(Member.Type))
175   Вызывает DropSchemaReference(Member.ExtraWord.InnerSchema)
```

<a id="sym-1243718"></a>

## UE::GC::ReplaceSchemaReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 179 · function

```
void UE::GC::ReplaceSchemaReference(FSchemaView & Out,FSchemaView New)
```

AST · строки 179–187

```
181 Если (Out.GetWords() != New.GetWords())
183   Вызывает TryAddSchemaReference(New)
184   Вызывает TryDropSchemaReference(Out)
185   Записывает в Out значение New
```

<a id="sym-1243719"></a>

## UE::GC::FSchemaOwner::FSchemaOwner

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 189 · function

```
UE::GC::FSchemaOwner::FSchemaOwner(FSchemaView Schema)
```

AST · строки 189–194

```
190 Инициализирует — : SchemaView(reinterpret_cast<uint64&>(Schema))
192 Операция — static_assert(sizeof(FSchemaOwner) == sizeof(FSchemaView) && alignof(FSchemaOwner) == alignof(FSchemaView) && offsetof(FSchemaOwner, SchemaView) == 0);
193 Вызывает TryAddSchemaReference(Schema)
```

<a id="sym-1243720"></a>

## UE::GC::FSchemaOwner::Set

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 196 · function

```
void UE::GC::FSchemaOwner::Set(FSchemaView In)
```

AST · строки 196–199

```
198 Вызывает ReplaceSchemaReference(reinterpret_cast<FSchemaView&>(SchemaView), In)
```

<a id="sym-1243721"></a>

## UE::GC::FSchemaOwner::Reset

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 201 · function

```
void UE::GC::FSchemaOwner::Reset()
```

AST · строки 201–205

```
203 Вызывает TryDropSchemaReference(Get())
204 Записывает в SchemaView значение 0
```

<a id="sym-1243722"></a>

## UE::GC::ToName

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 209 · function

```
FName UE::GC::ToName(EMemberlessId Id)
```

AST · строки 209–227

```
211 Операция — static_assert(EMemberlessId::Collector == static_cast<EMemberlessId>(1u));
212 Операция — static_assert(EMemberlessId::Max == EMemberlessId::InitialReference);
214 Объявляет — static FName Names[] = { FName(EName::Error), FName("Collector"), // EMemberlessId::Collector FName("Class"), // EMemberlessId::Class FName("Outer"), // EMemberlessId::Outer FName("ExternalPackage"), // EMemberlessId::ExternalPackage FName("ClassOuter"), // EMemberlessId::ClassOuter FName("InitialReference"), // EMemberlessId::InitialReference };
225 Вызывает check(static_cast<uint32>(Id) < UE_ARRAY_COUNT(Names))
226 Возвращает Names[static_cast<uint32>(Id)]
```

<a id="sym-1243723"></a>

## UE::GC::FMemberId::StaticAssert

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 229 · function

```
void UE::GC::FMemberId::StaticAssert()
```

AST · строки 229–232

```
231 Операция — static_assert((1u << MemberlessIdBits) >= static_cast<uint32>(EMemberlessId::Max), "Need to bump MemberlessIdBits");
```

<a id="sym-1243724"></a>

## UE::GC::GetMemberDebugInfo

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 234 · function

```
FMemberInfo UE::GC::GetMemberDebugInfo(FSchemaView Schema,FMemberId Id)
```

AST · строки 234–281

```
236 Если (Id.IsMemberless())
239   Возвращает {-1, ToName(Id.AsMemberless()) }
242 Объявляет — int32 Offset = -1;
243 Объявляет — int32 DebugNameIdx = -1;
244 Объявляет — const uint32 FindIdx = Id.GetIndex();
245 Объявляет — uint32 MemberIdx = 0;
246 Объявляет — uint32 JumpedWords = 0;
247 Объявляет — uint32 NumJumps = 0;
248 Объявляет — const FMemberWord* WordIt = Schema.GetWords();
249 Цикл с условием — while (true)
251   Перебор — for (Private::FMemberUnpacked Member : WordIt++->Members)
253     Обновляет WordIt операцией += с IsIn<ExtraWordTypes>(Member.Type)
255     Если (MemberIdx++ == FindIdx)
257       Если (IsIn<StopTypes | ToBit(EMemberType::Jump)>(Member.Type))
259         Возвращает { IntCastChecked<int32>(Member.WordOffset), ToName(Member.Type) }
262       Записывает в Offset значение IntCastChecked<int32>(8 * (JumpedWords + Member.WordOffset))
264       Ветка препроцессора — #if UE_GC_DEBUGNAMES // Must visit all remaining words to find start of debug names
265         Записывает в DebugNameIdx значение FindIdx - NumJumps
266         Ветка препроцессора — #else
267           Возвращает { Offset, ToName(Member.Type) }
270     Иначе
270       Если (IsIn<StopTypes>(Member.Type))
272         Возвращает { Offset, DebugNameIdx >= 0 ? ((FName*)WordIt)[DebugNameIdx] : EName::Error }
274       Иначе
274         Если (Member.Type == EMemberType::Jump)
276           Обновляет JumpedWords операцией += с (Member.WordOffset + 1) * FMemberPacked::OffsetRange
277           Операция — ++NumJumps
```

<a id="sym-1243725"></a>

## UE::GC::FSchemaBuilder::FSchemaBuilder

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 285 · function

```
UE::GC::FSchemaBuilder::FSchemaBuilder(uint32 InStride,std::initializer_list<FMemberDeclaration> InMembers)
```

AST · строки 285–295

```
286 Инициализирует — : Members(InMembers) , StructStride(InStride)
289 Вызывает checkf(StructStride % 8 == 0, TEXT("Structs containing TObjectPtr/UObject* references must be 8-byte aligned"))
291 Перебор — for (FMemberDeclaration& Member : Members)
293   Вызывает TryAddSchemaReference(Member)
```

<a id="sym-1243726"></a>

## UE::GC::FSchemaBuilder::~FSchemaBuilder

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 297 · function

```
UE::GC::FSchemaBuilder::~FSchemaBuilder()
```

AST · строки 297–307

```
299 Вызывает check(StructStride % 8 == 0)
300 Вызывает check(!BuiltSchema || BuiltSchema->Get().IsEmpty() || FSchemaView(BuiltSchema->Get()).GetHeader().RefCount.load() > 0)
301 Вызывает check(!BuiltSchema || BuiltSchema->Get().IsEmpty() || FSchemaView(BuiltSchema->Get()).GetHeader().StructStride == StructStride)
303 Перебор — for (FMemberDeclaration& Member : Members)
305   Вызывает TryDropSchemaReference(Member)
```

<a id="sym-1243727"></a>

## UE::GC::FSchemaBuilder::Add

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 309 · function

```
void UE::GC::FSchemaBuilder::Add(FMemberDeclaration Member)
```

AST · строки 309–317

```
311 Вызывает checkf(IsIn<ExtraWordTypes>(Member.Type) == IsSet(Member.ExtraWord), TEXT("FSchemaBuilder::Add while IsIn(Type) doesn't match IsSet(ExtraWord). DebugName:%s"), *Member.DebugName.ToString())
312 Вызывает checkf(IsIn<~GeneratedTypes>(Member.Type), TEXT("Member type %d is generated by Build() and shouldn't be declared"), int32{EnumToUnderlyingType(Member.Type)})
313 Вызывает check(!BuiltSchema.IsSet())
315 Вызывает Members.Add(Member)
316 Вызывает TryAddSchemaReference(Member)
```

<a id="sym-1243728"></a>

## UE::GC::CopyDebugNames

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 319 · function

```
void UE::GC::CopyDebugNames(const FName * In,TArrayView<FMemberDeclaration> Out)
```

AST · строки 319–329

```
321 Перебор — for (FMemberDeclaration& Member : Out)
323   Ветка препроцессора — #if UE_GC_DEBUGNAMES
324     Записывает в Member.DebugName значение *In++
325     Ветка препроцессора — #else
326       Записывает в Member.DebugName значение ToName(Member.Type)
```

<a id="sym-1243729"></a>

## UE::GC::FSchemaBuilder::Append

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 331 · function

```
void UE::GC::FSchemaBuilder::Append(FSchemaView SuperSchema,int32 OffsetForProperties)
```

AST · строки 331–364

```
333 Если (SuperSchema.IsEmpty())
335   Завершает вызов без значения
338 Объявляет — uint32 JumpedWords = 0;
339 Объявляет — const int32 OldNum = Members.Num();
340 Объявляет — const FMemberWord* WordIt = SuperSchema.GetWords();
341 Цикл с условием — while (true)
343   Объявляет — FMemberWord Word = *WordIt++;
344   Перебор — for (Private::FMemberUnpacked Member : Word.Members)
346     Объявляет — FMemberWord ExtraWord = IsIn<ExtraWordTypes>(Member.Type) ? *WordIt++ : FMemberWord{};
348     Если (IsIn<StopTypes>(Member.Type))
350       Вызывает CopyDebugNames((const FName*)WordIt, MakeArrayView(Members).RightChop(OldNum))
351       Завершает вызов без значения
353     Иначе
353       Если (Member.Type == EMemberType::Jump)
355         Обновляет JumpedWords операцией += с (Member.WordOffset + 1) * FMemberPacked::OffsetRange
357       Иначе
359         Вызывает Members.Add({ FName(), OffsetForProperties + (JumpedWords + Member.WordOffset) * 8, Member.Type, ExtraWord})
360         Вызывает TryAddSchemaReference(Members.Last())
```

<a id="sym-1243730"></a>

## UE::GC::FSchemaPacker::FSchemaPacker

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 369 · function

```
UE::GC::FSchemaPacker::FSchemaPacker(TArrayView<FMemberDeclaration> Members)
```

AST · строки 369–376

```
371 Записывает в WordIdx значение Words.AddZeroed()
372 Перебор — for (const FMemberDeclaration& Member : Members)
374   Вызывает Pack(Member)
```

<a id="sym-1243731"></a>

## UE::GC::FSchemaPacker::Pack

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 388 · function

```
void UE::GC::FSchemaPacker::Pack(const FMemberDeclaration & Member)
```

AST · строки 388–407

```
390 Объявляет — uint16 RelativeWordOffset = IsIn<StopTypes>(Member.Type) ? IntCastChecked<uint16>(Member.Offset) : GenerateJumps(Member.Offset);
392 Если (TOptional<FStridedLayout> StridedLayout = TrySimplifyStructArray(Member))
394   Вызывает AddNamedMember(EMemberType::StridedArray, RelativeWordOffset, Member.DebugName)
395   Записывает в Words.AddZeroed_GetRef().StridedLayout значение StridedLayout.GetValue()
397 Иначе
399   Вызывает AddNamedMember(Member.Type, RelativeWordOffset, Member.DebugName)
401   Если (IsIn<ExtraWordTypes>(Member.Type))
403     Вызывает Words.Add(Member.ExtraWord)
```

<a id="sym-1243732"></a>

## UE::GC::FSchemaPacker::GenerateJumps

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 409 · function

```
uint16 UE::GC::FSchemaPacker::GenerateJumps(uint32 ByteOffset)
```

AST · строки 409–431

```
411 Вызывает check(ByteOffset % 8 == 0)
412 Вызывает check(ByteOffset / 8 >= JumpWordPos)
414 Объявляет — const uint32 WordOffsetFromJumpPos = ByteOffset / 8 - IntCastChecked<uint32>(JumpWordPos);
417 Объявляет — const uint32 JumpUnits = WordOffsetFromJumpPos / OffsetRange;
418 Цикл — for (uint32 MaxJumps = JumpUnits / OffsetRange; MaxJumps; --MaxJumps)
420   Вызывает GenerateJump(OffsetRange)
422 Если (uint32 LastJumpUnits = JumpUnits % OffsetRange)
424   Вызывает GenerateJump(LastJumpUnits)
427 Вызывает check(ByteOffset / 8 >= JumpWordPos)
428 Вызывает check(ByteOffset / 8 < JumpWordPos + OffsetRange)
430 Возвращает IntCastChecked<uint16>(WordOffsetFromJumpPos % OffsetRange)
```

<a id="sym-1243733"></a>

## UE::GC::FSchemaPacker::GenerateJump

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 433 · function

```
void UE::GC::FSchemaPacker::GenerateJump(uint32 JumpUnit)
```

AST · строки 433–439

```
435 Вызывает check(JumpUnit > 0 && JumpUnit < OffsetRange)
437 Вызывает AddMember(EMemberType::Jump, IntCastChecked<uint16>(JumpUnit - 1))
438 Обновляет JumpWordPos операцией += с JumpUnit * OffsetRange
```

<a id="sym-1243734"></a>

## UE::GC::FSchemaPacker::AddNamedMember

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 441 · function

```
void UE::GC::FSchemaPacker::AddNamedMember(EMemberType Type,uint16 Offset,FName DebugName)
```

AST · строки 441–447

```
443 Вызывает AddMember(Type, Offset)
444 Ветка препроцессора — #if UE_GC_DEBUGNAMES
445   Вызывает DebugNames.Add(DebugName)
```

<a id="sym-1243735"></a>

## UE::GC::FSchemaPacker::AddMember

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 449 · function

```
void UE::GC::FSchemaPacker::AddMember(EMemberType Type,uint16 Offset)
```

AST · строки 449–462

```
451 Операция — static_assert(MemberTypeCount <= 1u << FMemberPacked::TypeBits);
452 Вызывает check(Offset < OffsetRange)
454 Если (QuadIdx == 4)
456   Записывает в WordIdx значение Words.AddZeroed()
457   Записывает в QuadIdx значение 0
460 Записывает в Words[WordIdx].Members[QuadIdx] значение { ToInt(Type), Offset }
461 Операция — ++QuadIdx
```

<a id="sym-1243736"></a>

## UE::GC::FSchemaPacker::TrySimplifyStructArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 464 · function

```
TOptional<FStridedLayout> UE::GC::FSchemaPacker::TrySimplifyStructArray(const FMemberDeclaration & Member)
```

AST с фрагментами · строки 464–476

```
466 Объявляет — const FSchemaView& InnerSchema = Member.ExtraWord.InnerSchema;
467 Если (Member.Type == EMemberType::StructArray && InnerSchema.GetWords()[0].Members[0].Type == ToInt(EMemberType::Reference) && InnerSchema.GetWords()[0].Members[1].Type == ToInt(EMemberType::Stop) && InnerSchema.GetStructStride() / 8u <= std::numeric_limits<decltype(FStridedLayout::WordStride)>::max())
472   Возвращает FStridedLayout{ InnerSchema.GetWords()[0].Members[0].WordOffset, decltype(FStridedLayout::WordStride)(InnerSchema.GetStructStride() / 8u) }
475 Возвращает NullOpt
```

<a id="sym-1243737"></a>

## UE::GC::FindSlowImplementation

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 480 · prototype

```
int32 UE::GC::FindSlowImplementation(ObjectAROFn ARO)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243427)

<a id="sym-1243738"></a>

## UE::GC::GenerateTerminator

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 482 · function

```
FMemberDeclaration UE::GC::GenerateTerminator(ObjectAROFn ARO)
```

AST · строки 482–496

```
484 Если (!ARO)
486   Возвращает { ToName(EMemberType::Stop), 0, EMemberType::Stop }
488 Иначе
488   Если (int32 SlowAROIdx = FindSlowImplementation(ARO); SlowAROIdx != INDEX_NONE)
490     Возвращает { ToName(EMemberType::SlowARO), static_cast<uint32>(SlowAROIdx), EMemberType::SlowARO }
492   Иначе
494     Возвращает { ToName(EMemberType::ARO), 0, EMemberType::ARO, ToWord(ARO) }
```

<a id="sym-1243739"></a>

## UE::GC::FSchemaBuilder::Build

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 498 · function

```
FSchemaView UE::GC::FSchemaBuilder::Build(ObjectAROFn ARO)
```

AST · строки 498–528

```
500 Вызывает check(StructStride % 8 == 0)
501 Если (BuiltSchema.IsSet())
503   Возвращает BuiltSchema.GetValue().Get()
505 Иначе
505   Если (Members.IsEmpty() && ARO == nullptr)
507     Возвращает BuiltSchema.Emplace().Get()
511 Вызывает Algo::SortBy(Members, &FMemberDeclaration::Offset)
512 Вызывает Members.Add(GenerateTerminator(ARO))
515 Объявляет — FSchemaPacker Packed(Members);
516 Вызывает check(Packed.DebugNames.IsEmpty() == !UE_GC_DEBUGNAMES)
519 Объявляет — const SIZE_T Bytes = Align(sizeof(FSchemaHeader), sizeof(FMemberWord)) + sizeof(FMemberWord) * Packed.Words.Num() + sizeof(FName) * Packed.DebugNames.Num();
520 Объявляет — FSchemaHeader* Header = new (FMemory::Malloc(Bytes)) FSchemaHeader {StructStride};
521 Объявляет — FMemberWord* FirstWord = (FMemberWord*)(Header + 1);
522 Вызывает FMemory::Memcpy(FirstWord, Packed.Words.GetData(), sizeof(FMemberWord) * Packed.Words.Num())
523 Вызывает FMemory::Memcpy(FirstWord + Packed.Words.Num(), Packed.DebugNames.GetData(), sizeof(FName) * Packed.DebugNames.Num())
526 Вызывает VisitInnerSchemas(FSchemaView(FirstWord), [](FSchemaView Inner){ AddSchemaReference(Inner); })
527 Возвращает BuiltSchema.Emplace(FSchemaView(FirstWord)).Get()
```

<a id="sym-1243740"></a>

## UE::GC::FSchemaBuilder::Build::__anone083ae580102

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 526 · function

```
UE::GC::FSchemaBuilder::Build::__anone083ae580102(FSchemaView Inner)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — []
526 Вызывает AddSchemaReference(Inner)
```

<a id="sym-1243741"></a>

## UE::GC::DeclareIntrinsicSchema

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 534 · function

```
void UE::GC::DeclareIntrinsicSchema(UClass * Class,FSchemaView Schema)
```

AST · строки 534–539

```
536 Объявляет — FSchemaOwner& Owner = GIntrinsicClassSchemas.FindOrAdd(Class);
537 Вызывает checkf(Owner.Get().IsEmpty(), TEXT("Declared multiple schemas for same class"))
538 Вызывает Owner.Set(Schema)
```

<a id="sym-1243742"></a>

## UE::GC::GetIntrinsicSchema

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 541 · function

```
FSchemaView UE::GC::GetIntrinsicSchema(UClass * Class)
```

AST · строки 541–545

```
543 Объявляет — FSchemaOwner* Owner = GIntrinsicClassSchemas.Find(Class);
544 Возвращает Owner ? Owner->Get() : FSchemaView()
```

<a id="sym-1243743"></a>

## UE::GC::FPropertyStack::GetPropertyPath

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 549 · function

```
FString UE::GC::FPropertyStack::GetPropertyPath() const
```

AST · строки 549–572

```
551 Объявляет — TStringBuilder<128> Result;
552 Объявляет — const FProperty* PreviousProperty = nullptr;
553 Объявляет — const TCHAR DelimiterChar = TEXT('.');
555 Перебор — for (const FProperty* Property : Props)
557   Если (PreviousProperty)
559     Если (Property->GetOwner<FProperty>() == PreviousProperty && Property->GetFName() == PreviousProperty->GetFName())
563       Переходит к следующей итерации — continue;
565     Обновляет Result операцией += с DelimiterChar
567   Вызывает CA_ASSUME(Property)
568   Обновляет Result операцией += с Property->GetName()
569   Записывает в PreviousProperty значение Property
571 Возвращает Result.ToString()
```

<a id="sym-1243744"></a>

## UE::GC::FPropertyStack::ConvertPathToProperties

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 574 · function

```
bool UE::GC::FPropertyStack::ConvertPathToProperties(UClass * ObjectClass,FName InPropertyPath,TArray<FProperty * > & OutProperties)
```

AST · строки 574–578

```
576 Объявляет — FNameBuilder Buffer(InPropertyPath);
577 Возвращает ConvertPathToProperties(ObjectClass, Buffer.ToView(), OutProperties)
```

<a id="sym-1243745"></a>

## UE::GC::FPropertyStack::ConvertPathToProperties

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 580 · function

```
bool UE::GC::FPropertyStack::ConvertPathToProperties(UClass * ObjectClass,FStringView PropertyNameOrPath,TArray<FProperty * > & OutProperties)
```

AST · строки 580–637

```
582 Объявляет — constexpr FAsciiSet Delimiters(".");
583 Объявляет — bool bFullPathConstructed = true;
585 Объявляет — FStringView PropertyName = FAsciiSet::FindPrefixWithout(PropertyNameOrPath, Delimiters);
586 Если (PropertyName.Len() == PropertyNameOrPath.Len())
589   Если (FProperty* FoundProperty = ObjectClass->FindPropertyByName(FName(PropertyNameOrPath)))
591     Вызывает OutProperties.Add(FoundProperty)
593   Иначе
595     Записывает в bFullPathConstructed значение false
598 Иначе
601   Если (FProperty* FoundProperty = ObjectClass->FindPropertyByName(FName(PropertyName)))
603     Объявляет — FStringView Remaining = FAsciiSet::TrimPrefixWith(PropertyNameOrPath.RightChop(PropertyName.Len()), Delimiters);
604     Вызывает OutProperties.Add(FoundProperty)
605     Тело цикла — do
608       Записывает в PropertyName значение FAsciiSet::FindPrefixWithout(Remaining, Delimiters)
609       Записывает в Remaining значение FAsciiSet::TrimPrefixWith(Remaining.RightChop(PropertyName.Len()), Delimiters)
610       Если (FStructProperty* StructProp = CastField<FStructProperty>(FoundProperty))
613         Записывает в FoundProperty значение StructProp->Struct->FindPropertyByName(FName(PropertyName))
615       Иначе
618         Записывает в FoundProperty значение CastField<FProperty>(FoundProperty->GetInnerFieldByName(FName(PropertyName)))
621       Если (FoundProperty)
623         Вызывает OutProperties.Add(FoundProperty)
625       Иначе
627         Записывает в bFullPathConstructed значение false
605     Условие продолжения — (Remaining.Len() > 0 && bFullPathConstructed)
631   Иначе
633     Записывает в bFullPathConstructed значение false
636 Возвращает bFullPathConstructed
```

<a id="sym-1243746"></a>

## UE::GC::FStructMemberStats::VisitInstances

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 652 · function

```
void UE::GC::FStructMemberStats::VisitInstances(const uint8 * Instance,Fn Visitor) const
```

AST · строки 652–668

```
654 Объявляет — const uint8* Container = Instance + 8 * WordOffset;
655 Выбор ветви — switch (Type)
657   Ветка EMemberType::StructArray
657     Вызывает VisitArray(*(const FScriptArray*)Container, Visitor)
658     Выходит из ближайшего цикла или switch — break;
659   Ветка EMemberType::StructSet
659     Вызывает VisitSet(*(const FScriptSet*)Container, Visitor)
660     Выходит из ближайшего цикла или switch — break;
661   Ветка EMemberType::FreezableStructArray
661     Вызывает VisitArray(*(const FFreezableScriptArray*)Container, Visitor)
662     Выходит из ближайшего цикла или switch — break;
663   Ветка EMemberType::Optional
663     Вызывает VisitElements(Container, *(const bool*)(Container + Schema.GetStructStride()), Visitor)
664     Выходит из ближайшего цикла или switch — break;
665   Ветка default
665     Вызывает check(false)
666     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243747"></a>

## UE::GC::FStructMemberStats::VisitElements

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 672 · function

```
void UE::GC::FStructMemberStats::VisitElements(const uint8 * It,int32 Num,Fn Visitor) const
```

AST · строки 672–679

```
674 Объявляет — const uint32 Stride = Schema.GetStructStride();
675 Цикл — for (const uint8* End = It + Num * Stride; It != End; It += Stride)
677   Вызывает Visitor(It)
```

<a id="sym-1243748"></a>

## UE::GC::FStructMemberStats::VisitArray

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 682 · function

```
void UE::GC::FStructMemberStats::VisitArray(const ArrayType & Array,Fn Visitor) const
```

AST · строки 682–685

```
684 Вызывает VisitElements((const uint8*)Array.GetData(), Array.Num(), Visitor)
```

<a id="sym-1243749"></a>

## UE::GC::FStructMemberStats::VisitSet

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 688 · function

```
void UE::GC::FStructMemberStats::VisitSet(const FScriptSet & Set,Fn Visitor) const
```

AST · строки 688–699

```
690 Объявляет — const uint8* Data = Private::GetSetData(Set);
691 Объявляет — const uint32 Stride = Schema.GetStructStride();
692 Цикл — for (int32 Idx = 0, Num = Set.GetMaxIndex(); Idx < Num; ++Idx)
694   Если (Set.IsValidIndex(Idx))
696     Вызывает Visitor(Data + Idx * Stride)
```

<a id="sym-1243750"></a>

## UE::GC::FSchemaStats::FSchemaStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 709 · prototype

```
UE::GC::FSchemaStats::FSchemaStats()
```

Явное объявление · строки 709–709

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243751"></a>

## UE::GC::FSchemaStats::FSchemaStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 710 · function

```
UE::GC::FSchemaStats::FSchemaStats(FSchemaView Schema,TMap<const void *,FSchemaStats> & StructStats)
```

AST · строки 710–729

```
711 Инициализирует — : InnerStructs(MakeInnerStats(Schema, StructStats))
713 Объявляет — const FMemberWord* WordIt = Schema.GetWords();
714 Цикл с условием — while (true)
716   Перебор — for (Private::FMemberUnpacked Member : WordIt++->Members)
718     Операция — ++NumMembers
719     Операция — ++Counters[ToInt(Member.Type)]
720     Обновляет NumExtraWords операцией += с IsIn<ExtraWordTypes>(Member.Type)
721     Обновляет WordIt операцией += с IsIn<ExtraWordTypes>(Member.Type)
723     Если (IsIn<StopTypes>(Member.Type))
725       Завершает вызов без значения
```

<a id="sym-1243752"></a>

## UE::GC::FSchemaStats::Aggregate

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 731 · function

```
void UE::GC::FSchemaStats::Aggregate(const FSchemaStats & In)
```

AST · строки 731–739

```
733 Цикл — for (uint32 Idx = 0; Idx < MemberTypeCount; ++Idx)
735   Обновляет Counters[Idx] операцией += с In.Counters[Idx]
737 Обновляет NumMembers операцией += с In.NumMembers
738 Обновляет NumExtraWords операцией += с In.NumExtraWords
```

<a id="sym-1243753"></a>

## UE::GC::FSchemaStats::MakeInnerStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 741 · function

```
TArray<FStructMemberStats> UE::GC::FSchemaStats::MakeInnerStats(FSchemaView Schema,TMap<const void *,FSchemaStats> & StructStats)
```

AST · строки 741–776

```
743 Объявляет — TArray<FStructMemberStats> Out;
745 Вызывает check(!Schema.IsEmpty())
746 Объявляет — uint32 JumpedWords = 0;
747 Объявляет — const FMemberWord* WordIt = Schema.GetWords();
748 Цикл с условием — while (true)
750   Перебор — for (Private::FMemberUnpacked Member : WordIt++->Members)
752     Если (IsIn<StopTypes>(Member.Type))
754       Возвращает Out
756     Иначе
756       Если (Member.Type == EMemberType::Jump)
758         Обновляет JumpedWords операцией += с (Member.WordOffset + 1) * FMemberPacked::OffsetRange
760       Иначе
760         Если (IsIn<ExtraWordTypes>(Member.Type))
762           Объявляет — FMemberWord ExtraWord = *WordIt++;
763           Если (IsIn<InnerSchemaTypes>(Member.Type))
765             Объявляет — FSchemaView InnerSchema = ExtraWord.InnerSchema;
766             Вызывает Out.Add({Member.Type, JumpedWords + Member.WordOffset, InnerSchema})
768             Если (!StructStats.Contains(InnerSchema.GetWords()))
770               Вызывает StructStats.Emplace(InnerSchema.GetWords(), FSchemaStats(InnerSchema, StructStats))
```

<a id="sym-1243754"></a>

## UE::GC::FSchemaStats::LinkInnerStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 778 · function

```
void UE::GC::FSchemaStats::LinkInnerStats(TMap<const void *,FSchemaStats> & StructStats)
```

AST · строки 778–788

```
780 Перебор — for (FStructMemberStats& InnerStruct : InnerStructs)
782   Если (InnerStruct.Stat == nullptr)
784     Записывает в InnerStruct.Stat значение &StructStats.FindChecked(InnerStruct.Schema.GetWords())
785     Вызывает InnerStruct.Stat->LinkInnerStats(StructStats)
```

<a id="sym-1243755"></a>

## UE::GC::FSchemaStats::NumWords

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 790 · function

```
uint32 UE::GC::FSchemaStats::NumWords() const
```

AST · строки 790–793

```
792 Возвращает NumExtraWords + Align(NumMembers, 4) / 4
```

<a id="sym-1243756"></a>

## UE::GC::DumpDistribution

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 799 · function

```
void UE::GC::DumpDistribution(FOutputDevice & Out,const TCHAR * Title,const FLog2Distribution & Bins,uint32 Total,EDumpUnit Unit)
```

AST · строки 799–831

```
801 Если (Bins[0] == Total)
803   Завершает вызов без значения
806 Объявляет — uint32 End = 32;
807 Цикл — for (; End > 0 && Bins[End - 1] == 0; --End)
807   Операция — ;
809 Объявляет — uint32 Begin = 0;
810 Цикл — for (; Begin < End && Bins[Begin] == 0; ++Begin)
810   Операция — ;
812 Вызывает Out.Logf(TEXT(" _____ %-24s _____"), Title)
814 Цикл — for (uint32 Idx = Begin, Sum = 0; Idx < End; ++Idx)
816   Объявляет — uint32 Num = Bins[Idx];
817   Обновляет Sum операцией += с Num
818   Объявляет — uint32 Max = Idx == 0 ? 0 : 1u << (Idx - 1);
819   Объявляет — float Percentage = (100.f * (float)Num) / (float)Total;
820   Объявляет — float Cumulative = (100.f * (float)Sum) / (float)Total;
821   Если (Unit == EDumpUnit::Number)
823     Вызывает Out.Logf(TEXT(" %4d %5.1f%% %5.1f%%  %d"), Max, Percentage, Cumulative, Num)
825   Иначе
827     Объявляет — uint32 bK = Idx > 10;
828     Вызывает Out.Logf(TEXT(" %3d%c %5.1f%% %5.1f%%  %d"), Max >> bK*10, "BK"[bK], Percentage, Cumulative, Num)
```

<a id="sym-1243757"></a>

## UE::GC::DumpSchemaStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 832 · function

```
void UE::GC::DumpSchemaStats(FOutputDevice & Out,const FSchemaStats & Stats)
```

AST · строки 832–847

```
834 Объявляет — static constexpr TCHAR FormatStr[] = TEXT(" %18s %5.1f%% %5.1f%%  %d");
836 Объявляет — uint32 Sum = 0;
837 Цикл — for (uint32 Idx = 0; Idx < MemberTypeCount; ++Idx)
839   Если (uint32 Num = Stats.Counters[Idx])
841     Обновляет Sum операцией += с Num
842     Объявляет — float Percentage = (100.f * (float)Num) / (float)Stats.NumMembers;
843     Объявляет — float Cumulative = (100.f * (float)Sum) / (float)Stats.NumMembers;
844     Вызывает Out.Logf(FormatStr, *ToName(EMemberType(Idx)).ToString(), Percentage, Cumulative, Num)
```

<a id="sym-1243758"></a>

## UE::GC::GetBinIdx

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 849 · function

```
uint32 UE::GC::GetBinIdx(uint32 N)
```

AST · строки 849–849

```
849 Возвращает FMath::CeilLogTwo(N) + !!N
```

<a id="sym-1243759"></a>

## UE::GC::FInstanceStats::CountInstance

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 859 · function

```
void UE::GC::FInstanceStats::CountInstance(const uint8 * Instance,uint32 InstanceSize,const FSchemaStats & TypeStat)
```

AST · строки 859–870

```
861 Вызывает Sum.Aggregate(TypeStat)
862 Операция — ++SizeBins[GetBinIdx(InstanceSize)]
863 Операция — ++NumMemberBins[GetBinIdx(TypeStat.NumMembers)]
864 Операция — ++Num
866 Цикл — for (uint32 Idx = 0; Idx < MemberTypeCount; ++Idx)
868   Операция — ++MemberBins[Idx][GetBinIdx(TypeStat.Counters[Idx])]
```

<a id="sym-1243760"></a>

## UE::GC::FInstanceStats::CountInnerStructInstances

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 872 · function

```
void UE::GC::FInstanceStats::CountInnerStructInstances(const uint8 * Instance,TConstArrayView<FStructMemberStats> InnerStructs)
```

AST · строки 872–883

```
874 Перебор — for (const FStructMemberStats& InnerStruct : InnerStructs)
876   Вызывает check(InnerStruct.Stat)
877   Вызывает InnerStruct.VisitInstances(Instance, [this, &InnerStruct] (const uint8* InnerInstance) { CountInstance(InnerInstance, InnerStruct.Schema.GetStructStride(), *InnerStruct.Stat); CountInnerStructInstances(InnerInstance, InnerStruct.Stat->InnerStructs); })
```

<a id="sym-1243761"></a>

## UE::GC::FInstanceStats::CountInnerStructInstances::__anone083ae580202

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 878 · function

```
UE::GC::FInstanceStats::CountInnerStructInstances::__anone083ae580202(const uint8* InnerInstance)
```

Лямбда AST · строки 878–881

```
877 Захват лямбды — [this, &InnerStruct]
879 Вызывает CountInstance(InnerInstance, InnerStruct.Schema.GetStructStride(), *InnerStruct.Stat)
880 Вызывает CountInnerStructInstances(InnerInstance, InnerStruct.Stat->InnerStructs)
```

<a id="sym-1243762"></a>

## UE::GC::DumpSchemaStats

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 886 · function

```
void UE::GC::DumpSchemaStats(FOutputDevice & Out)
```

AST · строки 886–966

```
888 Операция — struct FTotals { uint32 NumMembers = 0; TMap<const void*, FSchemaStats> TypeStats; FInstanceStats InstanceStats; }
894 Объявляет — FTotals Classes;
895 Объявляет — FTotals Structs;
896 Объявляет — uint32 NumClasses = 0;
898 Объявляет — auto GatherStats = [&Classes, &Structs, &NumClasses](FSchemaView Schema) { ++NumClasses; FSchemaStats& ClassStat = Classes.TypeStats.FindOrAdd(Schema.GetWords()); if (ClassStat.NumMembers == 0 && !Schema.IsEmpty()) { ClassStat = FSchemaStats(Schema, Structs.TypeStats); Classes.NumMembers += ClassStat.NumMembers; } };
909 Цикл — for (TObjectIterator<UClass> It; It; ++It)
911   Вызывает GatherStats(It->ReferenceSchema.Get())
914 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
915   Цикл — for (TObjectIterator<UVerseStruct> It; It; ++It)
917     Вызывает GatherStats(It->ReferenceSchema.Get())
922 Перебор — for (TPair<const void*, FSchemaStats>& Pair : Classes.TypeStats)
924   Вызывает Pair.Value.LinkInnerStats(Structs.TypeStats)
927 Перебор — for (TPair<const void*, FSchemaStats>& Pair : Structs.TypeStats)
929   Обновляет Structs.NumMembers операцией += с Pair.Value.NumMembers
933 Цикл — for (TObjectIterator<UObject> It; It; ++It)
935   Объявляет — const uint8* Object = reinterpret_cast<const uint8*>(*It);
936   Объявляет — const FSchemaStats& ClassStat = Classes.TypeStats.FindChecked(It->GetClass()->ReferenceSchema.Get().GetWords());
937   Вызывает Classes.InstanceStats.CountInstance(Object, It->GetClass()->GetPropertiesSize(), ClassStat)
938   Вызывает Structs.InstanceStats.CountInnerStructInstances(Object, ClassStat.InnerStructs)
942 Вызывает Out.Logf(TEXT("----------------------- GC schema statistics -----------------------"))
943 Вызывает Out.Logf(TEXT(" %d schemas shared by %d classes contain %d members"), Classes.TypeStats.Num(), NumClasses, Classes.NumMembers)
944 Вызывает Out.Logf(TEXT(" %d inner struct schemas contain %d members"), Structs.TypeStats.Num(), Structs.NumMembers)
945 Вызывает Out.Logf(TEXT(" Sweeping %d objects and %d struct instances"), Classes.InstanceStats.Num, Structs.InstanceStats.Num)
946 Вызывает Out.Logf(TEXT(" will process %d class and %d struct members"), Classes.InstanceStats.Sum.NumMembers, Structs.InstanceStats.Sum.NumMembers)
947 Вызывает Out.Logf(TEXT("---------------------- Object distributions ------------------------"))
948 Вызывает DumpDistribution(Out, TEXT("Sizes"), Classes.InstanceStats.SizeBins, Classes.InstanceStats.Num, EDumpUnit::Bytes)
949 Вызывает DumpDistribution(Out, TEXT("Total members"), Classes.InstanceStats.NumMemberBins, Classes.InstanceStats.Num, EDumpUnit::Number)
950 Цикл — for (uint32 Idx = 0; Idx < MemberTypeCount; ++Idx)
952   Вызывает DumpDistribution(Out, *ToName(EMemberType(Idx)).ToString(), Classes.InstanceStats.MemberBins[Idx], Classes.InstanceStats.Num, EDumpUnit::Number)
954 Вызывает Out.Logf(TEXT("------------------ Struct instance distributions -------------------"))
955 Вызывает DumpDistribution(Out, TEXT("Sizes"), Structs.InstanceStats.SizeBins, Structs.InstanceStats.Num, EDumpUnit::Bytes)
956 Вызывает DumpDistribution(Out, TEXT("Total members"), Structs.InstanceStats.NumMemberBins, Structs.InstanceStats.Num, EDumpUnit::Number)
957 Цикл — for (uint32 Idx = 0; Idx < MemberTypeCount; ++Idx)
959   Вызывает DumpDistribution(Out, *ToName(EMemberType(Idx)).ToString(), Structs.InstanceStats.MemberBins[Idx], Structs.InstanceStats.Num, EDumpUnit::Number)
961 Вызывает Out.Logf(TEXT("--------------------- Class members to process ---------------------"))
962 Вызывает DumpSchemaStats(Out, Classes.InstanceStats.Sum)
963 Вызывает Out.Logf(TEXT("--------------------- Struct members to process --------------------"))
964 Вызывает DumpSchemaStats(Out, Structs.InstanceStats.Sum)
965 Вызывает Out.Logf(TEXT("--------------------------------------------------------------------"))
```

<a id="sym-1243763"></a>

## UE::GC::DumpSchemaStats::__anone083ae580302

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 899 · function

```
UE::GC::DumpSchemaStats::__anone083ae580302(FSchemaView Schema)
```

Лямбда AST · строки 899–907

```
898 Захват лямбды — [&Classes, &Structs, &NumClasses]
900 Операция — ++NumClasses
901 Объявляет — FSchemaStats& ClassStat = Classes.TypeStats.FindOrAdd(Schema.GetWords());
902 Если (ClassStat.NumMembers == 0 && !Schema.IsEmpty())
904   Записывает в ClassStat значение FSchemaStats(Schema, Structs.TypeStats)
905   Обновляет Classes.NumMembers операцией += с ClassStat.NumMembers
```

<a id="sym-1243764"></a>

## UE::GC::CountSchemas

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 970 · function

```
uint32 UE::GC::CountSchemas(uint32 & OutNumWords)
```

AST · строки 970–1011

```
973 Объявляет — TMap<const void*, FSchemaStats> ClassStats;
974 Объявляет — TMap<const void*, FSchemaStats> StructStats;
976 Объявляет — auto CountSchema = [&ClassStats, &StructStats](FSchemaView Schema) { if (!Schema.IsEmpty()) { FSchemaStats& Stat = ClassStats.FindOrAdd(Schema.GetWords()); if (Stat.NumMembers == 0) { Stat = FSchemaStats(Schema, StructStats); } } };
988 Цикл — for (TObjectIterator<UClass> It; It; ++It)
990   Вызывает CountSchema(It->ReferenceSchema.Get())
993 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
994   Цикл — for (TObjectIterator<UVerseStruct> It; It; ++It)
996     Вызывает CountSchema(It->ReferenceSchema.Get())
1001 Записывает в OutNumWords значение 0
1002 Перебор — for (const TMap<const void*, FSchemaStats>& Stats : {ClassStats, StructStats})
1004   Перебор — for (const TPair<const void*, FSchemaStats>& Pair : Stats)
1006     Обновляет OutNumWords операцией += с Pair.Value.NumWords()
1010 Возвращает ClassStats.Num() + StructStats.Num()
```

<a id="sym-1243765"></a>

## UE::GC::CountSchemas::__anone083ae580402

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionSchema.cpp, строка 977 · function

```
UE::GC::CountSchemas::__anone083ae580402(FSchemaView Schema)
```

Лямбда AST · строки 977–986

```
976 Захват лямбды — [&ClassStats, &StructStats]
978 Если (!Schema.IsEmpty())
980   Объявляет — FSchemaStats& Stat = ClassStats.FindOrAdd(Schema.GetWords());
981   Если (Stat.NumMembers == 0)
983     Записывает в Stat значение FSchemaStats(Schema, StructStats)
```

<a id="sym-1243766"></a>

## GenerateReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 20 · prototype

```
void GenerateReachabilityStressData(int Levels,UObjectReachabilityStressData * Data)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243770)

<a id="sym-1243767"></a>

## CanAllocateMoreUObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 22 · function

```
int32 CanAllocateMoreUObjects()
```

AST · строки 22–26

```
24 Объявляет — const int32 MinAvailableObjectCount = 64 * 1024;
25 Возвращает GUObjectArray.GetObjectArrayEstimatedAvailable() >= MinAvailableObjectCount
```

<a id="sym-1243768"></a>

## ConditionallyAllocateNewStressDataObject

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 28 · function

```
UObjectReachabilityStressData * ConditionallyAllocateNewStressDataObject()
```

AST · строки 28–35

```
30 Если (CanAllocateMoreUObjects())
32   Возвращает NewObject<UObjectReachabilityStressData>()
34 Возвращает nullptr
```

<a id="sym-1243769"></a>

## GenerateReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 37 · function

```
void GenerateReachabilityStressData(TArray<UObjectReachabilityStressData * > & Data)
```

AST · строки 37–57

```
40 Объявляет — const int32 NumRootObjects = 50;
41 Объявляет — const int32 SubLevels = 13;
43 Цикл — for (int32 Index = 0; Index < NumRootObjects; ++Index)
45   Объявляет — UObjectReachabilityStressData* RootData = ConditionallyAllocateNewStressDataObject();
46   Если (RootData)
48     Вызывает Data.Add(RootData)
49     Вызывает RootData->AddToRoot()
50     Вызывает GenerateReachabilityStressData(SubLevels, RootData)
52   Иначе
54     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243770"></a>

## GenerateReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 59 · function

```
void GenerateReachabilityStressData(int Levels,UObjectReachabilityStressData * Data)
```

AST · строки 59–80

```
61 Если (Levels == 0)
63   Завершает вызов без значения
66 Объявляет — const int N = 2;
67 Цикл — for (int I = 0; I < N; ++I)
69   Объявляет — UObjectReachabilityStressData* Child = ConditionallyAllocateNewStressDataObject();
70   Если (Child)
72     Вызывает GenerateReachabilityStressData(Levels - 1, Child)
73     Вызывает Data->Children.Add(Child)
75   Иначе
77     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243771"></a>

## UnlinkReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.cpp, строка 82 · function

```
void UnlinkReachabilityStressData(TArray<UObjectReachabilityStressData * > & Data)
```

AST · строки 82–88

```
84 Перебор — for (UObjectReachabilityStressData* RootData : Data)
86   Вызывает RootData->RemoveFromRoot()
```

<a id="sym-1243772"></a>

## GenerateReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.h, строка 25 · prototype

```
void GenerateReachabilityStressData(TArray<UObjectReachabilityStressData * > & Data)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243769)

<a id="sym-1243773"></a>

## UnlinkReachabilityStressData

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionTesting.h, строка 26 · prototype

```
void UnlinkReachabilityStressData(TArray<UObjectReachabilityStressData * > & Data)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243771)

<a id="sym-1243774"></a>

## FDisregardSetReferenceProcessor::FDisregardSetReferenceProcessor

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 72 · function

```
FDisregardSetReferenceProcessor::FDisregardSetReferenceProcessor()
```

AST · строки 72–75

```
73 Инициализирует — : NumErrors(0)
74 Пустое тело функции.
```

<a id="sym-1243775"></a>

## FDisregardSetReferenceProcessor::GetErrorCount

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 76 · function

```
int32 FDisregardSetReferenceProcessor::GetErrorCount() const
```

Возвращает результат NumErrors.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает NumErrors.GetValue()
```

<a id="sym-1243776"></a>

## FDisregardSetReferenceProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 80 · function

```
void FDisregardSetReferenceProcessor::HandleTokenStreamObjectReference(FWorkerContext & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST с фрагментами · строки 80–122

```
82 Если (Object)
84   Ветка препроцессора — #if ENABLE_GC_OBJECT_CHECKS
85     Фрагмент с неоднозначным синтаксисом — if (
86     Ветка препроцессора — #if DO_POINTER_CHECKS_ON_GC
87       Фрагмент с неоднозначным синтаксисом — !IsPossiblyAllocatedUObjectPointer(Object) || #endif !Object->IsValidLowLevelFast())
91       Объявляет — FString DebugInfo;
92       Если (UClass *Class = (ReferencingObject ? ReferencingObject->GetClass() : nullptr))
94         Записывает в DebugInfo значение FString::Printf(TEXT("ReferencingObjectClass: %s, Property: %s"), *Class->GetFullName(), *ObjectsToSerializeStruct.SchemaStack->ToString())
97       Иначе
100         Записывает в DebugInfo значение TEXT("Native Reference")
103       Вызывает UE_LOGF(LogGarbage, Fatal, "Invalid object while verifying Disregard for GC assumptions: 0x%016llx, ReferencingObject: %ls, %ls, MemberId: %d", (int64)(PTRINT)Object, ReferencingObject ? *ReferencingObject->GetFullName() : TEXT("NULL"), *DebugInfo, MemberId.AsPrintableIndex())
110     Если (!(Object->IsRooted() || GUObjectArray.IsDisregardForGC(Object) || GUObjectArray.ObjectToObjectItem(Object)->GetOwnerIndex() > 0 || GUObjectArray.ObjectToObjectItem(Object)->HasAnyFlags(EInternalObjectFlags::ClusterRoot)))
115       Вызывает UE_LOGF(LogGarbage, Warning, "Disregard for GC object %ls referencing %ls which is not part of root set. Property: %ls", *GetFullNameSafe(ReferencingObject), *Object->GetFullName(), ObjectsToSerializeStruct.SchemaStack ? *ObjectsToSerializeStruct.SchemaStack->ToString() : TEXT("unknown"))
119       Вызывает NumErrors.Increment()
```

<a id="sym-1243777"></a>

## VerifyGCAssumptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 125 · function

```
void VerifyGCAssumptions()
```

AST · строки 125–157

```
127 Объявляет — int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNumPermanent();
129 Объявляет — FDisregardSetReferenceProcessor Processor;
131 Объявляет — int32 NumThreads = GetNumCollectReferenceWorkers();
132 Объявляет — int32 NumberOfObjectsPerThread = (MaxNumberOfObjects / NumThreads) + 1;
134 Вызывает ParallelFor( TEXT("GC.VerifyAssumptions"),NumThreads,1, [&Processor, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects](int32 ThreadIndex) { int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1)*NumberOfObjectsPerThread); TArray<UObject*> ObjectsToSerialize; ObjectsToSerialize.Reserve(NumberOfObjectsPerThread + UE::GC::ObjectLookahead); for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex]; if (ObjectItem.GetObject() && ObjectItem.GetObject() != FGCObject::GGCObjectReferencer) { ObjectsToSerialize.Add(static_cast<UObject*>(ObjectItem.GetObject())); } } UE::GC::FWorkerContext Context; Context.SetInitialObjectsUnpadded(ObjectsToSerialize); CollectReferences(Processor, Context); })
156 Вызывает UE_CLOGF(Processor.GetErrorCount() > 0, LogGarbage, Fatal, "Encountered %d object(s) breaking Disregard for GC assumptions. Please check log for details.", Processor.GetErrorCount())
```

<a id="sym-1243778"></a>

## VerifyGCAssumptions::__anonddb2c6ea0102

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 135 · function

```
VerifyGCAssumptions::__anonddb2c6ea0102(int32 ThreadIndex)
```

Лямбда AST · строки 135–154

```
134 Захват лямбды — [&Processor, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects]
136 Объявляет — int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
137 Объявляет — int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1)*NumberOfObjectsPerThread);
139 Объявляет — TArray<UObject*> ObjectsToSerialize;
140 Вызывает ObjectsToSerialize.Reserve(NumberOfObjectsPerThread + UE::GC::ObjectLookahead)
142 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex)
144   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex];
145   Если (ObjectItem.GetObject() && ObjectItem.GetObject() != FGCObject::GGCObjectReferencer)
147     Вызывает ObjectsToSerialize.Add(static_cast<UObject*>(ObjectItem.GetObject()))
151 Объявляет — UE::GC::FWorkerContext Context;
152 Вызывает Context.SetInitialObjectsUnpadded(ObjectsToSerialize)
153 Вызывает CollectReferences(Processor, Context)
```

<a id="sym-1243779"></a>

## FClusterVerifyReferenceProcessor::FClusterVerifyReferenceProcessor

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 170 · function

```
FClusterVerifyReferenceProcessor::FClusterVerifyReferenceProcessor()
```

AST · строки 170–176

```
171 Инициализирует — : NumErrors(0) , CurrentObject(nullptr) , Cluster(nullptr) , ClusterRootObject(nullptr)
175 Пустое тело функции.
```

<a id="sym-1243780"></a>

## FClusterVerifyReferenceProcessor::GetErrorCount

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 177 · function

```
int32 FClusterVerifyReferenceProcessor::GetErrorCount() const
```

Возвращает результат NumErrors.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает NumErrors.GetValue()
```

<a id="sym-1243781"></a>

## FClusterVerifyReferenceProcessor::SetCurrentObjectAndCluster

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 181 · function

```
void FClusterVerifyReferenceProcessor::SetCurrentObjectAndCluster(UObject * InRootOrClusterObject)
```

AST · строки 181–190

```
183 Вызывает check(InRootOrClusterObject)
184 Записывает в CurrentObject значение InRootOrClusterObject
185 Записывает в Cluster значение GUObjectClusters.GetObjectCluster(CurrentObject)
186 Вызывает check(Cluster)
187 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(Cluster->RootIndex);
188 Вызывает check(RootItem && RootItem->GetObject())
189 Записывает в ClusterRootObject значение static_cast<UObject*>(RootItem->GetObject())
```

<a id="sym-1243782"></a>

## FClusterVerifyReferenceProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 196 · function

```
void FClusterVerifyReferenceProcessor::HandleTokenStreamObjectReference(FGCArrayStruct & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST с фрагментами · строки 196–305

```
198 Если (Object)
200   Если (ObjectsToSerializeStruct.GetReferencingObject() != CurrentObject)
202     Вызывает SetCurrentObjectAndCluster(ObjectsToSerializeStruct.GetReferencingObject())
204   Вызывает check(CurrentObject)
206   Ветка препроцессора — #if ENABLE_GC_OBJECT_CHECKS
207     Фрагмент с неоднозначным синтаксисом — if (
208     Ветка препроцессора — #if DO_POINTER_CHECKS_ON_GC
209       Фрагмент с неоднозначным синтаксисом — !IsPossiblyAllocatedUObjectPointer(Object) || #endif !Object->IsValidLowLevelFast())
213       Объявляет — FString DebugInfo;
214       Если (UClass *Class = (ReferencingObject ? ReferencingObject->GetClass() : nullptr))
216         Записывает в DebugInfo значение FString::Printf(TEXT("ReferencingObjectClass: %s, Property: %s"), *Class->GetFullName(), *ObjectsToSerializeStruct.SchemaStack->ToString())
219       Иначе
222         Записывает в DebugInfo значение TEXT("Native Reference")
225       Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
226         Вызывает DumpClusterToLog(*Cluster, true, true)
229       Вызывает UE_LOGF(LogGarbage, Fatal, "Invalid object while verifying cluster assumptions: 0x%016llx, ReferencingObject: %ls, %ls, MemberId: %d", (int64)(PTRINT)Object, ReferencingObject ? *ReferencingObject->GetFullName() : TEXT("NULL"), *DebugInfo, MemberId.AsPrintableIndex())
236     Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
237     Если (ObjectItem->GetOwnerIndex() <= 0)
240       Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
243         Объявляет — const FUObjectItem* ClusterRootObjectItem = GUObjectArray.ObjectToObjectItem(ClusterRootObject);
244         Объявляет — const int32 OtherClusterRootIndex = GUObjectArray.ObjectToIndex(Object);
245         Объявляет — const FUObjectItem* OtherClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(OtherClusterRootIndex);
246         Вызывает check(OtherClusterRootItem && OtherClusterRootItem->GetObject())
247         Объявляет — UObject* OtherClusterRootObject = static_cast<UObject*>(OtherClusterRootItem->GetObject());
248         Вызывает UE_CLOGF( OtherClusterRootIndex != Cluster->RootIndex // Same cluster is legal && !Cluster->ReferencedClusters.Contains(OtherClusterRootIndex) // cluster-cluster reference is legal && !Cluster->MutableObjects.Contains(OtherClusterRootIndex), // reference to an external object which later became a cluster root is legal LogGarbage, Warning, "Object %ls from source cluster %ls (%d) is referencing cluster root object %ls (0x%016llx) (%d) which is not referenced by the source cluster.", *GetFullNameSafe(ReferencingObject), *ClusterRootObject->GetFullName(), ClusterRootObjectItem->GetClusterIndex(), *Object->GetFullName(), (int64)(PTRINT)Object, OtherClusterRootItem->GetClusterIndex())
261       Иначе
261         Если ( !ObjectItem->HasAnyFlags(EInternalObjectFlags::RootSet) // Root set objects will stay alive that way && !GUObjectArray.IsDisregardForGC(Object) // Disregard-for-GC objects are never freed && !Cluster->MutableObjects.Contains(GUObjectArray.ObjectToIndex(Object)) // Mutable object ref is traversed during GC regardless of if the object is cluster root or not )
267           Вызывает UE_LOGF(LogGarbage, Warning, "Object %ls (0x%016llx) from cluster %ls (0x%016llx / 0x%016llx) is referencing 0x%016llx %ls which is not part of root set or cluster.", *CurrentObject->GetFullName(), (int64)(PTRINT)CurrentObject, *ClusterRootObject->GetFullName(), (int64)(PTRINT)ClusterRootObject, (int64)(PTRINT)Cluster, (int64)(PTRINT)Object, *Object->GetFullName())
275           Вызывает NumErrors.Increment()
276           Ветка препроцессора — #if UE_BUILD_DEBUG
277             Объявляет — FReferenceChainSearch RefChainSearch(Object, EReferenceChainSearchMode::Shortest | EReferenceChainSearchMode::PrintResults);
281     Иначе
281       Если (ObjectItem->GetOwnerIndex() != Cluster->RootIndex)
284         Объявляет — const FUObjectItem* ClusterRootObjectItem = GUObjectArray.ObjectToObjectItem(ClusterRootObject);
285         Объявляет — const int32 OtherClusterRootIndex = ObjectItem->GetOwnerIndex();
286         Вызывает check(OtherClusterRootIndex > 0)
287         Объявляет — const FUObjectItem* OtherClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(OtherClusterRootIndex);
288         Вызывает check(OtherClusterRootItem && OtherClusterRootItem->GetObject())
289         Объявляет — UObject* OtherClusterRootObject = static_cast<UObject*>(OtherClusterRootItem->GetObject());
290         Вызывает UE_CLOGF( OtherClusterRootIndex != Cluster->RootIndex // Same cluster is legal && !Cluster->ReferencedClusters.Contains(OtherClusterRootIndex) // Cluster-cluster reference && !Cluster->MutableObjects.Contains(GUObjectArray.ObjectToIndex(Object)), // Reference to an object which was later clustered LogGarbage, Warning, "Object %ls from source cluster %ls (%d) is referencing object %ls (0x%016llx) from cluster %ls (%d) which is not referenced by the source cluster.", *GetFullNameSafe(ReferencingObject), *ClusterRootObject->GetFullName(), ClusterRootObjectItem->GetClusterIndex(), *Object->GetFullName(), (int64)(PTRINT)Object, *OtherClusterRootObject->GetFullName(), OtherClusterRootItem->GetClusterIndex())
```

<a id="sym-1243783"></a>

## FClusterVerifyReferenceProcessor::HandleTokenStreamVerseCellReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 317 · function

```
void FClusterVerifyReferenceProcessor::HandleTokenStreamVerseCellReference(FWorkerContext & Context,UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin)
```

AST · строки 317–337

```
319 Если (Cell)
321   Если (Context.GetReferencingObject() != CurrentObject)
323     Вызывает SetCurrentObjectAndCluster(Context.GetReferencingObject())
325   Вызывает check(CurrentObject)
327   Объявляет — const FUObjectItem* ClusterRootObjectItem = GUObjectArray.ObjectToObjectItem(ClusterRootObject);
328   Вызывает UE_CLOGF( !Cluster->MutableCells.Contains(Cell), LogGarbage, Warning, "Object %ls from source cluster %ls (%d) is referencing cell (0x%016llx) which is not part of cluster.", *GetFullNameSafe(ReferencingObject), *ClusterRootObject->GetFullName(), ClusterRootObjectItem->GetClusterIndex(), (int64)(PTRINT)Cell)
```

<a id="sym-1243784"></a>

## VerifyClustersAssumptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 341 · function

```
void VerifyClustersAssumptions()
```

AST · строки 341–387

```
343 Объявляет — int32 MaxNumberOfClusters = GUObjectClusters.GetClustersUnsafe().Num();
344 Объявляет — int32 NumThreads = GetNumCollectReferenceWorkers();
345 Объявляет — int32 NumberOfClustersPerThread = (MaxNumberOfClusters / NumThreads) + 1;
347 Объявляет — FThreadSafeCounter NumErrors(0);
349 Вызывает ParallelFor( TEXT("GC.VerifyClusterAssumptions"),NumThreads,1, [&NumErrors, NumberOfClustersPerThread, NumThreads, MaxNumberOfClusters](int32 ThreadIndex) { int32 FirstClusterIndex = ThreadIndex * NumberOfClustersPerThread; int32 NumClusters = (ThreadIndex < (NumThreads - 1)) ? NumberOfClustersPerThread : (MaxNumberOfClusters - (NumThreads - 1) * NumberOfClustersPerThread); FClusterVerifyReferenceProcessor Processor; TArray<UObject*> ObjectsToSerialize; for (int32 ClusterIndex = 0; ClusterIndex < NumClusters && (FirstClusterIndex + ClusterIndex) < MaxNumberOfClusters; ++ClusterIndex) { FUObjectCluster& Cluster = GUObjectClusters.GetClustersUnsafe()[FirstClusterIndex + ClusterIndex]; if (Cluster.RootIndex >= 0 && Cluster.Objects.Num()) { ObjectsToSerialize.Reset(Cluster.Objects.Num() + 1 + UE::GC::ObjectLookahead); { FUObjectItem* RootItem = GUObjectArray.IndexToObject(Cluster.RootIndex); check(RootItem); check(RootItem->GetObject()); ObjectsToSerialize.Add(static_cast<UObject*>(RootItem->GetObject())); } for (int32 ObjectIndex : Cluster.Objects) { FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex); check(ObjectItem); check(ObjectItem->GetObject()); ObjectsToSerialize.Add(static_cast<UObject*>(ObjectItem->GetObject())); } UE::GC::FWorkerContext Context; Context.SetInitialObjectsUnpadded(ObjectsToSerialize); CollectReferences(Processor, Context); } } NumErrors.Add(Processor.GetErrorCount()); })
386 Вызывает UE_CLOGF(NumErrors.GetValue() > 0, LogGarbage, Fatal, "Encountered %d object(s) breaking GC Clusters assumptions. Please check log for details.", NumErrors.GetValue())
```

<a id="sym-1243785"></a>

## VerifyClustersAssumptions::__anonddb2c6ea0202

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 350 · function

```
VerifyClustersAssumptions::__anonddb2c6ea0202(int32 ThreadIndex)
```

Лямбда AST · строки 350–383

```
349 Захват лямбды — [&NumErrors, NumberOfClustersPerThread, NumThreads, MaxNumberOfClusters]
351 Объявляет — int32 FirstClusterIndex = ThreadIndex * NumberOfClustersPerThread;
352 Объявляет — int32 NumClusters = (ThreadIndex < (NumThreads - 1)) ? NumberOfClustersPerThread : (MaxNumberOfClusters - (NumThreads - 1) * NumberOfClustersPerThread);
354 Объявляет — FClusterVerifyReferenceProcessor Processor;
356 Объявляет — TArray<UObject*> ObjectsToSerialize;
357 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < NumClusters && (FirstClusterIndex + ClusterIndex) < MaxNumberOfClusters; ++ClusterIndex)
359   Объявляет — FUObjectCluster& Cluster = GUObjectClusters.GetClustersUnsafe()[FirstClusterIndex + ClusterIndex];
360   Если (Cluster.RootIndex >= 0 && Cluster.Objects.Num())
362     Вызывает ObjectsToSerialize.Reset(Cluster.Objects.Num() + 1 + UE::GC::ObjectLookahead)
364     Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(Cluster.RootIndex);
365     Вызывает check(RootItem)
366     Вызывает check(RootItem->GetObject())
367     Вызывает ObjectsToSerialize.Add(static_cast<UObject*>(RootItem->GetObject()))
369     Перебор — for (int32 ObjectIndex : Cluster.Objects)
371       Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
372       Вызывает check(ObjectItem)
373       Вызывает check(ObjectItem->GetObject())
374       Вызывает ObjectsToSerialize.Add(static_cast<UObject*>(ObjectItem->GetObject()))
377     Объявляет — UE::GC::FWorkerContext Context;
378     Вызывает Context.SetInitialObjectsUnpadded(ObjectsToSerialize)
379     Вызывает CollectReferences(Processor, Context)
382 Вызывает NumErrors.Add(Processor.GetErrorCount())
```

<a id="sym-1243786"></a>

## VerifyObjectFlags

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 389 · function

```
void VerifyObjectFlags()
```

AST · строки 389–444

```
391 Объявляет — using namespace UE::GC::Private;
393 Объявляет — int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNum();
394 Объявляет — int32 NumThreads = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
395 Объявляет — int32 NumberOfObjectsPerThread = (MaxNumberOfObjects / NumThreads) + 1;
396 Объявляет — std::atomic<uint32> NumErrors(0);
398 Вызывает ParallelFor( TEXT("GC.VerifyObjectFlags"),NumThreads,1, [&NumErrors, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects](int32 ThreadIndex) { int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread); for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex]; if (ObjectItem.GetObject()) { UObject* Object = (UObject*)ObjectItem.GetObject(); bool bHasObjectFlag = Object->HasAnyFlags(RF_MirroredGarbage); bool bHasInternalFlag = ObjectItem.HasAnyFlags(EInternalObjectFlags::Garbage); if (bHasObjectFlag != bHasInternalFlag) { UE_LOGF(LogGarbage, Warning, "RF_Garbage (%d) and EInternalObjectFlags::Garbage (%d) flag mismatch on %ls%ls", (int32)bHasObjectFlag, (int32)bHasInternalFlag, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); ++NumErrors; } if (!FGCFlags::IsReachable_ForGC(&ObjectItem) && !GUObjectArray.IsDisregardForGC(Object)) { UE_LOGF(LogGarbage, Warning, "Object %ls%ls is NOT marked as Reachable at the beginning of GC", *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); ++NumErrors; } if (FGCFlags::IsMaybeUnreachable_ForGC(&ObjectItem) || ObjectItem.IsUnreachable()) { UE_LOGF(LogGarbage, Warning, "Object %ls%ls is marked with at least one of the unreachable flags at the beginning of GC", *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); ++NumErrors; } } } })
443 Вызывает UE_CLOGF(NumErrors > 0, LogGarbage, Fatal, "Encountered %d object(s) breaking Object and Internal flag assumptions. Please check log for details.", (uint32)NumErrors)
```

<a id="sym-1243787"></a>

## VerifyObjectFlags::__anonddb2c6ea0302

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 399 · function

```
VerifyObjectFlags::__anonddb2c6ea0302(int32 ThreadIndex)
```

Лямбда AST · строки 399–441

```
398 Захват лямбды — [&NumErrors, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects]
400 Объявляет — int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
401 Объявляет — int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread);
403 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex)
405   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex];
406   Если (ObjectItem.GetObject())
408     Объявляет — UObject* Object = (UObject*)ObjectItem.GetObject();
409     Объявляет — bool bHasObjectFlag = Object->HasAnyFlags(RF_MirroredGarbage);
410     Объявляет — bool bHasInternalFlag = ObjectItem.HasAnyFlags(EInternalObjectFlags::Garbage);
411     Если (bHasObjectFlag != bHasInternalFlag)
413       Вызывает UE_LOGF(LogGarbage, Warning, "RF_Garbage (%d) and EInternalObjectFlags::Garbage (%d) flag mismatch on %ls%ls", (int32)bHasObjectFlag, (int32)bHasInternalFlag, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
419       Операция — ++NumErrors
422     Если (!FGCFlags::IsReachable_ForGC(&ObjectItem) && !GUObjectArray.IsDisregardForGC(Object))
424       Вызывает UE_LOGF(LogGarbage, Warning, "Object %ls%ls is NOT marked as Reachable at the beginning of GC", *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
428       Операция — ++NumErrors
431     Если (FGCFlags::IsMaybeUnreachable_ForGC(&ObjectItem) || ObjectItem.IsUnreachable())
433       Вызывает UE_LOGF(LogGarbage, Warning, "Object %ls%ls is marked with at least one of the unreachable flags at the beginning of GC", *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
437       Операция — ++NumErrors
```

<a id="sym-1243788"></a>

## FUnreachableReferenceProcessor::FUnreachableReferenceProcessor

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 454 · prototype

```
FUnreachableReferenceProcessor::FUnreachableReferenceProcessor()
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1243789"></a>

## FUnreachableReferenceProcessor::GetErrorCount

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 456 · function

```
int32 FUnreachableReferenceProcessor::GetErrorCount() const
```

AST · строки 456–459

```
458 Возвращает NumErrors
```

<a id="sym-1243790"></a>

## FUnreachableReferenceProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 461 · function

```
void FUnreachableReferenceProcessor::HandleTokenStreamObjectReference(FGCArrayStruct & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 461–514

```
463 Объявляет — using namespace UE::GC::Private;
465 Если (Object)
467   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
468   Если (ObjectItem->HasAnyFlags(FGCFlags::GetMaybeUnreachableFlagValue_ForGC() | EInternalObjectFlags::Unreachable))
470     Если (ReferencingObject)
472       Объявляет — FUObjectItem* ReferencingObjectItem = GUObjectArray.ObjectToObjectItem(ReferencingObject);
473       Если (ReferencingObjectItem->GetOwnerIndex() > 0 && ReferencingObjectItem->GetOwnerIndex() == GUObjectArray.ObjectToIndex(Object))
476         Завершает вызов без значения
480     Объявляет — FString DebugInfo;
481     Если (UClass* Class = (ReferencingObject ? ReferencingObject->GetClass() : nullptr))
483       Записывает в DebugInfo значение FString::Printf(TEXT("property: %s"), *ObjectsToSerializeStruct.SchemaStack->ToString())
486     Иначе
489       Записывает в DebugInfo значение TEXT("Native Reference")
492     Объявляет — FString ReferencingObjectName;
493     Если (!ReferencingObject && FGCObject::GGCObjectReferencer)
495       Если (FGCObject* CurrentlySerializingObject = FGCObject::GGCObjectReferencer->GetCurrentlySerializingObject())
497         Записывает в ReferencingObjectName значение CurrentlySerializingObject->GetReferencerName()
500     Если (ReferencingObjectName.IsEmpty())
502       Записывает в ReferencingObjectName значение GetFullNameSafe(ReferencingObject)
505     Вызывает UE_LOGF(LogGarbage, Warning, "Object %ls%ls is being referenced by reachable object %ls through %ls", *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName(), *ReferencingObjectName, *DebugInfo)
511     Операция — NumErrors++
```

<a id="sym-1243791"></a>

## VerifyNoUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 517 · function

```
void VerifyNoUnreachableObjects(int32 NumUnreachable)
```

AST · строки 517–602

```
519 Объявляет — using namespace UE::GC::Private;
521 Объявляет — const double StartTime = FPlatformTime::Seconds();
522 Объявляет — const int32 MaxNumberOfReachableObjects = GUObjectArray.GetObjectArrayNum();
523 Объявляет — const int32 NumThreads = GetNumCollectReferenceWorkers();
524 Объявляет — const int32 NumberOfObjectsPerThread = (MaxNumberOfReachableObjects / NumThreads) + 1;
525 Объявляет — std::atomic<uint32> NumErrors(0);
526 Объявляет — std::atomic<int32> VerifiedNumUnreachable(0);
528 Вызывает ParallelFor(TEXT("GC.VerifyNoUnreachableObjects"), NumThreads, 1, [&NumErrors, &VerifiedNumUnreachable, NumberOfObjectsPerThread, NumThreads, MaxNumberOfReachableObjects, NumUnreachable](int32 ThreadIndex) { int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfReachableObjects - (NumThreads - 1)*NumberOfObjectsPerThread); TArray<UObject*> ObjectsToSerialize; ObjectsToSerialize.Reserve(NumberOfObjectsPerThread); int32 ThisThreadUnrachableObjectsNum = 0; for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < GUObjectArray.GetObjectArrayNum(); ++ObjectIndex) { const int32 ObjectIndexInGlobalArray = FirstObjectIndex + ObjectIndex; FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndexInGlobalArray]; if (ObjectItem.GetObject()) { UObject* Object = static_cast<UObject*>(ObjectItem.GetObject()); if (!ObjectItem.HasAnyFlags(EInternalObjectFlags::Unreachable)) { if (FGCFlags::IsMaybeUnreachable_ForGC(&ObjectItem)) { UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is still marked as MaybeUnreachable after Reachability Analysis is complete.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); NumErrors++; } if (!FGCFlags::IsReachable_ForGC(&ObjectItem) && !GUObjectArray.IsDisregardForGC(Object)) { UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is NOT marked as Unreachable and NOT marked as Reachable.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); NumErrors++; } ObjectsToSerialize.Add(Object); } else { ThisThreadUnrachableObjectsNum++; if (FGCFlags::IsReachable_ForGC(&ObjectItem)) { UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is still marked as Reachable.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName()); NumErrors++; } } } } if (NumUnreachable > 0) { // No need to scan for unreachable obejcts if there's no unreachable objects. We only care about flag checks above in this case FUnreachableReferenceProcessor Processor; UE::GC::FWorkerContext Context; Context.SetInitialObjectsUnpadded(ObjectsToSerialize); CollectReferences(Processor, Context); NumErrors.fetch_add(Processor.GetErrorCount(), std::memory_order_acq_rel); } VerifiedNumUnreachable.fetch_add(ThisThreadUnrachableObjectsNum, std::memory_order_acq_rel); })
593 Если (VerifiedNumUnreachable.load() != NumUnreachable)
595   Операция — NumErrors++
596   Вызывает UE_LOGF(LogGarbage, Warning, "The actual number of objects with the Unreachable flag (%d) does not match the number of gathered unreachable objects (%d).", VerifiedNumUnreachable.load(), NumUnreachable)
599 Вызывает UE_CLOGF(NumErrors > 0, LogGarbage, Fatal, "Detected %d case(s) of breaking reachability assumptions.", NumErrors.load())
601 Вызывает UE_LOGF(LogGarbage, Log, "%f ms for VerifyNoUnreachableObjects", (FPlatformTime::Seconds() - StartTime) * 1000)
```

<a id="sym-1243792"></a>

## VerifyNoUnreachableObjects::__anonddb2c6ea0402

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 529 · function

```
VerifyNoUnreachableObjects::__anonddb2c6ea0402(int32 ThreadIndex)
```

Лямбда AST · строки 529–591

```
528 Захват лямбды — [&NumErrors, &VerifiedNumUnreachable, NumberOfObjectsPerThread, NumThreads, MaxNumberOfReachableObjects, NumUnreachable]
530 Объявляет — int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
531 Объявляет — int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfReachableObjects - (NumThreads - 1)*NumberOfObjectsPerThread);
532 Объявляет — TArray<UObject*> ObjectsToSerialize;
533 Вызывает ObjectsToSerialize.Reserve(NumberOfObjectsPerThread)
535 Объявляет — int32 ThisThreadUnrachableObjectsNum = 0;
537 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < GUObjectArray.GetObjectArrayNum(); ++ObjectIndex)
539   Объявляет — const int32 ObjectIndexInGlobalArray = FirstObjectIndex + ObjectIndex;
540   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndexInGlobalArray];
541   Если (ObjectItem.GetObject())
543     Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem.GetObject());
544     Если (!ObjectItem.HasAnyFlags(EInternalObjectFlags::Unreachable))
546       Если (FGCFlags::IsMaybeUnreachable_ForGC(&ObjectItem))
548         Вызывает UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is still marked as MaybeUnreachable after Reachability Analysis is complete.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
552         Операция — NumErrors++
554       Если (!FGCFlags::IsReachable_ForGC(&ObjectItem) && !GUObjectArray.IsDisregardForGC(Object))
556         Вызывает UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is NOT marked as Unreachable and NOT marked as Reachable.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
560         Операция — NumErrors++
562       Вызывает ObjectsToSerialize.Add(Object)
564     Иначе
566       Операция — ThisThreadUnrachableObjectsNum++
568       Если (FGCFlags::IsReachable_ForGC(&ObjectItem))
570         Вызывает UE_LOGF(LogGarbage, Warning, "Object [%d] %ls%ls is still marked as Reachable.", ObjectIndexInGlobalArray, *FReferenceChainSearch::GetObjectFlags(FGCObjectInfo(Object)), *Object->GetFullName())
574         Операция — NumErrors++
580 Если (NumUnreachable > 0)
583   Объявляет — FUnreachableReferenceProcessor Processor;
584   Объявляет — UE::GC::FWorkerContext Context;
585   Вызывает Context.SetInitialObjectsUnpadded(ObjectsToSerialize)
586   Вызывает CollectReferences(Processor, Context)
587   Вызывает NumErrors.fetch_add(Processor.GetErrorCount(), std::memory_order_acq_rel)
590 Вызывает VerifiedNumUnreachable.fetch_add(ThisThreadUnrachableObjectsNum, std::memory_order_acq_rel)
```

<a id="sym-1243793"></a>

## FScopedCBDProfile::DumpProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.cpp, строка 610 · function

```
void FScopedCBDProfile::DumpProfile()
```

AST · строки 610–624

```
612 Вызывает CBDTimings.ValueSort(TLess<FCBDTime>())
613 Объявляет — int32 NumPrint = 0;
614 Перебор — for (auto& Item : CBDTimings)
616   Вызывает UE_LOGF(LogGarbage, Log, "    %6d cnt %6.2fus per   %6.2fms total  %ls", Item.Value.Items, 1000.0f * 1000.0f * Item.Value.TotalTime / float(Item.Value.Items), 1000.0f * Item.Value.TotalTime, *Item.Key.ToString())
617   Если (NumPrint++ > 3000000000)
619     Выходит из ближайшего цикла или switch — break;
622 Вызывает CBDTimings.Empty()
623 Вызывает CBDNameLookup.Empty()
```

<a id="sym-1243794"></a>

## VerifyGCAssumptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 20 · prototype

```
void VerifyGCAssumptions()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243777)

Комментарий исходника

```
Verifies Disregard for GC assumptions
```

<a id="sym-1243795"></a>

## VerifyClustersAssumptions

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 23 · prototype

```
void VerifyClustersAssumptions()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243784)

Комментарий исходника

```
Verifies GC Cluster assumptions
```

<a id="sym-1243796"></a>

## VerifyObjectFlags

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 26 · prototype

```
void VerifyObjectFlags()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243786)

Комментарий исходника

```
Verifies Object and Internal flag mirroring assumptions
```

<a id="sym-1243797"></a>

## VerifyNoUnreachableObjects

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 29 · prototype

```
void VerifyNoUnreachableObjects(int32 NumUnreachable)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243791)

Комментарий исходника

```
Verifies Reachability assumptions
```

<a id="sym-1243798"></a>

## FCBDTime::FCBDTime

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 43 · function

```
FCBDTime::FCBDTime()
```

AST · строки 43–47

```
44 Инициализирует — : TotalTime(0.0) , Items(0)
46 Пустое тело функции.
```

<a id="sym-1243799"></a>

## FCBDTime::operator <

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 49 · function

```
bool FCBDTime::operator <(const FCBDTime & Other) const
```

Результат определяет оператор > для левого операнда TotalTime и правого операнда Other.TotalTime.

AST · строки 49–52

```
51 Возвращает TotalTime > Other.TotalTime
```

<a id="sym-1243800"></a>

## FScopedCBDProfile::FScopedCBDProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 63 · function

```
FScopedCBDProfile::FScopedCBDProfile(UObject * InObj)
```

Границы Ctags · строки 63–77

```
66 Вызывает CBDNameLookup.Add(InObj, InObj->GetFName())
67 Ветка препроцессора — #if PROFILE_GCConditionalBeginDestroyByClass
68   Объявляет — UObject* Outermost = ((UObject*)InObj->GetClass());
69   Ветка препроцессора — #else
70     Объявляет — UObject* Outermost = ((UObject*)InObj->GetOutermost());
72 Записывает в Obj значение Outermost->GetFName()
73 Если (Obj == NAME_None)
75   Записывает в Obj значение CBDNameLookup.FindRef(Outermost)
```

<a id="sym-1243801"></a>

## FScopedCBDProfile::~FScopedCBDProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 78 · function

```
FScopedCBDProfile::~FScopedCBDProfile()
```

AST · строки 78–84

```
80 Объявляет — double ThisTime = FPlatformTime::Seconds() - StartTime;
81 Объявляет — FCBDTime& Rec = CBDTimings.FindOrAdd(Obj);
82 Операция — Rec.Items++
83 Обновляет Rec.TotalTime операцией += с ThisTime
```

<a id="sym-1243802"></a>

## FScopedCBDProfile::DumpProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 85 · prototype

```
void FScopedCBDProfile::DumpProfile()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243793)

<a id="sym-1243803"></a>

## FScopedCBDProfile::FScopedCBDProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 92 · function

```
FScopedCBDProfile::FScopedCBDProfile(UObject *)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1243804"></a>

## FScopedCBDProfile::DumpProfile

Source/Runtime/CoreUObject/Private/UObject/GarbageCollectionVerification.h, строка 95 · function

```
void FScopedCBDProfile::DumpProfile()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1243805"></a>

## UE::Private::CreateClassReinstancer

Source/Runtime/CoreUObject/Private/UObject/IClassReinstancer.cpp, строка 10 · function

```
TUniquePtr<UE::Private::IClassReinstancer> UE::Private::CreateClassReinstancer(TArray<UClass * > & InOutClasses)
```

Границы Ctags · строки 10–17

```
12 Если (GCreateClassReinstancerFPtr)
14   Возвращает (*GCreateClassReinstancerFPtr)(InOutClasses)
16 Возвращает {}
```

<a id="sym-1243806"></a>

## UE::Cook::FCookLoadScopeStartupListener::FCookLoadScopeStartupListener

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 28 · prototype

```
UE::Cook::FCookLoadScopeStartupListener::FCookLoadScopeStartupListener()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243815)

<a id="sym-1243807"></a>

## UE::Cook::FCookLoadScopeStartupListener::~FCookLoadScopeStartupListener

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 29 · prototype

```
UE::Cook::FCookLoadScopeStartupListener::~FCookLoadScopeStartupListener()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243816)

<a id="sym-1243808"></a>

## UE::Cook::FCookLoadScopeStartupListener::NotifyUObjectCreated

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 31 · prototype

```
void UE::Cook::FCookLoadScopeStartupListener::NotifyUObjectCreated(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243817)

<a id="sym-1243809"></a>

## UE::Cook::FCookLoadScopeStartupListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 32 · prototype

```
void UE::Cook::FCookLoadScopeStartupListener::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243818)

<a id="sym-1243810"></a>

## UE::Cook::FCookLoadScopeStartupListener::Unsubscribe

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 34 · prototype

```
void UE::Cook::FCookLoadScopeStartupListener::Unsubscribe()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243819)

<a id="sym-1243811"></a>

## UE::Cook::LexToString

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 47 · function

```
const TCHAR * UE::Cook::LexToString(EInstigator Value)
```

AST с фрагментами · строки 47–56

```
49 Выбор ветви — switch (Value)
51   Операция — #define EINSTIGATOR_VALUE_CALLBACK(Name, bAllowUnparameterized) case EInstigator::Name: return TEXT(#Name);
52   Вызывает EINSTIGATOR_VALUES(EINSTIGATOR_VALUE_CALLBACK)
53   Операция — #undef EINSTIGATOR_VALUE_CALLBACK
54   Ветка default
54     Возвращает TEXT("OutOfRangeCategory")
```

<a id="sym-1243812"></a>

## UE::Cook::FInstigator::ToString

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 58 · function

```
FString UE::Cook::FInstigator::ToString() const
```

AST с фрагментами · строки 58–85

```
60 Объявляет — TStringBuilder<256> Result;
61 Если (!Referencer.IsNone())
63   Операция — Result << Referencer << TEXT(" -> ") << LexToString(Category)
65 Иначе
67   Объявляет — bool bCategoryAllowsUnparameterized = false;
68   Выбор ветви — switch (Category)
70     Операция — #define EINSTIGATOR_VALUE_CALLBACK(Name, bAllowUnparameterized) case EInstigator::Name: bCategoryAllowsUnparameterized = bAllowUnparameterized; break;
71     Вызывает EINSTIGATOR_VALUES(EINSTIGATOR_VALUE_CALLBACK)
72     Операция — #undef EINSTIGATOR_VALUE_CALLBACK
73     Ветка default
73       Выходит из ближайшего цикла или switch — break;
75   Если (bCategoryAllowsUnparameterized)
77     Операция — Result << LexToString(Category)
79   Иначе
81     Операция — Result << TEXT("<NoReferencer>") << TEXT(" -> ") << LexToString(Category)
84 Возвращает FString(Result)
```

<a id="sym-1243813"></a>

## UE::Cook::GetReferencedSetFilename

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 97 · function

```
const TCHAR * UE::Cook::GetReferencedSetFilename()
```

Возвращает результат TEXT с аргументами "ReferencedSet.txt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает TEXT("ReferencedSet.txt")
```

<a id="sym-1243814"></a>

## UE::Cook::GetReferencedSetOpName

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 102 · function

```
const TCHAR * UE::Cook::GetReferencedSetOpName()
```

Возвращает результат TEXT с аргументами "ReferencedSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("ReferencedSet")
```

<a id="sym-1243815"></a>

## UE::Cook::FCookLoadScopeStartupListener::FCookLoadScopeStartupListener

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 107 · function

```
UE::Cook::FCookLoadScopeStartupListener::FCookLoadScopeStartupListener()
```

AST · строки 107–111

```
109 Вызывает GUObjectArray.AddUObjectCreateListener(this)
110 Записывает в bSubscribed значение true
```

<a id="sym-1243816"></a>

## UE::Cook::FCookLoadScopeStartupListener::~FCookLoadScopeStartupListener

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 113 · function

```
UE::Cook::FCookLoadScopeStartupListener::~FCookLoadScopeStartupListener()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Unsubscribe()
```

<a id="sym-1243817"></a>

## UE::Cook::FCookLoadScopeStartupListener::NotifyUObjectCreated

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 118 · function

```
void UE::Cook::FCookLoadScopeStartupListener::NotifyUObjectCreated(const class UObjectBase * Object,int32 Index)
```

AST · строки 118–139

```
120 Если (Object->GetClass() != UPackage::StaticClass())
122   Завершает вызов без значения
125 Объявляет — ECookLoadType CookLoadType = FCookLoadScope::GetCurrentValue();
126 Если (CookLoadType == ECookLoadType::Unspecified)
128   Завершает вызов без значения
131 Объявляет — FScopeLock ListenerScopeLock(&GCookLoadScopeStartupListenerLock);
132 Если (!GCookLoadScopeStartupListener)
136   Завершает вызов без значения
138 Вызывает this->StartupPackageLoadTypes.Add(TPair<FName, ECookLoadType> { Object->GetFName(), CookLoadType})
```

<a id="sym-1243818"></a>

## UE::Cook::FCookLoadScopeStartupListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 141 · function

```
void UE::Cook::FCookLoadScopeStartupListener::OnUObjectArrayShutdown()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает Unsubscribe()
```

<a id="sym-1243819"></a>

## UE::Cook::FCookLoadScopeStartupListener::Unsubscribe

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 146 · function

```
void UE::Cook::FCookLoadScopeStartupListener::Unsubscribe()
```

AST · строки 146–153

```
148 Если (bSubscribed)
150   Вызывает GUObjectArray.RemoveUObjectCreateListener(this)
151   Записывает в bSubscribed значение false
```

<a id="sym-1243820"></a>

## UE::Cook::InitializeCookGlobals

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 155 · function

```
void UE::Cook::InitializeCookGlobals()
```

AST · строки 155–161

```
157 Вызывает check(!GCookLoadScopeStartupListener)
160 Записывает в GCookLoadScopeStartupListener значение new FCookLoadScopeStartupListener()
```

<a id="sym-1243821"></a>

## FCookLoadScope::FCookLoadScope

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 165 · function

```
FCookLoadScope::FCookLoadScope(ECookLoadType ScopeType)
```

AST · строки 165–169

```
166 Инициализирует — : PreviousScope(UE::Cook::GCookLoadType)
168 Записывает в UE::Cook::GCookLoadType значение ScopeType
```

<a id="sym-1243822"></a>

## FCookLoadScope::~FCookLoadScope

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 171 · function

```
FCookLoadScope::~FCookLoadScope()
```

Выполняет присваивание UE::Cook::GCookLoadType из PreviousScope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в UE::Cook::GCookLoadType значение PreviousScope
```

<a id="sym-1243823"></a>

## FCookLoadScope::GetCurrentValue

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 176 · function

```
ECookLoadType FCookLoadScope::GetCurrentValue()
```

AST · строки 176–179

```
178 Возвращает UE::Cook::GCookLoadType
```

<a id="sym-1243824"></a>

## FCookLoadScope::SetCookerStartupComplete

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 181 · function

```
void FCookLoadScope::SetCookerStartupComplete(TArray<TPair<FName,ECookLoadType>> & OutStartupPackageLoadTypes)
```

AST · строки 181–206

```
183 Объявляет — using namespace UE::Cook;
185 Если (!IsRunningCookCommandlet())
190   Завершает вызов без значения
193 Объявляет — FCookLoadScopeStartupListener* Listener = GCookLoadScopeStartupListener;
194 Вызывает check(Listener)
200 Вызывает Listener->Unsubscribe()
202 Объявляет — FScopeLock ListenerScopeLock(&GCookLoadScopeStartupListenerLock);
203 Записывает в GCookLoadScopeStartupListener значение nullptr
204 Записывает в OutStartupPackageLoadTypes значение MoveTemp(Listener->StartupPackageLoadTypes)
205 Операция — delete Listener
```

<a id="sym-1243825"></a>

## FCookLoadScope::GetCookerStartupPackages

Source/Runtime/CoreUObject/Private/UObject/ICookInfo.cpp, строка 208 · function

```
void FCookLoadScope::GetCookerStartupPackages(TMap<FName,UE::Cook::FInstigator> & OutStartupPackages)
```

AST · строки 208–249

```
210 Вызывает OutStartupPackages.Empty()
211 Цикл — for (TObjectIterator<UPackage> It; It; ++It)
213   Объявляет — UPackage* Package = *It;
214   Если (Package->GetOuter() == nullptr && Package != GetTransientPackage())
216     Вызывает OutStartupPackages.Add(Package->GetFName(), UE::Cook::FInstigator(UE::Cook::EInstigator::StartupPackage))
220 Объявляет — TArray<TPair<FName, ECookLoadType>> StartupPackageLoadTypes;
221 Вызывает FCookLoadScope::SetCookerStartupComplete(StartupPackageLoadTypes)
223 Перебор — for (TPair<FName, ECookLoadType>& Pair : StartupPackageLoadTypes)
225   Выбор ветви — switch (Pair.Value)
227     Ветка ECookLoadType::EditorOnly
229       Объявляет — UE::Cook::FInstigator* Instigator = OutStartupPackages.Find(Pair.Key);
230       Если (Instigator)
232         Записывает в *Instigator значение UE::Cook::FInstigator(UE::Cook::EInstigator::EditorOnlyLoad)
234       Выходит из ближайшего цикла или switch — break;
236     Ветка ECookLoadType::UsedInGame
238       Объявляет — UE::Cook::FInstigator* Instigator = OutStartupPackages.Find(Pair.Key);
239       Если (Instigator)
241         Записывает в *Instigator значение UE::Cook::FInstigator(UE::Cook::EInstigator::StartupPackageCookLoadScope)
243       Выходит из ближайшего цикла или switch — break;
245     Ветка default
246       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243826"></a>

## FImportExportCollector::FImportExportCollector

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 7 · function

```
FImportExportCollector::FImportExportCollector(UPackage * InRootPackage)
```

AST · строки 7–15

```
8 Инициализирует — : RootPackage(InRootPackage) , RootPackageName(InRootPackage->GetFName())
11 Записывает в ArIsObjectReferenceCollector значение true
12 Записывает в ArIsModifyingWeakAndStrongReferences значение true
13 Вызывает SetIsSaving(true)
14 Вызывает SetIsPersistent(true)
```

<a id="sym-1243827"></a>

## FImportExportCollector::Reset

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 17 · function

```
void FImportExportCollector::Reset()
```

AST · строки 17–22

```
19 Вызывает Visited.Reset()
20 Вызывает Imports.Reset()
21 Вызывает EditorOnlyObjectCache.Reset()
```

<a id="sym-1243828"></a>

## FImportExportCollector::AddExportToIgnore

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 24 · function

```
void FImportExportCollector::AddExportToIgnore(UObject * Export)
```

Передаёт управление Visited.Add с аргументами Export, EVisitResult::Excluded. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Visited.Add(Export, EVisitResult::Excluded)
```

<a id="sym-1243829"></a>

## FImportExportCollector::SerializeObjectAndReferencedExports

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 29 · function

```
void FImportExportCollector::SerializeObjectAndReferencedExports(UObject * RootObject)
```

AST · строки 29–37

```
31 Операция — *this << RootObject
32 Цикл с условием — while (!ExportsExploreQueue.IsEmpty())
34   Объявляет — UObject* Export = ExportsExploreQueue.PopFrontValue();
35   Вызывает Export->Serialize(*this)
```

<a id="sym-1243830"></a>

## FImportExportCollector::operator <<

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 39 · function

```
FArchive & FImportExportCollector::operator <<(UObject * & Obj)
```

Границы Ctags · строки 39–101

```
41 Если (!Obj)
43   Возвращает *this
46 Объявляет — bool bFirstVisit = false;
47 Объявляет — EVisitResult& VisitResult = Visited.FindOrAdd(Obj);
48 Выбор ветви — switch (VisitResult)
50   Ветка EVisitResult::Excluded
50     Операция — [[fallthrough]];
51   Ветка EVisitResult::Export
52     Возвращает *this
53   Ветка EVisitResult::Import
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EVisitResult::Uninitialized
59     Записывает в bFirstVisit значение true
60     Если (IsFilterEditorOnly() && CachedIsEditorOnlyObject(Obj))
62       Объявляет — bool bAllowedObject = ((bool)CallbackIsEditorOnlyObjectAllowed) && CallbackIsEditorOnlyObjectAllowed(Obj);
64       Если (!bAllowedObject)
66         Записывает в VisitResult значение EVisitResult::Excluded
67         Возвращает *this
71     Объявляет — UPackage* Package = Obj->GetPackage();
72     Если (!Package)
74       Записывает в VisitResult значение EVisitResult::Excluded
75       Возвращает *this
78     Записывает в VisitResult значение Package != RootPackage ? EVisitResult::Import : EVisitResult::Export
79     Выходит из ближайшего цикла или switch — break;
81   Ветка default
82     Вызывает checkNoEntry()
83     Возвращает *this
86 Выбор ветви — switch (VisitResult)
88   Ветка EVisitResult::Import
89     Вызывает AddImport(FSoftObjectPath(Obj), ESoftObjectPathCollectType::AlwaysCollect)
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EVisitResult::Export
92     Вызывает check(bFirstVisit)
93     Вызывает ExportsExploreQueue.Add(Obj)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка default
96     Вызывает checkNoEntry()
97     Возвращает *this
100 Возвращает *this
```

<a id="sym-1243831"></a>

## FImportExportCollector::operator <<

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 103 · function

```
FArchive & FImportExportCollector::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 103–121

```
105 Объявляет — FName CurrentPackage;
106 Объявляет — FName PropertyName;
107 Объявляет — ESoftObjectPathCollectType CollectType;
108 Объявляет — ESoftObjectPathSerializeType SerializeType;
109 Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
110 Вызывает ThreadContext.GetSerializationOptions(CurrentPackage, PropertyName, CollectType, SerializeType, this)
112 Если (UE::SoftObjectPath::IsCollectable(CollectType))
114   Объявляет — FName PackageName = Value.GetLongPackageFName();
115   Если (PackageName != RootPackageName && !PackageName.IsNone())
117     Вызывает AddImport(Value, CollectType)
120 Возвращает *this
```

<a id="sym-1243832"></a>

## FImportExportCollector::AddImport

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 123 · function

```
void FImportExportCollector::AddImport(const FSoftObjectPath & Path,ESoftObjectPathCollectType CollectType)
```

AST · строки 123–132

```
125 Объявляет — ESoftObjectPathCollectType& ExistingImport = Imports.FindOrAdd( Path, ESoftObjectPathCollectType::EditorOnlyCollect);
127 Записывает в ExistingImport значение Union(ExistingImport, CollectType)
129 Объявляет — ESoftObjectPathCollectType& ExistingPackage = ImportedPackages.FindOrAdd( Path.GetLongPackageFName(), ESoftObjectPathCollectType::EditorOnlyCollect);
131 Записывает в ExistingPackage значение Union(ExistingPackage, CollectType)
```

<a id="sym-1243833"></a>

## FImportExportCollector::Union

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 134 · function

```
ESoftObjectPathCollectType FImportExportCollector::Union(ESoftObjectPathCollectType A,ESoftObjectPathCollectType B)
```

AST · строки 134–137

```
136 Возвращает static_cast<ESoftObjectPathCollectType>(FMath::Max(static_cast<int>(A), static_cast<int>(B)))
```

<a id="sym-1243834"></a>

## FImportExportCollector::CachedIsEditorOnlyObject

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 139 · function

```
bool FImportExportCollector::CachedIsEditorOnlyObject(const UObject * Object)
```

AST · строки 139–157

```
141 Объявляет — using namespace UE::SavePackageUtilities;
143 Ветка препроцессора — #if WITH_EDITOR
144   Возвращает IsEditorOnlyObject(Object, true /* bCheckRecursive */, [this](const UObject* InObject) { return EditorOnlyObjectCache.FindOrAdd(InObject, EEditorOnlyObjectResult::Uninitialized); }, [this](const UObject* InObject, bool bEditorOnly) { EditorOnlyObjectCache.FindOrAdd(InObject) = bEditorOnly ? EEditorOnlyObjectResult::EditorOnly : EEditorOnlyObjectResult::NonEditorOnly; })
154   Ветка препроцессора — #else
155     Возвращает false
```

<a id="sym-1243835"></a>

## FImportExportCollector::CachedIsEditorOnlyObject::__anon9ef45ad60102

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 146 · function

```
FImportExportCollector::CachedIsEditorOnlyObject::__anon9ef45ad60102(const UObject* InObject)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [this]
147 Возвращает EditorOnlyObjectCache.FindOrAdd(InObject, EEditorOnlyObjectResult::Uninitialized)
```

<a id="sym-1243836"></a>

## FImportExportCollector::CachedIsEditorOnlyObject::__anon9ef45ad60202

Source/Runtime/CoreUObject/Private/UObject/ImportExportCollector.cpp, строка 150 · function

```
FImportExportCollector::CachedIsEditorOnlyObject::__anon9ef45ad60202(const UObject* InObject, bool bEditorOnly)
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [this]
151 Записывает в EditorOnlyObjectCache.FindOrAdd(InObject) значение bEditorOnly ? EEditorOnlyObjectResult::EditorOnly : EEditorOnlyObjectResult::NonEditorOnly
```

<a id="sym-1243837"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInstanceDataObject,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1243838"></a>

## UE::IDOHelpers::FSetupIsUnknownPropertyFnPtr::FSetupIsUnknownPropertyFnPtr

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 41 · function

```
UE::IDOHelpers::FSetupIsUnknownPropertyFnPtr::FSetupIsUnknownPropertyFnPtr()
```

Выполняет присваивание GIsUnknownPropertyFunc из UE::IsPropertyLoose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в GIsUnknownPropertyFunc значение UE::IsPropertyLoose
```

<a id="sym-1243839"></a>

## UE::IDOHelpers::FSetupIsUnknownPropertyFnPtr::~FSetupIsUnknownPropertyFnPtr

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 45 · function

```
UE::IDOHelpers::FSetupIsUnknownPropertyFnPtr::~FSetupIsUnknownPropertyFnPtr()
```

Передаёт управление GIsUnknownPropertyFunc.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает GIsUnknownPropertyFunc.Reset()
```

<a id="sym-1243840"></a>

## CalculatePropertyIndex

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 54 · prototype

```
int32 CalculatePropertyIndex(const UStruct * Struct,const FProperty * Property,int32 ArrayIndex)
```

Комментарий исходника

```
Implemented in Class.cpp
```

<a id="sym-1243841"></a>

## TInstanceDataObjectPropertyValueFlags::ActivateTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 65 · function

```
bool TInstanceDataObjectPropertyValueFlags::ActivateTrackingPropertyValueFlag(EPropertyValueFlags Flags,void * Data) const
```

Возвращает результат IsTrackingPropertyValueFlag с аргументами Flags, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–69

```
68 Возвращает IsTrackingPropertyValueFlag(Flags, Data)
```

<a id="sym-1243842"></a>

## TInstanceDataObjectPropertyValueFlags::IsTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 71 · function

```
bool TInstanceDataObjectPropertyValueFlags::IsTrackingPropertyValueFlag(EPropertyValueFlags Flags,const void * Data) const
```

AST · строки 71–74

```
73 Возвращает !!GetPropertyValueFlagsProperty(Flags)
```

<a id="sym-1243843"></a>

## TInstanceDataObjectPropertyValueFlags::HasPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 76 · function

```
bool TInstanceDataObjectPropertyValueFlags::HasPropertyValueFlag(EPropertyValueFlags Flags,const void * Data,const FProperty * Property,int32 ArrayIndex) const
```

AST · строки 76–98

```
78 Если (Property == InitializedValuesProperty || Property == SerializedValuesProperty)
80   Возвращает true
83 Если (const FProperty* FlagsProperty = GetPropertyValueFlagsProperty(Flags))
85   Объявляет — const int32 PropertyIndex = CalculatePropertyIndex(this, Property, ArrayIndex);
86   Объявляет — const int32 ByteIndex = PropertyIndex / 8;
87   Объявляет — const int32 BitOffset = PropertyIndex % 8;
88   Если (ensureMsgf(ByteIndex < FlagsProperty->ArrayDim, TEXT("Property %s in %s has out of range index %d with capacity for %d."), *Property->GetAuthoredName(), *SuperType::GetPathName(), PropertyIndex, FlagsProperty->ArrayDim * 8))
92     Объявляет — const uint8* FlagsData = FlagsProperty->ContainerPtrToValuePtr<uint8>(Data, ByteIndex);
93     Возвращает (*FlagsData & (1 << BitOffset)) != 0
97 Возвращает true
```

<a id="sym-1243844"></a>

## TInstanceDataObjectPropertyValueFlags::SetPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 100 · function

```
void TInstanceDataObjectPropertyValueFlags::SetPropertyValueFlag(EPropertyValueFlags Flags,bool bValue,void * Data,const FProperty * Property,int32 ArrayIndex) const
```

AST · строки 100–127

```
102 Если (Property == InitializedValuesProperty || Property == SerializedValuesProperty)
104   Завершает вызов без значения
107 Если (const FProperty* FlagsProperty = GetPropertyValueFlagsProperty(Flags))
109   Объявляет — const int32 PropertyIndex = CalculatePropertyIndex(this, Property, ArrayIndex);
110   Объявляет — const int32 ByteIndex = PropertyIndex / 8;
111   Объявляет — const int32 BitOffset = PropertyIndex % 8;
112   Если (ensureMsgf(ByteIndex < FlagsProperty->ArrayDim, TEXT("Property %s in %s has out of range index %d with capacity for %d."), *Property->GetAuthoredName(), *SuperType::GetPathName(), PropertyIndex, FlagsProperty->ArrayDim * 8))
116     Объявляет — uint8* FlagsData = FlagsProperty->ContainerPtrToValuePtr<uint8>(Data, ByteIndex);
117     Если (bValue)
119       Обновляет *FlagsData операцией |= с (1 << BitOffset)
121     Иначе
123       Обновляет *FlagsData операцией &= с ~(1 << BitOffset)
```

<a id="sym-1243845"></a>

## TInstanceDataObjectPropertyValueFlags::ResetPropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 129 · function

```
void TInstanceDataObjectPropertyValueFlags::ResetPropertyValueFlags(EPropertyValueFlags Flags,void * Data) const
```

AST · строки 129–136

```
131 Если (const FProperty* FlagsProperty = GetPropertyValueFlagsProperty(Flags))
133   Объявляет — uint8* FlagsData = FlagsProperty->ContainerPtrToValuePtr<uint8>(Data);
134   Вызывает FMemory::Memzero(FlagsData, FlagsProperty->ArrayDim)
```

<a id="sym-1243846"></a>

## TInstanceDataObjectPropertyValueFlags::SerializePropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 138 · function

```
void TInstanceDataObjectPropertyValueFlags::SerializePropertyValueFlags(EPropertyValueFlags Flags,void * Data,FStructuredArchiveRecord Record,FArchiveFieldName Name) const
```

AST · строки 138–147

```
140 Объявляет — const FProperty* FlagsProperty = GetPropertyValueFlagsProperty(Flags);
141 Если (TOptional<FStructuredArchiveSlot> Slot = Record.TryEnterField(Name, !!FlagsProperty))
143   Вызывает checkf(FlagsProperty, TEXT("Type %s is missing a property that is needed to serialize property value flags."), *SuperType::GetPathName())
144   Объявляет — uint8* FlagsData = FlagsProperty->ContainerPtrToValuePtr<uint8>(Data);
145   Вызывает Slot->Serialize(FlagsData, FlagsProperty->ArrayDim)
```

<a id="sym-1243847"></a>

## TInstanceDataObjectPropertyValueFlags::GetPropertyValueFlagsProperty

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 149 · function

```
const FProperty * TInstanceDataObjectPropertyValueFlags::GetPropertyValueFlagsProperty(EPropertyValueFlags Flags) const
```

AST · строки 149–161

```
151 Выбор ветви — switch (Flags)
153   Ветка EPropertyValueFlags::Initialized
154     Возвращает InitializedValuesProperty
155   Ветка EPropertyValueFlags::Serialized
156     Возвращает SerializedValuesProperty
157   Ветка default
158     Вызывает checkNoEntry()
159     Возвращает nullptr
```

<a id="sym-1243848"></a>

## UInstanceDataObjectClass::RELAY_CONSTRUCTOR

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 177 · function

```
UInstanceDataObjectClass,UClass,CLASS_Transient,TEXT ("/Script/CoreUObject"),CASTCLASS_UClass,NO_API UInstanceDataObjectClass::RELAY_CONSTRUCTOR(UInstanceDataObjectClass,SuperType)
```

Границы Ctags · строки 177–178

```
178 Пустое тело функции.
```

<a id="sym-1243849"></a>

## UInstanceDataObjectStruct::RELAY_CONSTRUCTOR

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 195 · function

```
UInstanceDataObjectStruct,UScriptStruct,CLASS_Transient,TEXT ("/Script/CoreUObject"),CASTCLASS_UScriptStruct,NO_API UInstanceDataObjectStruct::RELAY_CONSTRUCTOR(UInstanceDataObjectStruct,SuperType)
```

Границы Ctags · строки 195–196

```
196 Пустое тело функции.
```

<a id="sym-1243850"></a>

## UInstanceDataObjectStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 198 · prototype

```
uint32 UInstanceDataObjectStruct::GetStructTypeHash(const void * Src) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243852)

<a id="sym-1243851"></a>

## UInstanceDataObjectStruct::GetCustomGuid

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 199 · function

```
FGuid UInstanceDataObjectStruct::GetCustomGuid() const
```

AST · строки 199–199

```
199 Возвращает Guid
```

<a id="sym-1243852"></a>

## UInstanceDataObjectStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 208 · function

```
uint32 UInstanceDataObjectStruct::GetStructTypeHash(const void * Src) const
```

AST · строки 208–281

```
210 Операция — class FBoolHash { public: inline void Hash(bool bValue) { BoolValues = (BoolValues << 1) | (bValue ? 1 : 0); if ((++BoolCount & 63) == 0) { Flush(); } } inline uint32 CalculateHash() { if (BoolCount & 63) { Flush(); } return BoolHash; } private: inline void Flush() { BoolHash = HashCombineFast(BoolHash, GetTypeHash(BoolValues)); BoolValues = 0; } uint32 BoolHash = 0; uint32 BoolCount = 0; uint64 BoolValues = 0; }
243 Объявляет — FBoolHash BoolHash;
244 Объявляет — uint32 ValueHash = 0;
245 Цикл — for (TFieldIterator<const FProperty> It(this); It; ++It)
247   Если (It->GetFName() == NAME_InitializedValues || It->GetFName() == NAME_SerializedValues)
249     Переходит к следующей итерации — continue;
251   Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(*It))
253     Цикл — for (int32 I = 0; I < It->ArrayDim; ++I)
255       Вызывает BoolHash.Hash(BoolProperty->GetPropertyValue_InContainer(Src, I))
258   Иначе
258     Если (It->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
260       Цикл — for (int32 I = 0; I < It->ArrayDim; ++I)
262         Объявляет — uint32 Hash = It->GetValueTypeHash(It->ContainerPtrToValuePtr<void>(Src, I));
263         Записывает в ValueHash значение HashCombineFast(ValueHash, Hash)
266     Иначе
268       Вызывает UE_LOGFMT(LogInstanceDataObject, Warning, "Struct {StructType} contains property {PropertyName} of type {PropertyType} that is missing GetValueTypeHash.", UE::FAssetLog(this), It->GetFName(), WriteToString<128>(UE::FPropertyTypeName(*It)))
271       Записывает в ValueHash значение HashCombineFast(ValueHash, It->ArrayDim)
275 Если (const uint32 Hash = BoolHash.CalculateHash())
277   Записывает в ValueHash значение HashCombineFast(ValueHash, Hash)
280 Возвращает ValueHash
```

<a id="sym-1243853"></a>

## UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::Hash

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 213 · function

```
void UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::Hash(bool bValue)
```

AST · строки 213–220

```
215 Записывает в BoolValues значение (BoolValues << 1) | (bValue ? 1 : 0)
216 Если ((++BoolCount & 63) == 0)
218   Вызывает Flush()
```

<a id="sym-1243854"></a>

## UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::CalculateHash

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 222 · function

```
uint32 UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::CalculateHash()
```

AST · строки 222–229

```
224 Если (BoolCount & 63)
226   Вызывает Flush()
228 Возвращает BoolHash
```

<a id="sym-1243855"></a>

## UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::Flush

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 232 · function

```
void UInstanceDataObjectStruct::GetStructTypeHash::FBoolHash::Flush()
```

AST · строки 232–236

```
234 Записывает в BoolHash значение HashCombineFast(BoolHash, GetTypeHash(BoolValues))
235 Записывает в BoolValues значение 0
```

<a id="sym-1243856"></a>

## UE::TCacheItem::Extract

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 305 · function

```
T * UE::TCacheItem::Extract()
```

AST · строки 305–314

```
307 Если (!ReadyEvent.IsNotified())
309   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IDO_CacheItem_Wait)
310   Вызывает ReadyEvent.Wait()
313 Возвращает WeakPtr.Get()
```

<a id="sym-1243857"></a>

## UE::OnInstanceDataObjectSupportChanged

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 320 · prototype

```
void UE::OnInstanceDataObjectSupportChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243878)

<a id="sym-1243858"></a>

## UE::__anone42ab5890102

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 445 · function

```
UE::__anone42ab5890102(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 445–456

```
444 Захват лямбды — []
446 Если (Args.Num() == 1)
448   Объявляет — bool bEnabled = Args[0] == TEXT("True") || Args[0] == TEXT("1");
449   Вызывает EnableIDOUnknownProperties->Set(bEnabled)
450   Вызывает EnableIDOUnknownEnums->Set(bEnabled)
451   Вызывает EnableIDOUnknownStructs->Set(bEnabled)
454 Объявляет — bool bEnabled = bEnableIDOUnknownProperties && bEnableIDOUnknownEnums && bEnableIDOUnknownStructs;
455 Вызывает OutputDevice.Logf(TEXT("IDO.Unknowns.Enable = \"%s\""), bEnabled ? TEXT("True") : TEXT("False"))
```

<a id="sym-1243859"></a>

## UE::SetEnableAllIDOFeatures

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 459 · function

```
void UE::SetEnableAllIDOFeatures(bool bEnabled)
```

AST · строки 459–473

```
461 Вызывает EnableIDOSupportCVar->Set(bEnabled)
462 Вызывает EnableIDOUnknownProperties->Set(bEnabled)
463 Вызывает EnableIDOUnknownEnums->Set(bEnabled)
464 Вызывает EnableIDOUnknownStructs->Set(bEnabled)
465 Вызывает EnableUninitializedUICVar->Set(bEnabled)
466 Вызывает EnableIDOImpersonationOnSaveCVar->Set(bEnabled)
467 Вызывает EnableIDOsForBlueprintArchetypesCVar->Set(bEnabled)
468 Вызывает EnableIDOsForBlueprintInstancesCVar->Set(bEnabled)
469 Вызывает EnableIDOArchetypeChainCVar->Set(bEnabled)
470 Вызывает EnableIDOPlaceholderObjectsCVar->Set(bEnabled)
471 Вызывает EnableFullIDOInherritanceCVar->Set(bEnabled)
472 Вызывает EnableIDOOuterChainCVar->Set(bEnabled)
```

<a id="sym-1243860"></a>

## UE::AreAllIDOFeaturesEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 475 · function

```
bool UE::AreAllIDOFeaturesEnabled()
```

AST · строки 475–490

```
477 Возвращает bEnableIDOSupport && bEnableIDOUnknownProperties && bEnableIDOUnknownEnums && bEnableIDOUnknownStructs && bEnableUninitializedUI && bEnableIDOImpersonationOnSave && bEnableIDOsForBlueprintArchetypes && bEnableIDOsForBlueprintInstances && bEnableIDOArchetypeChain && bEnableIDOPlaceholderObjects && bEnableFullIDOInherritance && bEnableIDOOuterChain
```

<a id="sym-1243861"></a>

## UE::__anone42ab5890202

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 496 · function

```
UE::__anone42ab5890202(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 496–504

```
495 Захват лямбды — []
497 Если (Args.Num() == 1)
499   Объявляет — bool Val = Args[0] == TEXT("True") || Args[0] == TEXT("1");
500   Вызывает SetEnableAllIDOFeatures(Val)
503 Вызывает OutputDevice.Logf(TEXT("IDO.EnableAllFeatures = \"%s\""), AreAllIDOFeaturesEnabled() ? TEXT("True") : TEXT("False"))
```

<a id="sym-1243862"></a>

## UE::OutputIDOStats

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 507 · function

```
void UE::OutputIDOStats(FOutputDevice & OutputDevice)
```

AST · строки 507–598

```
509 Ветка препроцессора — #if STATS
510   Операция — struct MemoryMetric { const TCHAR* Unit; double Value; }
516   Объявляет — const auto ConvertToMemoryMetric = [](size_t MemoryBytes) -> MemoryMetric { MemoryMetric Metric = {}; size_t GB = 1024ULL * 1024ULL * 1024ULL; size_t MB = 1024ULL * 1024ULL; size_t KB = 1024ULL; Metric.Value = (double)MemoryBytes; if (MemoryBytes >= GB) { Metric.Value /= (double)GB; Metric.Unit = TEXT("GB"); } else if (MemoryBytes >= MB) { Metric.Value /= (double)MB; Metric.Unit = TEXT("MB"); } else if (MemoryBytes >= KB) { Metric.Value /= (double)KB; Metric.Unit = TEXT("KB"); } else { Metric.Unit = TEXT("bytes"); } return Metric; };
548   Объявляет — FPropertyBagRepository::FPropertyBagRepositoryStats Stats;
549   Вызывает FPropertyBagRepository::Get().GatherStats(Stats)
551   Объявляет — int32 NumIDOClasses = 0;
552   Объявляет — size_t ClassMemoryBytes = 0;
553   Объявляет — size_t CDOMemoryBytes = 0;
555   Объявляет — TUniqueLock Lock(IDOClassCacheMutex);
557   Перебор — for (const TPair<FBlake3Hash, TSharedPtr<TCacheItem<UInstanceDataObjectClass>>>& Pair : IDOClassCache)
559     Объявляет — UInstanceDataObjectClass* Class = Pair.Value->WeakPtr.Get();
561     Если (Class)
563       Операция — ++NumIDOClasses
566       Объявляет — FArchiveCountMem MemoryCount(Class);
567       Обновляет ClassMemoryBytes операцией += с MemoryCount.GetMax()
570       Если (UObject* CDO = Class->GetDefaultObject(/*bCreateIfNeeded*/false))
572         Объявляет — FArchiveCountMem MemoryCount(CDO);
573         Обновляет CDOMemoryBytes операцией += с MemoryCount.GetMax()
580   Объявляет — size_t TotalMemoryBytes = Stats.IDOMemoryBytes + ClassMemoryBytes + CDOMemoryBytes;
582   Объявляет — MemoryMetric TotalMemory = ConvertToMemoryMetric(TotalMemoryBytes);
583   Объявляет — MemoryMetric ObjectMemory = ConvertToMemoryMetric(Stats.IDOMemoryBytes);
584   Объявляет — MemoryMetric ClassMemory = ConvertToMemoryMetric(ClassMemoryBytes);
585   Объявляет — MemoryMetric CDOMemory = ConvertToMemoryMetric(CDOMemoryBytes);
587   Вызывает OutputDevice.Logf(TEXT("Number of IDOs = %d"), Stats.NumIDOs)
588   Вызывает OutputDevice.Logf(TEXT("Number of IDOs with loose properties = %d"), Stats.NumIDOsWithLooseProperties)
589   Вызывает OutputDevice.Logf(TEXT("Number of IDO classes = %u"), NumIDOClasses)
590   Вызывает OutputDevice.Logf(TEXT("Number of placeholder types = %u"), Stats.NumPlaceholderTypes)
591   Вызывает OutputDevice.Logf(TEXT("Total IDO memory = %.2f %s"), TotalMemory.Value, TotalMemory.Unit)
592   Вызывает OutputDevice.Logf(TEXT("    IDO object memory = %.2f %s"), ObjectMemory.Value, ObjectMemory.Unit)
593   Вызывает OutputDevice.Logf(TEXT("    IDO class memory = %.2f %s"), ClassMemory.Value, ClassMemory.Unit)
594   Вызывает OutputDevice.Logf(TEXT("    IDO CDO memory = %.2f %s"), CDOMemory.Value, CDOMemory.Unit)
595   Ветка препроцессора — #else
596     Вызывает OutputDevice.Log(TEXT("Stats not enabled on current build"))
```

<a id="sym-1243863"></a>

## UE::OutputIDOStats::__anone42ab5890302

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 517 · function

```
MemoryMetric UE::OutputIDOStats::__anone42ab5890302(size_t MemoryBytes)
```

Лямбда AST · строки 517–546

```
516 Захват лямбды — []
518 Объявляет — MemoryMetric Metric = {};
520 Объявляет — size_t GB = 1024ULL * 1024ULL * 1024ULL;
521 Объявляет — size_t MB = 1024ULL * 1024ULL;
522 Объявляет — size_t KB = 1024ULL;
523 Записывает в Metric.Value значение (double)MemoryBytes
525 Если (MemoryBytes >= GB)
527   Обновляет Metric.Value операцией /= с (double)GB
528   Записывает в Metric.Unit значение TEXT("GB")
530 Иначе
530   Если (MemoryBytes >= MB)
532     Обновляет Metric.Value операцией /= с (double)MB
533     Записывает в Metric.Unit значение TEXT("MB")
535   Иначе
535     Если (MemoryBytes >= KB)
537       Обновляет Metric.Value операцией /= с (double)KB
538       Записывает в Metric.Unit значение TEXT("KB")
540     Иначе
542       Записывает в Metric.Unit значение TEXT("bytes")
545 Возвращает Metric
```

<a id="sym-1243864"></a>

## UE::DumpIDOs

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 600 · function

```
void UE::DumpIDOs(FOutputDevice & OutputDevice)
```

AST · строки 600–629

```
602 Вызывает FPropertyBagRepository::Get().DumpPropertyBagPlaceholderTypes(OutputDevice)
604 Вызывает OutputDevice.Log(TEXT("Instance Data Object classes:"))
605 Вызывает OutputDevice.Log(TEXT("------------------------------"))
608 Объявляет — TUniqueLock Lock(IDOClassCacheMutex);
610 Объявляет — int32 NumIDOClasses = 0;
612 Перебор — for (const TPair<FBlake3Hash, TSharedPtr<TCacheItem<UInstanceDataObjectClass>>>& Pair : IDOClassCache)
614   Объявляет — UInstanceDataObjectClass* Class = Pair.Value->WeakPtr.Get();
616   Если (Class)
618     Операция — ++NumIDOClasses
620     Вызывает OutputDevice.Logf(TEXT("%s"), *Class->GetFullName())
625 Вызывает OutputDevice.Logf(TEXT("%d IDO class(es)"), NumIDOClasses)
628 Вызывает FPropertyBagRepository::Get().DumpIDOs(OutputDevice)
```

<a id="sym-1243865"></a>

## UE::__anone42ab5890402

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 635 · function

```
UE::__anone42ab5890402(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 635–637

```
634 Захват лямбды — []
636 Вызывает OutputIDOStats(OutputDevice)
```

<a id="sym-1243866"></a>

## UE::__anone42ab5890502

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 644 · function

```
UE::__anone42ab5890502(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Вызывает DumpIDOs(OutputDevice)
```

<a id="sym-1243867"></a>

## UE::GetExcludedUnknownPropertyTypes

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 649 · function

```
TSet<FString> UE::GetExcludedUnknownPropertyTypes()
```

AST · строки 649–654

```
651 Объявляет — TArray<FString> Result;
652 Вызывает ExcludedUnknownPropertyTypesVar.ParseIntoArray(Result, TEXT(","))
653 Возвращает TSet<FString>(Result)
```

<a id="sym-1243868"></a>

## UE::IsInstanceDataObjectSupportEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 656 · function

```
bool UE::IsInstanceDataObjectSupportEnabled()
```

AST · строки 656–672

```
658 Ветка препроцессора — #if UE_EDITOR
660   Если (!GIsEditor)
662     Возвращает false
666   Если (IsRunningCommandlet() && !IsRunningCookCommandlet())
668     Возвращает false
671 Возвращает bEnableIDOSupport
```

<a id="sym-1243869"></a>

## UE::IsUninitializedAlertUIEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 674 · function

```
bool UE::IsUninitializedAlertUIEnabled()
```

AST · строки 674–677

```
676 Возвращает bEnableUninitializedUI
```

<a id="sym-1243870"></a>

## UE::IsInstanceDataObjectImpersonationEnabledOnSave

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 679 · function

```
bool UE::IsInstanceDataObjectImpersonationEnabledOnSave(const UObject * Object)
```

AST · строки 679–692

```
681 Если (bEnableIDOImpersonationOnSave)
683   Если (bSkipImpersonationWithoutUnknowns)
685     Объявляет — UObject* Ido = FPropertyBagRepository::Get().FindInstanceDataObject(Object);
687     Возвращает Ido && StructContainsLooseProperties(Ido->GetClass())
689   Возвращает true
691 Возвращает false
```

<a id="sym-1243871"></a>

## UE::IsInstanceDataObjectArchetypeChainEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 694 · function

```
bool UE::IsInstanceDataObjectArchetypeChainEnabled()
```

AST · строки 694–697

```
696 Возвращает bEnableIDOArchetypeChain
```

<a id="sym-1243872"></a>

## UE::IsInstanceDataObjectPlaceholderObjectSupportEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 699 · function

```
bool UE::IsInstanceDataObjectPlaceholderObjectSupportEnabled()
```

AST · строки 699–702

```
701 Возвращает bEnableIDOPlaceholderObjects && !IsRunningCookCommandlet()
```

<a id="sym-1243873"></a>

## UE::IsInstanceDataObjectOuterChainEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 704 · function

```
bool UE::IsInstanceDataObjectOuterChainEnabled()
```

AST · строки 704–707

```
706 Возвращает bEnableIDOOuterChain
```

<a id="sym-1243874"></a>

## UE::GetBlueprintGeneratedObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 709 · function

```
const UObject * UE::GetBlueprintGeneratedObject(const UObject * InObject)
```

AST · строки 709–721

```
711 Объявляет — const UObject* Current = InObject;
712 Цикл с условием — while (Current && !Current->IsA<UPackage>())
714   Если (Current->GetClass()->GetClass()->GetFName() == NAME_BlueprintGeneratedClass)
716     Возвращает Current
718   Записывает в Current значение Current->GetOuter()
720 Возвращает nullptr
```

<a id="sym-1243875"></a>

## UE::IsInstanceDataObjectSupportEnabledForClass

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 723 · function

```
bool UE::IsInstanceDataObjectSupportEnabledForClass(const UClass * Class)
```

AST · строки 723–726

```
725 Возвращает bEnableIDOSupport && (bEnableIDOSupportOnEveryObject || Class->CanCreateInstanceDataObject())
```

<a id="sym-1243876"></a>

## UE::IsInstanceDataObjectSupportEnabledForGC

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 728 · function

```
bool UE::IsInstanceDataObjectSupportEnabledForGC(const UClass * Class)
```

AST · строки 728–732

```
731 Возвращает bEverEnabledIDOSupport && (bEverEnabledIDOSupportOnEveryObject || Class->CanCreateInstanceDataObject())
```

<a id="sym-1243877"></a>

## UE::IsInstanceDataObjectSupportEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 734 · function

```
bool UE::IsInstanceDataObjectSupportEnabled(const UObject * InObject)
```

AST · строки 734–789

```
736 Если (!InObject || !bEverEnabledIDOSupport)
738   Возвращает false
741 Если (IsInstanceDataObject(InObject))
743   Возвращает true
747 Если (FPropertyBagRepository::IsPropertyBagPlaceholderObject(InObject))
749   Возвращает true
754 Если (FPropertyBagRepository::Get().HasInstanceDataObject(InObject))
756   Возвращает true
759 Если (!IsInstanceDataObjectSupportEnabled())
761   Возвращает false
765 Объявляет — const UClass* ObjClass = InObject->GetClass();
766 Если (!IsInstanceDataObjectSupportEnabledForClass(ObjClass))
768   Возвращает false
772 Если (!bEnableIDOsForBlueprintArchetypes || !bEnableIDOsForBlueprintInstances)
774   Если (const UObject* BlueprintGeneratedObject = GetBlueprintGeneratedObject(InObject))
776     Объявляет — const bool bIsArchetype = BlueprintGeneratedObject->GetClass()->GetDefaultObject(false) == BlueprintGeneratedObject;
777     Если (!bEnableIDOsForBlueprintArchetypes && bIsArchetype)
779       Возвращает false
781     Если (!bEnableIDOsForBlueprintInstances && !bIsArchetype)
783       Возвращает false
788 Возвращает true
```

<a id="sym-1243878"></a>

## UE::OnInstanceDataObjectSupportChanged

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 791 · function

```
void UE::OnInstanceDataObjectSupportChanged(IConsoleVariable *)
```

AST · строки 791–808

```
793 Записывает в bEverEnabledIDOSupport значение bEnableIDOSupport || (bEverEnabledIDOSupport && bEverCreatedIDO)
794 Записывает в bEverEnabledIDOSupportOnEveryObject значение bEnableIDOSupportOnEveryObject || (bEverEnabledIDOSupportOnEveryObject && bEverCreatedIDO)
797 Объявляет — TArray<UClass*> AllClasses;
798 Вызывает AllClasses.Add(UObject::StaticClass())
799 Вызывает GetDerivedClasses(UObject::StaticClass(), AllClasses)
800 Перебор — for (UClass* Class : AllClasses)
803   Если (Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
805     Вызывает Class->AssembleReferenceTokenStream(/*bForce*/ true)
```

<a id="sym-1243879"></a>

## UE::CanCreatePropertyBagPlaceholderTypeForImportClass

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 810 · function

```
bool UE::CanCreatePropertyBagPlaceholderTypeForImportClass(const UClass * ClassKind,const UE::Serialization::Private::FImportTypeHierarchy * ImportTypeHierarchy)
```

AST · строки 810–843

```
812 Объявляет — bool bResult = false;
814 Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(UE::FPropertyBagRepository::EPlaceholderObjectFeature::DoNotRestrictMissingTypeImports))
816   Возвращает true
819 Если (ClassKind)
823   Если (ClassKind->GetFName() == NAME_VerseClass)
825     Записывает в bResult значение true
827   Иначе
827     Если (ImportTypeHierarchy && (ClassKind->GetFName() == NAME_BlueprintGeneratedClass))
829       Объявляет — const TArray<UE::Serialization::Private::FTypeResource>& SuperTypes = ImportTypeHierarchy->GetSuperTypes();
831       Перебор — for (const UE::Serialization::Private::FTypeResource& SuperType : SuperTypes)
833         Если (SuperType.TypeName == NAME_Entity)
835           Записывает в bResult значение true
836           Выходит из ближайшего цикла или switch — break;
842 Возвращает bResult
```

<a id="sym-1243880"></a>

## UE::CanCreatePropertyBagPlaceholderForType

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 845 · function

```
bool UE::CanCreatePropertyBagPlaceholderForType(const UClass * ClassKind,const UStruct * Type)
```

AST · строки 845–871

```
847 Объявляет — bool bResult = false;
849 Если (CanCreatePropertyBagPlaceholderTypeForImportClass(ClassKind, /*ImportTypeHierarchy*/nullptr))
851   Записывает в bResult значение true
853 Иначе
857   Если (Type && ClassKind && (ClassKind->GetFName() == NAME_BlueprintGeneratedClass))
859     Перебор — for (const UStruct* Struct : Type->GetSuperStructIterator())
861       Если (Struct->GetFName() == NAME_Entity)
863         Записывает в bResult значение true
864         Выходит из ближайшего цикла или switch — break;
870 Возвращает bResult
```

<a id="sym-1243881"></a>

## UE::CanCreatePropertyBagPlaceholderSuperType

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 873 · function

```
bool UE::CanCreatePropertyBagPlaceholderSuperType(FName TypeName,FName ClassName)
```

AST · строки 873–887

```
875 Объявляет — bool bResult = false;
877 Если ((TypeName == NAME_Component) && (ClassName == NAME_VerseClass))
879   Записывает в bResult значение true
881 Иначе
881   Если ((TypeName == NAME_Entity) && (ClassName == NAME_Class || ClassName == NAME_VerseClass))
883     Записывает в bResult значение true
886 Возвращает bResult
```

<a id="sym-1243882"></a>

## UE::CanCreatePropertyBagPlaceholderSuperType

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 889 · function

```
bool UE::CanCreatePropertyBagPlaceholderSuperType(const UE::Serialization::Private::FTypeResource & SuperType)
```

Возвращает результат CanCreatePropertyBagPlaceholderSuperType с аргументами SuperType.TypeName, SuperType.ClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает CanCreatePropertyBagPlaceholderSuperType(SuperType.TypeName, SuperType.ClassName)
```

<a id="sym-1243883"></a>

## UE::CanCreatePropertyBagPlaceholderSuperType

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 894 · function

```
bool UE::CanCreatePropertyBagPlaceholderSuperType(const UStruct * SuperType)
```

AST · строки 894–897

```
896 Возвращает CanCreatePropertyBagPlaceholderSuperType(SuperType->GetFName(), SuperType->GetClass()->GetFName())
```

<a id="sym-1243884"></a>

## UE::IsClassOfInstanceDataObjectClass

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 899 · function

```
bool UE::IsClassOfInstanceDataObjectClass(const UStruct * Class)
```

AST · строки 899–902

```
901 Возвращает Class->IsA(UInstanceDataObjectClass::StaticClass()) || Class->IsA(UInstanceDataObjectStruct::StaticClass())
```

<a id="sym-1243885"></a>

## UE::StructContainsLooseProperties

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 904 · function

```
bool UE::StructContainsLooseProperties(const UStruct * Struct)
```

Возвращает результат Struct->GetBoolMetaData с аргументами NAME_ContainsLoosePropertiesMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает Struct->GetBoolMetaData(NAME_ContainsLoosePropertiesMetadata)
```

<a id="sym-1243886"></a>

## UE::StructIsInstanceDataObjectStruct

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 909 · function

```
bool UE::StructIsInstanceDataObjectStruct(const UStruct * Struct)
```

Возвращает результат Struct->GetBoolMetaData с аргументами NAME_IsInstanceDataObjectStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает Struct->GetBoolMetaData(NAME_IsInstanceDataObjectStruct)
```

<a id="sym-1243887"></a>

## UE::CleanUpInstanceDataObjectTypeCache

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 915 · function

```
void UE::CleanUpInstanceDataObjectTypeCache(TMap<FBlake3Hash,TSharedPtr<TCacheItem<T>>> & Cache)
```

AST · строки 915–928

```
917 Если (Cache.Num() % 64 == 0)
919   Цикл — for (auto It = Cache.CreateIterator(); It; ++It)
922     Если (!It->Value->WeakPtr.IsValid() && It->Value->ReadyEvent.IsNotified())
924       Вызывает It.RemoveCurrent()
```

<a id="sym-1243888"></a>

## UE::CreateInstanceDataObjectStruct

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 930 · prototype

```
UScriptStruct * UE::CreateInstanceDataObjectStruct(const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames,UScriptStruct * OwnerStruct,UObject * Outer,const FGuid & Guid,const TCHAR * OriginalName)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243914)

<a id="sym-1243889"></a>

## UE::CreateInstanceDataObjectStructRec

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 932 · prototype

```
UStruct * UE::CreateInstanceDataObjectStructRec(const UClass * StructClass,UStruct * TemplateStruct,UObject * Outer,const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243902)

<a id="sym-1243890"></a>

## UE::CreateInstanceDataObjectStructRec

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 935 · function

```
StructType * UE::CreateInstanceDataObjectStructRec(UStruct * TemplateStruct,UObject * Outer,const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames)
```

AST · строки 935–938

```
937 Возвращает CastChecked<StructType>(CreateInstanceDataObjectStructRec(StructType::StaticClass(), TemplateStruct, Outer, PropertyTree, EnumNames))
```

<a id="sym-1243891"></a>

## UE::FindOrCreateInstanceDataObjectEnum

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 940 · function

```
UEnum * UE::FindOrCreateInstanceDataObjectEnum(UEnum * TemplateEnum,UObject * Outer,const FProperty * Property,const FUnknownEnumNames * EnumNames)
```

AST · строки 940–1067

```
942 Если (!bEnableIDOUnknownEnums || !TemplateEnum || !EnumNames)
944   Возвращает TemplateEnum
947 Объявляет — TArray<FName> UnknownNames;
948 Объявляет — bool bHasFlags = false;
951 Объявляет — FPropertyTypeName EnumTypeName = FindOriginalType(Property);
952 Если (EnumTypeName.IsEmpty())
954   Объявляет — FPropertyTypeNameBuilder Builder;
955   Вызывает Builder.AddPath(TemplateEnum)
956   Записывает в EnumTypeName значение Builder.Build()
959 Вызывает EnumNames->Find(EnumTypeName, UnknownNames, bHasFlags)
960 Если (UnknownNames.IsEmpty())
962   Возвращает TemplateEnum
965 Объявляет — int64 MaxEnumValue = -1;
966 Объявляет — int64 CombinedEnumValues = 0;
967 Объявляет — TArray<TPair<FName, int64>> EnumValueNames;
968 Объявляет — TStringBuilder<128> EnumName(InPlace, EnumTypeName.GetName());
970 Объявляет — const auto MakeFullEnumName = [&EnumName, Form = TemplateEnum->GetCppForm()](FName Name) -> FName { if (Form == UEnum::ECppForm::Regular) { return Name; } return FName(WriteToString<128>(EnumName, TEXTVIEW("::"), Name)); };
979 Объявляет — const auto MakeNextEnumValue = [&MaxEnumValue, &CombinedEnumValues, bHasFlags]() -> int64 { if (!bHasFlags) { return ++MaxEnumValue; } const int64 NextEnumValue = ~CombinedEnumValues & (CombinedEnumValues + 1); CombinedEnumValues |= NextEnumValue; return NextEnumValue; };
991 Объявляет — const bool bContainsExistingMax = TemplateEnum->ContainsExistingMax();
992 Цикл — for (int32 Index = 0, Count = TemplateEnum->NumEnums() - (bContainsExistingMax ? 1 : 0); Index < Count; ++Index)
994   Объявляет — FName EnumValueName = TemplateEnum->GetNameByIndex(Index);
995   Объявляет — int64 EnumValue = TemplateEnum->GetValueByIndex(Index);
996   Вызывает EnumValueNames.Emplace(EnumValueName, EnumValue)
997   Записывает в MaxEnumValue значение FMath::Max(MaxEnumValue, EnumValue)
998   Обновляет CombinedEnumValues операцией |= с EnumValue
1002 Перебор — for (FName UnknownName : UnknownNames)
1004   Вызывает EnumValueNames.Emplace(MakeFullEnumName(UnknownName), MakeNextEnumValue())
1008 Объявляет — const FName MaxEnumName = bContainsExistingMax ? TemplateEnum->GetNameByIndex(TemplateEnum->NumEnums() - 1) : MakeFullEnumName("MAX");
1009 Вызывает EnumValueNames.Emplace(MaxEnumName, bHasFlags ? CombinedEnumValues : MaxEnumValue)
1012 Объявляет — FBlake3Hash Key;
1014 Объявляет — FBlake3 KeyBuilder;
1015 Вызывает AppendHash(KeyBuilder, EnumTypeName)
1016 Перебор — for (const TPair<FName, int64>& Name : EnumValueNames)
1018   Вызывает AppendHash(KeyBuilder, Name.Key)
1019   Вызывает KeyBuilder.Update(&Name.Value, sizeof(Name.Value))
1021 Вызывает KeyBuilder.Update(&bHasFlags, sizeof(bHasFlags))
1022 Записывает в Key значение KeyBuilder.Finalize()
1026 Объявляет — static TMap<FBlake3Hash, TSharedPtr<TCacheItem<UEnum>>> EnumCache;
1027 Объявляет — static FSharedMutex EnumCacheMutex;
1029 Объявляет — TSharedPtr<TCacheItem<UEnum>> Item;
1031 Объявляет — TSharedLock Lock(EnumCacheMutex);
1032 Записывает в Item значение EnumCache.FindRef(Key)
1035 Если (UEnum* Enum = Item ? Item->Extract() : nullptr)
1037   Возвращает Enum
1041 Объявляет — TUniqueLock Lock(EnumCacheMutex);
1042 Вызывает CleanUpInstanceDataObjectTypeCache(EnumCache)
1043 Записывает в Item значение EnumCache.FindRef(Key)
1044 Если (UEnum* Enum = Item ? Item->Extract() : nullptr)
1046   Возвращает Enum
1049 Записывает в Item значение EnumCache.Add(Key, MakeShared<TCacheItem<UEnum>>())
1053 Объявляет — const FName InstanceDataObjectName(WriteToString<128>(EnumName, TEXTVIEW("_InstanceDataObject")));
1054 Объявляет — UEnum* NewEnum = NewObject<UEnum>(Outer, MakeUniqueObjectName(Outer, UEnum::StaticClass(), InstanceDataObjectName));
1056 Объявляет — const EEnumFlags EnumFlags = bHasFlags ? EEnumFlags::Flags : EEnumFlags::None;
1058 Объявляет — const UEnum::EUnderlyingType UnderlyingType = UEnum::EUnderlyingType::int64;
1059 Объявляет — constexpr UEnum::EAddMaxKeyIfMissing AddMaxKeyIfMissing = UEnum::EAddMaxKeyIfMissing::No;
1060 Вызывает NewEnum->SetEnums(EnumValueNames, TemplateEnum->GetCppForm(), UnderlyingType, EnumFlags, AddMaxKeyIfMissing)
1061 Вызывает NewEnum->SetMetaData(*WriteToString<32>(NAME_OriginalType), *WriteToString<128>(EnumTypeName))
1063 Записывает в Item->WeakPtr значение NewEnum
1064 Вызывает Item->ReadyEvent.Notify()
1066 Возвращает NewEnum
```

<a id="sym-1243892"></a>

## UE::FindOrCreateInstanceDataObjectEnum::__anone42ab5890602

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 971 · function

```
FName UE::FindOrCreateInstanceDataObjectEnum::__anone42ab5890602(FName Name)
```

Лямбда AST · строки 971–977

```
970 Захват лямбды — [&EnumName, Form = TemplateEnum->GetCppForm()]
972 Если (Form == UEnum::ECppForm::Regular)
974   Возвращает Name
976 Возвращает FName(WriteToString<128>(EnumName, TEXTVIEW("::"), Name))
```

<a id="sym-1243893"></a>

## UE::FindOrCreateInstanceDataObjectEnum::__anone42ab5890702

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 980 · function

```
int64 UE::FindOrCreateInstanceDataObjectEnum::__anone42ab5890702()
```

Лямбда AST · строки 980–988

```
979 Захват лямбды — [&MaxEnumValue, &CombinedEnumValues, bHasFlags]
981 Если (!bHasFlags)
983   Возвращает ++MaxEnumValue
985 Объявляет — const int64 NextEnumValue = ~CombinedEnumValues & (CombinedEnumValues + 1);
986 Обновляет CombinedEnumValues операцией |= с NextEnumValue
987 Возвращает NextEnumValue
```

<a id="sym-1243894"></a>

## UE::UnmanglePropertyName

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1069 · function

```
FString UE::UnmanglePropertyName(const FName MaybeMangledName,bool & bOutNameWasMangled)
```

AST · строки 1069–1083

```
1071 Объявляет — FString Result = MaybeMangledName.ToString();
1072 Если (Result.StartsWith(TEXTVIEW("__verse_0x")))
1075   Записывает в Result значение Result.RightChop(19)
1076   Записывает в bOutNameWasMangled значение true
1078 Иначе
1080   Записывает в bOutNameWasMangled значение false
1082 Возвращает Result
```

<a id="sym-1243895"></a>

## UE::ConvertToInstanceDataObjectProperty

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1086 · function

```
void UE::ConvertToInstanceDataObjectProperty(FProperty * Property,FPropertyTypeName PropertyType,UObject * Outer,const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames)
```

AST · строки 1086–1172

```
1088 Если (!Property->HasMetaData(NAME_DisplayName))
1090   Объявляет — bool bNeedsDisplayName = false;
1091   Объявляет — FString DisplayName = UnmanglePropertyName(Property->GetFName(), bNeedsDisplayName);
1092   Если (bNeedsDisplayName)
1094     Вызывает Property->SetMetaData(NAME_DisplayName, MoveTemp(DisplayName))
1098 Если (!PropertyTree)
1104 Если (FStructProperty* AsStructProperty = CastField<FStructProperty>(Property))
1107   Если (bEnableIDOUnknownStructs && !AsStructProperty->Struct->UseNativeSerialization() && !(AsStructProperty->Struct->StructFlags & STRUCT_Immutable))
1110     Объявляет — TStringBuilder<256> OriginalName;
1111     Если (const FString* OriginalType = FindOriginalTypeName(AsStructProperty))
1113       Операция — OriginalName << *OriginalType
1116     Если (OriginalName.Len() == 0)
1118       Объявляет — UE::FPropertyTypeNameBuilder OriginalNameBuilder;
1119       Вызывает OriginalNameBuilder.AddPath(AsStructProperty->Struct)
1120       Операция — OriginalName << OriginalNameBuilder.Build()
1123     Объявляет — FGuid StructGuid;
1124     Если (const FName StructGuidName = PropertyType.GetParameterName(1); !StructGuidName.IsNone())
1126       Вызывает FGuid::Parse(StructGuidName.ToString(), StructGuid)
1129     Записывает в AsStructProperty->Struct значение CreateInstanceDataObjectStruct(PropertyTree, EnumNames, AsStructProperty->Struct, Outer, StructGuid, *OriginalName)
1130     Вызывает AsStructProperty->SetMetaData(NAME_OriginalType, *OriginalName)
1131     Вызывает AsStructProperty->SetMetaData(NAME_PresentAsTypeMetadata, *OriginalName)
1134 Иначе
1134   Если (FByteProperty* AsByteProperty = CastField<FByteProperty>(Property))
1136     Записывает в AsByteProperty->Enum значение FindOrCreateInstanceDataObjectEnum(AsByteProperty->Enum, Outer, Property, EnumNames)
1138   Иначе
1138     Если (FEnumProperty* AsEnumProperty = CastField<FEnumProperty>(Property))
1140       Вызывает AsEnumProperty->SetEnumForImpersonation(FindOrCreateInstanceDataObjectEnum(AsEnumProperty->GetEnum(), Outer, Property, EnumNames))
1142     Иначе
1142       Если (FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Property))
1144         Вызывает ConvertToInstanceDataObjectProperty(AsArrayProperty->Inner, PropertyType.GetParameter(0), Outer, PropertyTree, EnumNames)
1146       Иначе
1146         Если (FSetProperty* AsSetProperty = CastField<FSetProperty>(Property))
1148           Вызывает ConvertToInstanceDataObjectProperty(AsSetProperty->ElementProp, PropertyType.GetParameter(0), Outer, PropertyTree, EnumNames)
1150         Иначе
1150           Если (FMapProperty* AsMapProperty = CastField<FMapProperty>(Property))
1152             Объявляет — const FPropertyPathNameTree* KeyTree = nullptr;
1153             Объявляет — const FPropertyPathNameTree* ValueTree = nullptr;
1154             Если (PropertyTree)
1156               Объявляет — FPropertyPathName Path;
1157               Вызывает Path.Push({NAME_IDOMapKey})
1158               Записывает в KeyTree значение PropertyTree->Find(Path).GetSubTree()
1159               Вызывает Path.Pop()
1160               Вызывает Path.Push({NAME_IDOMapValue})
1161               Записывает в ValueTree значение PropertyTree->Find(Path).GetSubTree()
1162               Вызывает Path.Pop()
1165             Вызывает ConvertToInstanceDataObjectProperty(AsMapProperty->KeyProp, PropertyType.GetParameter(0), Outer, KeyTree, EnumNames)
1166             Вызывает ConvertToInstanceDataObjectProperty(AsMapProperty->ValueProp, PropertyType.GetParameter(1), Outer, ValueTree, EnumNames)
1168           Иначе
1168             Если (FOptionalProperty* AsOptionalProperty = CastField<FOptionalProperty>(Property))
1170               Вызывает ConvertToInstanceDataObjectProperty(AsOptionalProperty->GetValueProperty(), PropertyType.GetParameter(0), Outer, PropertyTree, EnumNames)
```

<a id="sym-1243896"></a>

## UE::TrySetContainsLoosePropertyMetadata

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1175 · function

```
void UE::TrySetContainsLoosePropertyMetadata(FProperty * Property)
```

AST · строки 1175–1216

```
1177 Объявляет — const auto Helper = [](FProperty* Property, const FFieldVariant& Inner) { if (Inner.HasMetaData(NAME_ContainsLoosePropertiesMetadata)) { Property->SetMetaData(NAME_ContainsLoosePropertiesMetadata, TEXT("True")); } };
1185 Если (FStructProperty* AsStructProperty = CastField<FStructProperty>(Property))
1187   Вызывает Helper(AsStructProperty, AsStructProperty->Struct)
1189 Иначе
1189   Если (FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Property))
1191     Вызывает TrySetContainsLoosePropertyMetadata(AsArrayProperty->Inner)
1192     Вызывает Helper(AsArrayProperty, AsArrayProperty->Inner)
1194   Иначе
1194     Если (FSetProperty* AsSetProperty = CastField<FSetProperty>(Property))
1196       Вызывает TrySetContainsLoosePropertyMetadata(AsSetProperty->ElementProp)
1197       Вызывает Helper(AsSetProperty, AsSetProperty->ElementProp)
1199     Иначе
1199       Если (FMapProperty* AsMapProperty = CastField<FMapProperty>(Property))
1201         Вызывает TrySetContainsLoosePropertyMetadata(AsMapProperty->KeyProp)
1202         Вызывает Helper(AsMapProperty, AsMapProperty->KeyProp)
1203         Вызывает TrySetContainsLoosePropertyMetadata(AsMapProperty->ValueProp)
1204         Вызывает Helper(AsMapProperty, AsMapProperty->ValueProp)
1206       Иначе
1206         Если (FOptionalProperty* AsOptionalProperty = CastField<FOptionalProperty>(Property))
1208           Вызывает TrySetContainsLoosePropertyMetadata(AsOptionalProperty->GetValueProperty())
1209           Вызывает Helper(AsOptionalProperty, AsOptionalProperty->GetValueProperty())
1212 Если (Property->GetBoolMetaData(NAME_IsLooseMetadata) || Property->GetBoolMetaData(NAME_ContainsLoosePropertiesMetadata))
1214   Вызывает Property->GetOwnerStruct()->SetMetaData(NAME_ContainsLoosePropertiesMetadata, TEXT("True"))
```

<a id="sym-1243897"></a>

## UE::TrySetContainsLoosePropertyMetadata::__anone42ab5890802

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1178 · function

```
UE::TrySetContainsLoosePropertyMetadata::__anone42ab5890802(FProperty* Property, const FFieldVariant& Inner)
```

Лямбда AST · строки 1178–1183

```
1177 Захват лямбды — []
1179 Если (Inner.HasMetaData(NAME_ContainsLoosePropertiesMetadata))
1181   Вызывает Property->SetMetaData(NAME_ContainsLoosePropertiesMetadata, TEXT("True"))
```

<a id="sym-1243898"></a>

## UE::MarkPropertyAsLoose

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1219 · function

```
void UE::MarkPropertyAsLoose(FProperty * Property,EPropertyFlags PropertyFlags=CPF_None)
```

AST · строки 1219–1271

```
1221 Вызывает Property->SetMetaData(NAME_IsLooseMetadata, TEXT("True"))
1222 Вызывает Property->SetPropertyFlags(CPF_Edit | CPF_EditConst | PropertyFlags)
1224 Если (const FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Property))
1227   Если (PropertyFlags & CPF_ExperimentalOverridableLogic)
1229     Обновляет PropertyFlags операцией &= с ~CPF_ExperimentalOverridableLogic
1230     Если (AsArrayProperty->Inner->IsA<FObjectProperty>())
1232       Обновляет PropertyFlags операцией |= с CPF_InstancedReference | CPF_PersistentInstance
1236   Вызывает MarkPropertyAsLoose(AsArrayProperty->Inner, PropertyFlags)
1238 Иначе
1238   Если (const FSetProperty* AsSetProperty = CastField<FSetProperty>(Property))
1240     Вызывает MarkPropertyAsLoose(AsSetProperty->ElementProp)
1242   Иначе
1242     Если (const FMapProperty* AsMapProperty = CastField<FMapProperty>(Property))
1245       Если (PropertyFlags & CPF_ExperimentalOverridableLogic)
1247         Обновляет PropertyFlags операцией &= с ~CPF_ExperimentalOverridableLogic
1248         Если (AsMapProperty->KeyProp->IsA<FObjectProperty>())
1250           Обновляет PropertyFlags операцией |= с CPF_InstancedReference | CPF_PersistentInstance
1254       Вызывает MarkPropertyAsLoose(AsMapProperty->KeyProp, PropertyFlags)
1255       Вызывает MarkPropertyAsLoose(AsMapProperty->ValueProp)
1257     Иначе
1257       Если (const FOptionalProperty* AsOptionalProperty = CastField<FOptionalProperty>(Property))
1259         Вызывает MarkPropertyAsLoose(AsOptionalProperty->GetValueProperty())
1261       Иначе
1261         Если (FObjectProperty* AsObjectProperty = CastField<FObjectProperty>(Property))
1264           Вызывает AsObjectProperty->SetPropertyFlags(CPF_TObjectPtr)
1267           Записывает в AsObjectProperty->PropertyClass значение UObject::StaticClass()
```

<a id="sym-1243899"></a>

## UE::IsPropertyLoose

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1273 · function

```
bool UE::IsPropertyLoose(TNotNull<const FProperty * > Property)
```

AST · строки 1273–1276

```
1275 Возвращает IsInstanceDataObjectSupportEnabled() && Property->GetBoolMetaData(NAME_IsLooseMetadata)
```

<a id="sym-1243900"></a>

## UE::IsSerializingUnknownData

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1278 · function

```
bool UE::IsSerializingUnknownData(const FArchive & Archive,const FProperty * InProperty)
```

AST · строки 1278–1296

```
1280 Если (!IsInstanceDataObjectSupportEnabled())
1282   Возвращает false
1285 Объявляет — bool bHasUnknownProperty = false;
1286 Если (const FArchiveSerializedPropertyChain * PropertyChain = Archive.GetSerializedPropertyChain())
1288   Записывает в bHasUnknownProperty значение PropertyChain->HasUnknownProperty()
1290 Если (!bHasUnknownProperty && InProperty)
1292   Записывает в bHasUnknownProperty значение InProperty->HasMetaData(NAME_IsLooseMetadata)
1295 Возвращает bHasUnknownProperty
```

<a id="sym-1243901"></a>

## UE::CreateInstanceDataObjectSuperHierarchy

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1300 · function

```
UStruct * UE::CreateInstanceDataObjectSuperHierarchy(const UClass * StructClass,UStruct * TemplateStruct,UObject * Outer,const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames,TSet<FPropertyPathName> & OutSuperPropertyPathsFromTree)
```

AST · строки 1300–1366

```
1302 Объявляет — UStruct* Super = nullptr;
1303 Если (StructClass->IsChildOf<UClass>())
1306   Объявляет — UClass* TemplateSuper = TemplateStruct ? Cast<UClass>(TemplateStruct->GetSuperStruct()) : nullptr;
1307   Если (bEnableFullIDOInherritance && TemplateSuper && TemplateSuper != UObject::StaticClass())
1309     Записывает в Super значение CreateInstanceDataObjectSuperHierarchy(StructClass, TemplateSuper, Outer, PropertyTree, EnumNames, OutSuperPropertyPathsFromTree)
1311   Иначе
1313     Записывает в Super значение UObject::StaticClass()
1317 Если (TemplateStruct)
1319   Объявляет — const FName SuperName(WriteToString<128>(TemplateStruct->GetName(), TEXTVIEW("_Super")));
1320   Объявляет — const UClass* SuperStructClass = StructClass->GetSuperClass();
1321   Объявляет — UStruct* Result = NewObject<UStruct>(Outer, SuperStructClass, MakeUniqueObjectName(nullptr, SuperStructClass, SuperName));
1322   Вызывает Result->SetSuperStruct(Super)
1323   Вызывает Result->SetMetaData(NAME_IsInstanceDataObjectStruct, TEXT("True"))
1324   Вызывает Result->SetMetaData(NAME_TemplateStructName, *TemplateStruct->GetName())
1327   Объявляет — TArray<FProperty*> SuperProperties;
1328   Объявляет — EFieldIterationFlags ExcludeSuperFlags = (EFieldIterationFlags)((uint8)EFieldIterationFlags::Default & ~(uint8)EFieldIterationFlags::IncludeSuper);
1329   Перебор — for (const FProperty* TemplateProperty : TFieldRange<FProperty>(TemplateStruct, ExcludeSuperFlags))
1331     Объявляет — FProperty* SuperProperty = CastFieldChecked<FProperty>(FField::Duplicate(TemplateProperty, Result));
1332     Вызывает SuperProperties.Add(SuperProperty)
1334     Вызывает FField::CopyMetaData(TemplateProperty, SuperProperty)
1336     Объявляет — FPropertyTypeName Type(TemplateProperty);
1339     Объявляет — const FPropertyPathNameTree* SubTree = nullptr;
1340     Если (PropertyTree)
1342       Объявляет — FPropertyPathName Path;
1343       Вызывает Path.Push({ TemplateProperty->GetFName(), Type })
1344       Если (FPropertyPathNameTree::FConstNode Node = PropertyTree->Find(Path))
1346         Записывает в SubTree значение Node.GetSubTree()
1347         Вызывает OutSuperPropertyPathsFromTree.Add(MoveTemp(Path))
1351     Вызывает ConvertToInstanceDataObjectProperty(SuperProperty, Type, Outer, SubTree, EnumNames)
1352     Вызывает TrySetContainsLoosePropertyMetadata(SuperProperty)
1356   Перебор — for (FProperty* Property : ReverseIterate(SuperProperties))
1358     Вызывает Result->AddCppProperty(Property)
1360   Вызывает Result->Bind()
1361   Вызывает Result->StaticLink(/*bRelinkExistingProperties*/true)
1362   Возвращает Result
1365 Возвращает Super
```

<a id="sym-1243902"></a>

## UE::CreateInstanceDataObjectStructRec

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1369 · function

```
UStruct * UE::CreateInstanceDataObjectStructRec(const UClass * StructClass,UStruct * TemplateStruct,UObject * Outer,const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames)
```

AST · строки 1369–1484

```
1374 Объявляет — TSet<FPropertyPathName> SuperPropertyPathsFromTree;
1375 Объявляет — UStruct* Super = CreateInstanceDataObjectSuperHierarchy(StructClass, TemplateStruct, Outer, PropertyTree, EnumNames, SuperPropertyPathsFromTree);
1377 Объявляет — const FName InstanceDataObjectName = (TemplateStruct) ? FName(WriteToString<128>(TemplateStruct->GetName(), TEXTVIEW("_InstanceDataObject"))) : FName(TEXTVIEW("InstanceDataObject"));
1378 Объявляет — UStruct* Result = NewObject<UStruct>(Outer, StructClass, MakeUniqueObjectName(Outer, StructClass, InstanceDataObjectName));
1379 Вызывает Result->SetSuperStruct(Super)
1380 Вызывает Result->SetMetaData(NAME_IsInstanceDataObjectStruct, TEXT("True"))
1381 Если (TemplateStruct)
1383   Вызывает Result->SetMetaData(NAME_TemplateStructName, *TemplateStruct->GetName())
1387 Если (Super && Super->GetBoolMetaData(NAME_ContainsLoosePropertiesMetadata))
1389   Вызывает Result->SetMetaData(NAME_ContainsLoosePropertiesMetadata, TEXT("True"))
1392 Объявляет — TSet<FString> ExcludedLoosePropertyTypes = GetExcludedUnknownPropertyTypes();
1395 Объявляет — TArray<FProperty*> LooseInstanceDataObjectProperties;
1396 Если (PropertyTree)
1398   Цикл — for (FPropertyPathNameTree::FConstIterator It = PropertyTree->CreateConstIterator(); It; ++It)
1400     Объявляет — FName Name = It.GetName();
1401     Если (Name == NAME_InitializedValues || Name == NAME_SerializedValues)
1405       Переходит к следующей итерации — continue;
1407     Объявляет — FPropertyTypeName Type = It.GetType();
1408     Объявляет — FPropertyPathName Path;
1409     Вызывает Path.Push({Name, Type})
1410     Если (!SuperPropertyPathsFromTree.Contains(Path))
1413       Объявляет — FField* Field = FField::TryConstruct(Type.GetName(), Result, Name);
1414       Если (FProperty* Property = CastField<FProperty>(Field); Property && Property->LoadTypeName(Type, It.GetNode().GetTag()))
1416         Если (ExcludedLoosePropertyTypes.Contains(Property->GetClass()->GetName()))
1419           Переходит к следующей итерации — continue;
1421         Объявляет — EPropertyFlags PropertyFlags = CPF_None;
1422         Если (const FPropertyTag* PropertyTag = It.GetNode().GetTag())
1424           Если (PropertyTag->bExperimentalOverridableLogic)
1426             Обновляет PropertyFlags операцией |= с CPF_ExperimentalOverridableLogic
1429         Вызывает ConvertToInstanceDataObjectProperty(Property, Type, Outer, It.GetNode().GetSubTree(), EnumNames)
1430         Вызывает MarkPropertyAsLoose(Property, PropertyFlags)
1431         Вызывает TrySetContainsLoosePropertyMetadata(Property)
1432         Вызывает LooseInstanceDataObjectProperties.Add(Property)
1433         Переходит к следующей итерации — continue;
1435       Операция — delete Field
1441 Объявляет — FByteProperty* InitializedValuesProperty = CastFieldChecked<FByteProperty>(FByteProperty::Construct(Result, NAME_InitializedValues));
1442 Объявляет — FByteProperty* SerializedValuesProperty = CastFieldChecked<FByteProperty>(FByteProperty::Construct(Result, NAME_SerializedValues));
1444 Вызывает InitializedValuesProperty->SetPropertyFlags(CPF_Transient | CPF_EditorOnly | CPF_SkipSerialization | CPF_NativeAccessSpecifierPrivate)
1445 Вызывает SerializedValuesProperty->SetPropertyFlags(CPF_Transient | CPF_EditorOnly | CPF_SkipSerialization | CPF_NativeAccessSpecifierPrivate)
1446 Вызывает Result->AddCppProperty(InitializedValuesProperty)
1447 Вызывает Result->AddCppProperty(SerializedValuesProperty)
1451 Если (UInstanceDataObjectClass* IdoClass = Cast<UInstanceDataObjectClass>(Result))
1453   Записывает в IdoClass->InitializedValuesProperty значение InitializedValuesProperty
1454   Записывает в IdoClass->SerializedValuesProperty значение SerializedValuesProperty
1456 Иначе
1456   Если (UInstanceDataObjectStruct* IdoStruct = Cast<UInstanceDataObjectStruct>(Result))
1458     Записывает в IdoStruct->InitializedValuesProperty значение InitializedValuesProperty
1459     Записывает в IdoStruct->SerializedValuesProperty значение SerializedValuesProperty
1463 Перебор — for (FProperty* Property : ReverseIterate(LooseInstanceDataObjectProperties))
1465   Вызывает Result->AddCppProperty(Property)
1469 Объявляет — int32 PropertyCount = -2;
1470 Цикл — for (TFieldIterator<FProperty> It(Result); It; ++It)
1472   Обновляет PropertyCount операцией += с It->ArrayDim
1474 Объявляет — const int32 PropertyCountBytes = FMath::Max(1, FMath::DivideAndRoundUp(PropertyCount, 8));
1475 Записывает в InitializedValuesProperty->ArrayDim значение PropertyCountBytes
1476 Записывает в SerializedValuesProperty->ArrayDim значение PropertyCountBytes
1478 Вызывает Result->Bind()
1479 Вызывает Result->StaticLink(/*bRelinkExistingProperties*/true)
1480 Вызывает checkf(PropertyCount <= Result->TotalFieldCount, TEXT("Type %s had %d properties after linking when at least %d are expected."), *Result->GetPathName(), Result->TotalFieldCount, PropertyCount)
1483 Возвращает Result
```

<a id="sym-1243903"></a>

## UE::FSerializingDefaultsScope::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1488 · prototype

```
UE::FSerializingDefaultsScope::UE_NONCOPYABLE(FSerializingDefaultsScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1243904"></a>

## UE::FSerializingDefaultsScope::FSerializingDefaultsScope

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1490 · function

```
UE::FSerializingDefaultsScope::FSerializingDefaultsScope(FArchive & Ar,const UObject * Object)
```

AST · строки 1490–1497

```
1492 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
1494   Записывает в Archive значение &Ar
1495   Вызывает Archive->StartSerializingDefaults()
```

<a id="sym-1243905"></a>

## UE::FSerializingDefaultsScope::~FSerializingDefaultsScope

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1499 · function

```
UE::FSerializingDefaultsScope::~FSerializingDefaultsScope()
```

AST · строки 1499–1505

```
1501 Если (Archive)
1503   Вызывает Archive->StopSerializingDefaults()
```

<a id="sym-1243906"></a>

## UE::SaveTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1510 · function

```
TArray<uint8> UE::SaveTaggedProperties(const UObject * Source)
```

AST · строки 1510–1530

```
1512 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1516 Объявляет — const bool bIsCDO = Source->HasAnyFlags(RF_ClassDefaultObject);
1517 Объявляет — TGuardValue<bool> ScopedTrackInitializedProperties(SerializeContext->bTrackInitializedProperties, !bIsCDO);
1518 Объявляет — TGuardValue<bool> ScopedTrackSerializedProperties(SerializeContext->bTrackSerializedProperties, false);
1519 Объявляет — TGuardValue<bool> ScopedTrackUnknownProperties(SerializeContext->bTrackUnknownProperties, false);
1520 Объявляет — TGuardValue<bool> ScopedTrackUnknownEnumNames(SerializeContext->bTrackUnknownEnumNames, false);
1521 Объявляет — TGuardValue<bool> ImpersonatePropertiesScope(SerializeContext->bImpersonateProperties, IsInstanceDataObject(Source));
1523 Объявляет — TArray<uint8> Data;
1524 Объявляет — FObjectWriter Writer(Data);
1525 Записывает в Writer.ArNoDelta значение true
1526 Объявляет — FSerializingDefaultsScope WriterDefaultsScope(Writer, Source);
1527 Вызывает Source->GetClass()->SerializeTaggedProperties(Writer, (uint8*)Source, Source->GetClass(), nullptr)
1529 Возвращает Data
```

<a id="sym-1243907"></a>

## UE::LoadTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1532 · function

```
void UE::LoadTaggedProperties(const TArray<uint8> & Source,UObject * Dest)
```

AST · строки 1532–1550

```
1534 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1538 Объявляет — const bool bIsCDO = Dest->HasAnyFlags(RF_ClassDefaultObject);
1539 Объявляет — TGuardValue<bool> ScopedTrackInitializedProperties(SerializeContext->bTrackInitializedProperties, !bIsCDO);
1540 Объявляет — TGuardValue<bool> ScopedTrackSerializedProperties(SerializeContext->bTrackSerializedProperties, false);
1541 Объявляет — TGuardValue<bool> ScopedTrackUnknownProperties(SerializeContext->bTrackUnknownProperties, false);
1542 Объявляет — TGuardValue<bool> ScopedTrackUnknownEnumNames(SerializeContext->bTrackUnknownEnumNames, false);
1543 Объявляет — TGuardValue<bool> ImpersonatePropertiesScope(SerializeContext->bImpersonateProperties, IsInstanceDataObject(Dest));
1545 Объявляет — FObjectReader Reader(Source);
1546 Записывает в Reader.ArMergeOverrides значение true
1547 Записывает в Reader.ArPreserveArrayElements значение true
1548 Объявляет — FSerializingDefaultsScope ReaderDefaultsScope(Reader, Dest);
1549 Вызывает Dest->GetClass()->SerializeTaggedProperties(Reader, (uint8*)Dest, Dest->GetClass(), nullptr)
```

<a id="sym-1243908"></a>

## UE::CopyTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1552 · function

```
void UE::CopyTaggedProperties(const UObject * Source,UObject * Dest)
```

AST · строки 1552–1555

```
1554 Вызывает LoadTaggedProperties(SaveTaggedProperties(Source), Dest)
```

<a id="sym-1243909"></a>

## UE::GetTemplateForInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1557 · function

```
UObject * UE::GetTemplateForInstanceDataObject(const UObject * Instance,const UObject * InstanceArchetype,const UClass * InstanceDataObjectClass)
```

AST · строки 1557–1587

```
1559 Если (IsInstanceDataObjectArchetypeChainEnabled() && Instance && InstanceArchetype && InstanceDataObjectClass)
1561   Если (InstanceArchetype == Instance->GetClass()->GetDefaultObject(false))
1564     Возвращает InstanceDataObjectClass->GetDefaultObject(false)
1566   Иначе
1569     Объявляет — UObject* ArchetypeIdo = UE::CreateInstanceDataObject(const_cast<UObject*>(InstanceArchetype));
1570     Если (ArchetypeIdo && ArchetypeIdo->GetClass() && ArchetypeIdo->IsA(InstanceDataObjectClass))
1572       Возвращает ArchetypeIdo
1574     Иначе
1574       Если (InstanceArchetype->GetArchetype())
1577         Объявляет — FStaticConstructObjectParameters TemplateParams(InstanceDataObjectClass);
1578         Обновляет TemplateParams.SetFlags операцией |= с EObjectFlags::RF_ArchetypeObject
1579         Записывает в TemplateParams.Outer значение GetTransientPackage()
1580         Объявляет — UObject* Result = StaticConstructObject_Internal(TemplateParams);
1581         Вызывает CopyTaggedProperties(InstanceArchetype, Result)
1582         Возвращает Result
1586 Возвращает nullptr
```

<a id="sym-1243910"></a>

## UE::SetClassFlags

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1589 · function

```
void UE::SetClassFlags(UClass * IDOClass,const UClass * OwnerClass)
```

AST · строки 1589–1598

```
1592 Вызывает IDOClass->AssembleReferenceTokenStream()
1593 Обновляет IDOClass->ClassFlags операцией |= с CLASS_NotPlaceable | CLASS_Hidden | CLASS_HideDropDown
1596 Обновляет IDOClass->ClassFlags операцией |= с OwnerClass->ClassFlags & ( CLASS_EditInlineNew | CLASS_CollapseCategories | CLASS_Const | CLASS_CompiledFromBlueprint | CLASS_HasInstancedReference)
```

<a id="sym-1243911"></a>

## UE::TrackDefaultInitializedPropertiesInCDO

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1600 · function

```
void UE::TrackDefaultInitializedPropertiesInCDO(UObject * CDO,UClass * Class,const UVerseClass * OwnerClass)
```

AST с фрагментами · строки 1600–1679

```
1602 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(TrackDefaultInitializedPropertiesInCDO) const
1604 Объявляет — UClass* OwnerSuperClass = OwnerClass->GetSuperClass();
1605 Если (OwnerSuperClass)
1607   Если (const UVerseClass* VerseSuperClass = Cast<UVerseClass>(OwnerSuperClass))
1609     Вызывает TrackDefaultInitializedPropertiesInCDO(CDO, Class, VerseSuperClass)
1615 Перебор — for (const TFieldPath<FProperty>& OwnerFieldPath : OwnerClass->PropertiesWrittenByInitCDO)
1617   Объявляет — FProperty* OwnerProperty = OwnerFieldPath.Get();
1619   Если (FProperty* Property = Class->FindPropertyByName(OwnerProperty->GetFName()))
1621     Если (Property->HasAnyPropertyFlags(CPF_RequiredParm))
1623       Вызывает UE::FInitializedPropertyValueState(CDO).Set(Property)
1627     Объявляет — TSet<TTuple<const FProperty*, void*>> VisitedPropParents;
1629     Объявляет — FPropertyVisitorPath Path;
1630     Объявляет — FPropertyVisitorData VisitorData(CDO, /*ParentStructData*/CDO);
1631     Объявляет — FPropertyVisitorContext VisitorContext(Path, VisitorData, FPropertyVisitorContext::EScope::All);
1632     Вызывает PropertyVisitorHelpers::VisitProperty(Class, Property, VisitorContext, [CDO, &VisitedPropParents](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { const FPropertyVisitorPath& PropertyPath = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = PropertyPath.Top().Property; void* Parent = Data.ParentStructData; TTuple<const FProperty*, void*> PropParent(Property, Parent); if (!Property || VisitedPropParents.Contains(PropParent)) { return EPropertyVisitorControlFlow::StepOver; } bool bIsInCDO = true; const UStruct* ParentType = PropertyPath.Top().ParentStructType; if (ParentType && ParentType->IsChildOf<UObject>()) { const UObject* ParentObject = (const UObject*)Parent; if (ParentObject && (ParentObject != CDO)) { bIsInCDO = ParentObject->IsInOuter(CDO); } } // It is possible for the property and parent types to differ during re-instancing // when a new CDO is created. Skip tracking in this case. if (bIsInCDO && ParentType && Property->HasAnyPropertyFlags(CPF_RequiredParm) && ParentType->IsChildOf(Property->GetOwnerStruct())) { UE::FInitializedPropertyValueState(ParentType, Parent).Set(Property); } VisitedPropParents.Add(PropParent); if (bIsInCDO) { return EPropertyVisitorControlFlow::StepInto; } else { return EPropertyVisitorControlFlow::StepOver; } })
```

<a id="sym-1243912"></a>

## UE::TrackDefaultInitializedPropertiesInCDO::__anone42ab5890902

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1633 · function

```
EPropertyVisitorControlFlow UE::TrackDefaultInitializedPropertiesInCDO::__anone42ab5890902(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 1633–1676

```
1632 Захват лямбды — [CDO, &VisitedPropParents]
1634 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
1635 Объявляет — const FPropertyVisitorData& Data = Context.Data;
1636 Объявляет — const FProperty* Property = PropertyPath.Top().Property;
1637 Объявляет — void* Parent = Data.ParentStructData;
1638 Объявляет — TTuple<const FProperty*, void*> PropParent(Property, Parent);
1640 Если (!Property || VisitedPropParents.Contains(PropParent))
1642   Возвращает EPropertyVisitorControlFlow::StepOver
1645 Объявляет — bool bIsInCDO = true;
1647 Объявляет — const UStruct* ParentType = PropertyPath.Top().ParentStructType;
1649 Если (ParentType && ParentType->IsChildOf<UObject>())
1651   Объявляет — const UObject* ParentObject = (const UObject*)Parent;
1653   Если (ParentObject && (ParentObject != CDO))
1655     Записывает в bIsInCDO значение ParentObject->IsInOuter(CDO)
1661 Если (bIsInCDO && ParentType && Property->HasAnyPropertyFlags(CPF_RequiredParm) && ParentType->IsChildOf(Property->GetOwnerStruct()))
1663   Вызывает UE::FInitializedPropertyValueState(ParentType, Parent).Set(Property)
1666 Вызывает VisitedPropParents.Add(PropParent)
1668 Если (bIsInCDO)
1670   Возвращает EPropertyVisitorControlFlow::StepInto
1672 Иначе
1674   Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1243913"></a>

## UE::CreateInstanceDataObjectClass

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1681 · function

```
UClass * UE::CreateInstanceDataObjectClass(const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames,UClass * OwnerClass,UObject * Outer)
```

AST · строки 1681–1759

```
1683 Записывает в PropertyTree значение bEnableIDOUnknownProperties ? PropertyTree : nullptr
1685 Объявляет — FBlake3Hash Key;
1687 Объявляет — FBlake3 KeyBuilder;
1688 Вызывает KeyBuilder.Update(MakeMemoryView(OwnerClass->GetSchemaHash(/*bSkipEditorOnly*/ false).GetBytes()))
1692 Объявляет — const UObject* DefaultObject = OwnerClass->GetDefaultObject();
1693 Объявляет — const int32 DefaultIndex = GUObjectArray.ObjectToIndex(DefaultObject);
1694 Объявляет — const int32 DefaultSerial = GUObjectArray.AllocateSerialNumber(DefaultIndex);
1695 Вызывает KeyBuilder.Update(&DefaultIndex, sizeof(DefaultIndex))
1696 Вызывает KeyBuilder.Update(&DefaultSerial, sizeof(DefaultSerial))
1698 Если (PropertyTree)
1700   Вызывает AppendHash(KeyBuilder, *PropertyTree)
1702 Если (EnumNames)
1704   Вызывает AppendHash(KeyBuilder, *EnumNames)
1706 Записывает в Key значение KeyBuilder.Finalize()
1709 Объявляет — TSharedPtr<TCacheItem<UInstanceDataObjectClass>> Item;
1711 Объявляет — TSharedLock Lock(IDOClassCacheMutex);
1712 Записывает в Item значение IDOClassCache.FindRef(Key)
1715 Если (UClass* Class = Item ? Item->Extract() : nullptr)
1717   Возвращает Class
1721 Объявляет — TUniqueLock Lock(IDOClassCacheMutex);
1723 Вызывает CleanUpInstanceDataObjectTypeCache(IDOClassCache)
1725 Записывает в Item значение IDOClassCache.FindRef(Key)
1726 Если (UClass* Class = Item ? Item->Extract() : nullptr)
1728   Возвращает Class
1731 Записывает в Item значение IDOClassCache.Add(Key, MakeShared<TCacheItem<UInstanceDataObjectClass>>())
1734 Объявляет — UInstanceDataObjectClass* NewClass = CreateInstanceDataObjectStructRec<UInstanceDataObjectClass>(OwnerClass, Outer, PropertyTree, EnumNames);
1735 Если (const FString& DisplayName = OwnerClass->GetMetaData(NAME_DisplayName); !DisplayName.IsEmpty())
1737   Вызывает NewClass->SetMetaData(NAME_DisplayName, *DisplayName)
1740 Вызывает SetClassFlags(NewClass, OwnerClass)
1742 Вызывает CopyTaggedProperties(OwnerClass->GetDefaultObject(), NewClass->GetDefaultObject())
1750 Если (const UVerseClass* OwnerVerseClass = Cast<UVerseClass>(OwnerClass))
1752   Вызывает TrackDefaultInitializedPropertiesInCDO(NewClass->GetDefaultObject(), NewClass, OwnerVerseClass)
1755 Записывает в Item->WeakPtr значение NewClass
1756 Вызывает Item->ReadyEvent.Notify()
1758 Возвращает NewClass
```

<a id="sym-1243914"></a>

## UE::CreateInstanceDataObjectStruct

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1761 · function

```
UScriptStruct * UE::CreateInstanceDataObjectStruct(const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames,UScriptStruct * OwnerStruct,UObject * Outer,const FGuid & Guid,const TCHAR * OriginalName)
```

AST · строки 1761–1816

```
1763 Объявляет — FBlake3Hash Key;
1765 Объявляет — FBlake3 KeyBuilder;
1766 Вызывает KeyBuilder.Update(MakeMemoryView(OwnerStruct->GetSchemaHash(/*bSkipEditorOnly*/ false).GetBytes()))
1767 Вызывает KeyBuilder.Update(&Guid, sizeof(Guid))
1768 Вызывает KeyBuilder.Update(MakeMemoryView(WriteToUtf8String<256>(OriginalName)))
1769 Если (PropertyTree)
1771   Вызывает AppendHash(KeyBuilder, *PropertyTree)
1773 Если (EnumNames)
1775   Вызывает AppendHash(KeyBuilder, *EnumNames)
1777 Записывает в Key значение KeyBuilder.Finalize()
1780 Объявляет — static TMap<FBlake3Hash, TSharedPtr<TCacheItem<UInstanceDataObjectStruct>>> StructCache;
1781 Объявляет — static FSharedMutex StructCacheMutex;
1782 Объявляет — TSharedPtr<TCacheItem<UInstanceDataObjectStruct>> Item;
1784 Объявляет — TSharedLock Lock(StructCacheMutex);
1785 Записывает в Item значение StructCache.FindRef(Key)
1788 Если (UScriptStruct* Struct = Item ? Item->Extract() : nullptr)
1790   Возвращает Struct
1794 Объявляет — TUniqueLock Lock(StructCacheMutex);
1796 Вызывает CleanUpInstanceDataObjectTypeCache(StructCache)
1798 Записывает в Item значение StructCache.FindRef(Key)
1799 Если (UScriptStruct* Struct = Item ? Item->Extract() : nullptr)
1801   Возвращает Struct
1804 Записывает в Item значение StructCache.Add(Key, MakeShared<TCacheItem<UInstanceDataObjectStruct>>())
1807 Объявляет — UInstanceDataObjectStruct* NewStruct = CreateInstanceDataObjectStructRec<UInstanceDataObjectStruct>(OwnerStruct, Outer, PropertyTree, EnumNames);
1808 Записывает в NewStruct->Guid значение Guid
1809 Вызывает NewStruct->SetMetaData(NAME_OriginalType, OriginalName)
1810 Вызывает NewStruct->SetMetaData(NAME_PresentAsTypeMetadata, OriginalName)
1812 Записывает в Item->WeakPtr значение NewStruct
1813 Вызывает Item->ReadyEvent.Notify()
1815 Возвращает NewStruct
```

<a id="sym-1243915"></a>

## UE::FindSerializedValuesProperty

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1818 · function

```
const FByteProperty * UE::FindSerializedValuesProperty(const UStruct * Struct)
```

AST · строки 1818–1829

```
1820 Если (const UInstanceDataObjectClass* IdoClass = Cast<UInstanceDataObjectClass>(Struct))
1822   Возвращает IdoClass->SerializedValuesProperty
1824 Если (const UInstanceDataObjectStruct* IdoStruct = Cast<UInstanceDataObjectStruct>(Struct))
1826   Возвращает IdoStruct->SerializedValuesProperty
1828 Возвращает CastField<FByteProperty>(Struct->FindPropertyByName(NAME_SerializedValues))
```

<a id="sym-1243916"></a>

## UE::IsInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1831 · function

```
bool UE::IsInstanceDataObject(const UObject * Object)
```

AST · строки 1831–1834

```
1833 Возвращает Object && Object->GetClass()->UObject::IsA(UInstanceDataObjectClass::StaticClass())
```

<a id="sym-1243917"></a>

## UE::CreateInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1836 · function

```
UObject * UE::CreateInstanceDataObject(UObject * Owner)
```

AST · строки 1836–1853

```
1839 Если (UObject* Found = FPropertyBagRepository::Get().FindInstanceDataObject(Owner))
1841   Возвращает Found
1844 Объявляет — TArray<uint8> OwnerData;
1846 Объявляет — FObjectWriter Writer(OwnerData);
1847 Вызывает Owner->SerializeScriptProperties(Writer)
1849 Объявляет — FObjectReader Reader(OwnerData);
1850 Записывает в Reader.ArMergeOverrides значение true
1851 Записывает в Reader.ArPreserveArrayElements значение true
1852 Возвращает CreateInstanceDataObject(Owner, Reader, 0, Reader.TotalSize())
```

<a id="sym-1243918"></a>

## UE::CreateInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1855 · function

```
UObject * UE::CreateInstanceDataObject(UObject * Owner,FArchive & Ar,int64 StartOffset,int64 EndOffset)
```

AST · строки 1855–1859

```
1857 Записывает в bEverCreatedIDO значение true
1858 Возвращает FPropertyBagRepository::Get().CreateInstanceDataObject(Owner, Ar, StartOffset, EndOffset)
```

<a id="sym-1243919"></a>

## UE::ResolveInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataObjectUtils.cpp, строка 1861 · function

```
UObject * UE::ResolveInstanceDataObject(UObject * Object)
```

AST · строки 1861–1865

```
1863 Объявляет — UObject* InstanceDataObject = FPropertyBagRepository::Get().FindInstanceDataObject(Object);
1864 Возвращает InstanceDataObject ? InstanceDataObject : Object
```

<a id="sym-1243920"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInstanceDataTransforms,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1243921"></a>

## UE::Private::InstanceDataTransformDirectory

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 50 · function

```
FString UE::Private::InstanceDataTransformDirectory(const FTopLevelAssetPath & ClassOrStructPath)
```

AST · строки 50–66

```
52 Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(ClassOrStructPath.GetPackageName());
53 Если (PackagePath.IsMountedPath())
55   Вызывает PackagePath.SetHeaderExtension(EPackageExtension::Asset)
56   Объявляет — FString Directory = FPaths::GetPath(PackagePath.GetLocalFullPath());
57   Если (int32 Found = Directory.Find(TEXT("Content")); Found != INDEX_NONE)
59     Вызывает Directory.LeftInline(Found)
61   Обновляет Directory операцией /= с TEXT("Config")
63   Возвращает Directory / TEXT("InstanceDataTransforms.json")
65 Возвращает {}
```

<a id="sym-1243922"></a>

## UE::Private::FRegesterInstanceDataTransformHelper::FRegesterInstanceDataTransformHelper

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 70 · function

```
UE::Private::FRegesterInstanceDataTransformHelper::FRegesterInstanceDataTransformHelper(FStringView Name,FInstanceDataTransforms::FTransformFunction Function)
```

AST · строки 70–73

```
72 Вызывает FInstanceDataTransforms::Get().RegisterOperation(Name, Function)
```

<a id="sym-1243923"></a>

## UE::Private::WriteToBuffer

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 76 · function

```
TArray<uint8> UE::Private::WriteToBuffer(UObject * Owner,const FPropertyPathNameResolver & Src)
```

AST · строки 76–111

```
78 Объявляет — const FProperty* SourceProperty = Src.Value.Property;
79 Объявляет — const void* SourceContainer = Src.Value.Container;
80 Объявляет — int32 SourceIndex = Src.Value.ArrayIndex;
81 Объявляет — const void* SourceData = SourceProperty->ContainerPtrToValuePtr<void>(SourceContainer, SourceIndex == INDEX_NONE ? 0 : SourceIndex);
83 Объявляет — TArray<uint8> Buffer;
85 Объявляет — FObjectWriter ObjectWriter(Buffer);
86 Объявляет — FStructuredArchiveFromArchive StructuredWriter(ObjectWriter);
89 Объявляет — FScopedObjectSerializeContext SerializeContext(Owner, ObjectWriter, Src.Path);
92 Если (FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(Src.Object))
94   Вызывает FOverridableSerializationLogic::Enable(OverriddenProperties)
95   Цикл — for (const FEditPropertyChain::TDoubleLinkedListNode* Itr = Src.EventChain.GetHead(); Itr != Src.EventChain.GetTail(); Itr = Itr->GetNextNode())
97     Вызывает ObjectWriter.PushSerializedProperty(Itr->GetValue(), Itr->GetValue()->IsEditorOnlyProperty())
102 Объявляет — FPropertyTag WriteTag(const_cast<FProperty*>(SourceProperty), SourceIndex, (uint8*)SourceData);
103 Операция — StructuredWriter.GetSlot() << WriteTag
104 Вызывает WriteTag.SerializeTaggedProperty(StructuredWriter.GetSlot(), const_cast<FProperty*>(SourceProperty), (uint8*)SourceData, (uint8*)SourceData)
105 Если (FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(Src.Object))
107   Вызывает FOverridableSerializationLogic::Disable()
110 Возвращает Buffer
```

<a id="sym-1243924"></a>

## UE::Private::ReadFromBuffer

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 113 · function

```
bool UE::Private::ReadFromBuffer(UObject * Owner,const FPropertyPathNameResolver & Dst,TArray<uint8> Buffer,bool bAllowNoConvert)
```

AST · строки 113–169

```
115 Объявляет — bool bResult = false;
117 Объявляет — FProperty* DestinationProperty = const_cast<FProperty*>(Dst.Value.Property);
118 Объявляет — void* DestinationContainer = Dst.Value.Container;
119 Объявляет — int32 DestinationIndex = Dst.Value.ArrayIndex;
120 Объявляет — void* DestinationData = DestinationProperty->ContainerPtrToValuePtr<void>(DestinationContainer, DestinationIndex == INDEX_NONE ? 0 : DestinationIndex);
122 Объявляет — FObjectReader ObjectReader(Buffer);
123 Объявляет — FStructuredArchiveFromArchive StructuredReader(ObjectReader);
126 Объявляет — FScopedObjectSerializeContext ScopedSerializeContext(Owner, ObjectReader, Dst.Path);
129 Если (FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(Dst.Object))
131   Вызывает FOverridableSerializationLogic::Enable(OverriddenProperties)
132   Цикл — for (const FEditPropertyChain::TDoubleLinkedListNode* Itr = Dst.EventChain.GetHead(); Itr != Dst.EventChain.GetTail(); Itr = Itr->GetNextNode())
134     Вызывает ObjectReader.PushSerializedProperty(Itr->GetValue(), Itr->GetValue()->IsEditorOnlyProperty())
138 Объявляет — FPropertyTag ReadTag;
139 Операция — StructuredReader.GetSlot() << ReadTag
140 Вызывает ReadTag.SetProperty(DestinationProperty)
141 Записывает в ReadTag.ArrayIndex значение DestinationIndex
142 Записывает в ReadTag.Name значение DestinationProperty->GetFName()
144 Выбор ветви — switch (DestinationProperty->ConvertFromType(ReadTag, StructuredReader.GetSlot(), (uint8*)DestinationContainer, Dst.Value.Struct, (uint8*)DestinationContainer))
146   Ветка EConvertFromTypeResult::UseSerializeItem
147     Если (bAllowNoConvert)
149       Вызывает ReadTag.SerializeTaggedProperty(StructuredReader.GetSlot(), DestinationProperty, (uint8*)DestinationData, (uint8*)DestinationData)
150       Записывает в bResult значение true
152     Выходит из ближайшего цикла или switch — break;
153   Ветка EConvertFromTypeResult::Serialized
154     Записывает в bResult значение true
155     Выходит из ближайшего цикла или switch — break;
156   Ветка EConvertFromTypeResult::CannotConvert
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EConvertFromTypeResult::Converted
159     Записывает в bResult значение true
160     Выходит из ближайшего цикла или switch — break;
163 Если (FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(Dst.Object))
165   Вызывает FOverridableSerializationLogic::Disable()
168 Возвращает bResult
```

<a id="sym-1243925"></a>

## UE::Private::TryCopyOrConvert

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 173 · function

```
bool UE::Private::TryCopyOrConvert(const FPropertyPathNameResolver & Src,const FPropertyPathNameResolver & Dst)
```

AST · строки 173–248

```
175 Объявляет — const FProperty* SourceProperty = Src.Value.Property;
176 Объявляет — const void* SourceContainer = Src.Value.Container;
177 Объявляет — int32 SourceIndex = Src.Value.ArrayIndex;
178 Объявляет — FProperty* DestinationProperty = const_cast<FProperty*>(Dst.Value.Property);
179 Объявляет — void* DestinationContainer = Dst.Value.Container;
180 Объявляет — int32 DestinationIndex = Dst.Value.ArrayIndex;
182 Объявляет — const void* SourceData = SourceProperty->ContainerPtrToValuePtr<void>(SourceContainer, SourceIndex == INDEX_NONE ? 0 : SourceIndex);
183 Объявляет — void* DestinationData = DestinationProperty->ContainerPtrToValuePtr<void>(DestinationContainer, DestinationIndex == INDEX_NONE ? 0 : DestinationIndex);
185 Объявляет — UObject* Owner = Dst.Object;
186 Если (const UObject* Instance = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(Dst.Object))
188   Записывает в Owner значение const_cast<UObject*>(Instance)
192 Объявляет — TArray<uint8> Buffer = WriteToBuffer(Owner, Src);
193 Объявляет — bool bResult = ReadFromBuffer(Owner, Dst, Buffer, SourceProperty->GetID() == DestinationProperty->GetID());
195 Если (!bResult)
197   Объявляет — bool bTryTextSerialize = false;
199   Объявляет — const auto IsStringType = [](const FProperty* Property) { static FName VerseStringName = "VerseStringProperty"; return Property->IsA<FStrProperty>() || Property->IsA<FTextProperty>() || Property->IsA<FNameProperty>() || Property->GetID() == VerseStringName; };
205   Если (IsStringType(SourceProperty) || IsStringType(DestinationProperty))
208     Записывает в bTryTextSerialize значение true
210   Иначе
210     Если (const FStructProperty* SourceAsStructProperty = CastField<FStructProperty>(SourceProperty))
212       Если (FStructProperty* DestinationAsStructProperty = CastField<FStructProperty>(DestinationProperty))
214         Если (!SourceAsStructProperty->Struct->UseNativeSerialization() && !DestinationAsStructProperty->Struct->UseNativeSerialization())
217           Записывает в bTryTextSerialize значение true
223   Если (bTryTextSerialize)
225     Объявляет — FString StrBuffer;
226     Вызывает SourceProperty->ExportText_Direct(StrBuffer, SourceData, nullptr, nullptr, PPF_None)
227     Объявляет — FStringOutputDevice ErrorOutput;
228     Вызывает DestinationProperty->ImportText_Direct(*StrBuffer, DestinationData, nullptr, PPF_None, &ErrorOutput)
229     Записывает в bResult значение ErrorOutput.IsEmpty()
233 Если (bResult)
235   Вызывает UE::FInitializedPropertyValueState(Dst.Value.Struct, DestinationContainer).Set(DestinationProperty, DestinationIndex)
236   Перебор — for (const FPropertyValueInContainer& Value : Dst.ContainerValues)
238     Если (Value.IsDynamicContainerElement())
241       Переходит к следующей итерации — continue;
243     Вызывает UE::FInitializedPropertyValueState(Value.Struct, Value.Container).Set(Value.Property, Value.ArrayIndex)
247 Возвращает bResult
```

<a id="sym-1243926"></a>

## UE::Private::TryCopyOrConvert::__anon74d629700102

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 200 · function

```
UE::Private::TryCopyOrConvert::__anon74d629700102(const FProperty* Property)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — []
201 Объявляет — static FName VerseStringName = "VerseStringProperty";
202 Возвращает Property->IsA<FStrProperty>() || Property->IsA<FTextProperty>() || Property->IsA<FNameProperty>() || Property->GetID() == VerseStringName
```

<a id="sym-1243927"></a>

## UE::Private::InferMisingTypeInfo

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 250 · function

```
bool UE::Private::InferMisingTypeInfo(FPropertyTypeName & Type,UStruct * & CurrentStruct)
```

AST · строки 250–277

```
253 Если (Type.GetName() == NAME_StructProperty && Type.GetParameterCount() == 1)
255   Объявляет — const UE::FPropertyTypeName& StructType = Type.GetParameter(0);
256   Если (StructType.GetParameterCount() == 1)
258     Объявляет — FName StructName = StructType.GetName();
259     Объявляет — FName PackageName = StructType.GetParameter(0).GetName();
260     Объявляет — FTopLevelAssetPath StructAssetPath(PackageName, StructName);
261     Если (UScriptStruct* Struct = Cast<UScriptStruct>(StaticFindObject(UStruct::StaticClass(), StructAssetPath)))
264       Объявляет — FPropertyTypeNameBuilder Builder;
265       Вызывает Builder.AddName(NAME_StructProperty)
266       Вызывает Builder.BeginParameters()
267       Вызывает Builder.AddPath(Struct)
268       Вызывает Builder.AddGuid(Struct->GetCustomGuid())
269       Вызывает Builder.EndParameters()
270       Записывает в Type значение Builder.Build()
271       Записывает в CurrentStruct значение Struct
272       Возвращает true
276 Возвращает false
```

<a id="sym-1243928"></a>

## UE::Private::InferMissingPathInfo

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 279 · function

```
void UE::Private::InferMissingPathInfo(FPropertyPathName & Path,UStruct * CurrentStruct)
```

AST · строки 279–302

```
281 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Path.GetSegmentCount(); ++SegmentIndex)
283   Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(SegmentIndex);
284   Объявляет — bool bUpdateSegment = false;
285   Если (FPackageName::IsVersePackage(CurrentStruct->GetPackage()->GetName()))
287     Объявляет — FString PropertyName = Segment.Name.ToString();
288     Если (!PropertyName.StartsWith(TEXT("__verse_0x")))
290       Записывает в PropertyName значение ::Verse::Names::Private::MangleCasedName(PropertyName, PropertyName)
291       Записывает в Segment.Name значение FName(PropertyName)
292       Записывает в bUpdateSegment значение true
295   Обновляет bUpdateSegment операцией |= с InferMisingTypeInfo(Segment.Type, CurrentStruct)
297   Если (bUpdateSegment)
299     Вызывает Path.SetSegment(SegmentIndex, Segment)
```

<a id="sym-1243929"></a>

## UE::Private::FlattenPropertyTree

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 304 · function

```
void UE::Private::FlattenPropertyTree(const FPropertyPathNameTree & UnknownPropertyTree,TArray<FPropertyPathName> & OutPaths,FPropertyPathName & Path)
```

AST · строки 304–316

```
306 Цикл — for (FPropertyPathNameTree::FConstIterator Itr = UnknownPropertyTree.CreateConstIterator(); Itr; ++Itr)
308   Вызывает Path.Push(FPropertyPathNameSegment{ Itr.GetName(), Itr.GetType() })
309   Вызывает OutPaths.Push(Path)
310   Если (const FPropertyPathNameTree* SubTree = Itr.GetNode().GetSubTree())
312     Вызывает FlattenPropertyTree(*SubTree, OutPaths, Path)
314   Вызывает Path.Pop()
```

<a id="sym-1243930"></a>

## UE::Private::GetTreePathsForStruct

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 318 · function

```
void UE::Private::GetTreePathsForStruct(const FPropertyPathNameTree & UnknownPropertyTree,TArray<FPropertyPathName> & OutPaths,FPropertyTypeName StructType,FPropertyPathName & CurPath)
```

AST · строки 318–357

```
320 Цикл — for (FPropertyPathNameTree::FConstIterator Itr = UnknownPropertyTree.CreateConstIterator(); Itr; ++Itr)
322   Вызывает CurPath.Push(FPropertyPathNameSegment{ Itr.GetName(), Itr.GetType() })
324   Объявляет — FPropertyTypeName Type = Itr.GetType();
325   Если (Type.GetName() == NAME_StructProperty && Type.GetParameter(0) == StructType)
327     Вызывает OutPaths.Push(CurPath)
329   Иначе
329     Если (Type.GetName() == NAME_ArrayProperty || Type.GetName() == NAME_SetProperty)
331       Объявляет — FPropertyTypeName InnerType = Type.GetParameter(0);
332       Если (InnerType.GetName() == NAME_StructProperty && InnerType.GetParameter(0) == StructType)
334         Вызывает OutPaths.Push(CurPath)
337     Иначе
337       Если (Type.GetName() == NAME_MapProperty)
339         Объявляет — FPropertyTypeName KeyType = Type.GetParameter(0);
340         Если (KeyType.GetName() == NAME_StructProperty && KeyType.GetParameter(0) == StructType)
342           Вызывает OutPaths.Push(CurPath)
344         Объявляет — FPropertyTypeName ValType = Type.GetParameter(1);
345         Если (ValType.GetName() == NAME_StructProperty && ValType.GetParameter(0) == StructType)
347           Вызывает OutPaths.Push(CurPath)
351   Если (const FPropertyPathNameTree* SubTree = Itr.GetNode().GetSubTree())
353     Вызывает GetTreePathsForStruct(*SubTree, OutPaths, StructType, CurPath)
355   Вызывает CurPath.Pop()
```

<a id="sym-1243931"></a>

## UE::Private::GetTreePathsForStruct

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 359 · function

```
void UE::Private::GetTreePathsForStruct(const FPropertyPathNameTree & UnknownPropertyTree,TArray<FPropertyPathName> & OutPaths,UScriptStruct * Struct)
```

AST · строки 359–365

```
361 Объявляет — FPropertyPathName BasePath;
362 Объявляет — FPropertyTypeNameBuilder Builder;
363 Вызывает Builder.AddPath(Struct)
364 Вызывает GetTreePathsForStruct(UnknownPropertyTree, OutPaths, Builder.Build(), BasePath)
```

<a id="sym-1243932"></a>

## UE::Private::SubPathIsLeaf

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 367 · function

```
bool UE::Private::SubPathIsLeaf(const TSharedPtr<FPropertyPathNameTree> & UnknownPropertyTree,FPropertyPathName PathName)
```

AST · строки 367–379

```
369 Вызывает PathName.Pop()
370 Цикл с условием — while (PathName.GetSegmentCount() > 0)
372   Если (UE::FPropertyPathNameTree::FNode Found = UnknownPropertyTree->Find(PathName))
374     Возвращает !Found.GetSubTree()
376   Вызывает PathName.Pop()
378 Возвращает false
```

<a id="sym-1243933"></a>

## UE::Private::AnticipateUnknownPropertiesForTypeConversion

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 387 · function

```
void UE::Private::AnticipateUnknownPropertiesForTypeConversion(const TSharedPtr<FPropertyPathNameTree> & UnknownPropertyTree,const FPropertyPathNameResolver & SrcValue,FPropertyPathName DstPath)
```

AST · строки 387–436

```
389 Объявляет — const FPropertyTypeName& SrcType = SrcValue.Path.GetSegment(SrcValue.Path.GetSegmentCount() - 1).Type;
390 Объявляет — const FPropertyTypeName& DstType = DstPath.GetSegment(DstPath.GetSegmentCount() - 1).Type;
393 Если (SrcType.GetName() != NAME_StructProperty || DstType.GetName() != NAME_StructProperty)
395   Завершает вызов без значения
399 Объявляет — FProperty* SrcProperty = const_cast<FProperty*>(SrcValue.Value.Property);
400 Объявляет — const void* SourceData = SrcProperty->ContainerPtrToValuePtr<void>(SrcValue.Value.Container, SrcValue.Value.ArrayIndex == INDEX_NONE ? 0 : SrcValue.Value.ArrayIndex);
402 Объявляет — UObject* Owner = SrcValue.Object;
403 Если (const UObject* Instance = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(SrcValue.Object))
405   Записывает в Owner значение const_cast<UObject*>(Instance)
409 Объявляет — TArray<uint8> Buffer = WriteToBuffer(Owner, SrcValue);
413 Объявляет — FObjectReader ObjectReader(Buffer);
414 Объявляет — FStructuredArchiveFromArchive StructuredReader(ObjectReader);
415 Объявляет — FScopedObjectSerializeContext ScopedSerializeContext(Owner, ObjectReader, DstPath);
417 Объявляет — FPropertyTag ReadTag;
418 Операция — StructuredReader.GetSlot() << ReadTag
419 Записывает в ReadTag.ArrayIndex значение DstPath.GetSegment(DstPath.GetSegmentCount() - 1).Index
420 Записывает в ReadTag.Name значение DstType.GetName()
422 Объявляет — TUniquePtr<FField> DstField(FField::TryConstruct(DstType.GetName(), nullptr, ReadTag.Name));
423 Объявляет — FProperty* DstProperty = CastField<FProperty>(DstField.Get());
424 Если (!(DstProperty && DstProperty->LoadTypeName(DstType, &ReadTag)))
426   Завершает вызов без значения
428 Вызывает DstProperty->Link(ObjectReader)
429 Вызывает ReadTag.SetProperty(DstProperty)
430 Объявляет — void* DestinationData = DstProperty->AllocateAndInitializeValue();
433 Вызывает ReadTag.SerializeTaggedProperty(StructuredReader.GetSlot(), DstProperty, (uint8*)DestinationData, nullptr)
434 Вызывает DstProperty->DestroyAndFreeValue(DestinationData)
```

<a id="sym-1243934"></a>

## UE::Private::PruneUnknownPropertyTree

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 442 · function

```
void UE::Private::PruneUnknownPropertyTree(FPropertyPathNameTree * UnknownPropertyTree,const UStruct * Struct,const FOverriddenPropertyNode * Overrides)
```

AST · строки 442–492

```
444 Объявляет — TArray<FPropertyPathName> PathsToRemove;
445 Объявляет — auto PushPathToRemove = [&PathsToRemove](const FPropertyPathNameSegment& Segment) { FPropertyPathName SubPath; SubPath.Push(Segment); PathsToRemove.Add(SubPath); };
451 Цикл — for (UE::FPropertyPathNameTree::FConstIterator Itr = UnknownPropertyTree->CreateConstIterator(); Itr; ++Itr)
453   Объявляет — const FProperty* Property = UE::FindPropertyByNameAndTypeName(Struct, Itr.GetName(), Itr.GetType());
454   Если (!Property)
456     Вызывает PushPathToRemove({ Itr.GetName(), Itr.GetType() })
457     Переходит к следующей итерации — continue;
461   Объявляет — FPropertyPathNameTree* SubTree = const_cast<FPropertyPathNameTree*>(Itr.GetNode().GetSubTree());
462   Объявляет — const FStructProperty* AsStructProperty = CastField<FStructProperty>(Property);
463   Объявляет — const FOverriddenPropertyNode* FoundOverride = Overrides->GetSubPropertyNodes().FindByKey(FOverriddenPropertyNodeID(Property));
464   Если (!FoundOverride)
466     Вызывает PushPathToRemove({ Itr.GetName(), Itr.GetType() })
467     Переходит к следующей итерации — continue;
471   Если (SubTree && !SubTree->IsEmpty() && AsStructProperty)
473     Вызывает PruneUnknownPropertyTree(SubTree, AsStructProperty->Struct, FoundOverride)
479   Если (!SubTree || SubTree->IsEmpty())
481     Если (!Property->GetBoolMetaData(NAME_IsLooseMetadata))
483       Вызывает PushPathToRemove({ Itr.GetName(), Itr.GetType() })
485     Переходит к следующей итерации — continue;
488 Перебор — for (FPropertyPathName& Path : PathsToRemove)
490   Вызывает UnknownPropertyTree->Remove(Path)
```

<a id="sym-1243935"></a>

## UE::Private::PruneUnknownPropertyTree::__anon74d629700202

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 445 · function

```
UE::Private::PruneUnknownPropertyTree::__anon74d629700202(const FPropertyPathNameSegment& Segment)
```

Лямбда AST · строки 445–449

```
445 Захват лямбды — [&PathsToRemove]
446 Объявляет — FPropertyPathName SubPath;
447 Вызывает SubPath.Push(Segment)
448 Вызывает PathsToRemove.Add(SubPath)
```

<a id="sym-1243936"></a>

## UE::Private::IDT::RemoveProperty

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 505 · function

```
ETransformResult UE::Private::IDT::RemoveProperty(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner,const FPropertyPathName & BasePath,const FTransformParams & Params)
```

AST · строки 505–551

```
507 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Owner).FindOrCreate();
508 Объявляет — FUnknownEnumNames UnknownEnumNames = FUnknownEnumNames(Owner);
510 Объявляет — FPropertyPathName SrcPath;
511 Если (!ensureAlwaysMsgf(Params && FPropertyPathName::FromJsonValue(Params->TryGetField(TEXT("src")), SrcPath), TEXT("Failed to parse src parameter for a RemoveProperty IDT operation")))
514   Возвращает ETransformResult::Break
516 Вызывает InferMissingPathInfo(SrcPath, Owner->GetClass())
518 Если (UnknownPropertyTree->Remove(SrcPath) || SubPathIsLeaf(UnknownPropertyTree, SrcPath))
522   Объявляет — FPropertyPathNameResolver SrcValue(SrcPath, IDO);
523   Цикл с условием — while (SrcValue)
525     Объявляет — TSharedPtr<FPropertyChangedChainEvent> ClearOverrideChangeEvent;
526     Вызывает SrcValue.BuildChangeEvent(ClearOverrideChangeEvent, EPropertyChangeType::ResetToDefault)
527     Вызывает UE::SendClearOverriddenPropertyEvent(IDO, *ClearOverrideChangeEvent, ClearOverrideChangeEvent->PropertyChain)
528     Вызывает SrcValue.Next()
532   Объявляет — TObjectPtr<UObject> OldIDO = IDO;
533   Записывает в IDO значение UE::FPropertyBagRepository::Get().ReinstanceWithCachedUnknownPropertyTree(Owner)
536   Если (const FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(IDO))
538     Если (const FOverriddenPropertyNode* OverrideTree = OverriddenProperties->GetOverriddenPropertyNode(nullptr))
540       Вызывает PruneUnknownPropertyTree(UnknownPropertyTree.Get(), IDO->GetClass(), OverrideTree)
544   Ветка препроцессора — #if WITH_EDITOR
545     Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Broadcast({ {OldIDO, IDO} })
550 Возвращает ETransformResult::Continue
```

<a id="sym-1243937"></a>

## UE::Private::IDT::REGISTER_IDT_OPERATION

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 552 · prototype

```
UE::Private::IDT::REGISTER_IDT_OPERATION(RemoveProperty)
```

[Одноимённые определения макроса](macros.md#macro-1720)

<a id="sym-1243938"></a>

## UE::Private::IDT::RedirectProperty

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 562 · function

```
ETransformResult UE::Private::IDT::RedirectProperty(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner,const FPropertyPathName & BasePath,const FTransformParams & Params)
```

AST · строки 562–651

```
564 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Owner).FindOrCreate();
565 Объявляет — FUnknownEnumNames UnknownEnumNames = FUnknownEnumNames(Owner);
567 Объявляет — FPropertyPathName SrcPath = BasePath;
568 Если (!ensureAlwaysMsgf(Params && FPropertyPathName::FromJsonValue(Params->TryGetField(TEXT("src")), SrcPath), TEXT("Failed to parse src parameter for a RedirectProperty IDT operation")))
571   Возвращает ETransformResult::Break
573 Вызывает InferMissingPathInfo(SrcPath, Owner->GetClass())
575 Объявляет — FPropertyPathName DstPath = BasePath;
576 Если (!ensureAlwaysMsgf(Params && FPropertyPathName::FromJsonValue(Params->TryGetField(TEXT("dst")), DstPath), TEXT("Failed to parse dst parameter for a RedirectProperty IDT operation")))
579   Возвращает ETransformResult::Break
581 Вызывает InferMissingPathInfo(DstPath, Owner->GetClass())
583 Если (UnknownPropertyTree->Remove(SrcPath) || SubPathIsLeaf(UnknownPropertyTree, SrcPath))
585   Объявляет — FPropertyPathNameResolver DstInstanceValue(DstPath, Owner);
586   Если (!DstInstanceValue)
589     Вызывает UnknownPropertyTree->Add(DstPath)
593   Объявляет — FPropertyPathNameResolver SrcValue(SrcPath, IDO);
594   Если (!SrcValue)
596     Возвращает ETransformResult::Continue
599   Вызывает AnticipateUnknownPropertiesForTypeConversion(UnknownPropertyTree, SrcValue, DstPath)
602   Объявляет — TObjectPtr<UObject> OldIDO = IDO;
603   Записывает в IDO значение UE::FPropertyBagRepository::Get().ReinstanceWithCachedUnknownPropertyTree(Owner)
606   Объявляет — FPropertyPathNameResolver DstIDOValue(DstPath, IDO);
607   Вызывает check(DstIDOValue)
609   Цикл с условием — while (SrcValue && DstIDOValue) // because of wildcards in the path, it's possible that there's several values to copy!
611     Объявляет — TSharedPtr<FPropertyChangedChainEvent> DstIdoChangeEvent;
612     Вызывает DstIDOValue.BuildChangeEvent(DstIdoChangeEvent, EPropertyChangeType::ValueSet)
615     Вызывает IDO->PreEditChange(DstIdoChangeEvent->PropertyChain)
616     Вызывает TryCopyOrConvert(SrcValue, DstIDOValue)
617     Вызывает IDO->PostEditChangeChainProperty(*DstIdoChangeEvent)
619     Объявляет — TSharedPtr<FPropertyChangedChainEvent> ClearOverrideChangeEvent;
620     Вызывает SrcValue.BuildChangeEvent(ClearOverrideChangeEvent, EPropertyChangeType::ResetToDefault)
621     Вызывает UE::SendClearOverriddenPropertyEvent(IDO, *ClearOverrideChangeEvent, ClearOverrideChangeEvent->PropertyChain)
628     Вызывает SrcValue.Next()
629     Вызывает DstIDOValue.Next()
633   Вызывает ensureMsgf(!SrcValue && !DstIDOValue, TEXT("An IDT ran that operates on every element of a container but the source and destination had a " "different number of elements! This may have caused corruption in your data. Save at your own risk."))
637   Если (const FOverriddenPropertySet* OverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(IDO))
639     Если (const FOverriddenPropertyNode* OverrideTree = OverriddenProperties->GetOverriddenPropertyNode(nullptr))
641       Вызывает PruneUnknownPropertyTree(UnknownPropertyTree.Get(), IDO->GetClass(), OverrideTree)
645   Ветка препроцессора — #if WITH_EDITOR
646     Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Broadcast({ {OldIDO, IDO} })
650 Возвращает ETransformResult::Continue
```

<a id="sym-1243939"></a>

## UE::Private::IDT::REGISTER_IDT_OPERATION

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 652 · prototype

```
UE::Private::IDT::REGISTER_IDT_OPERATION(RedirectProperty)
```

[Одноимённые определения макроса](macros.md#macro-1720)

<a id="sym-1243940"></a>

## UE::UE::FInstanceDataTransformSet::FOperation::operator ()

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 658 · function

```
FInstanceDataTransformSet::ETransformResult UE::UE::FInstanceDataTransformSet::FOperation::operator ()(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner,const FPropertyPathName & BasePath) const
```

Границы Ctags · строки 658–665

```
660 Если (FInstanceDataTransforms::FTransformFunction* Function = FInstanceDataTransforms::Get().RegisteredOperations.Find(OpCode))
662   Возвращает (*Function)(IDO, Owner, BasePath, Params)
664 Возвращает FInstanceDataTransformSet::ETransformResult::Break
```

<a id="sym-1243941"></a>

## UE::FInstanceDataTransformSet::FOperation::operator ()

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 667 · function

```
FInstanceDataTransformSet::ETransformResult UE::FInstanceDataTransformSet::FOperation::operator ()(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner) const
```

Границы Ctags с фрагментами · строки 667–670

```
669 Возвращает this->operator()(IDO, Owner, {})
```

<a id="sym-1243942"></a>

## UE::FInstanceDataTransforms::Get

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 672 · function

```
FInstanceDataTransforms & UE::FInstanceDataTransforms::Get()
```

Границы Ctags · строки 672–676

```
674 Объявляет — static FInstanceDataTransforms Instance;
675 Возвращает Instance
```

<a id="sym-1243943"></a>

## UE::FInstanceDataTransforms::PatchInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 678 · function

```
TObjectPtr<UObject> UE::FInstanceDataTransforms::PatchInstanceDataObject(TNotNull<UObject * > IDO,TNotNull<UObject * > Owner)
```

AST · строки 678–686

```
680 Объявляет — TObjectPtr<UObject> ResultIdo = IDO;
681 Объявляет — TObjectPtr<UObject> ResultOwner = Owner;
682 Вызывает PatchClass(ResultIdo, ResultOwner)
683 Вызывает PatchStructs(ResultIdo, ResultOwner)
685 Возвращает ResultIdo
```

<a id="sym-1243944"></a>

## UE::FInstanceDataTransforms::GetTransformSet

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 688 · function

```
FInstanceDataTransformSet UE::FInstanceDataTransforms::GetTransformSet(UStruct & ClassOrStruct)
```

AST · строки 688–699

```
690 Объявляет — const FTopLevelAssetPath StructPath = ClassOrStruct.GetStructPathName();
691 Если (bEnableInstanceDataTransformSerialization)
693   Если (const FInstanceDataTransformSet* TransformSet = FindTransformsInternal(StructPath))
695     Возвращает *TransformSet
698 Возвращает FInstanceDataTransformSet{.StructPath= StructPath }
```

<a id="sym-1243945"></a>

## UE::FInstanceDataTransforms::ApplyTransformSet

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 701 · function

```
TObjectPtr<UObject> UE::FInstanceDataTransforms::ApplyTransformSet(const FInstanceDataTransformSet & TransformSet,TNotNull<UObject * > IDO,TNotNull<UObject * > Owner)
```

AST · строки 701–726

```
703 Объявляет — TArray<FPropertyPathName> PathsToStruct;
704 Если (TransformSet.StructPath == Owner->GetClass()->GetClassPathName())
706   Вызывает PathsToStruct.Emplace()
708 Иначе
708   Если (UScriptStruct* FoundStruct = FindObject<UScriptStruct>(TransformSet.StructPath))
710     Если (TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Owner).Find())
712       Вызывает Private::GetTreePathsForStruct(*UnknownPropertyTree, PathsToStruct, FoundStruct)
716 Объявляет — TObjectPtr<UObject> ResultIdo = IDO;
717 Объявляет — TObjectPtr<UObject> ResultOwner = Owner;
718 Перебор — for (const FPropertyPathName& BasePath : PathsToStruct)
720   Перебор — for (const FInstanceDataTransformSet::FOperation& Operation : TransformSet.Operations)
722     Вызывает Operation(ResultIdo, ResultOwner, BasePath)
725 Возвращает ResultIdo
```

<a id="sym-1243946"></a>

## UE::FInstanceDataTransforms::SaveTransformSet

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 728 · function

```
void UE::FInstanceDataTransforms::SaveTransformSet(const FInstanceDataTransformSet & TransformSet)
```

AST · строки 728–801

```
730 Если (!bEnableInstanceDataTransformSerialization)
732   Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "Current configuration does not allow you to save IDTs.")
733   Завершает вызов без значения
736 Объявляет — FString ConfigFilepath = Private::InstanceDataTransformDirectory(TransformSet.StructPath);
737 Если (ConfigFilepath.IsEmpty())
739   Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "Couldn't find a valid IDT config path for '%ls'. Perhaps it's not mounted?", *TransformSet.StructPath.ToString())
740   Завершает вызов без значения
743 Объявляет — FString JsonRaw;
744 Объявляет — TSharedPtr<FJsonObject> ConfigJson;
745 Если (FFileHelper::LoadFileToString(JsonRaw, *ConfigFilepath))
747   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw);
748   Если (!FJsonSerializer::Deserialize(JsonReader, ConfigJson))
750     Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "'%ls' is malformed and could not deserialize.", *ConfigFilepath)
751     Завершает вызов без значения
754 Иначе
756   Записывает в ConfigJson значение MakeShared<FJsonObject>()
757   Вызывает ConfigJson->SetStringField(TEXT("Package"), TransformSet.StructPath.GetPackageName().ToString())
758   Вызывает ConfigJson->SetObjectField(TEXT("Transforms"), MakeShared<FJsonObject>())
761 Объявляет — const TSharedPtr<FJsonObject>* TransformsMapPtr = nullptr;
762 Если (!ConfigJson->TryGetObjectField(TEXT("Transforms"), TransformsMapPtr) || !TransformsMapPtr)
764   Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "'Transforms' object was missing or malformed in '%ls'", *ConfigFilepath)
765   Завершает вызов без значения
769 Объявляет — TArray<TSharedPtr<FJsonValue>> StructTransformsArray;
770 Перебор — for (const FInstanceDataTransformSet::FOperation& Operation : TransformSet.Operations)
773   Объявляет — TSharedPtr<FJsonObject> NewTransform = MakeShared<FJsonObject>();
774   Вызывает NewTransform->SetStringField(TEXT("OpCode"), Operation.OpCode)
775   Если (Operation.Params)
777     Вызывает NewTransform->SetObjectField(TEXT("Params"), Operation.Params)
781   Вызывает StructTransformsArray.Add(StaticCastSharedRef<FJsonValue>(MakeShared<FJsonValueObject>(NewTransform)))
785 Вызывает (*TransformsMapPtr)->SetArrayField(TransformSet.StructPath.GetAssetName().ToString(), StructTransformsArray)
788 Вызывает JsonRaw.Empty()
789 Объявляет — TSharedRef<TJsonWriter<TCHAR>> JsonWriter = TJsonWriterFactory<TCHAR>::Create(&JsonRaw);
790 Если (!FJsonSerializer::Serialize(ConfigJson.ToSharedRef(), JsonWriter))
792   Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "'%ls' failed to Serialize json for.", *ConfigFilepath)
793   Завершает вызов без значения
796 Если (!FFileHelper::SaveStringToFile(JsonRaw, *ConfigFilepath))
798   Вызывает UE_LOGF(LogInstanceDataTransforms, Error, "'%ls' failed to save.", *ConfigFilepath)
799   Завершает вызов без значения
```

<a id="sym-1243947"></a>

## UE::FInstanceDataTransforms::IsSerializationEnabled

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 803 · function

```
bool UE::FInstanceDataTransforms::IsSerializationEnabled()
```

AST · строки 803–806

```
805 Возвращает bEnableInstanceDataTransformSerialization
```

<a id="sym-1243948"></a>

## UE::FInstanceDataTransforms::FindTransformsInternal

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 808 · function

```
const FInstanceDataTransformSet * UE::FInstanceDataTransforms::FindTransformsInternal(const FTopLevelAssetPath & ClassPath)
```

AST · строки 808–832

```
812 Объявляет — FString ConfigFilepath = Private::InstanceDataTransformDirectory(ClassPath);
813 Если (IFileManager::Get().FileExists(*ConfigFilepath))
815   Объявляет — FDateTime FileModificationTime = IFileManager::Get().GetTimeStamp(*ConfigFilepath);
817   Если (FDateTime* LastReadTime = ConfigFileLastReadTime.Find(ConfigFilepath))
820     Если (*LastReadTime < FileModificationTime)
822       Вызывает ReadConfigFile(ConfigFilepath)
825   Иначе
827     Вызывает ReadConfigFile(ConfigFilepath)
831 Возвращает StructPathToIDTs.Find(ClassPath)
```

<a id="sym-1243949"></a>

## UE::FInstanceDataTransforms::FindTransformsInternal

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 834 · function

```
const FInstanceDataTransformSet * UE::FInstanceDataTransforms::FindTransformsInternal(const TNotNull<UStruct * > Struct)
```

AST · строки 834–843

```
836 Если (Struct->GetOuter() != Struct->GetPackage())
840   Возвращает nullptr
842 Возвращает FindTransformsInternal(Struct->GetStructPathName())
```

<a id="sym-1243950"></a>

## UE::FInstanceDataTransforms::ReadConfigFile

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 845 · function

```
void UE::FInstanceDataTransforms::ReadConfigFile(const FString & ConfigFilepath)
```

AST · строки 845–923

```
847 Объявляет — TSharedPtr<FJsonObject> ConfigJson;
848 Объявляет — FString JsonRaw;
849 Если (FFileHelper::LoadFileToString(JsonRaw, *ConfigFilepath))
851   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw);
852   Если (FJsonSerializer::Deserialize(JsonReader, ConfigJson))
854     Объявляет — FString PackagePathString;
855     Если (!ConfigJson->TryGetStringField(TEXT("Package"), PackagePathString))
857       Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "'Package' feild was missing from '%ls'", *ConfigFilepath)
858       Завершает вызов без значения
861     Объявляет — FPackagePath PackagePath;
862     Если (!FPackagePath::TryFromPackageName(PackagePathString, PackagePath))
864       Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "'ClassPackage' feild was malformed in '%ls'", *ConfigFilepath)
865       Завершает вызов без значения
868     Объявляет — const TSharedPtr<FJsonObject>* TransformsJson = nullptr;
869     Если (!ConfigJson->TryGetObjectField(TEXT("Transforms"), TransformsJson) || !TransformsJson)
871       Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "'Transforms' object was missing or malformed in '%ls'", *ConfigFilepath)
872       Завершает вызов без значения
875     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& TransformSetInfo : (*TransformsJson)->Values)
877       Объявляет — FTopLevelAssetPath StructPath(PackagePath.GetPackageFName(), FName(FStringView(TransformSetInfo.Key)));
879       Объявляет — FInstanceDataTransformSet ReadTransformSet{ .StructPath = StructPath };
881       Объявляет — const TArray<TSharedPtr<FJsonValue>>* TransformOperationsJson;
882       Если (!TransformSetInfo.Value->TryGetArray(TransformOperationsJson) || !TransformOperationsJson)
884         Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "Transform array was malformed for '%ls' in '%ls'", *TransformSetInfo.Key, *ConfigFilepath)
885         Завершает вызов без значения
888       Перебор — for (const TSharedPtr<FJsonValue>& TransformOperationJson : *TransformOperationsJson)
890         Объявляет — TSharedPtr<FJsonObject>* TransformInfo;
891         Если (!TransformOperationJson->TryGetObject(TransformInfo) || !TransformInfo)
893           Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "Found a malfomed object in the Transform array for '%ls' in '%ls'", *TransformSetInfo.Key, *ConfigFilepath)
894           Переходит к следующей итерации — continue;
897         Объявляет — FInstanceDataTransformSet::FOperation Operation;
899         Если (!(*TransformInfo)->TryGetStringField(TEXT("OpCode"), Operation.OpCode))
901           Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "An element of the Transform array for '%ls' in '%ls' was missing a 'OpCode' field", *TransformSetInfo.Key, *ConfigFilepath)
902           Переходит к следующей итерации — continue;
904         Объявляет — const FTransformFunction* Func = RegisteredOperations.Find(Operation.OpCode);
905         Если (!Func)
907           Вызывает UE_LOGF(LogInstanceDataTransforms, Warning, "The transform OpCode in '%ls' was malformed. '%ls' is not a valid operation.", *ConfigFilepath, *Operation.OpCode)
908           Переходит к следующей итерации — continue;
911         Если (const FTransformParams* ParamsPtr; (*TransformInfo)->TryGetObjectField(TEXT("Params"), ParamsPtr))
913           Записывает в Operation.Params значение *ParamsPtr
915         Вызывает ReadTransformSet.Operations.Emplace(MoveTemp(Operation))
917       Вызывает StructPathToIDTs.Add(StructPath, ReadTransformSet)
922 Вызывает ConfigFileLastReadTime.Add(ConfigFilepath, FDateTime::Now())
```

<a id="sym-1243951"></a>

## UE::FInstanceDataTransforms::RegisterOperation

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 925 · function

```
void UE::FInstanceDataTransforms::RegisterOperation(FStringView Name,FTransformFunction Function)
```

AST · строки 925–928

```
927 Вызывает RegisteredOperations.Add(FString(Name), Function)
```

<a id="sym-1243952"></a>

## UE::FInstanceDataTransforms::PatchClass

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 930 · function

```
void UE::FInstanceDataTransforms::PatchClass(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner)
```

AST · строки 930–945

```
933 Если (const FInstanceDataTransformSet* TransformSet = FindTransformsInternal(Owner->GetClass()))
935   Перебор — for (const FInstanceDataTransformSet::FOperation& Operation : TransformSet->Operations)
937     Объявляет — FPropertyPathName RootPath;
938     Объявляет — ETransformResult Result = Operation(IDO, Owner);
939     Если (Result == ETransformResult::Break)
941       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243953"></a>

## UE::FInstanceDataTransforms::PatchStructs

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 947 · function

```
void UE::FInstanceDataTransforms::PatchStructs(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner)
```

AST · строки 947–1007

```
950 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Owner).FindOrCreate();
953 Объявляет — TArray<FPropertyPathName> Paths;
954 Объявляет — FPropertyPathName BasePath;
955 Вызывает Private::FlattenPropertyTree(*UnknownPropertyTree, Paths, BasePath)
958 Цикл — for (int32 i = 0; i < Paths.Num(); ++i)
960   Объявляет — FPropertyPathName& Path = Paths[i];
961   Объявляет — FPropertyPathNameSegment LeafSegment = Path.GetSegment(Path.GetSegmentCount() - 1);
963   Объявляет — auto PatchStruct = [&Path, &IDO, &Owner, this](const FPropertyTypeName& StructPath) { if (UStruct* Struct = UE::FindObjectByTypePath<UScriptStruct>(StructPath)) { if (const FInstanceDataTransformSet* TransformSet = FindTransformsInternal(Struct)) { for (const FInstanceDataTransformSet::FOperation& Operation : TransformSet->Operations) { ETransformResult Result = Operation(IDO, Owner, Path); if (Result == ETransformResult::Break) { break; } } } } };
981   Если (LeafSegment.Type.GetName() == NAME_StructProperty)
983     Вызывает PatchStruct(LeafSegment.Type.GetParameter(0))
985   Иначе
985     Если (LeafSegment.Type.GetName() == NAME_ArrayProperty || LeafSegment.Type.GetName() == NAME_SetProperty)
987       Объявляет — FPropertyTypeName InnerType = LeafSegment.Type.GetParameter(0);
988       Если (InnerType.GetName() == NAME_StructProperty)
990         Вызывает PatchStruct(InnerType.GetParameter(0))
993     Иначе
993       Если (LeafSegment.Type.GetName() == NAME_MapProperty)
995         Объявляет — FPropertyTypeName KeyType = LeafSegment.Type.GetParameter(0);
996         Если (KeyType.GetName() == NAME_StructProperty)
998           Вызывает PatchStruct(KeyType.GetParameter(0))
1000         Объявляет — FPropertyTypeName ValType = LeafSegment.Type.GetParameter(1);
1001         Если (ValType.GetName() == NAME_StructProperty)
1003           Вызывает PatchStruct(ValType.GetParameter(0))
```

<a id="sym-1243954"></a>

## UE::FInstanceDataTransforms::PatchStructs::__anon74d629700302

Source/Runtime/CoreUObject/Private/UObject/InstanceDataTransforms.cpp, строка 964 · function

```
UE::FInstanceDataTransforms::PatchStructs::__anon74d629700302(const FPropertyTypeName& StructPath)
```

Лямбда AST · строки 964–979

```
963 Захват лямбды — [&Path, &IDO, &Owner, this]
965 Если (UStruct* Struct = UE::FindObjectByTypePath<UScriptStruct>(StructPath))
967   Если (const FInstanceDataTransformSet* TransformSet = FindTransformsInternal(Struct))
969     Перебор — for (const FInstanceDataTransformSet::FOperation& Operation : TransformSet->Operations)
971       Объявляет — ETransformResult Result = Operation(IDO, Owner, Path);
972       Если (Result == ETransformResult::Break)
974         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1243955"></a>

## RemapGuid

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 21 · function

```
FGuid RemapGuid(const FUniqueObjectGuid & Guid,int32 PIEInstanceID)
```

AST · строки 21–46

```
24 Если (Guid.IsDefault())
26   Возвращает FGuid()
29 Вызывает check(PIEInstanceID != INDEX_NONE)
31 Объявляет — UE::TScopeLock Lock(PIEGuidMapLock);
33 Если (PIEInstanceID >= PIEGuidMap.Num())
35   Вызывает PIEGuidMap.AddDefaulted(PIEInstanceID + 1 - PIEGuidMap.Num())
38 Объявляет — FGuid& FoundGuid = PIEGuidMap[PIEInstanceID].FindOrAdd(Guid.GetGuid());
40 Если (!FoundGuid.IsValid())
42   Записывает в FoundGuid значение FGuid::NewGuid()
45 Возвращает FoundGuid
```

<a id="sym-1243956"></a>

## FUniqueObjectGuid::FUniqueObjectGuid

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 52 · function

```
FUniqueObjectGuid::FUniqueObjectGuid(const class UObject * InObject)
```

AST · строки 52–55

```
53 Инициализирует — : Guid(GuidAnnotation.GetAnnotation(InObject).Guid)
54 Пустое тело функции.
```

<a id="sym-1243957"></a>

## FUniqueObjectGuid::FixupForPIE

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 57 · function

```
FUniqueObjectGuid FUniqueObjectGuid::FixupForPIE(int32 PlayInEditorID) const
```

AST · строки 57–60

```
59 Возвращает RemapGuid(GetGuid(), PlayInEditorID)
```

<a id="sym-1243958"></a>

## FUniqueObjectGuid::ResolveObject

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 62 · function

```
UObject * FUniqueObjectGuid::ResolveObject() const
```

AST · строки 62–66

```
64 Объявляет — UObject* Result = GuidAnnotation.Find(*this);
65 Возвращает Result
```

<a id="sym-1243959"></a>

## FUniqueObjectGuid::ToString

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 68 · function

```
FString FUniqueObjectGuid::ToString() const
```

Возвращает результат Guid.ToString с аргументами EGuidFormats::UniqueObjectGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Guid.ToString(EGuidFormats::UniqueObjectGuid)
```

<a id="sym-1243960"></a>

## FUniqueObjectGuid::FromString

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 73 · function

```
void FUniqueObjectGuid::FromString(const FString & From)
```

AST · строки 73–88

```
75 Объявляет — TArray<FString> Split;
76 Вызывает Split.Empty(4)
77 Если ( From.ParseIntoArray( Split, TEXT("-"), false ) == 4 )
79   Записывает в Guid.A значение FParse::HexNumber(*Split[0])
80   Записывает в Guid.B значение FParse::HexNumber(*Split[1])
81   Записывает в Guid.C значение FParse::HexNumber(*Split[2])
82   Записывает в Guid.D значение FParse::HexNumber(*Split[3])
84 Иначе
86   Вызывает Guid.Invalidate()
```

<a id="sym-1243961"></a>

## FUniqueObjectGuid::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 90 · function

```
FUniqueObjectGuid FUniqueObjectGuid::GetOrCreateIDForObject(FObjectPtr ObjectPtr)
```

AST · строки 90–110

```
92 Объявляет — UObject* Object = ObjectPtr.Get();
94 Вызывает check(Object)
95 Вызывает checkSlow(IsInGameThread())
96 Объявляет — FUniqueObjectGuid ObjectGuid(Object);
97 Если (!ObjectGuid.IsValid())
99   Ветка препроцессора — #if WITH_EDITOR
100     Если (GIsCookerLoadingPackage)
102       Вызывает UE_ASSET_LOG(LogUObjectGlobals, Warning, Object, TEXT("Creating a new object GUID for object '%s' during cooking - this asset should be resaved"), *Object->GetFullName())
105   Записывает в ObjectGuid.Guid значение FGuid::NewGuid()
106   Вызывает GuidAnnotation.AddAnnotation(Object, ObjectGuid)
107   Вызывает Object->MarkPackageDirty()
109 Возвращает ObjectGuid
```

<a id="sym-1243962"></a>

## FLazyObjectPtr::PossiblySerializeObjectGuid

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 116 · function

```
void FLazyObjectPtr::PossiblySerializeObjectGuid(UObject * Object,FStructuredArchive::FRecord Record)
```

AST с фрагментами · строки 116–201

```
118 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
120 Если (UnderlyingArchive.IsSaving() || UnderlyingArchive.IsCountingMemory())
122   Объявляет — FUniqueObjectGuid Guid = GuidAnnotation.GetAnnotation(Object);
123   Объявляет — TOptional<FStructuredArchiveSlot> GuidSlot = Record.TryEnterField(TEXT("Guid"), Guid.IsValid());
124   Если (GuidSlot.IsSet())
126     Если (UnderlyingArchive.GetPortFlags() & PPF_DuplicateForPIE)
128       Записывает в Guid значение RemapGuid(Guid, UE::GetPlayInEditorID())
131     Операция — GuidSlot.GetValue() << Guid
134 Иначе
134   Если (UnderlyingArchive.IsLoading())
136     Объявляет — TOptional<FStructuredArchiveSlot> GuidSlot = Record.TryEnterField(TEXT("Guid"), false);
137     Если (GuidSlot.IsSet())
139       Объявляет — FUniqueObjectGuid Guid;
140       Операция — GuidSlot.GetValue() << Guid
143       Объявляет — const UPackage* Package = Object->GetOutermost();
144       Объявляет — const bool bLoadedForDiff = Package->HasAnyPackageFlags(PKG_ForDiffing);
145       Если (!bLoadedForDiff && (!(UnderlyingArchive.GetPortFlags() & PPF_Duplicate) || (UnderlyingArchive.GetPortFlags() & PPF_DuplicateForPIE)))
147         Вызывает check(!Guid.IsDefault())
148         Объявляет — UObject* OtherObject = Guid.ResolveObject();
149         Если (OtherObject != Object)
151           Объявляет — const bool bDuplicate = OtherObject != nullptr;
152           Объявляет — const bool bReassigning = FParse::Param(FCommandLine::Get(), TEXT("AssignNewMapGuids"));
154           Если (bDuplicate || bReassigning)
156             Если (!bReassigning && OtherObject && OtherObject->HasAnyFlags(RF_NewerVersionExists))
158               Вызывает GuidAnnotation.RemoveAnnotation(OtherObject)
159               Вызывает GuidAnnotation.AddAnnotation(Object, Guid)
161             Ветка препроцессора — #if WITH_EDITOR
162               Объявляет — else if (Object->GetOutermostObject()->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
164               Объявляет — int32 PIEInstanceID = Object->GetOutermostObject()->GetPackage()->GetPIEInstanceID();
166               Если (PIEInstanceID != INDEX_NONE)
168                 Записывает в Guid значение RemapGuid(Guid, PIEInstanceID)
169                 Вызывает GuidAnnotation.AddAnnotation(Object, Guid)
173             Операция — else { if (!bReassigning) { // Always warn for non-map packages, skip map packages in PIE, game, or when editor only. Editor-only maps are usually instances, and do not affect the game. const bool bInGame = FApp::IsGame() || Package->HasAnyPackageFlags(PKG_PlayInEditor); const bool bIsMapOrMapData = Package->ContainsMap() || Package->HasAnyPackageFlags(PKG_ContainsMapData); UE_CLOGF(!bIsMapOrMapData || (!bInGame && !Package->HasAnyPackageFlags(PKG_EditorOnly)), LogUObjectGlobals, Warning, "Guid referenced by %ls is already used by %ls, which should never happen in the editor but could happen at runtime with duplicate level loading or PIE", *Object->GetFullName(), *OtherObject->GetFullName()); } else { UE_LOGF(LogUObjectGlobals, Warning, "Assigning new Guid to %ls", *Object->GetFullName()); } // This guid is in use, which should never happen in the editor but could happen at runtime with duplicate level loading or PIE. If so give it an invalid GUID and don't add to the annotation map. Guid = FGuid()
193         Иначе
195           Вызывает GuidAnnotation.AddAnnotation(Object, Guid)
```

<a id="sym-1243963"></a>

## FLazyObjectPtr::ResetPIEFixups

Source/Runtime/CoreUObject/Private/UObject/LazyObjectPtr.cpp, строка 203 · function

```
void FLazyObjectPtr::ResetPIEFixups()
```

AST · строки 203–212

```
205 Объявляет — const int32 PlayInEditorID = UE::GetPlayInEditorID();
206 Вызывает check(PlayInEditorID != -1)
207 Объявляет — UE::TScopeLock Lock(PIEGuidMapLock);
208 Если (PIEGuidMap.IsValidIndex(PlayInEditorID))
210   Вызывает PIEGuidMap[PlayInEditorID].Reset()
```

<a id="sym-1243964"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogLinker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1243965"></a>

## Linker::IsCorePackage

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 39 · function

```
bool Linker::IsCorePackage(const FName & PackageName)
```

AST · строки 39–42

```
41 Возвращает PackageName == NAME_Core || PackageName == GLongCorePackageName
```

<a id="sym-1243966"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 51 · function

```
uint32 GetTypeHash(const FDependencyRef & Ref)
```

AST · строки 51–54

```
53 Возвращает PointerHash(Ref.Linker) ^ Ref.ExportIndex
```

<a id="sym-1243967"></a>

## FCompressedChunk::FCompressedChunk

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 60 · function

```
FCompressedChunk::FCompressedChunk()
```

AST · строки 60–66

```
61 Инициализирует — : UncompressedOffset(0) , UncompressedSize(0) , CompressedOffset(0) , CompressedSize(0)
65 Пустое тело функции.
```

<a id="sym-1243968"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 69 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedChunk & Chunk)
```

Границы Ctags · строки 69–76

```
71 Операция — Ar << Chunk.UncompressedOffset
72 Операция — Ar << Chunk.UncompressedSize
73 Операция — Ar << Chunk.CompressedOffset
74 Операция — Ar << Chunk.CompressedSize
75 Возвращает Ar
```

<a id="sym-1243969"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 78 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FCompressedChunk & Chunk)
```

AST · строки 78–85

```
80 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
81 Операция — Record << SA_VALUE(TEXT("UncompressedOffset"), Chunk.UncompressedOffset)
82 Операция — Record << SA_VALUE(TEXT("UncompressedSize"), Chunk.UncompressedSize)
83 Операция — Record << SA_VALUE(TEXT("CompressedOffset"), Chunk.CompressedOffset)
84 Операция — Record << SA_VALUE(TEXT("CompressedSize"), Chunk.CompressedSize)
```

<a id="sym-1243970"></a>

## FGenerationInfo::FGenerationInfo

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 91 · function

```
FGenerationInfo::FGenerationInfo(int32 InExportCount,int32 InNameCount)
```

AST · строки 91–93

```
92 Инициализирует — : ExportCount(InExportCount), NameCount(InNameCount)
93 Пустое тело функции.
```

<a id="sym-1243971"></a>

## FGenerationInfo::Serialize

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 98 · function

```
void FGenerationInfo::Serialize(FArchive & Ar,const struct FPackageFileSummary & Summary)
```

AST · строки 98–101

```
100 Операция — Ar << ExportCount << NameCount
```

<a id="sym-1243972"></a>

## FGenerationInfo::Serialize

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 103 · function

```
void FGenerationInfo::Serialize(FStructuredArchive::FSlot Slot,const struct FPackageFileSummary & Summary)
```

AST · строки 103–107

```
105 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
106 Операция — Record << SA_VALUE(TEXT("ExportCount"), ExportCount) << SA_VALUE(TEXT("NameCount"), NameCount)
```

<a id="sym-1243973"></a>

## FLinkerTables::SerializeSearchableNamesMap

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 109 · function

```
void FLinkerTables::SerializeSearchableNamesMap(FArchive & Ar)
```

AST · строки 109–112

```
111 Вызывает SerializeSearchableNamesMap(FStructuredArchiveFromArchive(Ar).GetSlot())
```

<a id="sym-1243974"></a>

## FLinkerTables::SerializeSearchableNamesMap

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 114 · function

```
void FLinkerTables::SerializeSearchableNamesMap(FStructuredArchive::FSlot Slot)
```

AST · строки 114–129

```
116 Если (Slot.GetUnderlyingArchive().IsSaving())
119   Вызывает SearchableNamesMap.KeySort(TLess<FPackageIndex>())
121   Перебор — for (TPair<FPackageIndex, TArray<FName> >& Pair : SearchableNamesMap)
123     Вызывает Pair.Value.Sort(FNameLexicalLess())
128 Операция — Slot << SearchableNamesMap
```

<a id="sym-1243975"></a>

## FLinkerTables::GetExportClassName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 131 · function

```
FName FLinkerTables::GetExportClassName(int32 ExportIndex) const
```

AST · строки 131–142

```
133 Если (ExportMap.IsValidIndex(ExportIndex))
135   Объявляет — const FObjectExport& Export = ExportMap[ExportIndex];
136   Если ( !Export.ClassIndex.IsNull() )
138     Возвращает ImpExp(Export.ClassIndex).ObjectName
141 Возвращает NAME_Class
```

<a id="sym-1243976"></a>

## FLinkerTables::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 144 · function

```
SIZE_T FLinkerTables::GetAllocatedSize() const
```

AST · строки 144–161

```
146 Объявляет — SIZE_T Result = 0;
147 Обновляет Result операцией += с ImportMap.GetAllocatedSize()
148 Обновляет Result операцией += с ExportMap.GetAllocatedSize()
149 Обновляет Result операцией += с DependsMap.GetAllocatedSize()
150 Перебор — for (const TArray<FPackageIndex>& DependencyList : DependsMap)
152   Обновляет Result операцией += с DependencyList.GetAllocatedSize()
154 Обновляет Result операцией += с SoftPackageReferenceList.GetAllocatedSize()
155 Обновляет Result операцией += с SearchableNamesMap.GetAllocatedSize()
156 Перебор — for (const TPair<FPackageIndex, TArray<FName>>& Pair : SearchableNamesMap)
158   Обновляет Result операцией += с Pair.Value.GetAllocatedSize()
160 Возвращает Result
```

<a id="sym-1243977"></a>

## FLinker::FLinker

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 166 · function

```
FLinker::FLinker(ELinkerType::Type InType,UPackage * InRoot)
```

AST · строки 166–182

```
167 Инициализирует — : LinkerType(InType) , LinkerRoot( InRoot ) , FilterClientButNotServer(false) , FilterServerButNotClient(false)
172 Вызывает check(LinkerRoot)
174 Если ( !GIsClient && GIsServer)
176   Записывает в FilterClientButNotServer значение true
178 Если ( GIsClient && !GIsServer)
180   Записывает в FilterServerButNotClient значение true
```

<a id="sym-1243978"></a>

## FLinker::GetDebugName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 185 · function

```
FString FLinker::GetDebugName() const
```

Возвращает результат FString с аргументами "UnexpectedCallToBaseClassGetDebugName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FString("UnexpectedCallToBaseClassGetDebugName")
```

<a id="sym-1243979"></a>

## FLinker::Serialize

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 191 · function

```
void FLinker::Serialize(FArchive & Ar)
```

AST · строки 191–205

```
194 Если ( Ar.IsCountingMemory() )
197   Операция — Ar << ImportMap
198   Операция — Ar << ExportMap
199   Операция — Ar << DependsMap
200   Операция — Ar << SoftPackageReferenceList
201   Операция — Ar << GatherableTextDataMap
202   Операция — Ar << SearchableNamesMap
203   Операция — Ar << ImportTypeHierarchies
```

<a id="sym-1243980"></a>

## FLinkerTables::GetImportPathName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 215 · function

```
FString FLinkerTables::GetImportPathName(int32 ImportIndex)
```

AST · строки 215–246

```
217 Объявляет — FString Result;
218 Цикл — for (FPackageIndex LinkerIndex = FPackageIndex::FromImport(ImportIndex); !LinkerIndex.IsNull();)
220   Объявляет — const FObjectResource& Resource = ImpExp(LinkerIndex);
221   Объявляет — bool bSubobjectDelimiter=false;
223   Если (Result.Len() > 0 && GetClassName(LinkerIndex) != NAME_Package && (Resource.OuterIndex.IsNull() || GetClassName(Resource.OuterIndex) == NAME_Package) )
226     Записывает в bSubobjectDelimiter значение true
230   Если ( Result.Len() > 0 )
232     Если ( bSubobjectDelimiter )
234       Записывает в Result значение FString(SUBOBJECT_DELIMITER) + Result
236     Иначе
238       Записывает в Result значение FString(".") + Result
242   Записывает в Result значение Resource.ObjectName.ToString() + Result
243   Записывает в LinkerIndex значение Resource.OuterIndex
245 Возвращает Result
```

<a id="sym-1243981"></a>

## FLinkerTables::GetExportPathName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 259 · function

```
FString FLinkerTables::GetExportPathName(const FString & RootPackagePath,int32 ExportIndex,bool bResolveForcedExports)
```

AST · строки 259–299

```
261 Объявляет — TStringBuilder<64> Result;
263 Объявляет — bool bForcedExport = false;
264 Объявляет — bool bHasOuterImport = false;
265 Цикл — for ( FPackageIndex LinkerIndex = FPackageIndex::FromExport(ExportIndex); !LinkerIndex.IsNull(); LinkerIndex = ImpExp(LinkerIndex).OuterIndex )
267   Обновляет bHasOuterImport операцией |= с LinkerIndex.IsImport()
268   Объявляет — const FObjectResource& Resource = ImpExp(LinkerIndex);
271   Если ( Result.Len() > 0 )
274     Если ((Resource.OuterIndex.IsNull() || GetClassName(Resource.OuterIndex) == NAME_Package) && GetClassName(LinkerIndex) != NAME_Package)
277       Вызывает Result.Prepend(SUBOBJECT_DELIMITER)
279     Иначе
281       Вызывает Result.Prepend(TEXT("."))
284   Вызывает Result.Prepend(Resource.ObjectName.ToString())
285   Записывает в bForcedExport значение bForcedExport || (LinkerIndex.IsExport() ? Exp(LinkerIndex).bForcedExport : false)
288 Если ((bForcedExport && bResolveForcedExports) || // if the export we are building the path of has an import in its outer chain, no need to append the LinkerRoot path bHasOuterImport )
293   Возвращает Result.ToString()
296 Вызывает Result.Prepend(TEXT("."))
297 Вызывает Result.Prepend(RootPackagePath)
298 Возвращает Result.ToString()
```

<a id="sym-1243982"></a>

## FLinkerTables::GetImportFullName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 301 · function

```
FString FLinkerTables::GetImportFullName(int32 ImportIndex)
```

AST · строки 301–304

```
303 Возвращает ImportMap[ImportIndex].ClassName.ToString() + TEXT(" ") + GetImportPathName(ImportIndex)
```

<a id="sym-1243983"></a>

## FLinkerTables::GetExportFullName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 306 · function

```
FString FLinkerTables::GetExportFullName(const FString & RootPackagePath,int32 ExportIndex,bool bResolveForcedExports)
```

AST · строки 306–312

```
308 Объявляет — FPackageIndex ClassIndex = ExportMap[ExportIndex].ClassIndex;
309 Объявляет — FName ClassName = ClassIndex.IsNull() ? FName(NAME_Class) : ImpExp(ClassIndex).ObjectName;
311 Возвращает ClassName.ToString() + TEXT(" ") + GetExportPathName(RootPackagePath, ExportIndex, bResolveForcedExports)
```

<a id="sym-1243984"></a>

## FLinkerTables::ResourceGetOutermost

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 314 · function

```
FPackageIndex FLinkerTables::ResourceGetOutermost(FPackageIndex LinkerIndex) const
```

AST · строки 314–323

```
316 Объявляет — const FObjectResource* Res = &ImpExp(LinkerIndex);
317 Цикл с условием — while (!Res->OuterIndex.IsNull())
319   Записывает в LinkerIndex значение Res->OuterIndex
320   Записывает в Res значение &ImpExp(LinkerIndex)
322 Возвращает LinkerIndex
```

<a id="sym-1243985"></a>

## FLinkerTables::ResourceIsIn

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 325 · function

```
bool FLinkerTables::ResourceIsIn(FPackageIndex LinkerIndex,FPackageIndex OuterIndex) const
```

AST · строки 325–337

```
327 Записывает в LinkerIndex значение ImpExp(LinkerIndex).OuterIndex
328 Цикл с условием — while (!LinkerIndex.IsNull())
330   Записывает в LinkerIndex значение ImpExp(LinkerIndex).OuterIndex
331   Если (LinkerIndex == OuterIndex)
333     Возвращает true
336 Возвращает false
```

<a id="sym-1243986"></a>

## FLinkerTables::DoResourcesShareOutermost

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 339 · function

```
bool FLinkerTables::DoResourcesShareOutermost(FPackageIndex LinkerIndexLHS,FPackageIndex LinkerIndexRHS) const
```

AST · строки 339–342

```
341 Возвращает ResourceGetOutermost(LinkerIndexLHS) == ResourceGetOutermost(LinkerIndexRHS)
```

<a id="sym-1243987"></a>

## FLinkerTables::ImportIsInAnyExport

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 344 · function

```
bool FLinkerTables::ImportIsInAnyExport(int32 ImportIndex) const
```

AST · строки 344–357

```
346 Объявляет — FPackageIndex LinkerIndex = ImportMap[ImportIndex].OuterIndex;
347 Цикл с условием — while (!LinkerIndex.IsNull())
349   Записывает в LinkerIndex значение ImpExp(LinkerIndex).OuterIndex
350   Если (LinkerIndex.IsExport())
352     Возвращает true
355 Возвращает false
```

<a id="sym-1243988"></a>

## FLinkerTables::AnyExportIsInImport

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 359 · function

```
bool FLinkerTables::AnyExportIsInImport(int32 ImportIndex) const
```

AST · строки 359–370

```
361 Объявляет — FPackageIndex OuterIndex = FPackageIndex::FromImport(ImportIndex);
362 Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num(); ++ExportIndex)
364   Если (ResourceIsIn(FPackageIndex::FromExport(ExportIndex), OuterIndex))
366     Возвращает true
369 Возвращает false
```

<a id="sym-1243989"></a>

## FLinkerTables::AnyExportShareOuterWithImport

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 372 · function

```
bool FLinkerTables::AnyExportShareOuterWithImport(int32 ImportIndex) const
```

AST · строки 372–384

```
374 Объявляет — FPackageIndex Import = FPackageIndex::FromImport(ImportIndex);
375 Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num(); ++ExportIndex)
377   Если (ExportMap[ExportIndex].OuterIndex.IsImport() && DoResourcesShareOutermost(FPackageIndex::FromExport(ExportIndex), Import))
380     Возвращает true
383 Возвращает false
```

<a id="sym-1243990"></a>

## FLinker::GetExportPathName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 386 · function

```
FString FLinker::GetExportPathName(int32 ExportIndex,const TCHAR * FakeRoot,bool bResolveForcedExports)
```

AST · строки 386–394

```
388 Если (FakeRoot)
391   Записывает в bResolveForcedExports значение false
393 Возвращает FLinkerTables::GetExportPathName(FakeRoot ? FakeRoot : LinkerRoot->GetPathName(), ExportIndex, bResolveForcedExports)
```

<a id="sym-1243991"></a>

## FLinker::GetExportFullName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 396 · function

```
FString FLinker::GetExportFullName(int32 ExportIndex,const TCHAR * FakeRoot,bool bResolveForcedExports)
```

AST · строки 396–404

```
398 Если (FakeRoot)
401   Записывает в bResolveForcedExports значение false
403 Возвращает FLinkerTables::GetExportFullName(FakeRoot ? FakeRoot : LinkerRoot->GetPathName(), ExportIndex, bResolveForcedExports)
```

<a id="sym-1243992"></a>

## FLinker::StartScriptSHAGeneration

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 406 · function

```
void FLinker::StartScriptSHAGeneration()
```

AST с фрагментами · строки 406–415

```
408 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ScriptSHA == NULL)
411 Записывает в ScriptSHA значение new FSHA1
413 Вызывает ScriptSHA->Reset()
414 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1243993"></a>

## FLinker::UpdateScriptSHAKey

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 417 · function

```
void FLinker::UpdateScriptSHAKey(const TArray<uint8> & ScriptCode)
```

AST с фрагментами · строки 417–425

```
419 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ScriptSHA && ScriptCode.Num())
422 Вызывает ScriptSHA->Update((uint8*)ScriptCode.GetData(), ScriptCode.Num())
424 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1243994"></a>

## FLinker::GetScriptSHAKey

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 427 · function

```
void FLinker::GetScriptSHAKey(uint8 * OutKey)
```

AST с фрагментами · строки 427–434

```
429 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(ScriptSHA);
431 Вызывает ScriptSHA->Final()
432 Вызывает ScriptSHA->GetHash(OutKey)
433 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1243995"></a>

## FLinker::~FLinker

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 437 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLinker::~FLinker()
```

AST · строки 437–441

```
440 Операция — delete ScriptSHA
```

<a id="sym-1243996"></a>

## LogGetPackageLinkerError

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 450 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void LogGetPackageLinkerError(FUObjectSerializeContext * LoadContext,const FPackagePath & PackagePath,const FText & InErrorMessage,UObject * InOuter,uint32 LoadFlags)
```

AST · строки 450–564

```
452 Объявляет — static FName NAME_LoadErrors("LoadErrors");
453 Операция — struct Local { /** Helper function to output more detailed error info if available */ static void OutputErrorDetail(FUObjectSerializeContext* InLoadContext, const FName& LogName) { FUObjectSerializeContext* LoadContextToReport = InLoadContext; if (LoadContextToReport && LoadContextToReport->SerializedObject && LoadContextToReport->SerializedImportLinker) { FMessageLog LoadErrors(LogName); TSharedRef<FTokenizedMessage> Message = LoadErrors.Info(); Message->AddToken(FTextToken::Create(LOCTEXT("FailedLoad_Message", "Failed to load"))); Message->AddToken(FAssetNameToken::Create(LoadContextToReport->SerializedImportLinker->GetImportPathName(LoadContextToReport->SerializedImportIndex))); Message->AddToken(FTextToken::Create(LOCTEXT("FailedLoad_Referenced", "Referenced by"))); Message->AddToken(FUObjectToken::Create(LoadContextToReport->SerializedObject)); } } }
472 Объявляет — FLinkerLoad* SerializedPackageLinker = LoadContext ? LoadContext->SerializedPackageLinker : nullptr;
473 Объявляет — UObject* SerializedObject = LoadContext ? LoadContext->SerializedObject : nullptr;
474 Объявляет — FString LoadingFile = !PackagePath.IsEmpty() ? PackagePath.GetDebugName() : FString("NULL");
476 Объявляет — FFormatNamedArguments Arguments;
477 Вызывает Arguments.Add(TEXT("LoadingFile"), FText::FromString(LoadingFile))
478 Вызывает Arguments.Add(TEXT("ErrorMessage"), InErrorMessage)
480 Объявляет — FText FullErrorMessage = FText::Format(LOCTEXT("FailedLoad", "Failed to load '{LoadingFile}': {ErrorMessage}"), Arguments);
481 Если (SerializedPackageLinker || SerializedObject)
483   Объявляет — FLinkerLoad* LinkerToUse = SerializedPackageLinker;
484   Если (!LinkerToUse)
486     Записывает в LinkerToUse значение SerializedObject->GetLinker()
488   Объявляет — FString LoadedByFile = LinkerToUse ? LinkerToUse->GetDebugName() : SerializedObject->GetOutermost()->GetName();
489   Записывает в FullErrorMessage значение FText::FromString(FAssetMsg::GetAssetLogString(*LoadedByFile, FullErrorMessage.ToString()))
492 Объявляет — FMessageLog LoadErrors(NAME_LoadErrors);
494 Если ( GIsEditor && !IsRunningCommandlet() )
498   Если (LoadFlags & (LOAD_NoWarn | LOAD_Quiet))
500     Вызывает SET_WARN_COLOR(COLOR_RED)
501     Вызывает UE_LOGF(LogLinker, Log, "%ls", *FullErrorMessage.ToString())
502     Вызывает CLEAR_WARN_COLOR()
504   Иначе
506     Вызывает SET_WARN_COLOR(COLOR_RED)
507     Вызывает UE_LOGF(LogLinker, Warning, "%ls", *FullErrorMessage.ToString())
508     Вызывает CLEAR_WARN_COLOR()
513     Если (!PackagePath.IsEmpty() && InOuter != NULL)
515       Объявляет — FString PackageName = PackagePath.GetPackageNameOrFallback();
516       Объявляет — FString OuterPackageName;
517       Если (!FPackageName::TryConvertFilenameToLongPackageName(InOuter->GetPathName(), OuterPackageName))
519         Записывает в OuterPackageName значение InOuter->GetPathName()
522       Объявляет — TSharedRef<FTokenizedMessage> Message = LoadErrors.Error();
523       Вызывает Message->AddToken(FAssetNameToken::Create(PackageName))
524       Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(":"))))
525       Вызывает Message->AddToken(FTextToken::Create(FullErrorMessage))
526       Вызывает Message->AddToken(FAssetNameToken::Create(OuterPackageName))
529     Вызывает Local::OutputErrorDetail(LoadContext, NAME_LoadErrors)
532 Иначе
534   Объявляет — bool bLogMessageEmitted = false;
536   Если ( FParse::Param(FCommandLine::Get(),TEXT("SavePackagesThatHaveFailedLoads")) == true )
538     Вызывает LoadErrors.Warning(FullErrorMessage)
540   Иначе
543     Записывает в bLogMessageEmitted значение SafeLoadError(InOuter, LoadFlags, *FullErrorMessage.ToString())
547   Если (!bLogMessageEmitted)
549     Если (LoadFlags & (LOAD_NoWarn | LOAD_Quiet))
551       Вызывает SET_WARN_COLOR(COLOR_RED)
552       Вызывает UE_LOGF(LogLinker, Log, "%ls", *FullErrorMessage.ToString())
553       Вызывает CLEAR_WARN_COLOR()
555     Иначе
557       Вызывает SET_WARN_COLOR(COLOR_RED)
558       Вызывает UE_LOGF(LogLinker, Warning, "%ls", *FullErrorMessage.ToString())
559       Вызывает CLEAR_WARN_COLOR()
560       Вызывает Local::OutputErrorDetail(LoadContext, NAME_LoadErrors)
```

<a id="sym-1243997"></a>

## LogGetPackageLinkerError::Local::OutputErrorDetail

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 456 · function

```
void LogGetPackageLinkerError::Local::OutputErrorDetail(FUObjectSerializeContext * InLoadContext,const FName & LogName)
```

AST · строки 456–469

```
458 Объявляет — FUObjectSerializeContext* LoadContextToReport = InLoadContext;
459 Если (LoadContextToReport && LoadContextToReport->SerializedObject && LoadContextToReport->SerializedImportLinker)
461   Объявляет — FMessageLog LoadErrors(LogName);
463   Объявляет — TSharedRef<FTokenizedMessage> Message = LoadErrors.Info();
464   Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("FailedLoad_Message", "Failed to load")))
465   Вызывает Message->AddToken(FAssetNameToken::Create(LoadContextToReport->SerializedImportLinker->GetImportPathName(LoadContextToReport->SerializedImportIndex)))
466   Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("FailedLoad_Referenced", "Referenced by")))
467   Вызывает Message->AddToken(FUObjectToken::Create(LoadContextToReport->SerializedObject))
```

<a id="sym-1243998"></a>

## GetPrestreamPackageLinkerName

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 566 · function

```
FString GetPrestreamPackageLinkerName(const TCHAR * InLongPackageName,bool bSkipIfExists)
```

AST · строки 566–595

```
568 Если (!InLongPackageName)
570   Возвращает FString()
573 Объявляет — FPackagePath PackagePath;
574 Если (!FPackagePath::TryFromMountedName(InLongPackageName, PackagePath))
576   Возвращает FString()
578 Объявляет — FName PackageFName(PackagePath.GetPackageFName());
579 Объявляет — UPackage* ExistingPackage = bSkipIfExists ? FindObjectFast<UPackage>(nullptr, PackageFName) : nullptr;
580 Если (ExistingPackage)
582   Возвращает FString()
587 Объявляет — bool DoesPackageExist = FPackageName::DoesPackageExistEx(PackagePath, FPackageName::EPackageLocationFilter::FileSystem, false, &PackagePath) != FPackageName::EPackageLocationFilter::None;
589 Если (!DoesPackageExist)
591   Возвращает FString()
594 Возвращает PackagePath.GetLocalFullPath()
```

<a id="sym-1243999"></a>

## GetPackagePath

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 597 · function

```
FPackagePath GetPackagePath(UPackage * InOuter,const TCHAR * InPackageNameOrFileName)
```

AST · строки 597–622

```
599 Если (InPackageNameOrFileName)
601   Объявляет — FPackagePath PackagePath;
602   Если (FPackagePath::TryFromMountedName(InPackageNameOrFileName, PackagePath))
604     Возвращает PackagePath
606   Иначе
608     Вызывает UE_LOGF(LogLinker, Warning, "GetPackagePath: Path \"%ls\" is not in a mounted path; returning empty PackagePath. LoadPackage or GetPackageLinker will fail.", InPackageNameOrFileName)
609     Возвращает FPackagePath()
612 Иначе
612   Если (InOuter)
615     Возвращает FPackagePath::FromPackageNameChecked(InOuter->GetName())
617   Иначе
619     Вызывает UE_LOGF(LogLinker, Warning, "GetPackagePath was passed an empty PackageName.")
620     Возвращает FPackagePath()
```

<a id="sym-1244000"></a>

## GetPackageLinker

Source/Runtime/CoreUObject/Private/UObject/Linker.cpp, строка 627 · function

```
FLinkerLoad * GetPackageLinker(UPackage * InOuter,const FPackagePath & InPackagePath,uint32 LoadFlags,UPackageMap * Sandbox,FArchive * InReaderOverride,FUObjectSerializeContext ** InOutLoadContext,FLinkerLoad * ImportLinker,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 627–800

```
639 Объявляет — FUObjectSerializeContext* InExistingContext = InOutLoadContext ? *InOutLoadContext : nullptr;
642 Если (FLinkerLoad* Result = FLinkerLoad::FindExistingLinkerForPackage(InOuter))
644   Возвращает Result
647 Объявляет — FPackagePath PackagePath(InPackagePath);
648 Объявляет — FString PackageName = PackagePath.GetPackageName();
649 Объявляет — FName PackageFName(*PackageName);
650 Если (PackageFName.IsNone())
653   Вызывает LogGetPackageLinkerError(InExistingContext, InPackagePath, LOCTEXT("PackageResolveFailed", "Can't resolve asset name"), InOuter, LoadFlags)
654   Возвращает nullptr
657 Вызывает UE_SCOPED_COOK_STAT(PackageFName, EPackageEventStatType::LoadPackage)
660 Объявляет — const FCoreRedirectObjectName NewPackageName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, PackageFName));
661 Если (NewPackageName.PackageName != PackageFName)
663   Записывает в PackageFName значение NewPackageName.PackageName
664   Записывает в PackageName значение PackageFName.ToString()
665   Если (!FPackagePath::TryFromMountedName(PackageName, PackagePath))
667     Вызывает LogGetPackageLinkerError(InExistingContext, InPackagePath, LOCTEXT("InvalidPackageRedirect", "PackagePath has invalid FCoreRedirects redirector to unmounted contentroot"), InOuter, LoadFlags)
668     Возвращает nullptr
673 Объявляет — UPackage* TargetPackage = nullptr;
674 Если (InOuter)
676   Записывает в TargetPackage значение InOuter
678 Иначе
680   Записывает в TargetPackage значение FindObject<UPackage>(nullptr, *PackageName)
681   Если (TargetPackage && TargetPackage->GetOuter() != nullptr)
683     Записывает в TargetPackage значение nullptr
687 Если (TargetPackage && TargetPackage->HasAnyPackageFlags(PKG_InMemoryOnly))
690   Возвращает nullptr
694 Объявляет — FString PackageNameToCreate = PackageName;
695 Если (!(GIsEditor || FPackageName::IsScriptPackage(PackageName)))
698   Объявляет — FString PackageNameToLoad = FPackageName::GetDelegateResolvedPackagePath(PackageName);
699   Записывает в PackageNameToLoad значение FPackageName::GetLocalizedPackagePath(PackageNameToLoad)
700   Если (PackageNameToLoad != PackageName)
702     Записывает в PackageName значение MoveTemp(PackageNameToLoad)
703     Записывает в PackageFName значение FName(*PackageName)
704     Если (!FPackagePath::TryFromMountedName(PackageName, PackagePath))
706       Вызывает LogGetPackageLinkerError(InExistingContext, InPackagePath, LOCTEXT("UnmountedContentRoot", "GetDelegateResolvedPackagePath or GetLocalizedPackagePath returned path to unmounted contentroot"), InOuter, LoadFlags)
707       Возвращает nullptr
716 Ветка препроцессора — #if WITH_EDITORONLY_DATA
718   Объявляет — bool bMatchCaseOnDisk = TargetPackage == nullptr;
719   Ветка препроцессора — #else
720     Объявляет — bool bMatchCaseOnDisk = false;
722 Объявляет — bool bPackageExists = FPackageName::DoesPackageExist(PackagePath, bMatchCaseOnDisk, &PackagePath);
723 Записывает в PackageName значение PackagePath.GetPackageName()
724 Если (!bPackageExists)
727   Объявляет — bool bIssueWarning = (LoadFlags & (LOAD_NoWarn | LOAD_Quiet)) == 0 && !FLinkerLoad::IsKnownMissingPackage(InPackagePath.GetPackageFName());
728   Если (bIssueWarning)
731     Вызывает LogGetPackageLinkerError(InExistingContext, InPackagePath, LOCTEXT("FileNotFoundShort", "Can't find file."), InOuter, LoadFlags)
733   Возвращает nullptr
736 Объявляет — UPackage* CreatedPackage = nullptr;
737 Если (!TargetPackage)
739   Если (PackageNameToCreate.Equals(PackageName, ESearchCase::IgnoreCase))
741     Записывает в PackageNameToCreate значение PackageName
743   Иначе
745     Ветка препроцессора — #if WITH_EDITORONLY_DATA
747       Объявляет — FPackagePath PackagePathToCreate = FPackagePath::FromPackageNameChecked(PackageNameToCreate);
748       Вызывает IPackageResourceManager::Get().TryMatchCaseOnDisk(PackagePathToCreate, &PackagePathToCreate)
749       Записывает в PackageNameToCreate значение PackagePathToCreate.GetPackageName()
754   Записывает в CreatedPackage значение CreatePackage(*PackageNameToCreate)
755   Если (!CreatedPackage)
757     Вызывает LogGetPackageLinkerError(InExistingContext, InPackagePath, LOCTEXT("FilenameToPackageShort", "Can't convert filename to asset name"), InOuter, LoadFlags)
758     Возвращает nullptr
760   Если (LoadFlags & LOAD_PackageForPIE)
762     Вызывает CreatedPackage->SetPackageFlags(PKG_PlayInEditor)
764   Записывает в TargetPackage значение CreatedPackage
766 Если (InOuter != TargetPackage)
769   Если (FLinkerLoad* Result = FLinkerLoad::FindExistingLinkerForPackage(TargetPackage))
771     Если (InExistingContext)
773       Объявляет — TRefCountPtr<FUObjectSerializeContext> CurrentContext(FUObjectThreadContext::Get().GetSerializeContext());
774       Если ((CurrentContext->HasStartedLoading() && InExistingContext->GetBeginLoadCount() == 1) || IsInAsyncLoadingThread())
777         Записывает в *InOutLoadContext значение CurrentContext
779       Иначе
779         Если (CurrentContext != InExistingContext)
783           Вызывает InExistingContext->AddUniqueLoadedObjects(CurrentContext->PRIVATE_GetObjectsLoadedInternalUseOnly())
786     Возвращает Result
791 Объявляет — TRefCountPtr<FUObjectSerializeContext> LoadContext(InExistingContext ? InExistingContext : FUObjectThreadContext::Get().GetSerializeContext());
792 Объявляет — FLinkerLoad* Result = FLinkerLoad::CreateLinker(LoadContext, TargetPackage, PackagePath, LoadFlags, InReaderOverride, InstancingContext);
794 Если (!Result && CreatedPackage)
796   Вызывает CreatedPackage->MarkAsGarbage()
799 Возвращает Result
```

