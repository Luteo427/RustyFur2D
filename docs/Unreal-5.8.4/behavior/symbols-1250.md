# Записи 1249001–1250000

[По модулям](README.md) · [Предыдущий том](symbols-1249.md) · [Следующий том](symbols-1251.md)

<a id="sym-1249001"></a>

## Verse::VClass::NewNativeStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 304 · function

```
VNativeConstructorWrapper & Verse::VClass::NewNativeStruct(FAllocationContext Context)
```

Границы Ctags · строки 304–311

```
306 Вызывает V_DIE_UNLESS(IsNativeStruct())
308 Объявляет — VEmergentType& EmergentType = GetOrCreateEmergentTypeForNativeStruct(Context);
309 Объявляет — VNativeStruct& NewObject = VNativeStruct::NewUninitialized(Context, EmergentType);
310 Возвращает VNativeConstructorWrapper::New(Context, *this, NewObject)
```

<a id="sym-1249002"></a>

## Verse::__anon6b2233fd0111::MakeUniqueObjectNameForDefaultSubObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 318 · function

```
FName Verse::__anon6b2233fd0111::MakeUniqueObjectNameForDefaultSubObject(UObject * Parent,UClass * Class)
```

AST · строки 318–332

```
320 Объявляет — FName BaseName = Class->GetFName();
322 Объявляет — FName TestName;
323 Объявляет — UObject* ExistingObject;
324 Тело цикла — do
326   Объявляет — int32 NameNumber = UpdateSuffixForNextNewObject(Parent, Class, [](int32& Index) { ++Index; });
327   Записывает в TestName значение FName(BaseName, NameNumber)
328   Записывает в ExistingObject значение StaticFindObjectFastInternal(nullptr, Parent, TestName)
324 Условие продолжения — (ExistingObject)
331 Возвращает TestName
```

<a id="sym-1249003"></a>

## Verse::__anon6b2233fd0111::MakeUniqueObjectNameForDefaultSubObject::__anon6b2233fd0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 326 · function

```
Verse::__anon6b2233fd0111::MakeUniqueObjectNameForDefaultSubObject::__anon6b2233fd0202(int32& Index)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — []
326 Операция — ++Index
```

<a id="sym-1249004"></a>

## Verse::VClass::NewUObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 335 · function

```
FOpResult Verse::VClass::NewUObject(FAllocationContext Context,VArchetype & InArchetype)
```

AST с фрагментами · строки 335–460

```
337 Вызывает V_DIE_IF(IsStruct())
339 Объявляет — UClass* Class = GetUETypeChecked<UClass>();
340 Объявляет — UObject* const Outer = verse::GetInstantiationOuter();
341 Объявляет — EObjectFlags const SetFlags = FInstantiationScope::Context.Flags;
343 Объявляет — FName Name = NAME_None;
344 Если (EnumHasAnyFlags(SetFlags, RF_DefaultSubObject) || FInstantiationScope::Context.bModuleTopLevel)
350   Записывает в Name значение MakeUniqueObjectNameForDefaultSubObject(Outer, Class)
353 Объявляет — VNativeConstructorWrapper* Result = nullptr;
354 Объявляет — UObject* Object = nullptr;
355 Объявляет — auto NewUObject = [&] AUTORTFM_ENABLE { Object = StaticAllocateObject(Class, Outer, Name, SetFlags); // Blueprint classes (like prefabs), as well as CDO subobjects, use instancing to initialize their properties. bool bInstanceSubobjects = false; if (EnumHasAnyFlags(SetFlags, RF_DefaultSubObject)) { bInstanceSubobjects = true; } else if (UVerseClass* VerseClass = Cast<UVerseClass>(Class)) { // Verse subclasses of Blueprint superclasses must also use instancing for their properties, // in order to preserve subclass-before-superclass initialization order. // // TODO: Consider switching back to the Verse constructor for Verse superclasses like entity. // This will require determining which properties the Blueprint subclass may have overridden. bInstanceSubobjects |= VerseClass->SolClassFlags & VCLASS_InheritsFromBlueprint; // The @field attribute currently relies on instancing to initialize OwnedEntities/Components. // TODO: Fix @field to work with bytecode-based construction and remove this. bInstanceSubobjects |= VerseClass->SolClassFlags & VCLASS_HasFieldAttribute; } else { bInstanceSubobjects = Class->HasAnyClassFlags(CLASS_CompiledFromBlueprint); } if (bInstanceSubobjects) { V_DIE_UNLESS(Class->GetDefaultObject(false) != nullptr); // Initialize properties, and instance subobjects, but do not run blocks. EObjectInitializerOptions Options = EObjectInitializerOptions::InitializeProperties; FObjectInstancingGraph InstanceGraph(Object, EObjectInstancingGraphOptions::None); // Exclude properties that will be initialized by the caller. VShape* Shape = UVerseClass::GetShape(Context, Class); for (int32 Index = 0; Index < InArchetype.NumEntries; ++Index) { VShape::VEntry& Field = Shape->Fields[InArchetype.Entries[Index].Name]; if (Field.IsProperty()) { InstanceGraph.AddPropertyToSubobjectExclusionList(Field.UProperty); } } // To support constructor delegation for classes with instanced properties, // the constructor's archetype entries must also be excluded from instancing.
			V_DIE_IF(InArchetype.NextArchetype.Get(Context));

			(*Class->ClassConstructor)(FObjectInitializer(Object, nullptr, Options, &InstanceGraph));

			// Mark properties that were initialized by the engine as created and initialized.
			AutoRTFM::Open([&] AUTORTFM_DISABLE {
				VNativeConstructorWrapper& Wrapper = VNativeConstructorWrapper::New(Context, *this, Object);
				VEmergentType* EmergentType = Wrapper.GetEmergentType();
				for (auto It = Shape->CreateFieldsIterator(); It; ++It)
				{
					if (It->Value.IsProperty() && !InstanceGraph.IsPropertyInSubobjectExclusionList(It->Value.UProperty))
					{
						int32 FieldIndex = It.GetId().AsInteger();
						if (!EmergentType->IsFieldCreated(FieldIndex))
						{
							EmergentType = EmergentType->MarkFieldAsCreated(Context, FieldIndex);
							VValue Placeholder = Wrapper.UnifyField(Context, FieldIndex);
							V_DIE_IF(Placeholder);
						}
					}
				}
				Wrapper.SetEmergentType(Context, EmergentType);
				Result = &Wrapper;
			});
		}
		else
		{
			// Do not initialize properties, instance subobjects (which shouldn't exist), or run blocks. // The caller (typically the Verse program itself) will do this work. EObjectInitializerOptions Options = EObjectInitializerOptions::None; FObjectInstancingGraph InstanceGraph(Object, EObjectInstancingGraphOptions::DisableInstancing); (*Class->ClassConstructor)(FObjectInitializer(Object, nullptr, Options, &InstanceGraph)); AutoRTFM::Open([&] AUTORTFM_DISABLE { VNativeConstructorWrapper& Wrapper = VNativeConstructorWrapper::New(Context, *this, Object); Result = &Wrapper; }); } };
442 Если (CVarUObjectLeniency.GetValueOnAnyThread())
444   Вызывает NewUObject()
446 Иначе
448   Вызывает V_REQUIRE_CONCRETE(Context.NativeFrame()->EffectToken.Follow())
449   Вызывает V_DIE_UNLESS(Context.NativeFrame()->IsCurrent(Context))
450   Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { NewUObject(); });
453   Если (Status != AutoRTFM::ETransactionStatus::Executing)
455     Возвращает {Context.HandleAutoRTFMFailure(Status)}
459 Вызывает V_RETURN(*Result)
```

<a id="sym-1249005"></a>

## Verse::VClass::NewUObject::__anon6b2233fd0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 450 · function

```
Verse::VClass::NewUObject::__anon6b2233fd0302
```

Лямбда AST · строки 450–452

```
450 Захват лямбды — [&]
451 Вызывает NewUObject()
```

<a id="sym-1249006"></a>

## Verse::VClass::WalkArchetypeFields

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 480 · function

```
void Verse::VClass::WalkArchetypeFields(FAllocationContext Context,VArchetype & InArchetype,VClass & InClass,VArchetype * InNextArchetype,int32 & BaseIndex,TFunction<void (int32 &)> WalkSuper,TFunction<void (VArchetype::VEntry &,int32,VClass &)> FieldCallbackProc)
```

AST · строки 480–553

```
489 Цикл — for (int32 Index = 0; Index < InArchetype.NumEntries; ++Index)
491   Вызывает FieldCallbackProc(InArchetype.Entries[Index], BaseIndex + Index, InClass)
493 Обновляет BaseIndex операцией += с InArchetype.NumEntries
495 Если (InNextArchetype)
497   Объявляет — auto WalkNextArchetype = [Context, InNextArchetype, FieldCallbackProc](int32& BaseIndex) { WalkArchetypeFields( Context, *InNextArchetype, InNextArchetype->Class.Get(Context).StaticCast<VClass>(), InNextArchetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, FieldCallbackProc); };
511   Объявляет — VClass& NextArchetypeClass = InNextArchetype->Class.Get(Context).StaticCast<VClass>();
512   Объявляет — bool bNextArchetypeForConstructor = InNextArchetype != &NextArchetypeClass.GetArchetype();
513   Объявляет — bool bNextArchetypeForBase = &InClass != &NextArchetypeClass;
514   Если (bNextArchetypeForConstructor && bNextArchetypeForBase)
516     Объявляет — VArchetype& ClassArchetype = InClass.GetArchetype();
517     Вызывает WalkArchetypeFields( Context, ClassArchetype, InClass, ClassArchetype.NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, WalkNextArchetype, FieldCallbackProc)
526   Иначе
526     Если (WalkSuper)
528       Вызывает WalkSuper(BaseIndex)
530     Иначе
532       Вызывает WalkNextArchetype(BaseIndex)
536 Объявляет — bool bIsClassArchetype = &InArchetype == &InClass.GetArchetype();
537 Если (bIsClassArchetype && InClass.NumInherited > 0)
539   Объявляет — int32 Index = InClass.Inherited[0]->GetKind() == VClass::EKind::Class;
540   Цикл — for (; Index < InClass.NumInherited; ++Index)
542     Объявляет — VArchetype& ClassArchetype = InClass.Inherited[Index]->GetArchetype();
543     Вызывает WalkArchetypeFields( Context, ClassArchetype, *InClass.Inherited[Index], ClassArchetype.NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, FieldCallbackProc)
```

<a id="sym-1249007"></a>

## Verse::VClass::WalkArchetypeFields::__anon6b2233fd0402

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 497 · function

```
Verse::VClass::WalkArchetypeFields::__anon6b2233fd0402(int32& BaseIndex)
```

Лямбда AST · строки 497–506

```
497 Захват лямбды — [Context, InNextArchetype, FieldCallbackProc]
498 Вызывает WalkArchetypeFields( Context, *InNextArchetype, InNextArchetype->Class.Get(Context).StaticCast<VClass>(), InNextArchetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, FieldCallbackProc)
```

<a id="sym-1249008"></a>

## Verse::VClass::GetOrCreateEmergentTypeForVObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 555 · function

```
VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForVObject(FAllocationContext Context,VCppClassInfo * CppClassInfo,VArchetype & InArchetype)
```

Границы Ctags · строки 555–624

```
557 Вызывает V_DIE_IF_MSG(IsNativeRepresentation(), "This code path for archetype instantiation should only be executed for non-native Verse objects!")
559 Объявляет — TMap<FUtf8StringView, VValue> FunctionsByName;
561 Объявляет — VArchetype* NextArchetype = InArchetype.NextArchetype.IsUninitialized() ? Archetype.Get() : InArchetype.NextArchetype.Get(Context).DynamicCast<VArchetype>();
564 Объявляет — VShape::FieldsMap ShapeFields;
565 Вызывает ShapeFields.Reserve(InArchetype.NumEntries)
566 Объявляет — int32 BaseIndex = 0;
567 Вызывает WalkArchetypeFields(Context, InArchetype, *this, NextArchetype, BaseIndex, {}, [this, Context, &FunctionsByName, &ShapeFields](VArchetype::VEntry& Entry, int32, VClass&) { // e.g. for `c := class { var X:int = 0 }`, `X`'s data is stored in the object, not the shape. if (!Entry.IsConstant()) { ShapeFields.FindOrAdd({Context, *Entry.Name}, VShape::VEntry::Offset()); } else if (Entry.Value.Get().IsCellOfType<VAccessor>()) { // we want to generate the same code for archetype expressions regardless of whether a field is an accessor (for backwards compat, separate compilation, etc) // thus, we end up adding entries from accessors from archetype instantiation and need to overwrite them here when we find their original const entry ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, Entry.Value.Get())); } else { VValue EntryValue = Entry.Value.Get(); if (Entry.IsMethod() && EnumHasAllFlags(Flags, EFlags::EmulateCaseInsensitiveOverrides)) { EntryValue = FunctionsByName.FindOrAdd(Entry.Name->AsStringView(), EntryValue); } ShapeFields.FindOrAdd({Context, *Entry.Name}, VShape::VEntry::Constant(Context, EntryValue)); } return true; })
593 Объявляет — TSet<VUniqueString*> ObjectFields;
594 Вызывает ObjectFields.Reserve(InArchetype.NumEntries)
595 Перебор — for (auto& Pair : ShapeFields)
597   Если (Pair.Value.Type == EFieldType::Offset)
599     Вызывает ObjectFields.FindOrAdd(Pair.Key.Get())
604 Объявляет — VUniqueStringSet& ObjectFieldNames = VUniqueStringSet::New(Context, ObjectFields);
605 Объявляет — const uint32 ArcheTypeHash = GetSetVUniqueStringTypeHash(ObjectFields);
607 Если (TWriteBarrier<VEmergentType>* ExistingEmergentType = EmergentTypesCache.FindByHash(ArcheTypeHash, ObjectFieldNames))
609   Возвращает *ExistingEmergentType->Get()
613 Объявляет — VShape* NewShape = VShape::New(Context, MoveTemp(ShapeFields));
614 Объявляет — VEmergentType* NewEmergentType = VEmergentType::New(Context, NewShape, this, CppClassInfo);
615 Вызывает V_DIE_IF(NewEmergentType == nullptr)
617 Объявляет — FCellUniqueLock Lock(Mutex);
621 Вызывает EmergentTypesCache.AddByHash(ArcheTypeHash, {Context, ObjectFieldNames}, {Context, *NewEmergentType})
623 Возвращает *NewEmergentType
```

<a id="sym-1249009"></a>

## Verse::VClass::GetOrCreateEmergentTypeForVObject::__anon6b2233fd0502

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 568 · function

```
Verse::VClass::GetOrCreateEmergentTypeForVObject::__anon6b2233fd0502(VArchetype::VEntry& Entry, int32, VClass&)
```

Лямбда AST · строки 568–591

```
568 Захват лямбды — [this, Context, &FunctionsByName, &ShapeFields]
570 Если (!Entry.IsConstant())
572   Вызывает ShapeFields.FindOrAdd({Context, *Entry.Name}, VShape::VEntry::Offset())
574 Иначе
574   Если (Entry.Value.Get().IsCellOfType<VAccessor>())
578     Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, Entry.Value.Get()))
580   Иначе
582     Объявляет — VValue EntryValue = Entry.Value.Get();
583     Если (Entry.IsMethod() && EnumHasAllFlags(Flags, EFlags::EmulateCaseInsensitiveOverrides))
585       Записывает в EntryValue значение FunctionsByName.FindOrAdd(Entry.Name->AsStringView(), EntryValue)
588     Вызывает ShapeFields.FindOrAdd({Context, *Entry.Name}, VShape::VEntry::Constant(Context, EntryValue))
590 Возвращает true
```

<a id="sym-1249010"></a>

## Verse::VClass::GetOrCreateEmergentTypeForNativeStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 626 · function

```
VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForNativeStruct(FAllocationContext Context)
```

Границы Ctags · строки 626–659

```
628 Вызывает V_DIE_UNLESS(IsNativeStruct())
631 Объявляет — const uint32 SingleHash = 0;
632 Если (TWriteBarrier<VEmergentType>* ExistingEmergentType = EmergentTypesCache.FindByHash(SingleHash, TWriteBarrier<VUniqueStringSet>{}))
634   Возвращает *ExistingEmergentType->Get()
637 Объявляет — UStruct* Struct = GetUETypeChecked<UStruct>();
638 Вызывает V_DIE_UNLESS(Struct->GetMinAlignment() <= VObject::DataAlignment)
640 Объявляет — VShape* Shape = nullptr;
641 Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct))
643   Записывает в Shape значение &VerseStruct->Shape.Get(Context).StaticCast<VShape>()
645 Иначе
647   Записывает в Shape значение GlobalProgram->LookupShape(Context, Struct)
649 Вызывает V_DIE_UNLESS(Shape)
651 Объявляет — VEmergentType* NewEmergentType = VEmergentType::New(Context, Shape, this, &VNativeStruct::StaticCppClassInfo);
653 Объявляет — FCellUniqueLock Lock(Mutex);
656 Вызывает EmergentTypesCache.AddByHash(SingleHash, {Context, nullptr}, {Context, NewEmergentType})
658 Возвращает *NewEmergentType
```

<a id="sym-1249011"></a>

## Verse::VClass::GetOrCreateEmergentTypeForNativeConstructorWrapper

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 661 · function

```
VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForNativeConstructorWrapper(FAllocationContext Context)
```

Границы Ctags · строки 661–693

```
663 Если (NativeConstructorEmergentType)
665   Возвращает *NativeConstructorEmergentType
668 Объявляет — UStruct* Struct = GetUETypeChecked<UStruct>();
670 Объявляет — VShape* Shape = nullptr;
671 Если (IsStruct())
673   Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct))
675     Записывает в Shape значение &VerseStruct->Shape.Get(Context).StaticCast<VShape>()
677   Иначе
679     Записывает в Shape значение GlobalProgram->LookupShape(Context, Struct)
682 Иначе
684   Записывает в Shape значение UVerseClass::GetShape(Context, CastChecked<UClass>(Struct))
686 Вызывает V_DIE_UNLESS(Shape)
688 Объявляет — VEmergentType* NewEmergentType = VEmergentType::New(Context, VTrivialType::Singleton.Get(), &VNativeConstructorWrapper::StaticCppClassInfo);
689 Вызывает NewEmergentType->CreatedFields.Init(Context, Shape->GetMaxFieldIndex())
691 Вызывает NativeConstructorEmergentType.Set(Context, NewEmergentType)
692 Возвращает *NewEmergentType
```

<a id="sym-1249012"></a>

## Verse::VClass::CreateShapeForUStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 695 · function

```
VShape * Verse::VClass::CreateShapeForUStruct(Verse::FAllocationContext Context,TFunction<FProperty * (VArchetype::VEntry &,int32)> && CreateProperty,TFunction<UFunction * (VArchetype::VEntry &)> && CreateFunction)
```

AST · строки 695–780

```
700 Объявляет — UStruct* Struct = GetUETypeChecked<UStruct>();
701 Объявляет — UVerseClass* VerseClass = Cast<UVerseClass>(Struct);
703 Объявляет — VShape* SuperShape = nullptr;
704 Если (UClass* SuperClass = Cast<UClass>(Struct->GetSuperStruct()))
706   Записывает в SuperShape значение UVerseClass::GetShape(Context, SuperClass)
709 Объявляет — TMap<FUtf8StringView, VValue> FunctionsByName;
711 Объявляет — VShape::FieldsMap ShapeFields;
712 Вызывает ShapeFields.Reserve(Archetype->NumEntries)
713 Объявляет — int32 BaseIndex = 0;
714 Вызывает WalkArchetypeFields(Context, *Archetype.Get(), *this, Archetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, [this, Context, &CreateProperty, &CreateFunction, VerseClass, SuperShape, &FunctionsByName, &ShapeFields](VArchetype::VEntry& Entry, int32 Index, VClass&) { if (ShapeFields.Contains({Context, *Entry.Name})) { return true; } // UObjects store data fields as properties in the object, and methods in the function map. if (Entry.IsMethod()) { VValue EntryValue = Entry.Value.Get(); if (EnumHasAllFlags(Flags, EFlags::EmulateCaseInsensitiveOverrides)) { EntryValue = FunctionsByName.FindOrAdd(Entry.Name->AsStringView(), EntryValue); } CreateFunction(Entry); ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, EntryValue)); } else if (Entry.Value.Get().IsCellOfType<VAccessor>()) { ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, Entry.Value.Get())); } else { FProperty* FieldProperty = nullptr; if (const VShape::VEntry* SuperEntry = SuperShape ? SuperShape->GetField(*Entry.Name) : nullptr) { // If the super shape has it, recycle the same property V_DIE_UNLESS(SuperEntry->IsProperty()); FieldProperty = SuperEntry->UProperty; ShapeFields.Add({Context, *Entry.Name}, *SuperEntry); } else { FieldProperty = CreateProperty(Entry, Index); V_DIE_UNLESS(FieldProperty != nullptr); if (Entry.IsNativeRepresentation()) { VValue FieldType = Entry.Type.Follow(); V_DIE_IF(FieldType.IsUninitialized() || FieldType.IsPlaceholder()); if (FieldType.IsCellOfType<VPointerType>()) { ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::PropertyVar(FieldProperty)); } else { ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Property(FieldProperty)); } } else { V_DIE_UNLESS(FieldProperty->IsA<FVRestValueProperty>()); ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::VerseProperty(FieldProperty)); } } if (VerseClass && Entry.HasDefaultValueExpression()) { VerseClass->PropertiesWrittenByInitCDO.Add(FieldProperty); } } return true; })
779 Возвращает VShape::New(Context, MoveTemp(ShapeFields))
```

<a id="sym-1249013"></a>

## Verse::VClass::CreateShapeForUStruct::__anon6b2233fd0602

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 715 · function

```
Verse::VClass::CreateShapeForUStruct::__anon6b2233fd0602(VArchetype::VEntry& Entry, int32 Index, VClass&)
```

Лямбда AST · строки 715–777

```
715 Захват лямбды — [this, Context, &CreateProperty, &CreateFunction, VerseClass, SuperShape, &FunctionsByName, &ShapeFields]
716 Если (ShapeFields.Contains({Context, *Entry.Name}))
718   Возвращает true
722 Если (Entry.IsMethod())
724   Объявляет — VValue EntryValue = Entry.Value.Get();
725   Если (EnumHasAllFlags(Flags, EFlags::EmulateCaseInsensitiveOverrides))
727     Записывает в EntryValue значение FunctionsByName.FindOrAdd(Entry.Name->AsStringView(), EntryValue)
730   Вызывает CreateFunction(Entry)
731   Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, EntryValue))
733 Иначе
733   Если (Entry.Value.Get().IsCellOfType<VAccessor>())
735     Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Constant(Context, Entry.Value.Get()))
737   Иначе
739     Объявляет — FProperty* FieldProperty = nullptr;
740     Если (const VShape::VEntry* SuperEntry = SuperShape ? SuperShape->GetField(*Entry.Name) : nullptr)
743       Вызывает V_DIE_UNLESS(SuperEntry->IsProperty())
744       Записывает в FieldProperty значение SuperEntry->UProperty
745       Вызывает ShapeFields.Add({Context, *Entry.Name}, *SuperEntry)
747     Иначе
749       Записывает в FieldProperty значение CreateProperty(Entry, Index)
750       Вызывает V_DIE_UNLESS(FieldProperty != nullptr)
751       Если (Entry.IsNativeRepresentation())
753         Объявляет — VValue FieldType = Entry.Type.Follow();
754         Вызывает V_DIE_IF(FieldType.IsUninitialized() || FieldType.IsPlaceholder())
755         Если (FieldType.IsCellOfType<VPointerType>())
757           Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::PropertyVar(FieldProperty))
759         Иначе
761           Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::Property(FieldProperty))
764       Иначе
766         Вызывает V_DIE_UNLESS(FieldProperty->IsA<FVRestValueProperty>())
767         Вызывает ShapeFields.Add({Context, *Entry.Name}, VShape::VEntry::VerseProperty(FieldProperty))
771     Если (VerseClass && Entry.HasDefaultValueExpression())
773       Вызывает VerseClass->PropertiesWrittenByInitCDO.Add(FieldProperty)
776 Возвращает true
```

<a id="sym-1249014"></a>

## Verse::VClass::CreateShapeForExistingUStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 782 · function

```
VShape * Verse::VClass::CreateShapeForExistingUStruct(FAllocationContext Context)
```

AST · строки 782–799

```
784 Объявляет — UStruct* Struct = GetUETypeChecked<UStruct>();
786 Объявляет — auto CreateProperty = [this, Struct](VArchetype::VEntry& Entry, int32) { FString Name = Entry.Name.Get()->AsString(); FStringView PropName = Verse::Names::RemoveQualifier(Name); FStringView CrcPropName = Entry.UseCRCName() ? Name : PropName; FName UePropName = Verse::Names::VersePropToUEFName(PropName, CrcPropName); FProperty* FieldProperty = Struct->FindPropertyByName(UePropName); check(FieldProperty); // should have been verified at script compile time return FieldProperty; };
795 Объявляет — auto CreateFunction = [](VArchetype::VEntry&) { return nullptr; };
798 Возвращает CreateShapeForUStruct(Context, CreateProperty, CreateFunction)
```

<a id="sym-1249015"></a>

## Verse::VClass::CreateShapeForExistingUStruct::__anon6b2233fd0702

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 786 · function

```
Verse::VClass::CreateShapeForExistingUStruct::__anon6b2233fd0702(VArchetype::VEntry& Entry, int32)
```

Лямбда AST · строки 786–794

```
786 Захват лямбды — [this, Struct]
787 Объявляет — FString Name = Entry.Name.Get()->AsString();
788 Объявляет — FStringView PropName = Verse::Names::RemoveQualifier(Name);
789 Объявляет — FStringView CrcPropName = Entry.UseCRCName() ? Name : PropName;
790 Объявляет — FName UePropName = Verse::Names::VersePropToUEFName(PropName, CrcPropName);
791 Объявляет — FProperty* FieldProperty = Struct->FindPropertyByName(UePropName);
792 Вызывает check(FieldProperty)
793 Возвращает FieldProperty
```

<a id="sym-1249016"></a>

## Verse::VClass::CreateShapeForExistingUStruct::__anon6b2233fd0802

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 795 · function

```
Verse::VClass::CreateShapeForExistingUStruct::__anon6b2233fd0802(VArchetype::VEntry&)
```

Лямбда AST · строки 795–797

```
795 Захват лямбды — []
796 Возвращает nullptr
```

<a id="sym-1249017"></a>

## Verse::VClass::MaybeCreateUFunctionForCallee

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 801 · function

```
UFunction * Verse::VClass::MaybeCreateUFunctionForCallee(Verse::FAllocationContext Context,VFunction & Callee)
```

AST · строки 801–836

```
803 Объявляет — VUniqueString* Name = nullptr;
804 Объявляет — uint32 NumPositionalParameters = 0;
805 Объявляет — uint32 NumNamedParameters = 0;
806 Если (VProcedure* Procedure = Callee.Procedure.Get().DynamicCast<VProcedure>())
808   Записывает в Name значение Procedure->Name.Get()
809   Записывает в NumPositionalParameters значение Procedure->NumPositionalParameters
810   Записывает в NumNamedParameters значение Procedure->NumNamedParameters
812 Иначе
812   Если (VNativeProcedure* NativeProcedure = Callee.Procedure.Get().DynamicCast<VNativeProcedure>())
814     Записывает в Name значение NativeProcedure->Name.Get()
815     Записывает в NumPositionalParameters значение NativeProcedure->NumPositionalParameters
816     Записывает в NumNamedParameters значение 0
820 Объявляет — const bool bShouldGenerateUFunction = (NumPositionalParameters + NumNamedParameters == 0);
821 Если (!bShouldGenerateUFunction)
823   Возвращает nullptr
827 Объявляет — UClass* UeClass = GetUETypeChecked<UClass>();
828 Объявляет — FName FunctionName = Verse::Names::VerseFuncToUEFName(FString(Name->AsStringView()));
829 Вызывает ensure(!StaticFindObjectFast(UVerseFunction::StaticClass(), UeClass, FunctionName))
830 Объявляет — UVerseFunction* CalleeFunction = NewObject<UVerseFunction>(UeClass, FunctionName);
831 Обновляет CalleeFunction->FunctionFlags операцией |= с FUNC_Public | FUNC_Native
832 Вызывает CalleeFunction->InitializeDerivedMembers()
833 Вызывает CalleeFunction->Callee.Set(Context, Callee)
834 Вызывает CalleeFunction->Bind()
835 Возвращает CalleeFunction
```

<a id="sym-1249018"></a>

## Verse::VClass::CommonPrepare

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 838 · function

```
void Verse::VClass::CommonPrepare(FAllocationContext Context,FInitOrValidateUStruct & InitOrValidate,UStruct * Type)
```

AST · строки 838–846

```
843 Ветка препроцессора — #if WITH_EDITOR
844   Вызывает InitOrValidate.SetMetaData(true, TEXT("IsBlueprintBase"), TEXT("false"))
```

<a id="sym-1249019"></a>

## Verse::VClass::Prepare

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 848 · function

```
void Verse::VClass::Prepare(FAllocationContext Context,FInitOrValidateUVerseStruct & InitOrValidate,UVerseStruct * Type)
```

AST · строки 848–866

```
853 Вызывает CommonPrepare(Context, InitOrValidate, Type)
855 Если (IsNativeBound() && InitOrValidate.IsInitializing())
857   Вызывает Type->SetNativeBound()
860 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> QualifiedName;
861 Вызывает AppendQualifiedName(QualifiedName)
863 Вызывает InitOrValidate.SetValue(Type->Guid, FGuid(FCrc::Strihash_DEPRECATED(*Type->GetName()), GetTypeHash(Type->GetPackage()->GetName()), 0, 0), TEXT("Guid"))
865 Вызывает InitOrValidate.SetValue(Type->QualifiedName, QualifiedName.ToString(), TEXT("QualifiedName"))
```

<a id="sym-1249020"></a>

## Verse::VClass::Prepare

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 868 · function

```
void Verse::VClass::Prepare(FAllocationContext Context,FInitOrValidateUVerseClass & InitOrValidate,UVerseClass * Type)
```

AST · строки 868–977

```
873 Вызывает CommonPrepare(Context, InitOrValidate, Type)
875 Если (IsNativeBound() && InitOrValidate.IsInitializing())
877   Вызывает Type->SetNativeBound()
880 Вызывает checkf(Type->GetDefaultObject(false) == nullptr || InitOrValidate.IsValidating(), TEXT("Class `%s` instantiated twice!"), *Type->GetName())
885 Вызывает InitOrValidate.SetValue(Type->ClassWithin, UObject::StaticClass(), TEXT("ClassWithin"))
886 Вызывает InitOrValidate.SetClassFlags(CLASS_EditInlineNew, true, TEXT("EditInlineNew"))
887 Вызывает InitOrValidate.SetClassFlags(CLASS_HasInstancedReference, true, TEXT("HasInstancedReference"))
888 Вызывает InitOrValidate.SetClassFlagsNoValidate(CLASS_CompiledFromBlueprint, true)
890 Вызывает InitOrValidate.SetClassFlags(CLASS_Interface, GetKind() == VClass::EKind::Interface, TEXT("Interface"))
891 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_Concrete, EnumHasAllFlags(Flags, EFlags::Concrete))
892 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_Castable, EnumHasAllFlags(Flags, EFlags::ExplicitlyCastable))
893 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_FinalSuper, EnumHasAllFlags(Flags, EFlags::FinalSuper))
894 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_Parametric, EnumHasAllFlags(Flags, EFlags::Parametric))
895 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_UniversallyAccessible, EnumHasAllFlags(Flags, EFlags::UniversallyAccessible))
896 Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_EpicInternal, EnumHasAllFlags(Flags, EFlags::EpicInternal))
897 Если (GetKind() == VClass::EKind::Struct)
899   Вызывает InitOrValidate.SetVerseClassFlags(VCLASS_PersonaConstructible, EnumHasAllFlags(Flags, EFlags::PersonaConstructible), TEXT("PersonaConstructible"))
901 Иначе
903   Вызывает InitOrValidate.ForceVerseClassFlags(VCLASS_PersonaConstructible, EnumHasAllFlags(Flags, EFlags::PersonaConstructible))
906 Если (GetKind() == VClass::EKind::Class)
912   Ветка препроцессора — #if WITH_EDITOR
920 Ветка препроцессора — #if WITH_EDITOR
941 Объявляет — UClass* SuperUClass;
942 Объявляет — int32 FirstInterfaceIndex;
943 Если (NumInherited > 0 && Inherited[0]->GetKind() == VClass::EKind::Class)
945   Записывает в SuperUClass значение CastChecked<UClass>(Inherited[0]->GetOrCreateNativeType(Context))
946   Записывает в FirstInterfaceIndex значение 1
948 Иначе
950   Записывает в SuperUClass значение GetKind() == VClass::EKind::Interface ? UInterface::StaticClass() : UObject::StaticClass()
951   Записывает в FirstInterfaceIndex значение 0
953 Вызывает InitOrValidate.SetSuperStruct(SuperUClass)
954 Если (UVerseClass* SuperVerseClass = Cast<UVerseClass>(SuperUClass))
956   Если (SuperVerseClass->SolClassFlags & VCLASS_InheritsFromBlueprint)
958     Вызывает InitOrValidate.SetVerseClassFlags(VCLASS_InheritsFromBlueprint, true, TEXT("InheritsFromBlueprint"))
961 Иначе
963   Если (SuperUClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
965     Вызывает InitOrValidate.SetVerseClassFlags(VCLASS_InheritsFromBlueprint, true, TEXT("InheritsFromBlueprint"))
968 Вызывает InitOrValidate.SetValue(Type->ClassConfigName, SuperUClass->ClassConfigName, TEXT("ClassConfigName"))
970 Объявляет — int32 NumDirectInterfaces = NumInherited - FirstInterfaceIndex;
971 Вызывает Type->Interfaces.Reserve(NumDirectInterfaces)
972 Цикл — for (int32 Index = FirstInterfaceIndex; Index < NumInherited; ++Index)
974   Вызывает LinkSuperInterface(Context, InitOrValidate, *Inherited[Index], EAddInterfaceType::Direct)
976 Вызывает InitOrValidate.ValidateInterfaces()
```

<a id="sym-1249021"></a>

## Verse::VClass::LinkSuperInterface

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 979 · function

```
void Verse::VClass::LinkSuperInterface(FAllocationContext Context,FInitOrValidateUVerseClass & InitOrValidate,VClass & SuperInterface,EAddInterfaceType InterfaceType)
```

AST · строки 979–990

```
981 Вызывает V_DIE_UNLESS(SuperInterface.IsInterface())
982 Объявляет — UClass* InheritedUClass = CastChecked<UClass>(SuperInterface.GetOrCreateNativeType(Context));
983 Если (InitOrValidate.AddInterface(InheritedUClass, InterfaceType))
985   Цикл — for (int32 Index = 0; Index < SuperInterface.NumInherited; ++Index)
987     Вызывает LinkSuperInterface(Context, InitOrValidate, *SuperInterface.Inherited[Index], EAddInterfaceType::Indirect)
```

<a id="sym-1249022"></a>

## Verse::VClass::GetOrCreateNativeType

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 992 · function

```
UStruct * Verse::VClass::GetOrCreateNativeType(FAllocationContext Context)
```

AST · строки 992–1023

```
994 Если (NativeType)
996   Вызывает V_DIE_IF(NativeType.Follow().IsPlaceholder())
997   Возвращает GetUETypeChecked<UStruct>()
1000 Объявляет — UPackage* UEPackage = Package->GetOrCreateUPackage(Context);
1002 Объявляет — EVersePackageType PackageType;
1003 Вызывает Names::GetUPackagePath(Package->GetName().AsStringView(), &PackageType)
1004 Объявляет — UTF8CHAR Separator = PackageType == EVersePackageType::VNI ? UTF8CHAR('_') : UTF8CHAR('-');
1006 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> UEName;
1007 Вызывает AppendMangledName(UEName, Separator)
1009 Объявляет — UStruct* Struct = nullptr;
1010 Объявляет — UVerseStruct* VerseStruct = nullptr;
1011 Объявляет — UVerseClass* VerseClass = nullptr;
1012 Если (IsStruct())
1014   Записывает в Struct значение VerseStruct = NewObject<UVerseStruct>(UEPackage, FName(UEName), RF_Public)
1016 Иначе
1018   Записывает в Struct значение VerseClass = NewObject<UVerseClass>(UEPackage, FName(UEName), RF_Public)
1020 Вызывает NativeType.Set(Context, Struct)
1022 Возвращает Struct
```

<a id="sym-1249023"></a>

## Verse::VClass::BindNativeClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1025 · function

```
FOpResult Verse::VClass::BindNativeClass(FAllocationContext Context,bool bImported)
```

AST · строки 1025–1259

```
1027 Объявляет — IEngineEnvironment* Environment = VerseVM::GetEngineEnvironment();
1028 Вызывает check(Environment)
1030 Объявляет — UStruct* NativeStruct = GetUETypeChecked<UStruct>();
1031 Объявляет — UVerseStruct* VerseStruct = Cast<UVerseStruct>(NativeStruct);
1032 Объявляет — UVerseClass* VerseClass = Cast<UVerseClass>(NativeStruct);
1034 Если (IsStruct())
1036   Если (bImported)
1038     Вызывает GlobalProgram->AddImport(Context, *this)
1039     Если (VerseStruct == nullptr)
1042       Вызывает CastChecked<UScriptStruct>(NativeStruct)
1043       Возвращает {FOpResult::Return}
1046     Вызывает check(VerseStruct->IsUHTNative())
1047     Вызывает Package->GetOrCreateUPackage(Context)
1050   Вызывает AddRedirect(ECoreRedirectFlags::Type_Struct)
1052   Вызывает VerseStruct->Class.Set(Context, this)
1054   Объявляет — Private::FVerseVMInitOrValidate<UVerseStruct> InitOrValidate(VerseStruct);
1055   Вызывает Prepare(Context, InitOrValidate, VerseStruct)
1057 Иначе
1059   Если (bImported)
1061     Вызывает GlobalProgram->AddImport(Context, *this)
1062     Если (VerseClass == nullptr)
1065       Вызывает CastChecked<UClass>(NativeStruct)
1066       Возвращает {FOpResult::Return}
1069     Вызывает check(VerseClass->IsUHTNative())
1070     Вызывает Package->GetOrCreateUPackage(Context)
1073   Вызывает AddRedirect(ECoreRedirectFlags::Type_Class)
1075   Вызывает VerseClass->Class.Set(Context, this)
1077   Объявляет — Private::FVerseVMInitOrValidate<UVerseClass> InitOrValidate(VerseClass);
1078   Вызывает Prepare(Context, InitOrValidate, VerseClass)
1081 Объявляет — TArray<TPair<int32, FClassEntryAttributeElement>> EntryAttributeElements;
1082 Вызывает EntryAttributeElements.Reserve(Archetype->NumEntries)
1085 Объявляет — VShape* Shape = nullptr;
1087 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&NativeStruct->ChildProperties);
1088 Объявляет — auto CreateProperty = [this, Context, bImported, Environment, NativeStruct, &EntryAttributeElements, &PropertyListBuilder, VerseClass](VArchetype::VEntry& Entry, int32 Index) { bool bHasAttributes = AttributeIndices && 1 + Index + 1 < AttributeIndices->Num() && AttributeIndices->GetValue(1 + Index + 0).AsInt32() < AttributeIndices->GetValue(1 + Index + 1).AsInt32(); FUtf8StringView PropName = Verse::Names::RemoveQualifier(Entry.Name.Get()->AsStringView()); FUtf8StringView CrcPropName = Entry.UseCRCName() ? Entry.Name.Get()->AsStringView() : PropName; FProperty* FieldProperty = nullptr; if (!bImported) { FieldProperty = Environment->CreateProperty( Context, Package->GetUPackage(), NativeStruct, PropName, CrcPropName, Entry.Type.Follow(), Entry.IsNativeRepresentation(), Entry.IsInstanced()); if (!Entry.HasDefaultValueExpression()) { // For the editor: This property has no default and therefore must be specified FieldProperty->PropertyFlags |= EPropertyFlags::CPF_RequiredParm; } if (bHasAttributes) { EntryAttributeElements.Emplace(Index, FClassEntryAttributeElement(FieldProperty)); } // Link the newly created property to the property list PropertyListBuilder.AppendNoTerminate(*FieldProperty); } else { FString PropNameString(PropName); FString CrcPropNameString(CrcPropName); FName UEVerseName = Verse::Names::VersePropToUEFName(PropNameString, CrcPropNameString); FieldProperty = NativeStruct->FindPropertyByName(UEVerseName); if (FieldProperty != nullptr) { VType* PropertyType = Entry.Type.Follow().DynamicCast<VType>(); if (!VerseVM::GetEngineEnvironment()->ValidateProperty(Context, FName(*PropNameString), PropertyType, FieldProperty, Entry.IsNativeRepresentation(), Entry.IsInstanced())) { V_DIE("The imported type: `%s` does not have the required property type for the property `%s`", *GetBaseName().AsString(), *PropNameString); } } else { V_DIE("The imported type: `%s` does not contain the required property `%s`", *GetBaseName().AsString(), *PropNameString); } } if (Entry.IsPredicts()) { VerseClass->PredictsVarNames.Add(FAnsiString{PropName}, FieldProperty->GetFName()); } return FieldProperty; };
1150 Объявляет — UField::FLinkedListBuilder ChildrenBuilder(ToRawPtr(MutableView(NativeStruct->Children)));
1151 Объявляет — auto CreateFunction = [this, Context, VerseClass, &ChildrenBuilder](VArchetype::VEntry& Entry) { UFunction* Function = MaybeCreateUFunctionForCallee(Context, Entry.Value.Get().StaticCast<VFunction>()); if (Function != nullptr) { ChildrenBuilder.AppendNoTerminate(*Function); VerseClass->AddFunctionToFunctionMap(Function, Function->GetFName()); FName DisplayName(Names::RemoveQualifier(Entry.Name->AsStringView())); VerseClass->DisplayNameToUENameFunctionMap.Add(DisplayName, Function->GetFName()); } if (Entry.IsPredicts()) { FName Name = UVerseFunction::GetUFunctionFName(Entry.Value.Get().StaticCast<Verse::VFunction>()); VerseClass->PredictsFunctionNames.Add(Name); } return Function; };
1171 Записывает в Shape значение CreateShapeForUStruct(Context, CreateProperty, CreateFunction)
1173 Если (bImported && !IsStruct())
1175   Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> ScopeName;
1176   Вызывает AppendScopeName(ScopeName)
1177   Вызывает VerseClass->BindVerseCallableFunctions(Package.Get(), ScopeName)
1180 Если (bImported)
1182   Вызывает V_RETURN(*Shape)
1186 Вызывает NativeStruct->Bind()
1187 Вызывает NativeStruct->StaticLink(/*bRelinkExistingProperties =*/true)
1189 Объявляет — TArray<FString> Errors;
1190 Если (Attributes)
1192   Вызывает V_DIE_UNLESS(Attributes->GetArrayType() == Verse::EArrayType::VValue || Attributes->GetArrayType() == Verse::EArrayType::None)
1193   Объявляет — VValue* AttributeValues = Attributes->GetData<VValue>();
1198   Объявляет — const int32 Begin = AttributeIndices->GetValue(0).AsInt32();
1199   Объявляет — const int32 End = AttributeIndices->GetValue(1).AsInt32();
1200   Перебор — for (VValue AttributeValue : TArrayView<VValue>(AttributeValues + Begin, End - Begin))
1202     Вызывает FClassAttribute::ApplyClassAttribute(Context, AttributeValue.Follow(), *this, NativeStruct, Errors)
1207   Перебор — for (TPair<int32, FClassEntryAttributeElement>& Element : EntryAttributeElements)
1210     Объявляет — const int32 EntryIndex = Element.Key;
1211     Объявляет — const int32 AttributeIndex = EntryIndex + 1;
1213     Объявляет — const int32 Begin = AttributeIndices->GetValue(AttributeIndex + 0).AsInt32();
1214     Объявляет — const int32 End = AttributeIndices->GetValue(AttributeIndex + 1).AsInt32();
1216     Объявляет — VArchetype::VEntry& Entry = Archetype->Entries[EntryIndex];
1217     Перебор — for (VValue AttributeValue : TArrayView<VValue>(AttributeValues + Begin, End - Begin))
1219       Вызывает Element.Value.Apply(Context, AttributeValue.Follow(), Entry, Errors)
1224   Если (UClass* NativeClass = Cast<UClass>(NativeStruct))
1226     Вызывает NativeClass->SetUpRuntimeReplicationData()
1231 Если (IsStruct())
1233   Вызывает VerseStruct->CollectBytecodeAndPropertyReferencedObjectsRecursively()
1234   Вызывает VerseStruct->AssembleReferenceTokenStream(/*bForce=*/true)
1235   Если (!VerseStruct->ReferenceSchema.Get().IsEmpty())
1237     Вызывает EnumAddFlags(Flags, EFlags::NativeStructWithObjectReferences)
1240 Иначе
1242   Вызывает VerseClass->CollectBytecodeAndPropertyReferencedObjectsRecursively()
1243   Вызывает VerseClass->AssembleReferenceTokenStream(/*bForce=*/true)
1246 Если (Errors.Num() > 0)
1248   Объявляет — TStringBuilder<128> ErrorMessages;
1249   Перебор — for (const FString& Error : Errors)
1251     Вызывает ErrorMessages.Append(Error)
1252     Вызывает ErrorMessages.Append("\n")
1254   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_Internal, FText::FromString(*ErrorMessages))
1255   Возвращает {FOpResult::Error}
1258 Вызывает V_RETURN(*Shape)
```

<a id="sym-1249024"></a>

## Verse::VClass::BindNativeClass::__anon6b2233fd0902

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1088 · function

```
Verse::VClass::BindNativeClass::__anon6b2233fd0902(VArchetype::VEntry& Entry, int32 Index)
```

Лямбда AST · строки 1088–1148

```
1088 Захват лямбды — [this, Context, bImported, Environment, NativeStruct, &EntryAttributeElements, &PropertyListBuilder, VerseClass]
1089 Объявляет — bool bHasAttributes = AttributeIndices && 1 + Index + 1 < AttributeIndices->Num() && AttributeIndices->GetValue(1 + Index + 0).AsInt32() < AttributeIndices->GetValue(1 + Index + 1).AsInt32();
1092 Объявляет — FUtf8StringView PropName = Verse::Names::RemoveQualifier(Entry.Name.Get()->AsStringView());
1093 Объявляет — FUtf8StringView CrcPropName = Entry.UseCRCName() ? Entry.Name.Get()->AsStringView() : PropName;
1095 Объявляет — FProperty* FieldProperty = nullptr;
1096 Если (!bImported)
1098   Записывает в FieldProperty значение Environment->CreateProperty( Context, Package->GetUPackage(), NativeStruct, PropName, CrcPropName, Entry.Type.Follow(), Entry.IsNativeRepresentation(), Entry.IsInstanced())
1108   Если (!Entry.HasDefaultValueExpression())
1111     Обновляет FieldProperty->PropertyFlags операцией |= с EPropertyFlags::CPF_RequiredParm
1114   Если (bHasAttributes)
1116     Вызывает EntryAttributeElements.Emplace(Index, FClassEntryAttributeElement(FieldProperty))
1120   Вызывает PropertyListBuilder.AppendNoTerminate(*FieldProperty)
1122 Иначе
1124   Объявляет — FString PropNameString(PropName);
1125   Объявляет — FString CrcPropNameString(CrcPropName);
1126   Объявляет — FName UEVerseName = Verse::Names::VersePropToUEFName(PropNameString, CrcPropNameString);
1127   Записывает в FieldProperty значение NativeStruct->FindPropertyByName(UEVerseName)
1128   Если (FieldProperty != nullptr)
1130     Объявляет — VType* PropertyType = Entry.Type.Follow().DynamicCast<VType>();
1131     Если (!VerseVM::GetEngineEnvironment()->ValidateProperty(Context, FName(*PropNameString), PropertyType, FieldProperty, Entry.IsNativeRepresentation(), Entry.IsInstanced()))
1133       Вызывает V_DIE("The imported type: `%s` does not have the required property type for the property `%s`", *GetBaseName().AsString(), *PropNameString)
1136   Иначе
1138     Вызывает V_DIE("The imported type: `%s` does not contain the required property `%s`", *GetBaseName().AsString(), *PropNameString)
1142 Если (Entry.IsPredicts())
1144   Вызывает VerseClass->PredictsVarNames.Add(FAnsiString{PropName}, FieldProperty->GetFName())
1147 Возвращает FieldProperty
```

<a id="sym-1249025"></a>

## Verse::VClass::BindNativeClass::__anon6b2233fd0a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1151 · function

```
Verse::VClass::BindNativeClass::__anon6b2233fd0a02(VArchetype::VEntry& Entry)
```

Лямбда AST · строки 1151–1169

```
1151 Захват лямбды — [this, Context, VerseClass, &ChildrenBuilder]
1152 Объявляет — UFunction* Function = MaybeCreateUFunctionForCallee(Context, Entry.Value.Get().StaticCast<VFunction>());
1153 Если (Function != nullptr)
1155   Вызывает ChildrenBuilder.AppendNoTerminate(*Function)
1156   Вызывает VerseClass->AddFunctionToFunctionMap(Function, Function->GetFName())
1158   Объявляет — FName DisplayName(Names::RemoveQualifier(Entry.Name->AsStringView()));
1159   Вызывает VerseClass->DisplayNameToUENameFunctionMap.Add(DisplayName, Function->GetFName())
1162 Если (Entry.IsPredicts())
1164   Объявляет — FName Name = UVerseFunction::GetUFunctionFName(Entry.Value.Get().StaticCast<Verse::VFunction>());
1165   Вызывает VerseClass->PredictsFunctionNames.Add(Name)
1168 Возвращает Function
```

<a id="sym-1249026"></a>

## Verse::VClass::ConstructNativeDefaultObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1266 · function

```
FOpResult Verse::VClass::ConstructNativeDefaultObject(FRunningContext Context)
```

AST · строки 1266–1345

```
1268 Вызывает V_DIE_IF(IsStruct())
1270 Объявляет — UVerseClass* VerseClass = GetUETypeChecked<UVerseClass>();
1275 Вызывает V_DIE_UNLESS(VerseClass->IsUHTNative() || VerseClass->GetDefaultObject(false) == nullptr)
1278 Объявляет — UObject* CDO = nullptr;
1279 Если (CVarUObjectLeniency.GetValueOnAnyThread())
1281   Записывает в CDO значение VerseClass->GetDefaultObject()
1283 Иначе
1285   Вызывает V_REQUIRE_CONCRETE(Context.NativeFrame()->EffectToken.Follow())
1286   Вызывает V_DIE_UNLESS(Context.NativeFrame()->IsCurrent(Context))
1287   Объявляет — FOpResult Result = Context.Close([&] { CDO = VerseClass->GetDefaultObject(); });
1288   Если (!Result.IsReturn())
1290     Возвращает Result
1293 Вызывает V_DIE_UNLESS(CDO)
1295 Если (!MarkSuperFieldsCreatedFunction)
1297   Объявляет — VNativeProcedure& NativeProcedure = VNativeProcedure::New(Context, 1, InitSuperDefaultObject, VUniqueString::New(Context, "InitSuperDefaultObject"));
1298   Вызывает MarkSuperFieldsCreatedFunction.Set(Context, &VFunction::New(Context, NativeProcedure, VValue()))
1301 Объявляет — FInstantiationScope InitCtx(FInstantiationContext(CDO, RF_Public | RF_Transactional | RF_ArchetypeObject | RF_DefaultSubObject));
1302 Объявляет — FPackageScope PackageScope = Context.SetCurrentPackage(Package.Get());
1304 Объявляет — VNativeConstructorWrapper& Self = VNativeConstructorWrapper::New(Context, *this, CDO);
1305 Объявляет — VValue CreateFieldToken = VValue::CreateFieldMarker();
1306 Объявляет — VValue SkipBlocks = GlobalTrue();
1307 Объявляет — VValue InitSuper = *MarkSuperFieldsCreatedFunction;
1308 Объявляет — FOpResult Result = Constructor->InvokeWithSelf(Context, Self, {CreateFieldToken, SkipBlocks, InitSuper});
1309 Если (!Result.IsReturn())
1311   Вызывает V_DIE_UNLESS(Result.IsError())
1312   Возвращает Result
1318 Вызывает V_DIE_UNLESS(Result.Value == VValue::CreateFieldMarker())
1319 Объявляет — VShape& Shape = VerseClass->Shape.Get(Context).StaticCast<VShape>();
1320 Объявляет — int32 BaseIndex = 0;
1321 Вызывает WalkArchetypeFields(Context, *Archetype.Get(), *this, Archetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, [&](VArchetype::VEntry& Entry, int32, VClass&) { if (Entry.HasDefaultValueExpression()) { int32 FieldIndex = Shape.GetFieldIndex(*Entry.Name); V_DIE_UNLESS(Self.LoadField(Context, FieldIndex).IsUninitialized()); } })
1330 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1331   Вызывает VerseClass->TrackDefaultInitializedProperties(CDO)
1334 Вызывает FOverridableManager::Get().Disable(CDO, /*bPropagateToSubObjects*/ true)
1336 Записывает в Result значение Context.Close([&] { VerseClass->PrePopulateVerseFields(CDO); })
1337 Если (!Result.IsReturn())
1339   Возвращает Result
1342 Вызывает UVerseClass::RenameDefaultSubobjects(CDO)
1344 Возвращает {FOpResult::Return}
```

<a id="sym-1249027"></a>

## Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1287 · function

```
Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0c02
```

Лямбда AST · строки 1287–1287

```
1287 Захват лямбды — [&]
1287 Записывает в CDO значение VerseClass->GetDefaultObject()
```

<a id="sym-1249028"></a>

## Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1322 · function

```
Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0d02(VArchetype::VEntry& Entry, int32, VClass&)
```

Лямбда AST · строки 1322–1328

```
1322 Захват лямбды — [&]
1323 Если (Entry.HasDefaultValueExpression())
1325   Объявляет — int32 FieldIndex = Shape.GetFieldIndex(*Entry.Name);
1326   Вызывает V_DIE_UNLESS(Self.LoadField(Context, FieldIndex).IsUninitialized())
```

<a id="sym-1249029"></a>

## Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1336 · function

```
Verse::VClass::ConstructNativeDefaultObject::__anon6b2233fd0e02
```

Лямбда AST · строки 1336–1336

```
1336 Захват лямбды — [&]
1336 Вызывает VerseClass->PrePopulateVerseFields(CDO)
```

<a id="sym-1249030"></a>

## Verse::VClass::InitSuperDefaultObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1347 · function

```
FOpResult Verse::VClass::InitSuperDefaultObject(FRunningContext Context,VValue Self,TArrayView<VValue> Arguments)
```

AST · строки 1347–1375

```
1349 Вызывает checkSlow(Arguments.Num() == 1)
1350 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
1351 Объявляет — VNativeConstructorWrapper& Wrapper = Self.StaticCast<VNativeConstructorWrapper>();
1352 Объявляет — UObject* Object = Wrapper.WrappedObject().AsUObject();
1353 Если (UVerseClass* SuperVerseClass = Cast<UVerseClass>(Object->GetClass()->GetSuperClass()))
1355   Объявляет — VEmergentType* EmergentType = Wrapper.GetEmergentType();
1356   Объявляет — VClass* SuperClass = SuperVerseClass->Class.Get();
1357   Объявляет — int32 BaseIndex = 0;
1358   Объявляет — VShape& Shape = CastChecked<UVerseClass>(Object->GetClass())->Shape.Get(Context).StaticCast<VShape>();
1359   Вызывает WalkArchetypeFields(Context, *SuperClass->Archetype.Get(), *SuperClass, SuperClass->Archetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, [&](VArchetype::VEntry& Entry, int32, VClass& Class) { if (Entry.HasDefaultValueExpression()) { int32 FieldIndex = Shape.GetFieldIndex(*Entry.Name.Get()); if (!EmergentType->IsFieldCreated(FieldIndex)) { EmergentType = EmergentType->MarkFieldAsCreated(Context, FieldIndex); VValue Placeholder = Wrapper.UnifyField(Context, FieldIndex); V_DIE_IF(Placeholder); } } })
1372   Вызывает Wrapper.SetEmergentType(Context, EmergentType)
1374 Вызывает V_RETURN(Arguments[0])
```

<a id="sym-1249031"></a>

## Verse::VClass::InitSuperDefaultObject::__anon6b2233fd0f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1360 · function

```
Verse::VClass::InitSuperDefaultObject::__anon6b2233fd0f02(VArchetype::VEntry& Entry, int32, VClass& Class)
```

Лямбда AST · строки 1360–1371

```
1360 Захват лямбды — [&]
1361 Если (Entry.HasDefaultValueExpression())
1363   Объявляет — int32 FieldIndex = Shape.GetFieldIndex(*Entry.Name.Get());
1364   Если (!EmergentType->IsFieldCreated(FieldIndex))
1366     Записывает в EmergentType значение EmergentType->MarkFieldAsCreated(Context, FieldIndex)
1367     Объявляет — VValue Placeholder = Wrapper.UnifyField(Context, FieldIndex);
1368     Вызывает V_DIE_IF(Placeholder)
```

<a id="sym-1249032"></a>

## Verse::VClass::SubsumesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1377 · function

```
bool Verse::VClass::SubsumesImpl(FAllocationContext Context,VValue Value)
```

AST · строки 1377–1428

```
1379 Объявляет — VClass* InputType = nullptr;
1380 Если (VObject* Object = Value.DynamicCast<VObject>())
1382   Объявляет — VCell* TypeCell = Object->GetEmergentType()->Type.Get();
1383   Вызывает checkSlow(TypeCell->IsA<VClass>())
1384   Записывает в InputType значение static_cast<VClass*>(TypeCell)
1386 Иначе
1386   Если (Value.IsUObject())
1388     Объявляет — UClass* UEClass = Value.AsUObject()->GetClass();
1389     Если (UVerseClass* VerseClass = Cast<UVerseClass>(UEClass))
1391       Записывает в InputType значение VerseClass->Class.Get()
1393     Иначе
1395       Записывает в InputType значение &GlobalProgram->LookupImport(Context, UEClass)->StaticCast<VClass>()
1398   Иначе
1400     Возвращает false
1403 Если (InputType == this)
1405   Возвращает true
1408 Объявляет — TArray<VClass*, TInlineAllocator<8>> ToCheck;
1409 Объявляет — auto PushInherited = [&ToCheck](VClass* Class) { for (uint32 I = 0; I < Class->NumInherited; ++I) { ToCheck.Push(Class->Inherited[I].Get()); } };
1416 Вызывает PushInherited(InputType)
1417 Цикл с условием — while (ToCheck.Num())
1419   Объявляет — VClass* Class = ToCheck.Pop();
1420   Если (Class == this)
1422     Возвращает true
1424   Вызывает PushInherited(Class)
1427 Возвращает false
```

<a id="sym-1249033"></a>

## Verse::VClass::SubsumesImpl::__anon6b2233fd1002

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1409 · function

```
Verse::VClass::SubsumesImpl::__anon6b2233fd1002(VClass* Class)
```

Лямбда AST · строки 1409–1414

```
1409 Захват лямбды — [&ToCheck]
1410 Цикл — for (uint32 I = 0; I < Class->NumInherited; ++I)
1412   Вызывает ToCheck.Push(Class->Inherited[I].Get())
```

<a id="sym-1249034"></a>

## Verse::VClass::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1430 · function

```
TSharedPtr<FJsonValue> Verse::VClass::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST с фрагментами · строки 1430–1533

```
1432 Вызывает VisitedObjects.Add(this, Verse::EVisitState::Visiting)
1433 Операция — ON_SCOPE_EXIT { VisitedObjects.Add(this, EVisitState::Visited); }
1438 Если (Format == EValueJSONFormat::Persona && !EnumHasAllFlags(Flags, EFlags::PersonaConstructible))
1440   Возвращает nullptr
1443 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
1444 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
1445 Объявляет — TArray<TSharedPtr<FJsonValue>> RequiredProperties;
1447 Объявляет — TSet<VUniqueString*> Processed;
1448 Объявляет — TSet<FString> Defaults;
1449 Объявляет — int32 BaseIndex = 0;
1450 Объявляет — bool bFail = false;
1451 Вызывает WalkArchetypeFields(Context, *Archetype.Get(), *this, Archetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, [&](VArchetype::VEntry& Entry, int32, VClass& Class) { VUniqueString* Name = Entry.Name.Get(); if (bFail || Entry.IsMethod() || Processed.Contains(Name)) { return; } Processed.Add(Name); TSharedPtr<FJsonValue> EntryValue = Entry.Type.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs); if (!EntryValue.IsValid()) { bFail = true; return; } FString PropName = Format == EValueJSONFormat::Persona ? Entry.Name->AsString() : FString(Verse::Names::RemoveQualifier(Entry.Name->AsString())); if (Format == EValueJSONFormat::Persona) { if (TSharedPtr<FJsonObject> FieldObject = EntryValue->AsObject()) { UStruct* OwnerStruct = Class.GetUEType<UStruct>(); const VShape::VEntry* ShapeEntry = nullptr; if (const UVerseClass* VerseClass = Cast<UVerseClass>(OwnerStruct)) { if (VShape* Shape = UVerseClass::GetShape(Context, const_cast<UVerseClass*>(VerseClass))) { ShapeEntry = Shape->GetField(*Entry.Name); } } else if (const UVerseStruct* VerseStruct = Cast<UVerseStruct>(OwnerStruct)) { if (VShape* Shape = const_cast<UVerseStruct*>(VerseStruct)->Shape.Get(Context).DynamicCast<VShape>()) { ShapeEntry = Shape->GetField(*Entry.Name); } } if (ShapeEntry) { FProperty* Property = ShapeEntry->UProperty; if (FVRestValueProperty* RestProp = CastField<FVRestValueProperty>(Property)) { Property = RestProp->GetOrCreateLegacyProperty(Context); } Verse::Persona::InjectLLMDescription(OwnerStruct, Property, *FieldObject); } } } Properties->SetField(PropName, ::MoveTemp(EntryValue)); if (Entry.HasDefaultValueExpression()) { Defaults.Add(Entry.Name->AsString()); } })
1510 Если (bFail)
1512   Возвращает nullptr
1515 Перебор — for (auto& [Key, Value] : Properties->Values)
1517   Объявляет — const FString KeyStr(Key);
1518   Если (IsStruct() || !Defaults.Find(KeyStr))
1521     Вызывает RequiredProperties.Add(MakeShared<FJsonValueString>(KeyStr))
1525 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::ObjectString)
1526 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> Description;
1527 Вызывает AppendScopeName(Description)
1528 Вызывает Object->SetStringField(JSON_FIELD(Description), Description.ToString())
1529 Вызывает Object->SetObjectField(JSON_FIELD(Properties), ::MoveTemp(Properties))
1530 Вызывает Object->SetArrayField(JSON_FIELD(Required), ::MoveTemp(RequiredProperties))
1532 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1249035"></a>

## Verse::VClass::ToJSONImpl::__anon6b2233fd1102

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1452 · function

```
Verse::VClass::ToJSONImpl::__anon6b2233fd1102(VArchetype::VEntry& Entry, int32, VClass& Class)
```

Лямбда AST · строки 1452–1508

```
1452 Захват лямбды — [&]
1453 Объявляет — VUniqueString* Name = Entry.Name.Get();
1454 Если (bFail || Entry.IsMethod() || Processed.Contains(Name))
1456   Завершает вызов без значения
1459 Вызывает Processed.Add(Name)
1460 Объявляет — TSharedPtr<FJsonValue> EntryValue = Entry.Type.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
1461 Если (!EntryValue.IsValid())
1463   Записывает в bFail значение true
1464   Завершает вызов без значения
1467 Объявляет — FString PropName = Format == EValueJSONFormat::Persona ? Entry.Name->AsString() : FString(Verse::Names::RemoveQualifier(Entry.Name->AsString()));
1469 Если (Format == EValueJSONFormat::Persona)
1471   Если (TSharedPtr<FJsonObject> FieldObject = EntryValue->AsObject())
1473     Объявляет — UStruct* OwnerStruct = Class.GetUEType<UStruct>();
1474     Объявляет — const VShape::VEntry* ShapeEntry = nullptr;
1476     Если (const UVerseClass* VerseClass = Cast<UVerseClass>(OwnerStruct))
1478       Если (VShape* Shape = UVerseClass::GetShape(Context, const_cast<UVerseClass*>(VerseClass)))
1480         Записывает в ShapeEntry значение Shape->GetField(*Entry.Name)
1483     Иначе
1483       Если (const UVerseStruct* VerseStruct = Cast<UVerseStruct>(OwnerStruct))
1485         Если (VShape* Shape = const_cast<UVerseStruct*>(VerseStruct)->Shape.Get(Context).DynamicCast<VShape>())
1487           Записывает в ShapeEntry значение Shape->GetField(*Entry.Name)
1491     Если (ShapeEntry)
1493       Объявляет — FProperty* Property = ShapeEntry->UProperty;
1494       Если (FVRestValueProperty* RestProp = CastField<FVRestValueProperty>(Property))
1496         Записывает в Property значение RestProp->GetOrCreateLegacyProperty(Context)
1498       Вызывает Verse::Persona::InjectLLMDescription(OwnerStruct, Property, *FieldObject)
1503 Вызывает Properties->SetField(PropName, ::MoveTemp(EntryValue))
1504 Если (Entry.HasDefaultValueExpression())
1506   Вызывает Defaults.Add(Entry.Name->AsString())
```

<a id="sym-1249036"></a>

## Verse::Construct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1535 · function

```
bool Verse::Construct(FRunningContext Context,VClass & Class,VValue Object,VShape * Shape,EValueJSONFormat Format)
```

AST · строки 1535–1573

```
1542 Объявляет — bool bSkipBlocks = Format == EValueJSONFormat::Persistence;
1543 Объявляет — VValue CreateFieldToken = VValue::CreateFieldMarker();
1544 Объявляет — VValue SkipBlocks = bSkipBlocks ? GlobalTrue() : VValue();
1545 Объявляет — VValue InitSuper = VValue();
1546 Объявляет — FOpResult Result = Class.GetConstructor().InvokeWithSelf(Context, Object, {CreateFieldToken, SkipBlocks, InitSuper});
1547 Если (!Result.IsReturn())
1549   Возвращает false
1551 Если (!CVarUObjectLeniency.GetValueOnAnyThread())
1553   Если (Class.GetKind() == VClass::EKind::Class && !bSkipBlocks)
1555     Записывает в Result значение Class.GetBlocks().InvokeWithSelf(Context, Object, VFunction::Args{})
1556     Если (!Result.IsReturn())
1558       Возвращает false
1563 Объявляет — VEmergentType* EmergentType = Object.IsCellOfType<VValueObject>() ? Object.StaticCast<VValueObject>().GetEmergentType() : Object.StaticCast<VNativeConstructorWrapper>().GetEmergentType();
1564 Перебор — for (auto& Field : Shape->Fields)
1566   Если (Field.Value.Type != EFieldType::Constant && !EmergentType->IsFieldCreated(Shape->GetFieldIndex(*Field.Key)))
1568     Возвращает false
1572 Возвращает true
```

<a id="sym-1249037"></a>

## Verse::SetFieldsAndConstruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1587 · function

```
AUTORTFM_DISABLE bool Verse::SetFieldsAndConstruct(FRunningContext Context,VClass & Class,VValueObject & Object,const VFields & Fields,EValueJSONFormat Format)
```

AST · строки 1587–1625

```
1594 Объявляет — VEmergentType* EmergentType = Object.GetEmergentType();
1595 Объявляет — VShape* Shape = EmergentType->Shape.Get();
1596 Вызывает V_DIE_UNLESS(Shape != nullptr)
1597 Перебор — for (auto&& [FieldName, FieldValue, FieldValueDomain, bIsVar] : Fields)
1599   Объявляет — bool bFieldCreated = Object.CreateField(Context, *FieldName);
1600   Вызывает V_DIE_UNLESS(bFieldCreated)
1601   Объявляет — const VShape::VEntry* Field = Shape->GetField(*FieldName);
1602   Вызывает V_DIE_UNLESS(Field != nullptr)
1603   Объявляет — FOpResult Result;
1604   Если (bIsVar)
1606     Вызывает V_DIE_UNLESS(Field->Type == EFieldType::Offset)
1607     Объявляет — VRef& Var = VRef::New(Context, FieldValueDomain.Get());
1608     Вызывает Var.SetNonTransactionally(Context, FieldValue.Get())
1609     Записывает в Result значение Object.SetField(Context, *FieldName, Var)
1611   Иначе
1613     Записывает в Result значение Object.SetField(Context, *FieldName, FieldValue.Get())
1615   Если (!Result.IsReturn())
1617     Возвращает false
1620 Если (!Construct(Context, Class, Object, Shape, Format))
1622   Возвращает false
1624 Возвращает true
```

<a id="sym-1249038"></a>

## Verse::SetFieldsAndConstruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1627 · function

```
AUTORTFM_DISABLE bool Verse::SetFieldsAndConstruct(FRunningContext Context,VClass & Class,VNativeConstructorWrapper & Wrapper,VNativeStruct & Object,const VFields & Fields,EValueJSONFormat Format)
```

AST · строки 1627–1668

```
1635 Объявляет — VEmergentType* EmergentType = Object.GetEmergentType();
1636 Объявляет — VShape* Shape = EmergentType->Shape.Get();
1637 Вызывает V_DIE_UNLESS(Shape != nullptr)
1638 Перебор — for (auto&& [FieldName, FieldValue, FieldValueDomain, bIsVar] : Fields)
1640   Объявляет — bool bFieldCreated = Wrapper.CreateField(Context, *FieldName);
1641   Вызывает V_DIE_UNLESS(bFieldCreated)
1642   Объявляет — const VShape::VEntry* Field = Shape->GetField(*FieldName);
1643   Вызывает V_DIE_UNLESS(Field != nullptr)
1644   Объявляет — FOpResult Result;
1645   Если (bIsVar && Field->Type == EFieldType::FVerseProperty)
1648     Объявляет — VRef& Var = VRef::New(Context, FieldValueDomain.Get());
1649     Вызывает Var.SetNonTransactionally(Context, FieldValue.Get())
1650     Записывает в Result значение Object.SetField<EWriteMode::NonTransactional>(Context, *FieldName, Var)
1652   Иначе
1654     Записывает в Result значение CVarUObjectLeniency.GetValueOnAnyThread() ? Object.SetField<EWriteMode::NonTransactional>(Context, *FieldName, FieldValue.Get()) : Object.SetField<EWriteMode::Transactional>(Context, *FieldName, FieldValue.Get())
1658   Если (!Result.IsReturn())
1660     Возвращает false
1663 Если (!Construct(Context, Class, Wrapper, Shape, Format))
1665   Возвращает false
1667 Возвращает true
```

<a id="sym-1249039"></a>

## Verse::SetFieldsAndConstruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1670 · function

```
AUTORTFM_DISABLE bool Verse::SetFieldsAndConstruct(FRunningContext Context,VClass & Class,VNativeConstructorWrapper & Wrapper,UObject * Object,const VFields & Fields,EValueJSONFormat Format)
```

AST · строки 1670–1732

```
1678 Объявляет — VShape* Shape = UVerseClass::GetShape(Context, Object->GetClass());
1679 Перебор — for (auto&& [FieldName, FieldValue, FieldValueDomain, bIsVar] : Fields)
1681   Объявляет — bool bFieldCreated = Wrapper.CreateField(Context, *FieldName);
1682   Вызывает V_DIE_UNLESS(bFieldCreated)
1683   Объявляет — const VShape::VEntry* Field = Shape->GetField(*FieldName);
1684   Вызывает V_DIE_UNLESS(Field)
1686   Выбор ветви — switch (Field->Type)
1688     Ветка EFieldType::FProperty
1689     Ветка EFieldType::FPropertyVar
1691       Объявляет — FOpResult Result = CVarUObjectLeniency.GetValueOnAnyThread() ? VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Object, Field->UProperty, FieldValue.Get()) : VNativeRef::Set<EWriteMode::Transactional>(Context, nullptr, Object, Field->UProperty, FieldValue.Get());
1694       Если (!Result.IsReturn())
1696         Возвращает false
1698       Выходит из ближайшего цикла или switch — break;
1700     Ветка EFieldType::FVerseProperty
1701       Если (bIsVar)
1703         Объявляет — VRef& Var = VRef::New(Context, FieldValueDomain.Get());
1704         Вызывает Var.SetNonTransactionally(Context, FieldValue.Get())
1705         Вызывает Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Object)->Set(Context, Var)
1707       Иначе
1709         Объявляет — Verse::VRestValue* DstValue = Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Object);
1710         Если (CVarUObjectLeniency.GetValueOnAnyThread())
1712           Вызывает DstValue->Set(Context, FieldValue.Get())
1714         Иначе
1716           Вызывает DstValue->SetTransactionally(Context, FieldValue.Get())
1719       Выходит из ближайшего цикла или switch — break;
1720     Ветка EFieldType::Offset
1721     Ветка EFieldType::Constant
1722     Ветка default
1723       Вызывает V_DIE("Cannot convert %s from JSON", *FieldName->AsString())
1724       Возвращает false
1727 Если (!Construct(Context, Class, Wrapper, Shape, Format))
1729   Возвращает false
1731 Возвращает true
```

<a id="sym-1249040"></a>

## Verse::VClass::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1734 · function

```
VValue Verse::VClass::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 1734–1872

```
1736 Если (VValue Result = Callback(Context, JsonValue, *this))
1738   Возвращает Result
1741 Если (Format == EValueJSONFormat::Persona && !EnumHasAllFlags(Flags, EFlags::PersonaConstructible))
1743   Возвращает {}
1746 Объявляет — bool bPersistence = Format == EValueJSONFormat::Persistence;
1748 Объявляет — VArchetype& ClassArchetype = GetArchetype();
1749 Если (bPersistence && !ClassArchetype.NextArchetype.IsUninitialized())
1752   Возвращает VValue()
1755 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
1756 Если (!JsonValue.TryGetObject(JsonObject))
1758   Возвращает VValue()
1761 Объявляет — TOptional<TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>> JsonValues;
1762 Если (bPersistence)
1764   Записывает в JsonValues значение MapFromPersistentJson(**JsonObject)
1766 Иначе
1768   Вызывает JsonValues.Emplace()
1769   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& KV : (*JsonObject)->Values)
1771     Вызывает JsonValues->Emplace(FString(KV.Key), KV.Value)
1774 Если (!JsonValues)
1776   Возвращает VValue()
1778 Объявляет — VFields Fields;
1779 Вызывает Fields.Reserve(ClassArchetype.NumEntries)
1781 Объявляет — int32 BaseIndex = 0;
1782 Объявляет — bool bFail = false;
1783 Вызывает WalkArchetypeFields(Context, *Archetype.Get(), *this, Archetype->NextArchetype.Get(Context).DynamicCast<VArchetype>(), BaseIndex, {}, [&](VArchetype::VEntry& Entry, int32, VClass& Class) { if (bFail || Fields.FindByPredicate([&Entry](const VField& Field) { return Field.Name == Entry.Name; })) { return; } FString PropName = bPersistence ? FString(Verse::Names::RemoveQualifier(Entry.Name->AsString())) : Entry.Name->AsString(); const TSharedPtr<FJsonValue>* FieldJsonValue = JsonValues->Find(FJsonObject::FStringType(PropName)); if (!FieldJsonValue) { if (Format == EValueJSONFormat::Persona && IsStruct()) { // does the VerseVM need this to fail? Or is that BPVM specific? bFail = true; } return; } if (Entry.Value.Get().IsCellOfType<VAccessor>()) { UE_LOGF(LogVerseVM, Warning, "`FromJSON` does not support constructing via accessors yet! Instead, set the member the accessor accesses."); bFail = true; return; } VType* FieldType = Entry.Type.Get().Follow().DynamicCast<VType>(); if (!FieldType) { bFail = true; return; } VValue FieldValue = FieldType->FromJSON(Context, **FieldJsonValue, Format, Callback); if (!FieldValue) { bFail = true; return; } Fields.Emplace(Entry.Name, TWriteBarrier<VValue>{Context, FieldValue}, TWriteBarrier<VValue>{}, Entry.IsVar()); })
1822 Если (bFail)
1824   Возвращает VValue()
1827 Объявляет — auto MakeObjectArchetype = [Context, &Fields]() -> VArchetype& { TArray<VArchetype::VEntry> Entries; Entries.Reserve(Fields.Num()); for (VField& Field : Fields) { Entries.Emplace(VArchetype::VEntry::ObjectField(Context, *Field.Name)); } return VArchetype::New(Context, VValue(), Entries); };
1837 Если (IsNativeRepresentation())
1839   Если (IsStruct())
1841     Объявляет — VNativeConstructorWrapper& Wrapper = NewNativeStruct(Context);
1842     Объявляет — VNativeStruct& Object = Wrapper.WrappedObject().StaticCast<VNativeStruct>();
1843     Если (!SetFieldsAndConstruct(Context, *this, Wrapper, Object, Fields, Format))
1845       Возвращает VValue()
1847     Возвращает Object
1849   Иначе
1851     Объявляет — FOpResult Result = NewUObject(Context, MakeObjectArchetype());
1852     Если (!Result.IsReturn())
1854       Возвращает VValue()
1856     Объявляет — VNativeConstructorWrapper& Wrapper = Result.Value.StaticCast<VNativeConstructorWrapper>();
1857     Объявляет — UObject* Object = Wrapper.WrappedObject().AsUObject();
1858     Если (!SetFieldsAndConstruct(Context, *this, Wrapper, Object, Fields, Format))
1860       Возвращает VValue()
1862     Возвращает Object
1866 Объявляет — VValueObject& Object = NewVObject(Context, MakeObjectArchetype());
1867 Если (!SetFieldsAndConstruct(Context, *this, Object, Fields, Format))
1869   Возвращает VValue()
1871 Возвращает Object
```

<a id="sym-1249041"></a>

## Verse::VClass::FromJSONImpl::__anon6b2233fd1302

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1784 · function

```
Verse::VClass::FromJSONImpl::__anon6b2233fd1302(VArchetype::VEntry& Entry, int32, VClass& Class)
```

Лямбда AST · строки 1784–1820

```
1784 Захват лямбды — [&]
1785 Если (bFail || Fields.FindByPredicate([&Entry](const VField& Field) { return Field.Name == Entry.Name; }))
1787   Завершает вызов без значения
1790 Объявляет — FString PropName = bPersistence ? FString(Verse::Names::RemoveQualifier(Entry.Name->AsString())) : Entry.Name->AsString();
1791 Объявляет — const TSharedPtr<FJsonValue>* FieldJsonValue = JsonValues->Find(FJsonObject::FStringType(PropName));
1792 Если (!FieldJsonValue)
1794   Если (Format == EValueJSONFormat::Persona && IsStruct())
1797     Записывает в bFail значение true
1799   Завершает вызов без значения
1801 Если (Entry.Value.Get().IsCellOfType<VAccessor>())
1803   Вызывает UE_LOGF(LogVerseVM, Warning, "`FromJSON` does not support constructing via accessors yet! Instead, set the member the accessor accesses.")
1804   Записывает в bFail значение true
1805   Завершает вызов без значения
1807 Объявляет — VType* FieldType = Entry.Type.Get().Follow().DynamicCast<VType>();
1808 Если (!FieldType)
1810   Записывает в bFail значение true
1811   Завершает вызов без значения
1813 Объявляет — VValue FieldValue = FieldType->FromJSON(Context, **FieldJsonValue, Format, Callback);
1814 Если (!FieldValue)
1816   Записывает в bFail значение true
1817   Завершает вызов без значения
1819 Вызывает Fields.Emplace(Entry.Name, TWriteBarrier<VValue>{Context, FieldValue}, TWriteBarrier<VValue>{}, Entry.IsVar())
```

<a id="sym-1249042"></a>

## Verse::VClass::FromJSONImpl::__anon6b2233fd1302::__anon6b2233fd1402

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1785 · function

```
Verse::VClass::FromJSONImpl::__anon6b2233fd1302::__anon6b2233fd1402(const VField& Field)
```

Лямбда AST · строки 1785–1785

```
1785 Захват лямбды — [&Entry]
1785 Возвращает Field.Name == Entry.Name
```

<a id="sym-1249043"></a>

## Verse::VClass::FromJSONImpl::__anon6b2233fd1502

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 1827 · function

```
VArchetype & Verse::VClass::FromJSONImpl::__anon6b2233fd1502()
```

Лямбда AST · строки 1827–1835

```
1827 Захват лямбды — [Context, &Fields]
1828 Объявляет — TArray<VArchetype::VEntry> Entries;
1829 Вызывает Entries.Reserve(Fields.Num())
1830 Перебор — for (VField& Field : Fields)
1832   Вызывает Entries.Emplace(VArchetype::VEntry::ObjectField(Context, *Field.Name))
1834 Возвращает VArchetype::New(Context, VValue(), Entries)
```

<a id="sym-1249044"></a>

## Verse::FCollectionCycleRequest::IsDone

Source/Runtime/CoreUObject/Private/VerseVM/VVMCollectionCycleRequest.cpp, строка 13 · function

```
bool Verse::FCollectionCycleRequest::IsDone() const
```

Результат определяет оператор >= для левого операнда FHeap::CompletedCycleVersion и правого операнда RequestedCycleVersion.

AST · строки 13–16

```
15 Возвращает FHeap::CompletedCycleVersion >= RequestedCycleVersion
```

<a id="sym-1249045"></a>

## Verse::FCollectionCycleRequest::Wait

Source/Runtime/CoreUObject/Private/VerseVM/VVMCollectionCycleRequest.cpp, строка 18 · function

```
void Verse::FCollectionCycleRequest::Wait(FIOContext Context) const
```

AST · строки 18–40

```
20 Объявляет — using namespace UE;
22 Если (FHeap::NormalizeWithoutThreadingAtCollectionStart())
24   Цикл с условием — while (FHeap::CompletedCycleVersion < RequestedCycleVersion)
26     Вызывает FHeap::RunCollectionCycle(Context)
29 Иначе
31   Объявляет — TUniqueLock Lock(FHeap::Mutex);
32   Вызывает UE_LOGF(LogVerseGC, Verbose, "Waiting for cycle %llu to finish", RequestedCycleVersion)
33   Вызывает FHeap::CheckCycleTriggerInvariants()
34   Цикл с условием — while (FHeap::CompletedCycleVersion < RequestedCycleVersion)
36     Вызывает FHeap::ConditionVariable.Wait(FHeap::Mutex)
38   Вызывает FHeap::CheckCycleTriggerInvariants()
```

<a id="sym-1249046"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogContentScope)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1249047"></a>

## verse::FContentScope::SetCreatorDebugName

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 15 · function

```
void verse::FContentScope::SetCreatorDebugName(const FStringView & InCreatorDebugName)
```

AST · строки 15–21

```
17 Объявляет — TStringBuilder<64> Builder;
18 Вызывает Builder.Append(InCreatorDebugName)
19 Вызывает Builder.Append(TEXT("_VerseContentScope"))
20 Записывает в CreatorDebugName значение FString(Builder)
```

<a id="sym-1249048"></a>

## verse::FContentScope::SetCreatorDebugNameFromObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 23 · function

```
void verse::FContentScope::SetCreatorDebugNameFromObject(const UObject * Object)
```

AST · строки 23–33

```
25 Если (Object)
27   Вызывает SetCreatorDebugName(Object->GetName())
29 Иначе
31   Записывает в CreatorDebugName значение TEXT("FContentScope")
```

<a id="sym-1249049"></a>

## verse::FContentScope::GetCreatorDebugName

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 35 · function

```
FString verse::FContentScope::GetCreatorDebugName() const
```

AST · строки 35–38

```
37 Возвращает CreatorDebugName
```

<a id="sym-1249050"></a>

## verse::FContentScopeGuard::FContentScopeGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 40 · function

```
verse::FContentScopeGuard::FContentScopeGuard(const TSharedRef<FContentScope> & Scope)
```

AST · строки 40–52

```
41 Инициализирует — : ContentScope(Scope)
43 Вызывает ensure(Scope->ShouldExecuteCodeWithThisScope())
45 Объявляет — FContentScopeGuard*& ActiveScopeGuard = GetActiveScopeGuard();
46 Записывает в Parent значение ActiveScopeGuard
47 Записывает в ActiveScopeGuard значение this
49 Вызывает UE::FScriptTimeLimiter::Get().StartTimer()
51 Вызывает UE_LOGF(LogContentScope, Verbose, "ContentScope: EnterGuard [%p] with parent [%p] for Scope [%p]: [%ls]", this, Parent, &Scope.Get(), *Scope->GetCreatorDebugName())
```

<a id="sym-1249051"></a>

## verse::FContentScopeGuard::~FContentScopeGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 54 · function

```
verse::FContentScopeGuard::~FContentScopeGuard()
```

AST · строки 54–79

```
56 Объявляет — FContentScopeGuard*& ActiveScopeGuard = GetActiveScopeGuard();
57 Если (!ensure(this == ActiveScopeGuard))
59   Завершает вызов без значения
62 Вызывает UE_LOGF(LogContentScope, Verbose, "ContentScope: ExitGuard [%p] with parent [%p] for Scope [%p]: [%ls]", this, Parent, &ContentScope.Get(), *ContentScope->GetCreatorDebugName())
64 Вызывает EnforceExecutionTime()
66 Записывает в ActiveScopeGuard значение Parent
67 Если (Parent == nullptr)
69   Перебор — for (TFunction<void()>& PendingOnInactiveCallback : PendingOnInactiveCallbacks)
71     Вызывает PendingOnInactiveCallback()
73   Вызывает PendingOnInactiveCallbacks.Empty()
76 Вызывает UE::FScriptTimeLimiter::Get().StopTimer()
78 Вызывает ensure(PendingOnInactiveCallbacks.Num() == 0)
```

<a id="sym-1249052"></a>

## verse::FContentScopeGuard::ScheduleTerminateContentScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 81 · function

```
void verse::FContentScopeGuard::ScheduleTerminateContentScope(TSharedRef<FContentScope> ContentScope)
```

AST · строки 81–86

```
83 Вызывает OnInactive([ContentScope] { ContentScope->Terminate(); })
```

<a id="sym-1249053"></a>

## verse::FContentScopeGuard::ScheduleTerminateContentScope::__anon50f4675c0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 83 · function

```
verse::FContentScopeGuard::ScheduleTerminateContentScope::__anon50f4675c0102
```

Лямбда AST · строки 83–85

```
83 Захват лямбды — [ContentScope]
84 Вызывает ContentScope->Terminate()
```

<a id="sym-1249054"></a>

## verse::FContentScopeGuard::OnInactive

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 88 · function

```
void verse::FContentScopeGuard::OnInactive(TFunction<void ()> && Callback)
```

AST · строки 88–98

```
90 Если (FContentScopeGuard* RootGuard = GetRootScopeGuard())
92   Вызывает RootGuard->PendingOnInactiveCallbacks.Add(MoveTemp(Callback))
94 Иначе
96   Вызывает Callback()
```

<a id="sym-1249055"></a>

## verse::FContentScopeGuard::EnforceExecutionTimeForActiveContentScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 100 · function

```
bool verse::FContentScopeGuard::EnforceExecutionTimeForActiveContentScope()
```

AST · строки 100–107

```
102 Если (FContentScopeGuard* ActiveScopeGuard = GetActiveScopeGuard())
104   Возвращает ActiveScopeGuard->EnforceExecutionTime()
106 Возвращает true
```

<a id="sym-1249056"></a>

## verse::FContentScopeGuard::GetActiveScopeGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 109 · function

```
FContentScopeGuard * & verse::FContentScopeGuard::GetActiveScopeGuard()
```

Границы Ctags · строки 109–113

```
111 Объявляет — thread_local FContentScopeGuard* ActiveScopeGuard = nullptr;
112 Возвращает ActiveScopeGuard
```

<a id="sym-1249057"></a>

## verse::FContentScopeGuard::GetRootScopeGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 115 · function

```
FContentScopeGuard * verse::FContentScopeGuard::GetRootScopeGuard()
```

AST · строки 115–123

```
117 Объявляет — FContentScopeGuard* Guard = nullptr;
118 Цикл — for (FContentScopeGuard* Current = GetActiveScopeGuard(); Current; Current = Current->Parent)
120   Записывает в Guard значение Current
122 Возвращает Guard
```

<a id="sym-1249058"></a>

## verse::FContentScopeGuard::EnforceExecutionTime

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 125 · function

```
bool verse::FContentScopeGuard::EnforceExecutionTime()
```

AST · строки 125–139

```
127 Ветка препроцессора — #if WITH_VERSE_BPVM
129   Если (!ContentScope->WasTerminated() && UE::FScriptTimeLimiter::Get().HasExceededTimeLimit())
131     Вызывает RAISE_VERSE_RUNTIME_ERROR_FORMAT( Verse::ERuntimeDiagnostic::ErrRuntime_ComputationLimitExceeded, TEXT("Script (%s) has exceeded its maximum running time. Possible infinite loop or excessive computation."), *ContentScope->GetCreatorDebugName())
135     Возвращает false
138 Возвращает true
```

<a id="sym-1249059"></a>

## verse::GetInstantiationOuter

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 141 · function

```
UObject * verse::GetInstantiationOuter()
```

AST · строки 141–153

```
143 Объявляет — UObject* Outer = Verse::FInstantiationScope::Context.Outer;
144 Если (!Outer && FContentScopeGuard::IsActive())
146   Записывает в Outer значение const_cast<UObject*>(FContentScopeGuard::GetActiveScope()->GetInstantiationOuter())
148 Если (!Outer)
150   Записывает в Outer значение GetTransientPackage()
152 Возвращает Outer
```

<a id="sym-1249060"></a>

## verse::GetInstantiationFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMContentScope.cpp, строка 155 · function

```
EObjectFlags verse::GetInstantiationFlags()
```

AST · строки 155–158

```
157 Возвращает Verse::FInstantiationScope::Context.Flags
```

<a id="sym-1249061"></a>

## Verse::FIOContext::DieIfInvariantsBroken

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 16 · function

```
void Verse::FIOContext::DieIfInvariantsBroken() const
```

AST · строки 16–20

```
18 Вызывает V_DIE_UNLESS(GetImpl()->IsLive())
19 Вызывает V_DIE_IF(GetImpl()->HasAccess())
```

<a id="sym-1249062"></a>

## Verse::FIOContext::PairHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 22 · function

```
void Verse::FIOContext::PairHandshake(FContext Context,TFunctionRef<void (FHandshakeContext)> HandshakeAction) const
```

AST · строки 22–27

```
24 Вызывает DieIfInvariantsBroken()
25 Вызывает GetImpl()->PairHandshake(Context.GetImpl(), HandshakeAction)
26 Вызывает DieIfInvariantsBroken()
```

<a id="sym-1249063"></a>

## Verse::FIOContext::SoftHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 29 · function

```
void Verse::FIOContext::SoftHandshake(TFunctionRef<void (FHandshakeContext)> HandshakeAction) const
```

AST · строки 29–34

```
31 Вызывает DieIfInvariantsBroken()
32 Вызывает GetImpl()->SoftHandshake(HandshakeAction)
33 Вызывает DieIfInvariantsBroken()
```

<a id="sym-1249064"></a>

## Verse::FIOContext::StopTheWorld

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 37 · function

```
FStoppedWorld Verse::FIOContext::StopTheWorld() const
```

AST · строки 37–41

```
39 Вызывает DieIfInvariantsBroken()
40 Возвращает GetImpl()->StopTheWorld()
```

<a id="sym-1249065"></a>

## Verse::FIOContext::HardHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 44 · function

```
void Verse::FIOContext::HardHandshake(TFunctionRef<void (FHardHandshakeContext)> HandshakeAction) const
```

AST · строки 44–49

```
46 Вызывает DieIfInvariantsBroken()
47 Вызывает GetImpl()->HardHandshake(HandshakeAction)
48 Вызывает DieIfInvariantsBroken()
```

<a id="sym-1249066"></a>

## Verse::FHandshakeContext::RequestStop

Source/Runtime/CoreUObject/Private/VerseVM/VVMContext.cpp, строка 51 · function

```
FStopRequest Verse::FHandshakeContext::RequestStop() const
```

AST · строки 51–55

```
53 Вызывает GetImpl()->RequestStop()
54 Возвращает FStopRequest(*this)
```

<a id="sym-1249067"></a>

## Verse::FContextImpl::GetCurrentImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 41 · function

```
FContextImpl * Verse::FContextImpl::GetCurrentImpl()
```

Возвращает результат CurrentThreadContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает CurrentThreadContext.Get()
```

<a id="sym-1249068"></a>

## Verse::FContextImpl::EnterConservativeStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 46 · function

```
FORCENOINLINE void Verse::FContextImpl::EnterConservativeStack(TFunctionRef<void ()> Func)
```

AST · строки 46–59

```
48 Вызывает check(!InConservativeStack())
51 Вызывает check(HasAccess())
52 Объявляет — FConservativeStackEntryFrame Frame;
53 Записывает в Frame.ExitFrame значение TopExitFrame
54 Записывает в TopEntryFrame значение &Frame
55 Вызывает Func()
56 Вызывает check(TopEntryFrame == &Frame)
57 Вызывает check(TopExitFrame == Frame.ExitFrame)
58 Записывает в TopEntryFrame значение TopExitFrame ? TopExitFrame->EntryFrame : nullptr
```

<a id="sym-1249069"></a>

## Verse::FContextImpl::ExitConservativeStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 61 · function

```
FORCENOINLINE void Verse::FContextImpl::ExitConservativeStack(TFunctionRef<void ()> Func)
```

AST · строки 61–81

```
63 Вызывает check(TopEntryFrame)
64 Вызывает check(InConservativeStack())
65 Вызывает check(HasAccess())
66 Объявляет — FConservativeStackExitFrameWithJmpBuf Frame;
67 Ветка препроцессора — #if PLATFORM_WINDOWS
68   Операция — #pragma warning(push)
69   Операция — #pragma warning(disable : 4611)
70   Вызывает setjmp(Frame.JmpBuf)
71   Операция — #pragma warning(pop)
72   Ветка препроцессора — #else
73     Вызывает _setjmp(Frame.JmpBuf)
75 Записывает в Frame.EntryFrame значение TopEntryFrame
76 Записывает в TopExitFrame значение &Frame
77 Вызывает Func()
78 Вызывает check(TopExitFrame == &Frame)
79 Вызывает check(TopEntryFrame == Frame.EntryFrame)
80 Записывает в TopExitFrame значение TopEntryFrame->ExitFrame
```

<a id="sym-1249070"></a>

## Verse::FContextImpl::FContextImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 83 · function

```
Verse::FContextImpl::FContextImpl()
```

AST · строки 83–142

```
87 Объявляет — TArray<size_t> FastAllocatorSizes = { 16, 16, 32, 48, 64, 80, 96, 128, 128, 160, 160, 192, 192, 224, 224, 256, 256, 304, 304, 304, 352, 352, 352, 416, 416, 416, 416};
116 Объявляет — auto InitializeFastAllocators = [&FastAllocatorSizes](FastAllocatorArray& Allocators, FSubspace* Subspace) { V_DIE_UNLESS(FastAllocatorSizes.Num() == Allocators.size()); size_t LastSizeByIndex = 0; size_t LastSizeByTable = 0; for (size_t Index = 0; Index < Allocators.size(); ++Index) { size_t SizeByIndex = Index << VERSE_HEAP_MIN_ALIGN_SHIFT; V_DIE_UNLESS(SizeByIndex <= FastAllocatorSizes[Index]); if (FastAllocatorSizes[Index] != LastSizeByTable) { // Make sure that the sizes aren't unnecessarily sloppy. In particular, an allocator at a particular index should only point // to a size that is larger than that index if there is also some larger index that matches that size exactly. check(LastSizeByIndex == LastSizeByTable); } LastSizeByIndex = SizeByIndex; LastSizeByTable = FastAllocatorSizes[Index]; Allocators[Index].Initialize(Subspace, FastAllocatorSizes[Index]); } };
140 Вызывает InitializeFastAllocators(FastSpaceAllocators, FHeap::FastSpace)
141 Вызывает InitializeFastAllocators(AuxSpaceAllocators, FHeap::AuxSpace)
```

<a id="sym-1249071"></a>

## Verse::FContextImpl::FContextImpl::__anon58da745e0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 116 · function

```
Verse::FContextImpl::FContextImpl::__anon58da745e0102(FastAllocatorArray& Allocators, FSubspace* Subspace)
```

Лямбда AST · строки 116–138

```
116 Захват лямбды — [&FastAllocatorSizes]
117 Вызывает V_DIE_UNLESS(FastAllocatorSizes.Num() == Allocators.size())
119 Объявляет — size_t LastSizeByIndex = 0;
120 Объявляет — size_t LastSizeByTable = 0;
121 Цикл — for (size_t Index = 0; Index < Allocators.size(); ++Index)
123   Объявляет — size_t SizeByIndex = Index << VERSE_HEAP_MIN_ALIGN_SHIFT;
124   Вызывает V_DIE_UNLESS(SizeByIndex <= FastAllocatorSizes[Index])
126   Если (FastAllocatorSizes[Index] != LastSizeByTable)
130     Вызывает check(LastSizeByIndex == LastSizeByTable)
133   Записывает в LastSizeByIndex значение SizeByIndex
134   Записывает в LastSizeByTable значение FastAllocatorSizes[Index]
136   Вызывает Allocators[Index].Initialize(Subspace, FastAllocatorSizes[Index])
```

<a id="sym-1249072"></a>

## Verse::FContextImpl::~FContextImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 144 · function

```
Verse::FContextImpl::~FContextImpl()
```

Передаёт управление V_DIE_IF_MSG с аргументами bGTrue, "Contexts should be pooled, never destroyed". Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает V_DIE_IF_MSG(bGTrue, "Contexts should be pooled, never destroyed")
```

<a id="sym-1249073"></a>

## Verse::FContextImpl::ValidateUnclaimedContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 149 · function

```
void Verse::FContextImpl::ValidateUnclaimedContext()
```

AST · строки 149–156

```
151 Вызывает V_DIE_IF(LifecycleState == EContextLifecycleState::LiveAndInUse)
152 Вызывает V_DIE_IF(bUsesManualStackScanning)
153 Вызывает V_DIE_IF(ManualStackScanRequested())
154 Вызывает V_DIE_IF(bIsInManuallyEmptyStack)
155 Вызывает ValidateContextHasEmptyStack()
```

<a id="sym-1249074"></a>

## Verse::FContextImpl::ValidateContextHasEmptyStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 158 · function

```
void Verse::FContextImpl::ValidateContextHasEmptyStack()
```

AST · строки 158–164

```
160 Вызывает V_DIE_IF(HasAccess())
161 Вызывает V_DIE_IF(TopEntryFrame)
162 Вызывает V_DIE_IF(TopExitFrame)
163 Вызывает V_DIE_IF(State & HasAccessBit)
```

<a id="sym-1249075"></a>

## Verse::FContextImpl::ClaimOrAllocateContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 166 · function

```
FContextImpl * Verse::FContextImpl::ClaimOrAllocateContext(EContextHeapRole HeapRole)
```

AST · строки 166–214

```
168 Объявляет — using namespace UE;
169 Объявляет — FContextImpl* Result;
170 Записывает в Result значение CurrentThreadContext.Get()
171 Объявляет — auto ApplyDebuggingBits = [](FContextImpl* Context) { if (GetDebugger() && GetDebugger()->HasConnectedClient()) { Context->State |= HasDebuggerBit; } };
178 Если (Result)
180   Объявляет — TUniqueLock StateLock(Result->StateMutex);
181   Вызывает Result->ValidateUnclaimedContext()
182   Вызывает V_DIE_UNLESS(Result->LifecycleState == EContextLifecycleState::LiveButUnused)
183   Вызывает V_DIE_UNLESS(Result->HeapRole == HeapRole)
184   Записывает в Result->LifecycleState значение EContextLifecycleState::LiveAndInUse
185   Вызывает ApplyDebuggingBits(Result)
187 Иначе
189   Объявляет — TUniqueLock StopTheWorldLock(StoppedWorldMutex);
190   Объявляет — TUniqueLock CreationLock(ContextCreationMutex);
191   Объявляет — TUniqueLock Lock(LiveAndFreeContextsMutex);
192   Если (FreeContexts->IsEmpty())
194     Записывает в Result значение new FContextImpl()
196   Иначе
198     Записывает в Result значение FreeContexts->Pop()
200   Вызывает Result->ValidateUnclaimedContext()
202   Объявляет — TUniqueLock StateLock(Result->StateMutex);
203   Вызывает V_DIE_UNLESS(Result->LifecycleState == EContextLifecycleState::Free)
204   Записывает в Result->LifecycleState значение EContextLifecycleState::LiveAndInUse
205   Записывает в Result->ThreadLocalCacheNode значение verse_heap_get_thread_local_cache_node()
206   Записывает в Result->ThreadLocalCacheNodeVersion значение pas_thread_local_cache_node_version(Result->ThreadLocalCacheNode)
207   Записывает в Result->HeapRole значение HeapRole
208   Вызывает ApplyDebuggingBits(Result)
210   Вызывает LiveContexts->Add(Result)
211   Вызывает CurrentThreadContext.Set(Result)
213 Возвращает Result
```

<a id="sym-1249076"></a>

## Verse::FContextImpl::ClaimOrAllocateContext::__anon58da745e0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 171 · function

```
Verse::FContextImpl::ClaimOrAllocateContext::__anon58da745e0202(FContextImpl* Context)
```

Лямбда AST · строки 171–176

```
171 Захват лямбды — []
172 Если (GetDebugger() && GetDebugger()->HasConnectedClient())
174   Обновляет Context->State операцией |= с HasDebuggerBit
```

<a id="sym-1249077"></a>

## Verse::FContextImpl::ReleaseContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 216 · function

```
void Verse::FContextImpl::ReleaseContext()
```

AST · строки 216–231

```
218 Объявляет — using namespace UE;
219 Объявляет — TUniqueLock StateLock(StateMutex);
220 Вызывает V_DIE_UNLESS(LifecycleState == EContextLifecycleState::LiveAndInUse)
221 Вызывает V_DIE_UNLESS(CurrentThreadContext.Get() == this)
222 Если (ManualStackScanRequested())
224   Вызывает ClearManualStackScanRequestWhileHoldingLock()
225   Вызывает V_DIE_IF(ManualStackScanRequested())
227 Вызывает ValidateContextHasEmptyStack()
228 Записывает в LifecycleState значение EContextLifecycleState::LiveButUnused
229 Записывает в bUsesManualStackScanning значение false
230 Записывает в bIsInManuallyEmptyStack значение false
```

<a id="sym-1249078"></a>

## Verse::FContextImpl::FreeContextDueToThreadDeath

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 233 · function

```
void Verse::FContextImpl::FreeContextDueToThreadDeath()
```

AST · строки 233–251

```
235 Объявляет — using namespace UE;
236 Вызывает ValidateUnclaimedContext()
237 Объявляет — TUniqueLock Lock(LiveAndFreeContextsMutex);
239 Объявляет — TUniqueLock StateLock(StateMutex);
240 Вызывает V_DIE_UNLESS(LifecycleState == EContextLifecycleState::LiveButUnused)
243 Вызывает StopAllocators()
244 Записывает в LifecycleState значение EContextLifecycleState::Free
245 Записывает в ThreadLocalCacheNode значение nullptr
246 Записывает в ThreadLocalCacheNodeVersion значение 0
247 Вызывает StopComputationWatchdog()
249 Вызывает LiveContexts->Remove(this)
250 Вызывает FreeContexts->Push(this)
```

<a id="sym-1249079"></a>

## Verse::FContextImpl::RequestHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 253 · function

```
void Verse::FContextImpl::RequestHandshake(TUniqueFunction<void (FHandshakeContext)> && HandshakeAction)
```

AST · строки 253–268

```
255 Объявляет — using namespace UE;
256 Вызывает V_DIE_UNLESS(HandshakeMutex.IsLocked())
257 Объявляет — TUniqueLock Lock(StateMutex);
258 Вызывает V_DIE_IF(State & HandshakeRequestedBit)
259 Обновляет State операцией |= с HandshakeRequestedBit
261 Записывает в RequestedHandshakeAction значение MoveTemp(HandshakeAction)
```

<a id="sym-1249080"></a>

## Verse::FContextImpl::AttemptHandshakeAcknowledgement

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 270 · function

```
bool Verse::FContextImpl::AttemptHandshakeAcknowledgement()
```

AST · строки 270–289

```
272 Объявляет — using namespace UE;
273 Вызывает V_DIE_UNLESS(HandshakeMutex.IsLocked())
274 Объявляет — TUniqueLock Lock(StateMutex);
275 Если (State & HandshakeRequestedBit)
278   Если (State & HasAccessBit)
280     Возвращает false
282   Иначе
284     Вызывает AcknowledgeHandshakeRequestWhileHoldingLock()
287 Вызывает V_DIE_IF(State & HandshakeRequestedBit)
288 Возвращает true
```

<a id="sym-1249081"></a>

## Verse::FContextImpl::WaitForHandshakeAcknowledgement

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 291 · function

```
void Verse::FContextImpl::WaitForHandshakeAcknowledgement()
```

AST · строки 291–312

```
293 Объявляет — using namespace UE;
294 Вызывает V_DIE_UNLESS(HandshakeMutex.IsLocked())
295 Объявляет — TUniqueLock Lock(StateMutex);
296 Если (State & HandshakeRequestedBit)
299   Если (State & HasAccessBit)
301     Цикл с условием — while (State & HandshakeRequestedBit)
303       Вызывает StateConditionVariable.Wait(StateMutex)
306   Иначе
308     Вызывает AcknowledgeHandshakeRequestWhileHoldingLock()
311 Вызывает V_DIE_IF(State & HandshakeRequestedBit)
```

<a id="sym-1249082"></a>

## Verse::FContextImpl::AcknowledgeHandshakeRequest

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 314 · function

```
void Verse::FContextImpl::AcknowledgeHandshakeRequest()
```

AST · строки 314–319

```
316 Объявляет — using namespace UE;
317 Объявляет — TUniqueLock Lock(StateMutex);
318 Вызывает AcknowledgeHandshakeRequestWhileHoldingLock()
```

<a id="sym-1249083"></a>

## Verse::FContextImpl::AcknowledgeHandshakeRequestWhileHoldingLock

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 321 · function

```
void Verse::FContextImpl::AcknowledgeHandshakeRequestWhileHoldingLock()
```

AST · строки 321–339

```
323 Объявляет — using namespace UE;
324 Вызывает V_DIE_UNLESS(StateMutex.IsLocked())
325 Если (State & HandshakeRequestedBit)
327   Вызывает V_DIE_UNLESS(HandshakeMutex.IsLocked())
328   Объявляет — TUniqueFunction<void(FHandshakeContext)> HandshakeAction = MoveTemp(RequestedHandshakeAction);
329   Вызывает V_DIE_UNLESS(HandshakeAction)
330   Вызывает V_DIE_IF(RequestedHandshakeAction)
332   Вызывает HandshakeAction(FHandshakeContext(this))
336   Обновляет State операцией &= с ~HandshakeRequestedBit
337   Вызывает StateConditionVariable.NotifyAll()
```

<a id="sym-1249084"></a>

## Verse::FContextImpl::SetIsInManuallyEmptyStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 341 · function

```
void Verse::FContextImpl::SetIsInManuallyEmptyStack(bool bInIsInManuallyEmptyStack)
```

AST · строки 341–352

```
343 Объявляет — using namespace UE;
344 Вызывает V_DIE_UNLESS(bUsesManualStackScanning)
345 Объявляет — TUniqueLock Lock(StateMutex);
346 Вызывает V_DIE_IF(bManualStackScanRequested && bIsInManuallyEmptyStack)
347 Записывает в bIsInManuallyEmptyStack значение bInIsInManuallyEmptyStack
348 Если (bIsInManuallyEmptyStack && bManualStackScanRequested)
350   Вызывает ClearManualStackScanRequestWhileHoldingLock()
```

<a id="sym-1249085"></a>

## Verse::FContextImpl::ClearManualStackScanRequest

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 354 · function

```
void Verse::FContextImpl::ClearManualStackScanRequest()
```

AST · строки 354–363

```
356 Объявляет — using namespace UE;
357 Вызывает V_DIE_UNLESS(bUsesManualStackScanning)
358 Если (bManualStackScanRequested)
360   Объявляет — TUniqueLock Lock(StateMutex);
361   Вызывает ClearManualStackScanRequestWhileHoldingLock()
```

<a id="sym-1249086"></a>

## Verse::FContextImpl::ClearManualStackScanRequestWhileHoldingLock

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 365 · function

```
void Verse::FContextImpl::ClearManualStackScanRequestWhileHoldingLock()
```

AST · строки 365–386

```
367 Объявляет — using namespace UE;
368 Вызывает V_DIE_UNLESS(bUsesManualStackScanning)
369 Вызывает V_DIE_UNLESS(StateMutex.IsLocked())
370 Если (bManualStackScanRequested)
372   Объявляет — TUniqueLock Lock(FHeap::Mutex);
373   Вызывает V_DIE_UNLESS(FHeap::NumThreadsToScanStackManually)
374   Вызывает V_DIE_UNLESS(bManualStackScanRequested)
377   Вызывает FHeap::MarkStack->Append(MoveTemp(MarkStack))
379   Операция — FHeap::NumThreadsToScanStackManually--
380   Записывает в bManualStackScanRequested значение false
381   Если (!FHeap::NumThreadsToScanStackManually)
383     Вызывает FHeap::ConditionVariable.NotifyAll()
```

<a id="sym-1249087"></a>

## Verse::FContextImpl::RequestStop

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 388 · function

```
void Verse::FContextImpl::RequestStop()
```

AST · строки 388–394

```
390 Объявляет — using namespace UE;
391 Объявляет — TUniqueLock Lock(StateMutex);
392 Операция — StopRequestCount++
393 Обновляет State операцией |= с StopRequestedBit
```

<a id="sym-1249088"></a>

## Verse::FContextImpl::WaitForStop

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 396 · function

```
void Verse::FContextImpl::WaitForStop()
```

AST · строки 396–406

```
398 Объявляет — using namespace UE;
399 Объявляет — TUniqueLock Lock(StateMutex);
400 Вызывает V_DIE_UNLESS(State & StopRequestedBit)
401 Вызывает V_DIE_UNLESS(StopRequestCount)
402 Цикл с условием — while (State & HasAccessBit)
404   Вызывает StateConditionVariable.Wait(StateMutex)
```

<a id="sym-1249089"></a>

## Verse::FContextImpl::CancelStop

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 408 · function

```
void Verse::FContextImpl::CancelStop()
```

AST · строки 408–420

```
410 Объявляет — using namespace UE;
411 Объявляет — TUniqueLock Lock(StateMutex);
412 Вызывает V_DIE_UNLESS(State & StopRequestedBit)
413 Вызывает V_DIE_UNLESS(StopRequestCount)
414 Операция — StopRequestCount--
415 Если (!StopRequestCount)
417   Обновляет State операцией &= с ~StopRequestedBit
419 Вызывает StateConditionVariable.NotifyAll()
```

<a id="sym-1249090"></a>

## Verse::FContextImpl::RequestRuntimeError

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 422 · function

```
void Verse::FContextImpl::RequestRuntimeError()
```

AST · строки 422–427

```
424 Объявляет — using namespace UE;
425 Объявляет — TUniqueLock Lock(StateMutex);
426 Обновляет State операцией |= с RuntimeErrorRequestedBit
```

<a id="sym-1249091"></a>

## Verse::FContextImpl::ClearRuntimeErrorRequest

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 429 · function

```
void Verse::FContextImpl::ClearRuntimeErrorRequest()
```

AST · строки 429–434

```
431 Объявляет — using namespace UE;
432 Объявляет — TUniqueLock Lock(StateMutex);
433 Обновляет State операцией &= с ~RuntimeErrorRequestedBit
```

<a id="sym-1249092"></a>

## Verse::FContextImpl::PairHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 436 · function

```
void Verse::FContextImpl::PairHandshake(FContextImpl * TargetContext,TFunctionRef<void (FHandshakeContext)> HandshakeAction)
```

AST · строки 436–445

```
438 Объявляет — using namespace UE;
439 Вызывает V_DIE_IF(State & HasAccessBit)
440 Объявляет — TUniqueLock Lock(TargetContext->HandshakeMutex);
441 Вызывает TargetContext->RequestHandshake([HandshakeAction](FHandshakeContext Context) { HandshakeAction(Context); })
444 Вызывает TargetContext->WaitForHandshakeAcknowledgement()
```

<a id="sym-1249093"></a>

## Verse::FContextImpl::PairHandshake::__anon58da745e0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 441 · function

```
Verse::FContextImpl::PairHandshake::__anon58da745e0302(FHandshakeContext Context)
```

Лямбда AST · строки 441–443

```
441 Захват лямбды — [HandshakeAction]
442 Вызывает HandshakeAction(Context)
```

<a id="sym-1249094"></a>

## Verse::FContextImpl::SoftHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 447 · function

```
void Verse::FContextImpl::SoftHandshake(TFunctionRef<void (FHandshakeContext)> HandshakeAction)
```

AST · строки 447–511

```
449 Объявляет — using namespace UE;
450 Вызывает V_DIE_IF(State & HasAccessBit)
451 Объявляет — TUniqueLock CreationLock(ContextCreationMutex);
453 Объявляет — TSet<FContextImpl*> Contexts;
455 Объявляет — TUniqueLock Lock(LiveAndFreeContextsMutex);
456 Записывает в Contexts значение *LiveContexts
458 Объявляет — TArray<FMutex*> HandshakeMutexes;
459 Перебор — for (FContextImpl* Context : Contexts)
461   Вызывает HandshakeMutexes.Push(&Context->HandshakeMutex)
464 Объявляет — TMultiUniqueLock<FMutex> HandshakeLock(MoveTemp(HandshakeMutexes));
474 Перебор — for (FContextImpl* Context : Contexts)
479   Вызывает Context->RequestHandshake([HandshakeAction](FHandshakeContext Context) { HandshakeAction(Context); })
487 Объявляет — TArray<FContextImpl*> ContextsToRemove;
488 Тело цикла — do
490   Вызывает ContextsToRemove.Reset()
491   Перебор — for (FContextImpl* Context : Contexts)
493     Если (Context->AttemptHandshakeAcknowledgement())
495       Вызывает ContextsToRemove.Push(Context)
498   Перебор — for (FContextImpl* Context : ContextsToRemove)
500     Вызывает Contexts.Remove(Context)
488 Условие продолжения — (!ContextsToRemove.IsEmpty())
507 Перебор — for (FContextImpl* Context : Contexts)
509   Вызывает Context->WaitForHandshakeAcknowledgement()
```

<a id="sym-1249095"></a>

## Verse::FContextImpl::SoftHandshake::__anon58da745e0402

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 479 · function

```
Verse::FContextImpl::SoftHandshake::__anon58da745e0402(FHandshakeContext Context)
```

Лямбда AST · строки 479–481

```
479 Захват лямбды — [HandshakeAction]
480 Вызывает HandshakeAction(Context)
```

<a id="sym-1249096"></a>

## Verse::FContextImpl::StopTheWorld

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 513 · function

```
FStoppedWorld Verse::FContextImpl::StopTheWorld()
```

AST · строки 513–543

```
515 Объявляет — using namespace UE;
516 Вызывает V_DIE_IF(State & HasAccessBit)
518 Вызывает StoppedWorldMutex.Lock()
520 Объявляет — TUniqueLock CreationLock(ContextCreationMutex);
522 Объявляет — TSet<FContextImpl*> Contexts;
524 Объявляет — TUniqueLock Lock(LiveAndFreeContextsMutex);
525 Записывает в Contexts значение *LiveContexts
528 Объявляет — FStoppedWorld Result;
529 Записывает в Result.bHoldingStoppedWorldMutex значение true
530 Перебор — for (FContextImpl* Context : Contexts)
532   Если (Context != this)
534     Вызывает Result.Contexts.Push(FAccessContext(Context, EIsInHandshake::Yes))
535     Вызывает Context->RequestStop()
538 Перебор — for (FAccessContext Context : Result.Contexts)
540   Вызывает Context.GetImpl()->WaitForStop()
542 Возвращает Result
```

<a id="sym-1249097"></a>

## Verse::FContextImpl::HardHandshake

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 545 · function

```
void Verse::FContextImpl::HardHandshake(TFunctionRef<void (FHardHandshakeContext)> HandshakeAction)
```

AST · строки 545–550

```
547 Объявляет — FStoppedWorld StoppedWorld = StopTheWorld();
548 Вызывает HandshakeAction(FHardHandshakeContext(this, &StoppedWorld))
549 Вызывает StoppedWorld.CancelStop()
```

<a id="sym-1249098"></a>

## Verse::FContextImpl::StopAllocators

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 552 · function

```
void Verse::FContextImpl::StopAllocators()
```

AST · строки 552–571

```
554 Вызывает V_DIE_UNLESS(StateMutex.IsLocked())
555 Если (IsLive())
557   Перебор — for (FLocalAllocator& Allocator : FastSpaceAllocators)
559     Вызывает Allocator.Stop()
562   Перебор — for (FLocalAllocator& Allocator : AuxSpaceAllocators)
564     Вызывает Allocator.Stop()
567   Вызывает V_DIE_UNLESS(ThreadLocalCacheNode)
568   Вызывает V_DIE_UNLESS(ThreadLocalCacheNodeVersion)
569   Вызывает verse_heap_thread_local_cache_node_stop_local_allocators(ThreadLocalCacheNode, ThreadLocalCacheNodeVersion)
```

<a id="sym-1249099"></a>

## Verse::FContextImpl::MarkConservativeStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 573 · function

```
V_NO_SANITIZE_ADDRESS void Verse::FContextImpl::MarkConservativeStack()
```

AST · строки 573–638

```
579 Вызывает V_DIE_IF(InConservativeStack())
580 Объявляет — size_t NumMarkedBefore = MarkStack.Num();
581 Объявляет — FConservativeStackExitFrame* ExitFrame = TopExitFrame;
582 Цикл с условием — while (ExitFrame)
584   Объявляет — FConservativeStackEntryFrame* EntryFrame = ExitFrame->EntryFrame;
585   Вызывает V_DIE_UNLESS(EntryFrame)
586   Вызывает V_DIE_UNLESS(reinterpret_cast<void*>(EntryFrame) > reinterpret_cast<void*>(ExitFrame))
588   Объявляет — uintptr_t* Begin = reinterpret_cast<uintptr_t*>(ExitFrame + 1);
589   Объявляет — uintptr_t* End = reinterpret_cast<uintptr_t*>(EntryFrame);
591   Цикл — for (uintptr_t* Ptr = Begin; Ptr < End; ++Ptr)
593     Объявляет — uintptr_t Value = *Ptr;
595     Если (uintptr_t CellBase = verse_heap_find_allocated_object_start(Value))
618       Если (reinterpret_cast<FSubspace*>(verse_heap_get_heap(CellBase)) == FHeap::AuxSpace)
620         Вызывает MarkStack.FencedMarkAuxNonNull(reinterpret_cast<void*>(CellBase))
622       Иначе
624         Вызывает MarkStack.FencedMarkNonNull(reinterpret_cast<VCell*>(CellBase))
629   Записывает в ExitFrame значение EntryFrame->ExitFrame
632 Объявляет — size_t NumMarkedAfter = MarkStack.Num();
633 Объявляет — size_t NumMarked = NumMarkedAfter - NumMarkedBefore;
634 Если (NumMarked)
636   Вызывает UE_LOGF(LogVerseGC, Verbose, "Conservatively marked %zu cells in %p", NumMarked, this)
```

<a id="sym-1249100"></a>

## Verse::FContextImpl::MarkReferencedCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 640 · function

```
void Verse::FContextImpl::MarkReferencedCells()
```

AST · строки 640–646

```
642 Ветка препроцессора — #if WITH_EDITORONLY_DATA
643   Вызывает MarkStack.Mark(CellToPackage)
644   Вызывает MarkStack.Mark(CurrentPackage)
```

<a id="sym-1249101"></a>

## Verse::FContextImpl::AcquireAccessSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 648 · function

```
void Verse::FContextImpl::AcquireAccessSlow()
```

AST · строки 648–686

```
650 Объявляет — using namespace UE;
651 Вызывает V_DIE_IF(InConservativeStack())
652 Цикл — for (;;)
654   Объявляет — TState OldState = State;
655   Вызывает V_DIE_IF(OldState & HasAccessBit)
656   Если (OldState & HandshakeRequestedBit)
658     Вызывает AcknowledgeHandshakeRequest()
660   Иначе
660     Если (OldState & StopRequestedBit)
662       Объявляет — TUniqueLock Lock(StateMutex);
663       Цикл с условием — while (StopRequestCount)
666         Вызывает V_DIE_UNLESS(State & StopRequestedBit)
667         Вызывает StateConditionVariable.Wait(StateMutex)
671       Вызывает V_DIE_IF(State & StopRequestedBit)
673     Иначе
675       Объявляет — TState NewState = OldState | HasAccessBit;
676       Вызывает V_DIE_IF(OldState & HandshakeRequestedBit)
677       Вызывает V_DIE_IF(OldState & StopRequestedBit)
678       Вызывает V_DIE_IF(NewState & HandshakeRequestedBit)
679       Вызывает V_DIE_IF(NewState & StopRequestedBit)
680       Если (State.compare_exchange_weak(OldState, NewState))
682         Завершает вызов без значения
```

<a id="sym-1249102"></a>

## Verse::FContextImpl::RelinquishAccessSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 688 · function

```
void Verse::FContextImpl::RelinquishAccessSlow()
```

AST · строки 688–730

```
690 Объявляет — using namespace UE;
691 Вызывает V_DIE_IF(InConservativeStack())
692 Цикл — for (;;)
694   Объявляет — TState OldState = State;
695   Вызывает V_DIE_UNLESS(OldState & HasAccessBit)
696   Если (OldState & HandshakeRequestedBit)
698     Вызывает AcknowledgeHandshakeRequest()
700   Иначе
700     Если (OldState & StopRequestedBit)
702       Объявляет — TUniqueLock Lock(StateMutex);
703       Если (!(State & HandshakeRequestedBit) && (State & StopRequestedBit))
705         Вызывает V_DIE_UNLESS(StopRequestCount)
706         Вызывает StateConditionVariable.NotifyAll()
708         Вызывает V_DIE_IF(State & HandshakeRequestedBit)
709         Вызывает V_DIE_UNLESS(State & StopRequestedBit)
710         Вызывает V_DIE_UNLESS(StopRequestCount)
711         Вызывает V_DIE_UNLESS(State & HasAccessBit)
713         Обновляет State операцией &= с ~HasAccessBit
714         Завершает вызов без значения
717     Иначе
719       Объявляет — TState NewState = OldState & ~HasAccessBit;
720       Вызывает V_DIE_IF(OldState & HandshakeRequestedBit)
721       Вызывает V_DIE_IF(OldState & StopRequestedBit)
722       Вызывает V_DIE_IF(NewState & HandshakeRequestedBit)
723       Вызывает V_DIE_IF(NewState & StopRequestedBit)
724       Если (State.compare_exchange_weak(OldState, NewState))
726         Завершает вызов без значения
```

<a id="sym-1249103"></a>

## Verse::FContextImpl::CheckForHandshakeSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 732 · function

```
void Verse::FContextImpl::CheckForHandshakeSlow()
```

AST · строки 732–756

```
734 Вызывает V_DIE_UNLESS(State & HasAccessBit)
736 Объявляет — auto Check = [this]() { if (State & HandshakeRequestedBit) { AcknowledgeHandshakeRequest(); } if (State & StopRequestedBit) { RelinquishAccess(); AcquireAccess(); } };
748 Если (InConservativeStack())
750   Вызывает ExitConservativeStack(Check)
752 Иначе
754   Вызывает Check()
```

<a id="sym-1249104"></a>

## Verse::FContextImpl::CheckForHandshakeSlow::__anon58da745e0502

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 736 · function

```
Verse::FContextImpl::CheckForHandshakeSlow::__anon58da745e0502()
```

Лямбда AST · строки 736–746

```
736 Захват лямбды — [this]
737 Если (State & HandshakeRequestedBit)
739   Вызывает AcknowledgeHandshakeRequest()
741 Если (State & StopRequestedBit)
743   Вызывает RelinquishAccess()
744   Вызывает AcquireAccess()
```

<a id="sym-1249105"></a>

## Verse::FContextImpl::RunWeakReadBarrierNonNullSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 758 · function

```
VCell * Verse::FContextImpl::RunWeakReadBarrierNonNullSlow(VCell * Cell)
```

AST · строки 758–767

```
760 Вызывает V_DIE_UNLESS(Cell)
762 Если (FHeap::IsMarked(Cell))
764   Возвращает Cell
766 Возвращает RunWeakReadBarrierUnmarkedWhenActive(Cell, [this](const VCell* Cell) { MarkStack.MarkNonNull(Cell); })
```

<a id="sym-1249106"></a>

## Verse::FContextImpl::RunWeakReadBarrierNonNullSlow::__anon58da745e0602

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 766 · function

```
Verse::FContextImpl::RunWeakReadBarrierNonNullSlow::__anon58da745e0602(const VCell* Cell)
```

Лямбда AST · строки 766–766

```
766 Захват лямбды — [this]
766 Вызывает MarkStack.MarkNonNull(Cell)
```

<a id="sym-1249107"></a>

## Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 769 · function

```
void * Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow(void * Aux)
```

AST · строки 769–778

```
771 Вызывает V_DIE_UNLESS(Aux)
773 Если (FHeap::IsMarked(Aux))
775   Возвращает Aux
777 Возвращает RunWeakReadBarrierUnmarkedWhenActive(Aux, [this](const void* Aux) { MarkStack.MarkAuxNonNull(Aux); })
```

<a id="sym-1249108"></a>

## Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow::__anon58da745e0702

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 777 · function

```
Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow::__anon58da745e0702(const void* Aux)
```

Лямбда AST · строки 777–777

```
777 Захват лямбды — [this]
777 Вызывает MarkStack.MarkAuxNonNull(Aux)
```

<a id="sym-1249109"></a>

## Verse::FContextImpl::AttachedOrDetachedDebuggerOrProfilerImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 781 · function

```
void Verse::FContextImpl::AttachedOrDetachedDebuggerOrProfilerImpl(Function F)
```

AST · строки 781–797

```
783 Объявляет — using namespace UE;
784 Объявляет — TUniqueLock CreationLock(ContextCreationMutex);
786 Объявляет — TSet<FContextImpl*> Contexts;
788 Объявляет — TUniqueLock Lock(LiveAndFreeContextsMutex);
789 Записывает в Contexts значение *LiveContexts
792 Перебор — for (FContextImpl* Context : Contexts)
794   Объявляет — TUniqueLock StateLock(Context->StateMutex);
795   Вызывает F(Context)
```

<a id="sym-1249110"></a>

## Verse::FContextImpl::AttachedDebugger

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 799 · function

```
void Verse::FContextImpl::AttachedDebugger()
```

AST · строки 799–804

```
801 Вызывает AttachedOrDetachedDebuggerOrProfilerImpl([](FContextImpl* Context) { Context->State |= HasDebuggerBit; })
```

<a id="sym-1249111"></a>

## Verse::FContextImpl::AttachedDebugger::__anon58da745e0802

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 801 · function

```
Verse::FContextImpl::AttachedDebugger::__anon58da745e0802(FContextImpl* Context)
```

Лямбда AST · строки 801–803

```
801 Захват лямбды — []
802 Обновляет Context->State операцией |= с HasDebuggerBit
```

<a id="sym-1249112"></a>

## Verse::FContextImpl::DetachedDebugger

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 805 · function

```
void Verse::FContextImpl::DetachedDebugger()
```

AST · строки 805–810

```
807 Вызывает AttachedOrDetachedDebuggerOrProfilerImpl([](FContextImpl* Context) { Context->State &= ~HasDebuggerBit; })
```

<a id="sym-1249113"></a>

## Verse::FContextImpl::DetachedDebugger::__anon58da745e0902

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 807 · function

```
Verse::FContextImpl::DetachedDebugger::__anon58da745e0902(FContextImpl* Context)
```

Лямбда AST · строки 807–809

```
807 Захват лямбды — []
808 Обновляет Context->State операцией &= с ~HasDebuggerBit
```

<a id="sym-1249114"></a>

## Verse::FNativeFrame::Start

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 812 · function

```
void Verse::FNativeFrame::Start(FRunningContext Context) const
```

AST · строки 812–816

```
814 Вызывает V_DIE_UNLESS(EffectToken.Follow() == VValue::EffectDoneMarker())
815 Вызывает FailureContext->Transaction.Start(Context)
```

<a id="sym-1249115"></a>

## Verse::FNativeFrame::IsCurrent

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 818 · function

```
bool Verse::FNativeFrame::IsCurrent(FAccessContext Context) const
```

AST · строки 818–821

```
820 Возвращает &FailureContext->Transaction == Context.CurrentTransaction()
```

<a id="sym-1249116"></a>

## Verse::FNativeFrame::CommitIfNoAbort

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 823 · function

```
void Verse::FNativeFrame::CommitIfNoAbort(FRunningContext Context) const
```

AST · строки 823–835

```
825 Если (FailureContext->Transaction.IsActive())
829   Вызывает V_DIE_UNLESS(EffectToken.Follow() == VValue::EffectDoneMarker())
831   Вызывает FailureContext->FinishedExecuting(Context)
832   Вызывает FailureContext->Transaction.Commit(Context)
833   Вызывает FailureContext->Trail.Exit(Context)
```

<a id="sym-1249117"></a>

## Verse::FNativeFrame::RootFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 837 · function

```
VFailureContext * Verse::FNativeFrame::RootFailureContext() const
```

AST · строки 837–845

```
839 Объявляет — VFailureContext* Context = FailureContext;
840 Цикл с условием — while (Context->Parent)
842   Записывает в Context значение Context->Parent.Get()
844 Возвращает Context
```

<a id="sym-1249118"></a>

## Verse::FNativeFrame::GetStackDescription

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 847 · function

```
void Verse::FNativeFrame::GetStackDescription(FStringBuilderBase & StringBuilder) const
```

AST · строки 847–856

```
849 Если (Callee)
851   Если (const VUniqueString* Name = Callee->Name.Get(); Name && !Name->AsStringView().IsEmpty())
853     Операция — StringBuilder << TEXT("\t[native] ") << Name->AsStringView() << TEXT("\n")
```

<a id="sym-1249119"></a>

## Verse::FContextImpl::StartComputationWatchdog

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 858 · function

```
void Verse::FContextImpl::StartComputationWatchdog()
```

AST · строки 858–923

```
860 Вызывает checkSlow(HeapRole == EContextHeapRole::Mutator)
862 Если (StartTime == 0.0)
864   Объявляет — auto WatchdogLambda = [this] { while (true) { UE::FEventCountToken Token = WaitForVerseEvent.PrepareWait(); if (!bVerseIsRunning) { WaitForVerseEvent.Wait(Token); continue; } // Every 3s, check if the current transaction has exceeded the computation time limit UE::FEventCountToken StopToken = StopWatchdogEvent.PrepareWait(); if (!bStopRequested) { StopWatchdogEvent.WaitFor(StopToken, UE::FMonotonicTimeSpan::FromSeconds(3.0f)); } if (bStopRequested) { return; } if (bVerseIsRunning && !HasDebugger()) { // Account for overhead time by adjusting the time limit accordingly. const double OverheadTime = VerseHangDetection::ShouldExcludeOverhead() ? TotalOverheadTime.load() : 0.0; if (VerseHangDetection::IsComputationLimitExceeded(StartTime, VerseHangDetection::VerseHangThreshold() + OverheadTime)) { RequestRuntimeError(); UE_LOGF(LogVerseVM, Log, "Current top-level transaction has exceeded its maximum running time. Possible infinite loop or excessive computation."); } } } };
901   Записывает в ComputationWatchdog значение FThread( TEXT("VVMComputationWatchdog"), WatchdogLambda, 0, EThreadPriority::TPri_Normal, FThreadAffinity(), FThread::Forkable)
909   Вызывает VerseHangDetection::InstallOverheadTracking( /* OnOverheadBegin */ [this]() { // Prevent the watchdog from firing during expensive overhead scopes (e.g. stack walks). PauseComputationWatchdog(); }, /* OnOverheadEnd */ [this](double Duration) { // Adjust overhead time based on time spent in this overhead scope. AddOverheadTime(Duration); ResumeComputationWatchdog(); })
919 Вызывает StartTime.store(FPlatformTime::Seconds(), std::memory_order_seq_cst)
920 Вызывает TotalOverheadTime.store(0.0, std::memory_order_seq_cst)
921 Вызывает bVerseIsRunning.store(true, std::memory_order_seq_cst)
922 Вызывает WaitForVerseEvent.Notify()
```

<a id="sym-1249120"></a>

## Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 864 · function

```
Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0a02
```

Лямбда AST · строки 864–898

```
864 Захват лямбды — [this]
865 Цикл с условием — while (true)
867   Объявляет — UE::FEventCountToken Token = WaitForVerseEvent.PrepareWait();
868   Если (!bVerseIsRunning)
870     Вызывает WaitForVerseEvent.Wait(Token)
871     Переходит к следующей итерации — continue;
875   Объявляет — UE::FEventCountToken StopToken = StopWatchdogEvent.PrepareWait();
876   Если (!bStopRequested)
878     Вызывает StopWatchdogEvent.WaitFor(StopToken, UE::FMonotonicTimeSpan::FromSeconds(3.0f))
881   Если (bStopRequested)
883     Завершает вызов без значения
886   Если (bVerseIsRunning && !HasDebugger())
889     Объявляет — const double OverheadTime = VerseHangDetection::ShouldExcludeOverhead() ? TotalOverheadTime.load() : 0.0;
891     Если (VerseHangDetection::IsComputationLimitExceeded(StartTime, VerseHangDetection::VerseHangThreshold() + OverheadTime))
893       Вызывает RequestRuntimeError()
894       Вызывает UE_LOGF(LogVerseVM, Log, "Current top-level transaction has exceeded its maximum running time. Possible infinite loop or excessive computation.")
```

<a id="sym-1249121"></a>

## Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 910 · function

```
Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0b02()
```

Лямбда AST · строки 910–912

```
910 Захват лямбды — [this]
912 Вызывает PauseComputationWatchdog()
```

<a id="sym-1249122"></a>

## Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 913 · function

```
Verse::FContextImpl::StartComputationWatchdog::__anon58da745e0c02(double Duration)
```

Лямбда AST · строки 913–916

```
913 Захват лямбды — [this]
915 Вызывает AddOverheadTime(Duration)
916 Вызывает ResumeComputationWatchdog()
```

<a id="sym-1249123"></a>

## Verse::FContextImpl::AddOverheadTime

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 925 · function

```
void Verse::FContextImpl::AddOverheadTime(double Duration)
```

AST · строки 925–929

```
927 Объявляет — const double OldOverheadTime = TotalOverheadTime.load(std::memory_order_relaxed);
928 Вызывает TotalOverheadTime.store(OldOverheadTime + Duration, std::memory_order_seq_cst)
```

<a id="sym-1249124"></a>

## Verse::FContextImpl::ResumeComputationWatchdog

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 931 · function

```
void Verse::FContextImpl::ResumeComputationWatchdog()
```

AST · строки 931–935

```
933 Вызывает bVerseIsRunning.store(true, std::memory_order_seq_cst)
934 Вызывает WaitForVerseEvent.Notify()
```

<a id="sym-1249125"></a>

## Verse::FContextImpl::StopComputationWatchdog

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 937 · function

```
void Verse::FContextImpl::StopComputationWatchdog()
```

AST · строки 937–951

```
939 Вызывает VerseHangDetection::UninstallOverheadTracking()
941 Вызывает StartTime.store(0.0, std::memory_order_seq_cst)
942 Вызывает TotalOverheadTime.store(0.0, std::memory_order_seq_cst)
943 Вызывает bStopRequested.store(true, std::memory_order_seq_cst)
944 Вызывает bVerseIsRunning.store(true, std::memory_order_seq_cst)
945 Вызывает WaitForVerseEvent.Notify()
946 Вызывает StopWatchdogEvent.Notify()
947 Если (ComputationWatchdog.IsJoinable())
949   Вызывает ComputationWatchdog.Join()
```

<a id="sym-1249126"></a>

## Verse::FContextImpl::SetCurrentPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 953 · function

```
VPackage * Verse::FContextImpl::SetCurrentPackage(VPackage * Package)
```

AST · строки 953–977

```
955 Ветка препроцессора — #if WITH_EDITORONLY_DATA
958   Если (!IsRunningCookCommandlet())
960     Возвращает CurrentPackage
963   Если (CellToPackage == nullptr && Package != nullptr)
965     Объявляет — FAllocationContext Context(this, EIsInHandshake::No);
966     Записывает в CellToPackage значение &VWeakCellMap::New(Context)
967     Вызывает RunWriteBarrierNonNull(CellToPackage)
970   Объявляет — VPackage* OldPackage = CurrentPackage;
971   Записывает в CurrentPackage значение Package
972   Вызывает RunWriteBarrier(Package)
973   Возвращает OldPackage
974   Ветка препроцессора — #else
975     Возвращает nullptr
```

<a id="sym-1249127"></a>

## Verse::FContextImpl::RecordCell

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 979 · function

```
void Verse::FContextImpl::RecordCell(VCell * Cell)
```

AST · строки 979–988

```
981 Ветка препроцессора — #if WITH_EDITORONLY_DATA
982   Если (CurrentPackage != nullptr && Cell->GetEmergentType()->CppClassInfo->SerializeIdentity)
984     Объявляет — FAllocationContext Context(this, EIsInHandshake::No);
985     Вызывает CellToPackage->Add(Context, Cell, CurrentPackage)
```

<a id="sym-1249128"></a>

## Verse::FContextImpl::PackageForCell

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 990 · function

```
VPackage * Verse::FContextImpl::PackageForCell(VCell * Cell)
```

AST · строки 990–1004

```
992 Ветка препроцессора — #if WITH_EDITORONLY_DATA
993   Если (CellToPackage != nullptr)
995     Объявляет — FAccessContext Context(this, EIsInHandshake::No);
996     Если (VCell* Package = CellToPackage->Find(Context, Cell))
998       Возвращает &Package->StaticCast<VPackage>()
1003 Возвращает nullptr
```

<a id="sym-1249129"></a>

## Verse::FAccessContext::HandleAutoRTFMFailure

Source/Runtime/CoreUObject/Private/VerseVM/VVMContextImpl.cpp, строка 1006 · function

```
FOpResult Verse::FAccessContext::HandleAutoRTFMFailure(AutoRTFM::ETransactionStatus Status)
```

AST · строки 1006–1044

```
1008 Объявляет — FNativeFrame* const Native = NativeFrame();
1010 Выбор ветви — switch (Status)
1012   Ветка AutoRTFM::ETransactionStatus::AbortedByRequest
1015     Объявляет — constexpr auto AbortMode = FTransaction::EAbortMode::AutoRTFMTransactionAlreadyAborted;
1016     Вызывает Native->FailureContext->Fail<AbortMode>(*this)
1017     Возвращает FOpResult::Fail
1020   Ветка AutoRTFM::ETransactionStatus::AbortedByLanguage
1024     Объявляет — const ERuntimeDiagnostic Diagnostic = ERuntimeDiagnostic::ErrRuntime_TransactionAbortedByLanguage;
1025     Объявляет — const SRuntimeDiagnosticInfo& DiagnosticInfo = GetRuntimeDiagnosticInfo(Diagnostic);
1026     Вызывает RaiseVerseRuntimeError(Diagnostic, FText::FromString(DiagnosticInfo.Description))
1028     Возвращает FOpResult::Error
1030   Ветка AutoRTFM::ETransactionStatus::AbortedByCascadingAbort
1031   Ветка AutoRTFM::ETransactionStatus::AbortedByCascadingRetry
1034     Объявляет — constexpr auto AbortMode = FTransaction::EAbortMode::AutoRTFMTransactionAlreadyAborted;
1036     Вызывает Native->RootFailureContext()->Fail<AbortMode>(*this)
1037     Возвращает FOpResult::Error
1040   Ветка default
1041     Вызывает V_DIE("Unexpected EContextStatus value: %d", static_cast<int>(Status))
1042     Возвращает FOpResult::Error
```

<a id="sym-1249130"></a>

## Verse::VCppClassInfo::DebugName

Source/Runtime/CoreUObject/Private/VerseVM/VVMCppClassInfo.cpp, строка 14 · function

```
FString Verse::VCppClassInfo::DebugName() const
```

AST · строки 14–17

```
16 Возвращает Name
```

<a id="sym-1249131"></a>

## Verse::Registry::UpdateMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMCppClassInfo.cpp, строка 26 · function

```
void Verse::Registry::UpdateMap()
```

AST · строки 26–32

```
28 Цикл — for (VCppClassInfoRegister* Head = List.exchange(nullptr); Head; Head = Head->Next)
30   Вызывает Map.Add(FStringView(Head->CppClassInfo->Name), Head->CppClassInfo)
```

<a id="sym-1249132"></a>

## Verse::VCppClassInfoRegister::VCppClassInfoRegister

Source/Runtime/CoreUObject/Private/VerseVM/VVMCppClassInfo.cpp, строка 35 · function

```
Verse::VCppClassInfoRegister::VCppClassInfoRegister(VCppClassInfo * InCppClassInfo)
```

AST · строки 35–45

```
37 Записывает в CppClassInfo значение InCppClassInfo
38 Цикл — for (Next = Registry::List.load(std::memory_order_relaxed);;)
40   Если (LIKELY(Registry::List.compare_exchange_weak(Next, this, std::memory_order_release, std::memory_order_relaxed)))
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1249133"></a>

## Verse::VCppClassInfoRegister::~VCppClassInfoRegister

Source/Runtime/CoreUObject/Private/VerseVM/VVMCppClassInfo.cpp, строка 47 · function

```
Verse::VCppClassInfoRegister::~VCppClassInfoRegister()
```

AST · строки 47–57

```
50 Объявляет — UE::TUniqueLock Lock(Registry::Mutex);
51 Вызывает Registry::UpdateMap()
52 Объявляет — VCppClassInfo** Found = Registry::Map.Find(FStringView(CppClassInfo->Name));
53 Если (Found != nullptr && *Found == CppClassInfo)
55   Вызывает Registry::Map.Remove(CppClassInfo->Name)
```

<a id="sym-1249134"></a>

## Verse::VCppClassInfoRegistry::GetCppClassInfo

Source/Runtime/CoreUObject/Private/VerseVM/VVMCppClassInfo.cpp, строка 59 · function

```
VCppClassInfo * Verse::VCppClassInfoRegistry::GetCppClassInfo(FStringView Name)
```

AST · строки 59–65

```
61 Объявляет — UE::TUniqueLock Lock(Registry::Mutex);
62 Вызывает Registry::UpdateMap()
63 Объявляет — VCppClassInfo** Found = Registry::Map.Find(Name);
64 Возвращает Found != nullptr ? *Found : nullptr
```

<a id="sym-1249135"></a>

## Verse::ICustomAttributeHandler::~ICustomAttributeHandler

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 10 · function

```
Verse::ICustomAttributeHandler::~ICustomAttributeHandler()
```

AST · строки 10–28

```
12 Объявляет — TArray<FName> KeysToRemove;
15 Перебор — for (auto& MapIt : AttributeHandlers)
17   Если (MapIt.Value == this)
19     Вызывает KeysToRemove.Add(MapIt.Key)
24 Перебор — for (FName KeyIt : KeysToRemove)
26   Вызывает AttributeHandlers.Remove(KeyIt)
```

<a id="sym-1249136"></a>

## Verse::ICustomAttributeHandler::FindHandlerForAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 30 · function

```
ICustomAttributeHandler * Verse::ICustomAttributeHandler::FindHandlerForAttribute(const FName AttributeName)
```

AST · строки 30–39

```
32 Объявляет — ICustomAttributeHandler** Handler = AttributeHandlers.Find(AttributeName);
33 Если (Handler)
35   Возвращает *Handler
38 Возвращает nullptr
```

<a id="sym-1249137"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 41 · function

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FClassDefinition & Definition,TArray<FString> & OutErrorMessages)
```

AST · строки 41–45

```
43 Вызывает OutErrorMessages.Add(TEXT("ProcessAttribute is unimplemented"))
44 Возвращает false
```

<a id="sym-1249138"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 47 · function

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FDataDefinition & Definition,TArray<FString> & OutErrorMessages)
```

AST · строки 47–51

```
49 Вызывает OutErrorMessages.Add(TEXT("ProcessAttribute is unimplemented"))
50 Возвращает false
```

<a id="sym-1249139"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 53 · function

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FFunctionDefinition & Definition,TArray<FString> & OutErrorMessages)
```

AST · строки 53–57

```
55 Вызывает OutErrorMessages.Add(TEXT("ProcessAttribute is unimplemented"))
56 Возвращает false
```

<a id="sym-1249140"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMCustomAttributeHandler.cpp, строка 59 · function

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FEnumDefinition & Definition,TArray<FString> & OutErrorMessages)
```

AST · строки 59–63

```
61 Вызывает OutErrorMessages.Add(TEXT("ProcessAttribute is unimplemented"))
62 Возвращает false
```

<a id="sym-1249141"></a>

## Verse::GetDebugger

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 15 · function

```
Verse::FDebugger * Verse::GetDebugger()
```

AST · строки 15–18

```
17 Возвращает GDebugger
```

<a id="sym-1249142"></a>

## Verse::SetDebugger

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 20 · function

```
void Verse::SetDebugger(FDebugger * Arg)
```

AST · строки 20–24

```
22 Вызывает StoreStoreFence()
23 Записывает в GDebugger значение Arg
```

<a id="sym-1249143"></a>

## Verse::IsFalse

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 29 · function

```
bool Verse::IsFalse(VValue Arg)
```

AST · строки 29–32

```
31 Возвращает Arg.IsCell() && &Arg.AsCell() == GlobalFalsePtr.Get()
```

<a id="sym-1249144"></a>

## Verse::Debugger::ForEachStackFrame

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 34 · function

```
void Verse::Debugger::ForEachStackFrame(FRunningContext Context,const FOp * InPC,VFrame * InFrame,VTask * InTask,const FNativeFrame * NativeFrame,TFunctionRef<void (const FLocation *,FFrame)> Callback)
```

AST · строки 34–95

```
42 Вызывает checkf(NativeFrame, TEXT("ForEachStackFrame requires a non-null NativeFrame"))
45 Вызывает check(!!InPC == !!InFrame && !!InPC == !!InTask)
47 Объявляет — TWriteBarrier<VUniqueString> SelfName{Context, VUniqueString::New(Context, "Self")};
49 Объявляет — auto OnVFrame = [Context, Callback, &SelfName](const FOp* CurrentOp, VFrame* Frame) { VUniqueString& FilePath = *Frame->Procedure->FilePath; if (FilePath.Num() == 0) { return; } FRegisters Registers; VValue SelfValue = Frame->Registers[FRegisterIndex::SELF].Get(Context); V_DIE_IF_MSG( SelfValue.IsUninitialized(), "`Self` should have been bound by now for methods, and set to `GlobalFalse()` for functions. " "This indicates either a codegen issue, or a failure in `CallWithSelf`!"); if (IsFalse(SelfValue)) { Registers.Reserve(Frame->Procedure->NumRegisterNames); } else { Registers.Reserve(Frame->Procedure->NumRegisterNames + 1); Registers.Emplace(SelfName, Frame->Registers[FRegisterIndex::SELF].Get(Context)); } uint32 BytecodeOffset = Frame->Procedure->BytecodeOffset(*CurrentOp); for (FRegisterName *I = Frame->Procedure->GetRegisterNamesBegin(), *Last = Frame->Procedure->GetRegisterNamesEnd(); I != Last; ++I) { VValue RegisterValue; if (I->LiveRange.Contains(BytecodeOffset)) { RegisterValue = Frame->Registers[I->Index.Index].Get(Context); } Registers.Emplace(I->Name, RegisterValue); } Callback( Frame->Procedure->GetLocation(*CurrentOp), FFrame{Context, *Frame->Procedure->Name, FilePath, ::MoveTemp(Registers)}); };
87 Объявляет — auto OnNativeFrame = [Context, Callback](const FNativeFrame* NF) { if (const VNativeProcedure* Callee = NF->Callee) { Callback(nullptr, FFrame{Context, *Callee->Name}); } };
94 Вызывает NativeFrame->WalkCallstackFrames(InPC, InFrame, InTask, OnVFrame, OnNativeFrame)
```

<a id="sym-1249145"></a>

## Verse::Debugger::ForEachStackFrame::__anonda1f7c4c0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 49 · function

```
Verse::Debugger::ForEachStackFrame::__anonda1f7c4c0102(const FOp* CurrentOp, VFrame* Frame)
```

Лямбда AST · строки 49–85

```
49 Захват лямбды — [Context, Callback, &SelfName]
50 Объявляет — VUniqueString& FilePath = *Frame->Procedure->FilePath;
51 Если (FilePath.Num() == 0)
53   Завершает вызов без значения
55 Объявляет — FRegisters Registers;
56 Объявляет — VValue SelfValue = Frame->Registers[FRegisterIndex::SELF].Get(Context);
57 Вызывает V_DIE_IF_MSG( SelfValue.IsUninitialized(), "`Self` should have been bound by now for methods, and set to `GlobalFalse()` for functions. " "This indicates either a codegen issue, or a failure in `CallWithSelf`!")
61 Если (IsFalse(SelfValue))
63   Вызывает Registers.Reserve(Frame->Procedure->NumRegisterNames)
65 Иначе
67   Вызывает Registers.Reserve(Frame->Procedure->NumRegisterNames + 1)
68   Вызывает Registers.Emplace(SelfName, Frame->Registers[FRegisterIndex::SELF].Get(Context))
71 Объявляет — uint32 BytecodeOffset = Frame->Procedure->BytecodeOffset(*CurrentOp);
72 Цикл — for (FRegisterName *I = Frame->Procedure->GetRegisterNamesBegin(), *Last = Frame->Procedure->GetRegisterNamesEnd(); I != Last; ++I)
74   Объявляет — VValue RegisterValue;
75   Если (I->LiveRange.Contains(BytecodeOffset))
77     Записывает в RegisterValue значение Frame->Registers[I->Index.Index].Get(Context)
79   Вызывает Registers.Emplace(I->Name, RegisterValue)
82 Вызывает Callback( Frame->Procedure->GetLocation(*CurrentOp), FFrame{Context, *Frame->Procedure->Name, FilePath, ::MoveTemp(Registers)})
```

<a id="sym-1249146"></a>

## Verse::Debugger::ForEachStackFrame::__anonda1f7c4c0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMDebugger.cpp, строка 87 · function

```
Verse::Debugger::ForEachStackFrame::__anonda1f7c4c0202(const FNativeFrame* NF)
```

Лямбда AST · строки 87–92

```
87 Захват лямбды — [Context, Callback]
88 Если (const VNativeProcedure* Callee = NF->Callee)
90   Вызывает Callback(nullptr, FFrame{Context, *Callee->Name})
```

<a id="sym-1249147"></a>

## Verse::FDuplicationContext::WriteCellReference

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 12 · function

```
void Verse::FDuplicationContext::WriteCellReference(VCell * Cell)
```

AST · строки 12–34

```
14 Если (Cell && Cell->GetCppClassInfo()->InstancedCell)
17   Если (VFunction* Function = Cell->DynamicCast<VFunction>())
19     Объявляет — VCell* Self = Function->Self.Get().ExtractCell();
20     Если (!Self || !Self->GetCppClassInfo()->InstancedCell)
22       Завершает вызов без значения
26   Если (!DuplicatedCells.Contains(Cell))
28     Вызывает DuplicatedCells.Add(Cell, FDuplicatedCell())
29     Вызывает UnserializedCells.Add(Cell)
32   Вызывает ReferencedCells.Add(Cell)
```

<a id="sym-1249148"></a>

## Verse::FDuplicationContext::WriteUnserializedCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 36 · function

```
void Verse::FDuplicationContext::WriteUnserializedCells(FAllocationContext Context,FArchive & Ar)
```

AST · строки 36–55

```
38 Цикл с условием — while (UnserializedCells.Num())
40   Вызывает AutoRTFM::UnreachableIfClosed("VerseVM does not support serialization in the closed")
42   Объявляет — VCell* Cell = UnserializedCells.Pop();
44   Объявляет — int32 ReferencesBegin = ReferencedCells.Num();
45   Объявляет — const VCppClassInfo* CppClassInfo = Cell->GetCppClassInfo();
46   Объявляет — int64 LayoutOffset = Ar.Tell();
47   Вызывает VCell::SerializeLayout(Context, CppClassInfo, Cell, Ar)
48   Объявляет — int64 CellOffset = Ar.Tell();
49   Вызывает Cell->Serialize(Context, Ar)
50   Объявляет — int32 ReferencesEnd = ReferencedCells.Num();
52   Объявляет — int32 SerializedIndex = SerializedCells.Emplace(Cell, LayoutOffset, CellOffset, ReferencesBegin, ReferencesEnd);
53   Записывает в DuplicatedCells[Cell].SerializedIndex значение SerializedIndex
```

<a id="sym-1249149"></a>

## Verse::FDuplicationContext::CreateSerializedCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 57 · function

```
void Verse::FDuplicationContext::CreateSerializedCells(FAllocationContext Context,FArchive & Ar)
```

AST · строки 57–69

```
59 Перебор — for (const FSerializedCell& Entry : SerializedCells)
61   Вызывает AutoRTFM::UnreachableIfClosed("VerseVM does not support serialization in the closed")
63   Объявляет — VCell* SerializedCell = Entry.Cell;
64   Вызывает Ar.Seek(Entry.LayoutOffset)
66   Объявляет — VCell*& DuplicatedCell = DuplicatedCells[SerializedCell].DuplicatedCell;
67   Вызывает VCell::SerializeLayout(Context, SerializedCell->GetCppClassInfo(), DuplicatedCell, Ar)
```

<a id="sym-1249150"></a>

## Verse::FDuplicationContext::ReadCellReference

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 71 · function

```
VCell * Verse::FDuplicationContext::ReadCellReference(VCell * SourceCell)
```

AST · строки 71–78

```
73 Если (FDuplicatedCell* CellInfo = DuplicatedCells.Find(SourceCell))
75   Возвращает CellInfo->DuplicatedCell
77 Возвращает SourceCell
```

<a id="sym-1249151"></a>

## Verse::FDuplicationContext::ReadSerializedCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 80 · function

```
void Verse::FDuplicationContext::ReadSerializedCells(FAllocationContext Context,FArchive & Ar)
```

AST · строки 80–93

```
82 Объявляет — TArray<int32> SerializedCellOrder = TopologicalSortCells();
83 Перебор — for (int32 Index : SerializedCellOrder)
85   Вызывает AutoRTFM::UnreachableIfClosed("VerseVM does not support serialization in the closed")
86   Объявляет — const FSerializedCell& Entry = SerializedCells[Index];
87   Объявляет — VCell* SerializedCell = Entry.Cell;
88   Вызывает Ar.Seek(Entry.Offset)
90   Объявляет — VCell* DuplicatedCell = DuplicatedCells[SerializedCell].DuplicatedCell;
91   Вызывает DuplicatedCell->Serialize(Context, Ar)
```

<a id="sym-1249152"></a>

## Verse::FDuplicationContext::TopologicalSortCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 98 · function

```
TArray<int32> Verse::FDuplicationContext::TopologicalSortCells()
```

AST · строки 98–110

```
100 Объявляет — TArray<int32> Order;
101 Вызывает Order.Reserve(SerializedCells.Num())
103 Объявляет — TBitArray<> Visited(false, SerializedCells.Num());
104 Цикл — for (int32 Index = 0; Index < SerializedCells.Num(); ++Index)
106   Вызывает GatherCellDependencies(Index, Visited, Order)
109 Возвращает Order
```

<a id="sym-1249153"></a>

## Verse::FDuplicationContext::GatherCellDependencies

Source/Runtime/CoreUObject/Private/VerseVM/VVMDuplication.cpp, строка 113 · function

```
void Verse::FDuplicationContext::GatherCellDependencies(int32 SerializedIndex,TBitArray<> & Visited,TArray<int32> & OutOrder)
```

AST · строки 113–142

```
115 Если (!Visited[SerializedIndex])
117   Записывает в Visited[SerializedIndex] значение true
119   Объявляет — const FSerializedCell& Entry = SerializedCells[SerializedIndex];
120   Цикл — for (int32 Index = Entry.ReferencesBegin; Index < Entry.ReferencesEnd; ++Index)
122     Объявляет — VCell* ReferencedCell = ReferencedCells[Index];
124     Объявляет — bool bComparedByValue = true;
125     Если (VObject* Object = ReferencedCell->DynamicCast<VObject>())
127       Записывает в bComparedByValue значение Object->IsStruct()
129     Иначе
129       Если (VRef* Ref = ReferencedCell->DynamicCast<VRef>())
131         Записывает в bComparedByValue значение false
133     Если (bComparedByValue)
135       Объявляет — int32 ReferencedIndex = DuplicatedCells[ReferencedCell].SerializedIndex;
136       Вызывает GatherCellDependencies(ReferencedIndex, Visited, OutOrder)
140   Вызывает OutOrder.Add(SerializedIndex)
```

<a id="sym-1249154"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 20 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VEmergentType)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249155"></a>

## Verse::VEmergentType::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 23 · function

```
void Verse::VEmergentType::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 23–30

```
25 Вызывает Visitor.Visit(Shape, TEXT("Shape"))
26 Вызывает Visitor.Visit(Type, TEXT("Type"))
27 Вызывает Visitor.Visit(MeltTransition, TEXT("MeltTransition"))
28 Вызывает Visitor.Visit(CreatedFields, TEXT("CreatedFields"))
29 Вызывает Visitor.Visit(CachedFieldTransitions, TEXT("CachedFieldTransitions"))
```

<a id="sym-1249156"></a>

## Verse::VEmergentType::Equals

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 32 · function

```
bool Verse::VEmergentType::Equals(FAllocationContext Context,const VEmergentType & EmergentType,const VEmergentType * Other,const VBitMap * InCreatedFields)
```

AST · строки 32–35

```
34 Возвращает EmergentType.Shape == Other->Shape && EmergentType.Type == Other->Type && EmergentType.CppClassInfo == Other->CppClassInfo && InCreatedFields->Equals(Context, Other->CreatedFields)
```

<a id="sym-1249157"></a>

## Verse::VEmergentType::GetOrCreateMeltTransitionSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 37 · function

```
VEmergentType & Verse::VEmergentType::GetOrCreateMeltTransitionSlow(FAllocationContext Context)
```

Границы Ctags · строки 37–56

```
39 Если (Shape->NumIndexedFields == Shape->GetNumFields())
42   Вызывает MeltTransition.Set(Context, this)
43   Возвращает *this
46 Объявляет — VShape& NewShape = Shape->CopyToMeltedShape(Context);
47 Вызывает V_DIE_UNLESS(NewShape.NumIndexedFields == NewShape.GetNumFields())
49 Объявляет — VEmergentType* Transition = VEmergentType::New(Context, &NewShape, Type.Get(), CppClassInfo);
50 Вызывает Transition->MeltTransition.Set(Context, Transition)
53 Вызывает StoreStoreFence()
54 Вызывает MeltTransition.Set(Context, Transition)
55 Возвращает *Transition
```

<a id="sym-1249158"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 58 · function

```
Verse::VEmergentType::VEmergentType(FAllocationContext Context,VShape * InShape,VEmergentType * EmergentType,VType * InType,VCppClassInfo * InCppClassInfo)
```

AST · строки 58–68

```
59 Инициализирует — : VCell(Context, EmergentType) , Shape(Context, InShape) , Type(Context, InType) , CppClassInfo(InCppClassInfo)
64 Если (Shape && (Shape->NumIndexedFields || Shape->bHasAccessors))
66   Вызывает CreatedFields.Init(Context, Shape->GetMaxFieldIndex())
```

<a id="sym-1249159"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 70 · function

```
Verse::VEmergentType::VEmergentType(FAllocationContext Context,const VEmergentType * Other,const VBitMap * InCreatedFields)
```

AST · строки 70–77

```
71 Инициализирует — : VCell(Context, VEmergentTypeCreator::EmergentTypeForEmergentType.Get()) , Shape(Context, Other->Shape.Get()) , Type(Context, Other->Type.Get()) , CppClassInfo(Other->CppClassInfo) , CreatedFields(Context, *InCreatedFields)
76 Пустое тело функции.
```

<a id="sym-1249160"></a>

## Verse::VEmergentType::IsFieldCreated

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 79 · function

```
bool Verse::VEmergentType::IsFieldCreated(uint32 FieldIndex)
```

Возвращает результат CreatedFields.CheckBit с аргументами FieldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает CreatedFields.CheckBit(FieldIndex)
```

<a id="sym-1249161"></a>

## Verse::VEmergentType::MarkFieldAsCreated

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentType.cpp, строка 84 · function

```
VEmergentType * Verse::VEmergentType::MarkFieldAsCreated(FAllocationContext Context,uint32 FieldIndex)
```

AST · строки 84–106

```
86 Если (!CachedFieldTransitions)
90   Вызывает CachedFieldTransitions.Set(Context, VMapBase::New<VMap>(Context, 1))
93 Если (VEmergentType* CachedType = CachedFieldTransitions->Find(Context, VInt(Context, FieldIndex)).DynamicCast<VEmergentType>())
95   Возвращает CachedType
98 Объявляет — VBitMap NewCreatedFields = VBitMap(Context, CreatedFields);
99 Вызывает NewCreatedFields.SetBit(Context, FieldIndex)
103 Объявляет — VEmergentType* NewType = VEmergentType::New(Context, this, &NewCreatedFields);
104 Вызывает CachedFieldTransitions->Add(Context, VInt(Context, FieldIndex), *NewType)
105 Возвращает NewType
```

<a id="sym-1249162"></a>

## Verse::VEmergentTypeCreator::GetOrCreate

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentTypeCreator.cpp, строка 20 · function

```
VEmergentType * Verse::VEmergentTypeCreator::GetOrCreate(FAllocationContext Context,VType * Type,VCppClassInfo * CppClassInfo)
```

AST · строки 20–23

```
22 Возвращает UniqueCreator->GetOrCreate<VEmergentType>(Context, Type, CppClassInfo)
```

<a id="sym-1249163"></a>

## Verse::VEmergentTypeCreator::GetOrCreate

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentTypeCreator.cpp, строка 25 · function

```
VEmergentType * Verse::VEmergentTypeCreator::GetOrCreate(FAllocationContext Context,VShape * InShape,VType * Type,VCppClassInfo * CppClassInfo)
```

AST · строки 25–28

```
27 Возвращает UniqueCreator->GetOrCreate<VEmergentType>(Context, InShape, Type, CppClassInfo)
```

<a id="sym-1249164"></a>

## Verse::VEmergentTypeCreator::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMEmergentTypeCreator.cpp, строка 30 · function

```
void Verse::VEmergentTypeCreator::Initialize(FAllocationContext Context)
```

AST · строки 30–57

```
39 Если (!bIsInitialized)
41   Вызывает EmergentTypeForEmergentType.Set(Context, VEmergentType::NewIncomplete(Context, &VEmergentType::StaticCppClassInfo))
42   Вызывает EmergentTypeForEmergentType->SetEmergentType(Context, EmergentTypeForEmergentType.Get())
44   Вызывает EmergentTypeForTrivialType.Set(Context, VEmergentType::NewIncomplete(Context, &VTrivialType::StaticCppClassInfo))
45   Вызывает EmergentTypeForTrivialType->SetEmergentType(Context, EmergentTypeForEmergentType.Get())
47   Вызывает VTrivialType::Initialize(Context)
49   Вызывает EmergentTypeForEmergentType->Type.Set(Context, VTrivialType::Singleton.Get())
50   Вызывает EmergentTypeForTrivialType->Type.Set(Context, VTrivialType::Singleton.Get())
52   Вызывает UniqueCreator->Add(Context, EmergentTypeForEmergentType.Get())
53   Вызывает UniqueCreator->Add(Context, EmergentTypeForTrivialType.Get())
55   Записывает в bIsInitialized значение true
```

<a id="sym-1249165"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VEnumeration)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249166"></a>

## Verse::VEnumeration::GetEnumerator

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 22 · function

```
VEnumerator * Verse::VEnumeration::GetEnumerator(const VUniqueString & Name) const
```

AST · строки 22–32

```
24 Цикл — for (auto I = Enumerators, Last = I + NumEnumerators; I != Last; ++I)
26   Если ((*I)->GetName() == &Name)
28     Возвращает I->Get()
31 Возвращает nullptr
```

<a id="sym-1249167"></a>

## Verse::VEnumeration::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 34 · function

```
void Verse::VEnumeration::SerializeLayout(FAllocationContext Context,VEnumeration * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 34–47

```
36 Объявляет — int32 NumEnumerators = 0;
37 Если (!Visitor.IsLoading())
39   Записывает в NumEnumerators значение This->NumEnumerators
42 Вызывает Visitor.Visit(NumEnumerators, TEXT("NumEnumerators"))
43 Если (Visitor.IsLoading())
45   Записывает в This значение new (Context.AllocateFastCell(sizeof(VEnumeration) + NumEnumerators * sizeof(TWriteBarrier<VEnumerator>))) VEnumeration(Context, NumEnumerators)
```

<a id="sym-1249168"></a>

## Verse::VEnumeration::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 49 · function

```
void Verse::VEnumeration::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 49–53

```
51 Вызывает VNamedType::SerializeImpl(Context, Visitor)
52 Вызывает Visitor.Visit(Enumerators, NumEnumerators, TEXT("Enumerators"))
```

<a id="sym-1249169"></a>

## Verse::VEnumeration::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 55 · function

```
TSharedPtr<FJsonValue> Verse::VEnumeration::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 55–72

```
58 Объявляет — TArray<TSharedPtr<FJsonValue>> Values;
59 Вызывает Values.Reserve(NumEnumerators - 1)
60 Цикл — for (int32 Index = 0; Index < NumEnumerators - 1; ++Index)
62   Вызывает Values.Emplace(MakeShared<FJsonValueString>(Enumerators[Index]->GetName()->AsString()))
65 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
66 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::StringString)
67 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> Description;
68 Вызывает AppendScopeName(Description)
69 Вызывает Object->SetStringField(JSON_FIELD(Description), Description.ToString())
70 Вызывает Object->SetArrayField(JSON_FIELD(Enum), ::MoveTemp(Values))
71 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1249170"></a>

## Verse::VEnumeration::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 74 · function

```
VValue Verse::VEnumeration::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback)
```

AST · строки 74–97

```
76 Объявляет — FUtf8String Name;
77 Если (!JsonValue.TryGetUtf8String(Name))
79   Возвращает VValue()
82 Если (Format == EValueJSONFormat::Persistence)
84   Объявляет — int32 Index = Name.Find("::");
85   Если (Index != INDEX_NONE)
87     Вызывает Name.RightChopInline(Index + 2)
89   Объявляет — VUniqueString& EnumeratorName = VUniqueString::New(Context, Name);
90   Объявляет — VEnumerator* Enumerator = GetEnumerator(EnumeratorName);
91   Возвращает Enumerator ? *Enumerator : VValue()
95 Объявляет — VEnumerator* Enumerator = GetEnumerator(VUniqueString::New(Context, Name));
96 Возвращает Enumerator ? *Enumerator : VValue()
```

<a id="sym-1249171"></a>

## Verse::VEnumeration::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 100 · function

```
void Verse::VEnumeration::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 100–103

```
102 Вызывает Visitor.Visit(Enumerators, NumEnumerators, TEXT("Enumerators"))
```

<a id="sym-1249172"></a>

## Verse::VEnumeration::VEnumeration

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 105 · function

```
Verse::VEnumeration::VEnumeration(FAllocationContext Context,VPackage * InPackage,VArray * InRelativePath,VArray * InEnumName,VArray * InAttributeIndices,VArray * InAttributes,UEnum * InImportEnum,bool bInNative,const TArray<VEnumerator * > & InEnumerators)
```

AST · строки 105–124

```
106 Инициализирует — : VNamedType(Context, &GlobalTrivialEmergentType.Get(Context), InPackage, InRelativePath, InEnumName, InAttributeIndices, InAttributes, InImportEnum ? InImportEnum : VValue(), bInNative) , NumEnumerators(InEnumerators.Num())
109 Перебор — for (VEnumerator* Enumerator : InEnumerators)
111   Вызывает V_DIE_UNLESS(Enumerator->GetIntValue() >= 0 && Enumerator->GetIntValue() < int32(NumEnumerators))
112   Операция — new (&Enumerators[Enumerator->GetIntValue()]) TWriteBarrier<VEnumerator>(Context, Enumerator)
115 Если (UVerseEnum* UeEnum = Cast<UVerseEnum>(InImportEnum))
117   Если (EnumHasAnyFlags(UeEnum->VerseEnumFlags, EVerseEnumFlags::UHTNative))
119     Вызывает UeEnum->Enumeration.Set(Context, this)
120     Объявляет — Private::FVerseVMInitOrValidate<UVerseEnum> InitOrValidate(UeEnum);
121     Вызывает Prepare(InitOrValidate)
```

<a id="sym-1249173"></a>

## Verse::VEnumeration::VEnumeration

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 126 · function

```
Verse::VEnumeration::VEnumeration(FAllocationContext Context,int32 InNumEnumerators)
```

AST · строки 126–134

```
127 Инициализирует — : VNamedType(Context, &GlobalTrivialEmergentType.Get(Context), nullptr, nullptr, nullptr, nullptr, nullptr, VValue(), false) , NumEnumerators(InNumEnumerators)
130 Цикл — for (int32 Index = 0; Index < NumEnumerators; ++Index)
132   Операция — new (&Enumerators[Index]) TWriteBarrier<VEnumerator>{}
```

<a id="sym-1249174"></a>

## Verse::VEnumeration::Prepare

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 136 · function

```
void Verse::VEnumeration::Prepare(const FInitOrValidateUVerseEnum & InitOrValidate)
```

AST · строки 136–165

```
141 Объявляет — UVerseEnum* VerseEnum = InitOrValidate.GetUVerseEnum();
143 Объявляет — FString CppType = VerseEnum->GetName();
144 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> QualifiedName;
145 Вызывает AppendQualifiedName(QualifiedName)
147 Вызывает InitOrValidate.SetValue(VerseEnum->CppType, CppType, TEXT("CppType"))
148 Вызывает InitOrValidate.SetValue(VerseEnum->QualifiedName, QualifiedName.ToString(), TEXT("QualifiedName"))
150 Объявляет — FNameBuilder Name;
151 Вызывает Name.Append(CppType)
152 Вызывает Name.Append(TEXT("::"))
153 Объявляет — int NamePrefix = Name.Len();
156 Объявляет — TArray<TPair<FName, int64>> NameValuePairs;
157 Цикл — for (int32 Index = 0; Index < NumEnumerators - 1; ++Index)
159   Объявляет — VEnumerator& Enumerator = *Enumerators[Index].Get();
160   Вызывает Name.RemoveSuffix(Name.Len() - NamePrefix)
161   Вызывает Name.Append(Enumerator.GetName()->AsStringView())
162   Вызывает NameValuePairs.Emplace(FName(Name.ToView()), Enumerator.GetIntValue())
164 Вызывает InitOrValidate.SetEnums(NameValuePairs, UEnum::ECppForm::EnumClass, UEnum::EUnderlyingType::uint8)
```

<a id="sym-1249175"></a>

## Verse::VEnumeration::CreateUEType

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumeration.cpp, строка 167 · function

```
UEnum * Verse::VEnumeration::CreateUEType(FAllocationContext Context)
```

AST · строки 167–200

```
169 Вызывает ensure(!HasUEType())
173 Объявляет — IEngineEnvironment* Environment = VerseVM::GetEngineEnvironment();
174 Вызывает check(Environment)
177 Объявляет — UPackage* UePackage = Package->GetOrCreateUPackage(Context);
179 Вызывает AddRedirect(ECoreRedirectFlags::Type_Enum)
181 Объявляет — EVersePackageType PackageType;
182 Вызывает Names::GetUPackagePath(Package->GetName().AsStringView(), &PackageType)
183 Объявляет — UTF8CHAR Separator = PackageType == EVersePackageType::VNI ? UTF8CHAR('_') : UTF8CHAR('-');
185 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> UeName;
186 Вызывает AppendMangledName(UeName, Separator)
189 Объявляет — UVerseEnum* UeEnum = NewObject<UVerseEnum>(UePackage, FName(UeName), RF_Public /* | RF_Transient*/);
190 Вызывает NativeType.Set(Context, UeEnum)
191 Вызывает UeEnum->Enumeration.Set(Context, this)
192 Если (IsNativeBound())
194   Вызывает UeEnum->SetNativeBound()
197 Объявляет — Private::FVerseVMInitOrValidate<UVerseEnum> InitOrValidate(UeEnum);
198 Вызывает Prepare(InitOrValidate)
199 Возвращает UeEnum
```

<a id="sym-1249176"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VEnumerator)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249177"></a>

## Verse::VEnumerator::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 23 · function

```
void Verse::VEnumerator::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 23–27

```
25 Вызывает Visitor.Visit(Enumeration, TEXT("Enumeration"))
26 Вызывает Visitor.Visit(Name, TEXT("Name"))
```

<a id="sym-1249178"></a>

## Verse::VEnumerator::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 29 · function

```
uint32 Verse::VEnumerator::GetTypeHashImpl()
```

Возвращает результат PointerHash с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает PointerHash(this)
```

<a id="sym-1249179"></a>

## Verse::VEnumerator::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 34 · function

```
void Verse::VEnumerator::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 34–42

```
36 Если (VEnumeration* MyEnumeration = GetEnumeration())
38   Вызывает MyEnumeration->AppendQualifiedName(Builder)
40 Операция — Builder << UTF8TEXT('.')
41 Операция — Builder << GetName()->AsStringView()
```

<a id="sym-1249180"></a>

## Verse::VEnumerator::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 44 · function

```
TSharedPtr<FJsonValue> Verse::VEnumerator::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 44–51

```
46 Объявляет — FUtf8String String{GetEnumeration()->GetFullName()};
47 Обновляет String операцией += с "::"
48 Объявляет — VUniqueString* ShortName = GetName();
49 Вызывает String.Append(ShortName->GetData<UTF8CHAR>(), ShortName->Num())
50 Возвращает MakeShared<TJsonValueString<UTF8CHAR>>(::MoveTemp(String))
```

<a id="sym-1249181"></a>

## Verse::VEnumerator::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 53 · function

```
void Verse::VEnumerator::SerializeLayout(FAllocationContext Context,VEnumerator * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 53–59

```
55 Если (Visitor.IsLoading())
57   Записывает в This значение &VEnumerator::New(Context, nullptr, 0)
```

<a id="sym-1249182"></a>

## Verse::VEnumerator::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMEnumerator.cpp, строка 61 · function

```
void Verse::VEnumerator::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 61–66

```
63 Вызывает Visitor.Visit(Enumeration, TEXT("Enumeration"))
64 Вызывает Visitor.Visit(Name, TEXT("Name"))
65 Вызывает Visitor.Visit(IntValue, TEXT("IntValue"))
```

<a id="sym-1249183"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFailureContext.cpp, строка 17 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFailureContext)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249184"></a>

## Verse::VFailureContext::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFailureContext.cpp, строка 21 · function

```
void Verse::VFailureContext::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 21–30

```
23 Вызывает TIntrusiveTree<VFailureContext>::VisitReferencesImpl(Visitor)
24 Вызывает Visitor.Visit(Task, TEXT("Task"))
25 Вызывает Visitor.Visit(Frame, TEXT("Frame"))
26 Вызывает Visitor.Visit(IncomingEffectToken, TEXT("IncomingEffectToken"))
27 Вызывает Visitor.Visit(BatchedRefs, TEXT("BatchedRefs"))
28 Вызывает Visitor.Visit(BeforeThenEffectToken, TEXT("BeforeThenEffectToken"))
29 Вызывает Visitor.Visit(DoneEffectToken, TEXT("DoneEffectToken"))
```

<a id="sym-1249185"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFalse)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249186"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 20 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VFalse)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249187"></a>

## Verse::VFalse::InitializeGlobals

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 26 · function

```
void Verse::VFalse::InitializeGlobals(Verse::FAllocationContext Context)
```

AST · строки 26–32

```
28 Вызывает GlobalFalsePtr.Set(Context, &VFalse::New(Context))
30 Объявляет — VValue True(*GlobalFalsePtr.Get());
31 Вызывает GlobalTruePtr.Set(Context, &VOption::New(Context, True))
```

<a id="sym-1249188"></a>

## Verse::VFalse::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 34 · function

```
void Verse::VFalse::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 34–37

```
36 Операция — Builder << UTF8TEXT("false")
```

<a id="sym-1249189"></a>

## Verse::VFalse::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 39 · function

```
void Verse::VFalse::SerializeLayout(FAllocationContext Context,VFalse * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 39–45

```
41 Если (Visitor.IsLoading())
43   Записывает в This значение &GlobalFalse()
```

<a id="sym-1249190"></a>

## Verse::VFalse::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFalse.cpp, строка 47 · function

```
void Verse::VFalse::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1249191"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFastFailureContext.cpp, строка 16 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFastFailureContext)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249192"></a>

## Verse::VFastFailureContext::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFastFailureContext.cpp, строка 20 · function

```
void Verse::VFastFailureContext::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 20–28

```
22 Вызывает Visitor.Visit(Parent, TEXT("Parent"))
23 Вызывает Visitor.Visit(Frame, TEXT("Frame"))
24 Вызывает Visitor.Visit(BatchedRefs, TEXT("BatchedRefs"))
25 Вызывает Visitor.Visit(EnclosingFailureContext, TEXT("EnclosingFailureContext"))
26 Вызывает Visitor.Visit(IncomingEffectToken, TEXT("IncomingEffectToken"))
27 Вызывает Visitor.Visit(DoneEffectToken, TEXT("DoneEffectToken"))
```

<a id="sym-1249193"></a>

## Verse::VFastFailureContext::VFastFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMFastFailureContext.h, строка 53 · function

```
Verse::VFastFailureContext::VFastFailureContext(FAllocationContext Context)
```

AST · строки 53–56

```
54 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context))
55 Пустое тело функции.
```

<a id="sym-1249194"></a>

## Verse::VFastFailureContext::DidExecuteEndFastFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMFastFailureContext.h, строка 58 · function

```
bool Verse::VFastFailureContext::DidExecuteEndFastFailureContext()
```

AST · строки 58–61

```
60 Возвращает !!DonePC
```

<a id="sym-1249195"></a>

## Verse::VFastFailureContext::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMFastFailureContext.h, строка 63 · function

```
VFastFailureContext & Verse::VFastFailureContext::New(FAllocationContext Context)
```

Границы Ctags · строки 63–66

```
65 Возвращает *new (Context.AllocateFastCell(sizeof(VFastFailureContext))) VFastFailureContext(Context)
```

<a id="sym-1249196"></a>

## Verse::AppendDecimalToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatPrinting.cpp, строка 25 · function

```
void Verse::AppendDecimalToString(FUtf8StringBuilderBase & Builder,VFloat Float,EFloatStringFormat Format)
```

AST · строки 25–93

```
27 Ветка препроцессора — #if !HAS_FP_CHARCONV
28   Записывает в Format значение EFloatStringFormat::Legacy
31 Если (Float.IsNaN())
33   Вызывает Builder.Append(UTF8TEXT("NaN"))
35 Иначе
35   Если (Float == VFloat::Infinity())
37     Вызывает Builder.Append(UTF8TEXT("Inf"))
39   Иначе
39     Если (Float == -VFloat::Infinity())
41       Вызывает Builder.Append(UTF8TEXT("-Inf"))
43     Иначе
43       Если (Format == EFloatStringFormat::Legacy)
49         Вызывает Builder.Appendf(UTF8TEXT("%f"), Float.AsDouble())
51       Иначе
53         Вызывает check(Format == EFloatStringFormat::ShortestOfFixedOrScientific)
55         Ветка препроцессора — #if HAS_FP_CHARCONV
58           Объявляет — constexpr size_t NumBufferChars = 32;
59           Объявляет — char Buffer[NumBufferChars];
60           Объявляет — char* const BufferEnd = Buffer + NumBufferChars;
61           Объявляет — std::to_chars_result Result = std::to_chars(Buffer, BufferEnd, Float.AsDouble());
62           Если (!ensure(Result.ec == std::errc{}))
64             Вызывает Builder.Append(UTF8TEXT("<std::to_chars error>"))
65             Завершает вызов без значения
69           Объявляет — bool bHasDecimalPointOrExponent = false;
70           Цикл — for (char* Ptr = Buffer; Ptr != Result.ptr; ++Ptr)
72             Если (*Ptr == '.' || *Ptr == 'e')
74               Записывает в bHasDecimalPointOrExponent значение true
75               Выходит из ближайшего цикла или switch — break;
80           Если (!bHasDecimalPointOrExponent)
82             Вызывает check(Result.ptr + 2 < BufferEnd)
83             Записывает в *Result.ptr++ значение '.'
84             Записывает в *Result.ptr++ значение '0'
87           Записывает в *Result.ptr значение 0
88           Вызывает Builder.Append(FUtf8StringView(Buffer, IntCastChecked<int32>(Result.ptr - Buffer)))
89           Ветка препроцессора — #else
90             Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249197"></a>

## Helpers::ReadFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 12 · prototype

```
uint32 Helpers::ReadFloatingPointState()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1250.md#sym-1249201) · [вариант 2](symbols-1250.md#sym-1249204) · [вариант 3](symbols-1250.md#sym-1249206)

<a id="sym-1249198"></a>

## Helpers::WriteFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 13 · prototype

```
void Helpers::WriteFloatingPointState(uint32)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1250.md#sym-1249202) · [вариант 2](symbols-1250.md#sym-1249207)

Употребления имени в той же области · [строка 147](symbols-1250.md#sym-1249212)

<a id="sym-1249199"></a>

## Helpers::DesiredFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 14 · prototype

```
uint32 Helpers::DesiredFloatingPointState()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1250.md#sym-1249203) · [вариант 2](symbols-1250.md#sym-1249208)

<a id="sym-1249200"></a>

## Helpers::DoRelevantBitsMatchInFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 15 · prototype

```
bool Helpers::DoRelevantBitsMatchInFloatingPointState(uint32 A,uint32 B)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249209)

<a id="sym-1249201"></a>

## Helpers::ReadFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 26 · function

```
uint32 Helpers::ReadFloatingPointState()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64)
```

Возвращает результат _mm_getcsr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает _mm_getcsr()
```

<a id="sym-1249202"></a>

## Helpers::WriteFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 31 · function

```
void Helpers::WriteFloatingPointState(uint32 State)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64)
```

Передаёт управление _mm_setcsr с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает _mm_setcsr(State)
```

<a id="sym-1249203"></a>

## Helpers::DesiredFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 36 · function

```
uint32 Helpers::DesiredFloatingPointState()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64)
```

AST · строки 36–40

```
39 Возвращает _MM_MASK_MASK | _MM_ROUND_NEAREST | _MM_FLUSH_ZERO_OFF | _MM_DENORMALS_ZERO_OFF
```

<a id="sym-1249204"></a>

## Helpers::ReadFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 52 · function

```
uint32 Helpers::ReadFloatingPointState()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64) → #elif defined(__aarch64__) || defined(_M_ARM64)
#if defined(_MSC_VER) && !defined(__clang__)
```

AST · строки 52–58

```
57 Возвращает static_cast<uint32>(_ReadStatusReg(ARM64_FPCR))
```

<a id="sym-1249205"></a>

## Helpers::WriteFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 60 · function

```
void Helpers::WriteFloatingPointState(uint32_t State)
```

Передаёт управление _WriteStatusReg с аргументами ARM64_FPCR, State. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает _WriteStatusReg(ARM64_FPCR, State)
```

<a id="sym-1249206"></a>

## Helpers::ReadFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 67 · function

```
uint32 Helpers::ReadFloatingPointState()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64) → #elif defined(__aarch64__) || defined(_M_ARM64)
#if defined(_MSC_VER) && !defined(__clang__) → #elif defined(__GNUC__) || defined(__clang__)
```

AST · строки 67–76

```
69 Объявляет — uint64 Value;
73 Операция — __asm__ volatile("mrs %0, fpcr" : "=r"(Value))
75 Возвращает static_cast<uint32>(Value)
```

<a id="sym-1249207"></a>

## Helpers::WriteFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 78 · function

```
void Helpers::WriteFloatingPointState(uint32 State)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64) → #elif defined(__aarch64__) || defined(_M_ARM64)
#if defined(_MSC_VER) && !defined(__clang__) → #elif defined(__GNUC__) || defined(__clang__)
```

AST · строки 78–84

```
80 Объявляет — uint64 State64 = State;
81 Операция — __asm__ volatile("msr fpcr, %0" : : "r"(State64))
```

<a id="sym-1249208"></a>

## Helpers::DesiredFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 92 · function

```
uint32 Helpers::DesiredFloatingPointState()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM || defined(__INTELLISENSE__)
#if defined(_x86_64) || defined(__x86_64__) || defined(_M_AMD64) → #elif defined(__aarch64__) || defined(_M_ARM64)
```

AST · строки 92–96

```
95 Возвращает 0
```

<a id="sym-1249209"></a>

## Helpers::DoRelevantBitsMatchInFloatingPointState

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 107 · function

```
bool Helpers::DoRelevantBitsMatchInFloatingPointState(uint32 A,uint32 B)
```

AST · строки 107–110

```
109 Возвращает (A & FloatingPointStateCheckMask) == (B & FloatingPointStateCheckMask)
```

<a id="sym-1249210"></a>

## Verse::PreviousSavedStateAndWasSetPair::PreviousSavedStateAndWasSetPair

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 117 · function

```
Verse::PreviousSavedStateAndWasSetPair::PreviousSavedStateAndWasSetPair(uint32 PreviousSavedState,bool bWasSet)
```

AST · строки 117–119

```
118 Инициализирует — : PreviousSavedState(PreviousSavedState) , bWasSet(bWasSet)
119 Пустое тело функции.
```

<a id="sym-1249211"></a>

## Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 127 · function

```
Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard()
```

AST с фрагментами · строки 127–150

```
129 Объявляет — const PreviousSavedStateAndWasSetPair PreviousSavedStateAndWasSet = AutoRTFM::Open([&] AUTORTFM_DISABLE { SavedState = Helpers::ReadFloatingPointState(); const uint32 DesiredState = Helpers::DesiredFloatingPointState(); bWasSet = !Helpers::DoRelevantBitsMatchInFloatingPointState(SavedState, DesiredState); if (bWasSet) { Helpers::WriteFloatingPointState(DesiredState); } return PreviousSavedStateAndWasSetPair(SavedState, bWasSet); });
144 Если (PreviousSavedStateAndWasSet.bWasSet)
146   Вызывает AutoRTFM::PushOnAbortHandler(this, [PreviousSavedState = PreviousSavedStateAndWasSet.PreviousSavedState] { Helpers::WriteFloatingPointState(PreviousSavedState); })
```

<a id="sym-1249212"></a>

## Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard::__anon06761f310102

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 146 · function

```
Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard::__anon06761f310102
```

Лямбда AST · строки 146–148

```
146 Захват лямбды — [PreviousSavedState = PreviousSavedStateAndWasSet.PreviousSavedState]
147 Вызывает Helpers::WriteFloatingPointState(PreviousSavedState)
```

<a id="sym-1249213"></a>

## Verse::FFloatStateSaveRestoreGuard::~FFloatStateSaveRestoreGuard

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatStateSaveRestore.cpp, строка 152 · function

```
Verse::FFloatStateSaveRestoreGuard::~FFloatStateSaveRestoreGuard()
```

AST с фрагментами · строки 152–167

```
154 Если (bWasSet)
156   Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { // Check that the floating point state remained as we set it. If this fails // it is likely that someone trashed the control registers and did not set // them back correctly (and thus all operations in the VM would have computed // wrong results!). checkSlow(Helpers::DoRelevantBitsMatchInFloatingPointState(Helpers::DesiredFloatingPointState(), Helpers::ReadFloatingPointState())); Helpers::WriteFloatingPointState(SavedState); })
165   Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1249214"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFloatType)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249215"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 16 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VFloatType)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249216"></a>

## Verse::HasUnconstrainedMin

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 19 · function

```
bool Verse::HasUnconstrainedMin(const VFloatType & Type)
```

AST · строки 19–22

```
21 Возвращает Type.GetMin() == -VFloat::Infinity()
```

<a id="sym-1249217"></a>

## Verse::Subsumes

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 24 · function

```
bool Verse::Subsumes(const VFloatType & Type,VFloat Value)
```

AST · строки 24–31

```
26 Если (Value.IsNaN())
28   Возвращает HasUnconstrainedMin(Type) && Type.GetMax().IsNaN()
30 Возвращает Type.GetMin() <= Value && (Type.GetMax().IsNaN() || Type.GetMax() >= Value)
```

<a id="sym-1249218"></a>

## Verse::VFloatType::SubsumesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 33 · function

```
bool Verse::VFloatType::SubsumesImpl(FAllocationContext Context,VValue Value)
```

AST · строки 33–40

```
35 Если (!Value.IsFloat())
37   Возвращает false
39 Возвращает Verse::Subsumes(*this, Value.AsFloat())
```

<a id="sym-1249219"></a>

## Verse::VFloatType::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 42 · function

```
void Verse::VFloatType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 42–77

```
44 Объявляет — const bool bUnconstrainedMin = HasUnconstrainedMin(*this);
46 Объявляет — const bool bUnconstrainedMax = GetMax().IsNaN() || (GetMax().IsInfinite() && !bUnconstrainedMin);
47 Если (bUnconstrainedMin && bUnconstrainedMax)
49   Операция — Builder << UTF8TEXT("float")
51 Иначе
51   Если (bUnconstrainedMin)
53     Операция — Builder << UTF8TEXT("type{:float<=")
54     Вызывает AppendDecimalToString(Builder, GetMax())
55     Операция — Builder << UTF8TEXT('}')
57   Иначе
57     Если (bUnconstrainedMax)
59       Операция — Builder << UTF8TEXT("type{:float>=")
60       Вызывает AppendDecimalToString(Builder, GetMin())
61       Операция — Builder << UTF8TEXT('}')
63     Иначе
63       Если (GetMin() == GetMax())
65         Операция — Builder << UTF8TEXT("type{")
66         Вызывает AppendDecimalToString(Builder, GetMin())
67         Операция — Builder << UTF8TEXT('}')
69       Иначе
71         Операция — Builder << UTF8TEXT("type{:float>=")
72         Вызывает AppendDecimalToString(Builder, GetMin())
73         Операция — Builder << UTF8TEXT("<=")
74         Вызывает AppendDecimalToString(Builder, GetMax())
75         Операция — Builder << UTF8TEXT('}')
```

<a id="sym-1249220"></a>

## Verse::VFloatType::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 79 · function

```
TSharedPtr<FJsonValue> Verse::VFloatType::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 79–95

```
81 Объявляет — const bool bUnconstrainedMin = GetMin() == -VFloat::Infinity();
83 Объявляет — const bool bUnconstrainedMax = GetMax().IsNaN() || (GetMax().IsInfinite() && !bUnconstrainedMin);
84 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
85 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::NumberString)
86 Если (!bUnconstrainedMin)
88   Вызывает Object->SetField(JSON_FIELD(Minimum), MakeShared<FJsonValueNumber>(GetMin().AsDouble()))
90 Если (!bUnconstrainedMax)
92   Вызывает Object->SetField(JSON_FIELD(Maximum), MakeShared<FJsonValueNumber>(GetMax().AsDouble()))
94 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1249221"></a>

## Verse::VFloatType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 97 · function

```
VValue Verse::VFloatType::FromJSONImpl(FRunningContext,const FJsonValue & JsonValue,EValueJSONFormat,FFromJsonCallback)
```

AST · строки 97–110

```
99 Объявляет — double DoubleValue;
100 Если (!JsonValue.TryGetNumber(DoubleValue))
102   Возвращает {}
104 Объявляет — VFloat Result{DoubleValue};
105 Если (!Verse::Subsumes(*this, Result))
107   Возвращает {}
109 Возвращает Result
```

<a id="sym-1249222"></a>

## Verse::VFloatType::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 112 · function

```
void Verse::VFloatType::SerializeLayout(FAllocationContext Context,VFloatType * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 112–118

```
114 Если (Visitor.IsLoading())
116   Записывает в This значение &VFloatType::New(Context, VFloat(), VFloat())
```

<a id="sym-1249223"></a>

## Verse::VFloatType::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFloatType.cpp, строка 120 · function

```
void Verse::VFloatType::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor & Visitor)
```

AST · строки 120–131

```
122 Объявляет — double ScratchMin = Min.AsDouble();
123 Объявляет — double ScratchMax = Max.AsDouble();
124 Вызывает Visitor.Visit(ScratchMin, TEXT("Min"))
125 Вызывает Visitor.Visit(ScratchMax, TEXT("Max"))
126 Если (Visitor.IsLoading())
128   Записывает в Min значение VFloat(ScratchMin)
129   Записывает в Max значение VFloat(ScratchMax)
```

<a id="sym-1249224"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFrame.cpp, строка 16 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFrame)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249225"></a>

## Verse::VFrame::GetStackDescription

Source/Runtime/CoreUObject/Private/VerseVM/VVMFrame.cpp, строка 19 · function

```
void Verse::VFrame::GetStackDescription(FStringBuilderBase & StringBuilder,const FOp * PC) const
```

AST · строки 19–38

```
21 Если (Procedure)
23   Операция — StringBuilder << TEXT("\t")
24   Если (const VUniqueString* FilePath = Procedure->FilePath.Get(); FilePath && !FilePath->AsStringView().IsEmpty())
26     Операция — StringBuilder << FilePath->AsStringView()
28   Если (const VUniqueString* Name = Procedure->Name.Get(); Name && !Name->AsStringView().IsEmpty())
30     Операция — StringBuilder << TEXT(" ") << Name->AsStringView()
32   Если (const FLocation* Loc = PC ? Procedure->GetLocation(*PC) : nullptr)
34     Операция — StringBuilder << TEXT(":") << Loc->Line
36   Операция — StringBuilder << TEXT("\n")
```

<a id="sym-1249226"></a>

## Verse::VFrame::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFrame.cpp, строка 41 · function

```
void Verse::VFrame::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 41–47

```
43 Вызывает Visitor.Visit(CallerFrame, TEXT("CallerFrame"))
44 Вызывает Visitor.Visit(ReturnSlot, TEXT("ReturnSlot"))
45 Вызывает Visitor.Visit(Procedure, TEXT("Procedure"))
46 Вызывает Visitor.Visit(Registers, NumRegisters, TEXT("Registers"))
```

<a id="sym-1249227"></a>

## Verse::VFrame::InitializeGlobals

Source/Runtime/CoreUObject/Private/VerseVM/VVMFrame.cpp, строка 51 · function

```
void Verse::VFrame::InitializeGlobals(FAllocationContext Context)
```

AST · строки 51–55

```
53 Объявляет — VProcedure& EmptyProcedure = VProcedure::NewUninitialized(Context, 0, 0, 0, 0, 0, 0, 0, 0);
54 Вызывает GlobalEmptyFrame.Set(Context, &VFrame::New(Context, nullptr, nullptr, nullptr, EmptyProcedure))
```

<a id="sym-1249228"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VFunction)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249229"></a>

## Verse::VFunction::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 19 · function

```
void Verse::VFunction::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 19–24

```
21 Вызывает Visitor.Visit(Procedure, TEXT("Procedure"))
22 Вызывает Visitor.Visit(Self, TEXT("Self"))
23 Вызывает Visitor.Visit(ParentScope, TEXT("ParentScope"))
```

<a id="sym-1249230"></a>

## Verse::VFunction::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 26 · function

```
void Verse::VFunction::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 26–60

```
28 Объявляет — VUniqueString* Name = nullptr;
29 Если (VProcedure* Bytecode = Procedure.Get().DynamicCast<VProcedure>())
31   Записывает в Name значение Bytecode->Name.Get()
33 Иначе
33   Если (VNativeProcedure* Thunk = Procedure.Get().DynamicCast<VNativeProcedure>())
35     Записывает в Name значение Thunk->Name.Get()
38 Если (IsCellFormat(Format))
40   Вызывает Builder.Append(TEXT("Name="))
41   Вызывает Name->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
42   Если (Self)
44     Вызывает Builder.Append(TEXT(", Self="))
47     Объявляет — VValue SelfValue = Self.Get();
48     Вызывает SelfValue.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
50   Если (ParentScope)
52     Вызывает Builder.Append(TEXT(", ParentScope="))
53     Вызывает ParentScope->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
56 Иначе
58   Операция — Builder << Name->AsStringView()
```

<a id="sym-1249231"></a>

## Verse::VFunction::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 62 · function

```
void Verse::VFunction::SerializeLayout(FAllocationContext Context,VFunction * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 62–68

```
64 Если (Visitor.IsLoading())
66   Записывает в This значение new (Context.AllocateFastCell(sizeof(VFunction))) VFunction(Context, VValue(), VValue(), nullptr)
```

<a id="sym-1249232"></a>

## Verse::VFunction::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 70 · function

```
void Verse::VFunction::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 70–75

```
72 Вызывает Visitor.Visit(Procedure, TEXT("Procedure"))
73 Вызывает Visitor.Visit(Self, TEXT("Self"))
74 Вызывает Visitor.Visit(ParentScope, TEXT("ParentScope"))
```

<a id="sym-1249233"></a>

## Verse::VFunction::HasSelf

Source/Runtime/CoreUObject/Private/VerseVM/VVMFunction.cpp, строка 77 · function

```
bool Verse::VFunction::HasSelf() const
```

AST · строки 77–80

```
79 Возвращает !Self.Get().IsUninitialized()
```

<a id="sym-1249234"></a>

## Verse::FGlobalHeapCensusRoot::FGlobalHeapCensusRoot

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalHeapCensusRoot.cpp, строка 14 · function

```
Verse::FGlobalHeapCensusRoot::FGlobalHeapCensusRoot()
```

AST · строки 14–20

```
16 Объявляет — using namespace UE;
17 Объявляет — TUniqueLock Lock(FHeap::GlobalCensusRootMutex);
18 Вызывает V_DIE_UNLESS(FHeap::bIsInitialized)
19 Вызывает FHeap::GlobalCensusRoots->Push(this)
```

<a id="sym-1249235"></a>

## Verse::FGlobalHeapRoot::FGlobalHeapRoot

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalHeapRoot.cpp, строка 14 · function

```
Verse::FGlobalHeapRoot::FGlobalHeapRoot()
```

AST · строки 14–20

```
16 Объявляет — using namespace UE;
17 Объявляет — TUniqueLock Lock(FHeap::GlobalRootMutex);
18 Вызывает V_DIE_UNLESS(FHeap::bIsInitialized)
19 Вызывает FHeap::GlobalRoots->Push(this)
```

<a id="sym-1249236"></a>

## Verse::FGlobalTrivialEmergentTypePtrRoot::FGlobalTrivialEmergentTypePtrRoot

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalTrivialEmergentTypePtr.cpp, строка 17 · function

```
Verse::FGlobalTrivialEmergentTypePtrRoot::FGlobalTrivialEmergentTypePtrRoot(FAccessContext Context,VEmergentType * Type)
```

AST · строки 17–20

```
18 Инициализирует — : EmergentType(Context, Type)
19 Пустое тело функции.
```

<a id="sym-1249237"></a>

## Verse::FGlobalTrivialEmergentTypePtrRoot::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalTrivialEmergentTypePtr.cpp, строка 22 · function

```
void Verse::FGlobalTrivialEmergentTypePtrRoot::Visit(FMarkStackVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает VisitImpl(Visitor)
```

<a id="sym-1249238"></a>

## Verse::FGlobalTrivialEmergentTypePtrRoot::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalTrivialEmergentTypePtr.cpp, строка 23 · function

```
void Verse::FGlobalTrivialEmergentTypePtrRoot::Visit(FAbstractVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает VisitImpl(Visitor)
```

<a id="sym-1249239"></a>

## Verse::FGlobalTrivialEmergentTypePtrRoot::VisitImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalTrivialEmergentTypePtr.cpp, строка 26 · function

```
void Verse::FGlobalTrivialEmergentTypePtrRoot::VisitImpl(VisitorType & Visitor)
```

AST · строки 26–29

```
28 Вызывает Visitor.Visit(EmergentType, TEXT("EmergentType"))
```

<a id="sym-1249240"></a>

## Verse::FGlobalTrivialEmergentTypePtr::GetSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMGlobalTrivialEmergentTypePtr.cpp, строка 34 · function

```
VEmergentType & Verse::FGlobalTrivialEmergentTypePtr::GetSlow(FAllocationContext Context,VCppClassInfo * ClassInfo,bool bWithShape)
```

Границы Ctags · строки 34–52

```
36 Объявляет — VShape* Shape = bWithShape ? VShape::New(Context, {}) : nullptr;
37 Объявляет — VEmergentType* Object = VEmergentType::New(Context, Shape, VTrivialType::Singleton.Get(), ClassInfo);
38 Объявляет — VEmergentType* Expected = nullptr;
39 Вызывает EmergentType.compare_exchange_strong(Expected, Object)
40 Объявляет — VEmergentType* Result;
41 Если (Expected)
43   Записывает в Result значение Expected
45 Иначе
47   Записывает в Result значение Object
48   Операция — new FGlobalTrivialEmergentTypePtrRoot(Context, Object)
50 Вызывает V_DIE_UNLESS(EmergentType.load() == Result)
51 Возвращает *Result
```

<a id="sym-1249241"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 42 · prototype

```
LLM_DEFINE_TAG(Libpas)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1249242"></a>

## Verse::HandlePASAssertionFailure

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 87 · function

```
void Verse::HandlePASAssertionFailure(const char * Filename,int Line,const char * Function,const char * Expression,const uint64_t * MaybeExtra)
```

AST с фрагментами · строки 87–108

```
89 Ветка препроцессора — #if DO_CHECK || DO_GUARD_SLOW || DO_ENSURE
90   Если (MaybeExtra)
92     Вызывает FDebug::CheckVerifyFailedImpl2(Expression, Filename, Line, TEXT("libpas assert in %hs failed with extra detail %" PRIu64), Function, *MaybeExtra)
94   Иначе
96     Вызывает FDebug::CheckVerifyFailedImpl2(Expression, Filename, Line, TEXT("libpas assert in %hs failed"), Function)
98   Ветка препроцессора — #else
99     Если (MaybeExtra)
101       Вызывает UE_LOG(LogVerseGC, Fatal, TEXT("Assertion failed: %hs [File:%hs] [Line: %i] \nlibpas assert in %hs failed with extra detail %" PRIu64 "\n"), Expression, Filename, Line, Function, *MaybeExtra)
103     Иначе
105       Вызывает UE_LOGF(LogVerseGC, Fatal, "Assertion failed: %s [File:%s] [Line: %i] \nlibpas assert in %s failed\n", Expression, Filename, Line, Function)
```

<a id="sym-1249243"></a>

## Verse::HandlePASPanic

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 110 · function

```
void Verse::HandlePASPanic(const char * Format,va_list ArgList)
```

AST · строки 110–115

```
112 Объявляет — TAnsiStringBuilder<256> Builder;
113 Вызывает Builder.AppendV(Format, ArgList)
114 Вызывает UE_LOGF(LogVerseGC, Fatal, "libpas panic: %s", *Builder)
```

<a id="sym-1249244"></a>

## Verse::HandlePASOOM

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 117 · function

```
void Verse::HandlePASOOM()
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 117–121

```
120 Вызывает FPlatformMemory::OnOutOfMemory(0, 0)
```

<a id="sym-1249245"></a>

## Verse::FHeap::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 123 · function

```
void Verse::FHeap::Initialize()
```

AST · строки 123–193

```
125 Если (!bIsInitialized)
128   Вызывает pas_set_assertion_failure_callback(HandlePASAssertionFailure)
129   Вызывает pas_set_panic_callback(HandlePASPanic)
130   Вызывает pas_set_oom_callback(HandlePASOOM)
132   Записывает в FastSpace значение FSubspace::Create()
133   Записывает в AuxSpace значение FSubspace::Create()
134   Записывает в DestructorSpace значение FSubspace::Create()
135   Записывает в CensusSpace значение FSubspace::Create()
136   Записывает в DestructorAndCensusSpace значение FSubspace::Create()
137   Записывает в EmergentSpace значение FSubspace::Create(EmergentAlignment, EmergentReservationSize)
139   Записывает в DestructorIterationSet значение FHeapIterationSet::Create()
140   Записывает в CensusIterationSet значение FHeapIterationSet::Create()
142   Вызывает DestructorIterationSet->Add(DestructorSpace)
143   Вызывает DestructorIterationSet->Add(DestructorAndCensusSpace)
144   Вызывает CensusIterationSet->Add(CensusSpace)
145   Вызывает CensusIterationSet->Add(DestructorAndCensusSpace)
146   Записывает в EmergentTypeBase значение EmergentSpace->GetBase()
148   Записывает в verse_heap_live_bytes_trigger_threshold значение static_cast<size_t>(CVarHeapMinimumTrigger.GetValueOnAnyThread())
149   Записывает в verse_heap_live_bytes_trigger_callback значение LiveBytesTriggerCallback
151   Записывает в LiveNativeBytes значение 0
152   Записывает в MarkedNativeBytes значение 0
154   Вызывает verse_heap_did_become_ready_for_allocation()
155   Записывает в bIsInitialized значение true
157   Записывает в OnLLMTickHandle значение FCoreDelegates::OnLowLevelMemTrackerTick.AddStatic(&FHeap::OnLowLevelMemTrackerTick)
159   Если (!FPlatformProcess::SupportsMultithreading())
161     Записывает в bWithoutThreading значение true
166     Вызывает pas_scavenger_suspend()
169   Записывает в CollectorThread значение new FThread(TEXT("Verse GC Thread"), CollectorThreadMain, 0, TPri_Normal, FThreadAffinity(), FThread::Forkable)
172   Объявляет — FIOContext Context = FIOContext::CreateForManualStackScanning();
173   Вызывает Context.AcquireAccessForManualStackScanning()
176   Вызывает check(GConfig)
177   Объявляет — bool bEnableFrankenGC = true;
178   Вызывает GConfig->GetBool(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.EnableFrankenGC"), bEnableFrankenGC, GEngineIni)
181   Если (FParse::Param(FCommandLine::Get(), TEXT("DisableFrankenGC")))
183     Записывает в bEnableFrankenGC значение false
185   Иначе
185     Если (FParse::Param(FCommandLine::Get(), TEXT("EnableFrankenGC")))
187       Записывает в bEnableFrankenGC значение true
191   Вызывает UE::GC::EnableFrankenGCMode(bEnableFrankenGC)
```

<a id="sym-1249246"></a>

## Verse::FHeap::Deinitialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 195 · function

```
void Verse::FHeap::Deinitialize()
```

AST · строки 195–204

```
197 Если (bIsInitialized)
199   Объявляет — FRunningContext RunningContext = FRunningContextPromise{};
200   Объявляет — FIOContext Context = RunningContext.RelinquishAccessForManualStackScanning();
201   Вызывает Context.ReleaseForManualStackScanning()
202   Вызывает FCoreDelegates::OnLowLevelMemTrackerTick.Remove(OnLLMTickHandle)
```

<a id="sym-1249247"></a>

## Verse::FHeap::OnLowLevelMemTrackerTick

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 206 · function

```
void Verse::FHeap::OnLowLevelMemTrackerTick()
```

AST · строки 206–214

```
208 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
209   Объявляет — pas_heap_summary HeapSummary = pas_all_heaps_lock_and_compute_total_non_utility_summary(pas_lock_is_not_held);
211   Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Platform, LLM_TAG_NAME(Libpas), ELLMTagSet::None, HeapSummary.committed, /*bAddToTotal*/ false)
212   Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(Libpas), ELLMTagSet::None, HeapSummary.allocated, /*bAddToTotal*/ false)
```

<a id="sym-1249248"></a>

## Verse::FHeap::IsWithoutThreadingDuringCollection

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 216 · function

```
bool Verse::FHeap::IsWithoutThreadingDuringCollection()
```

AST · строки 216–229

```
218 Если (bWithoutThreading)
222   Вызывает V_DIE_IF(FForkProcessHelper::IsForkedMultithreadInstance())
223   Возвращает true
225 Иначе
227   Возвращает false
```

<a id="sym-1249249"></a>

## Verse::FHeap::NormalizeWithoutThreadingAtCollectionStart

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 231 · function

```
bool Verse::FHeap::NormalizeWithoutThreadingAtCollectionStart()
```

AST · строки 231–262

```
233 Объявляет — using namespace UE;
235 Если (bWithoutThreading)
237   Вызывает V_DIE_UNLESS(State == EState::Idle)
242   Если (FForkProcessHelper::IsForkedMultithreadInstance())
244     Объявляет — TUniqueLock Lock(Mutex);
245     Вызывает V_DIE_UNLESS(State == EState::Idle)
246     Если (bWithoutThreading)
248       Вызывает pas_scavenger_resume()
249       Записывает в bWithoutThreading значение false
251     Возвращает false
253   Иначе
255     Возвращает true
258 Иначе
260   Возвращает false
```

<a id="sym-1249250"></a>

## Verse::FHeap::CollectorThreadMain

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 264 · function

```
void Verse::FHeap::CollectorThreadMain()
```

Передаёт управление FIOContext::Create с аргументами CollectorThreadBody, EContextHeapRole::Collector. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает FIOContext::Create(CollectorThreadBody, EContextHeapRole::Collector)
```

<a id="sym-1249251"></a>

## Verse::FHeap::CollectorThreadBody

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 269 · function

```
void Verse::FHeap::CollectorThreadBody(FIOContext Context)
```

AST · строки 269–281

```
271 Вызывает V_DIE_UNLESS(State == EState::Idle)
273 Вызывает NormalizeWithoutThreadingAtCollectionStart()
275 Вызывает UE_LOGF(LogVerseGC, Verbose, "GC thread starting!")
276 Цикл — for (;;)
278   Вызывает WaitForTrigger(Context)
279   Вызывает RunCollectionCycle(Context)
```

<a id="sym-1249252"></a>

## Verse::FHeap::WaitForTrigger

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 283 · function

```
void Verse::FHeap::WaitForTrigger(FIOContext Context)
```

AST · строки 283–295

```
285 Объявляет — using namespace UE;
286 Объявляет — TUniqueLock Lock(Mutex);
287 Вызывает V_DIE_UNLESS(RequestedCycleVersion >= CompletedCycleVersion)
288 Вызывает V_DIE_UNLESS(State == EState::Idle)
289 Вызывает V_DIE_IF(bIsGCReadyForExternalMarking)
290 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
291 Цикл с условием — while (RequestedCycleVersion == CompletedCycleVersion)
293   Вызывает ConditionVariable.Wait(Mutex)
```

<a id="sym-1249253"></a>

## Verse::FHeap::RunCollectionCycle

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 297 · function

```
void Verse::FHeap::RunCollectionCycle(FIOContext Context)
```

AST · строки 297–316

```
299 Вызывает V_DIE_UNLESS(State == EState::Idle)
301 Вызывает RunPreMarking(Context)
303 Тело цикла — do
305   Вызывает V_DIE_UNLESS(State == EState::Marking)
307   Вызывает Mark(Context)
303 Условие продолжения — (!AttemptToTerminate(Context))
311 Вызывает V_DIE_UNLESS(State == EState::PostMarking)
313 Вызывает RunPostMarking(Context)
315 Вызывает V_DIE_UNLESS(State == EState::Idle)
```

<a id="sym-1249254"></a>

## Verse::FHeap::RunPreMarking

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 318 · function

```
void Verse::FHeap::RunPreMarking(FIOContext Context)
```

AST · строки 318–330

```
320 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8416")
322 Вызывает V_DIE_UNLESS(State == EState::Idle)
324 Записывает в TimeOfPreMarking значение FPlatformTime::Seconds()
325 Вызывает BeginCollection(Context)
327 Вызывает V_DIE_UNLESS(State == EState::Marking)
329 Вызывает MarkRoots(Context)
```

<a id="sym-1249255"></a>

## Verse::FHeap::RunPostMarking

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 332 · function

```
void Verse::FHeap::RunPostMarking(FIOContext Context)
```

AST · строки 332–353

```
334 Вызывает UE_LOGF(LogVerseGC, Verbose, "GC marking terminated!")
336 Вызывает V_DIE_UNLESS(State == EState::PostMarking)
338 Записывает в State значение EState::Census
339 Вызывает ConductCensus(Context)
341 Записывает в State значение EState::Destroying
342 Вызывает RunDestructors(Context)
344 Записывает в State значение EState::Sweeping
345 Вызывает Sweep(Context)
347 Записывает в State значение EState::Finishing
348 Вызывает EndCollection(Context)
350 Вызывает V_DIE_UNLESS(State == EState::Idle)
352 Обновляет TotalTimeSpentCollecting операцией += с FPlatformTime::Seconds() - TimeOfPreMarking
```

<a id="sym-1249256"></a>

## Verse::FHeap::BeginCollection

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 355 · function

```
void Verse::FHeap::BeginCollection(FIOContext Context)
```

AST · строки 355–413

```
357 Объявляет — using namespace UE;
359 Вызывает UE_LOGF(LogVerseGC, Verbose, "GC received trigger for GC %llu", CompletedCycleVersion + 1)
361 Вызывает V_DIE_UNLESS(RequestedCycleVersion > CompletedCycleVersion)
362 Вызывает V_DIE_UNLESS(State == EState::Idle)
363 Вызывает V_DIE_IF(bIsGCReadyForExternalMarking)
364 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
365 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::Inactive)
368 Объявляет — TUniqueLock Lock(Mutex);
369 Если (!IsWithoutThreadingDuringCollection())
371   Цикл с условием — while (bIsExternallyControlled && !bIsGCMarkingExternallySignaled)
373     Вызывает ConditionVariable.Wait(Mutex)
379 Записывает в bIsTerminated значение false
383 Вызывает verse_heap_mark_bits_page_commit_controller_lock()
386 Объявляет — TUniqueLock Lock(Mutex);
387 Записывает в State значение EState::Marking
390 Вызывает Context.SoftHandshake([](FHandshakeContext) {})
393 Объявляет — TUniqueLock Lock(Mutex);
394 Если (bIsExternallyControlled)
396   Вызывает V_DIE_UNLESS(bIsGCMarkingExternallySignaled)
397   Записывает в bIsGCReadyForExternalMarking значение true
398   Вызывает ConditionVariable.NotifyAll()
402 Вызывает verse_heap_start_allocating_black_before_handshake()
403 Вызывает Context.SoftHandshake([](FHandshakeContext TargetContext) { TargetContext.StopAllocators(); })
407 Записывает в LiveCellBytesAtStart значение verse_heap_live_bytes
408 Записывает в MarkedNativeBytes значение 0
410 Объявляет — size_t CurrentLiveNativeBytes = LiveNativeBytes;
412 Вызывает UE_LOGF(LogVerseGC, Verbose, "Starting with live cell bytes %zu, native bytes %zu, total bytes %zu", LiveCellBytesAtStart, CurrentLiveNativeBytes, LiveCellBytesAtStart + CurrentLiveNativeBytes)
```

<a id="sym-1249257"></a>

## Verse::FHeap::BeginCollection::__anon56c9b8850102

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 390 · function

```
Verse::FHeap::BeginCollection::__anon56c9b8850102(FHandshakeContext)
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — []
390 Пустое тело функции.
```

<a id="sym-1249258"></a>

## Verse::FHeap::BeginCollection::__anon56c9b8850202

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 403 · function

```
Verse::FHeap::BeginCollection::__anon56c9b8850202(FHandshakeContext TargetContext)
```

Лямбда AST · строки 403–405

```
403 Захват лямбды — []
404 Вызывает TargetContext.StopAllocators()
```

<a id="sym-1249259"></a>

## Verse::FHeap::MarkRoots

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 415 · function

```
void Verse::FHeap::MarkRoots(FIOContext Context)
```

AST · строки 415–446

```
417 Объявляет — using namespace UE;
418 Вызывает V_DIE_UNLESS(State == EState::Marking)
419 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::Inactive)
420 Вызывает V_DIE_IF(bIsTerminated)
421 Объявляет — FMarkStack MyMarkStack;
430 Объявляет — TArray<FGlobalHeapRoot*> RootsSnapshot;
432 Объявляет — TUniqueLock Lock(GlobalRootMutex);
433 Записывает в RootsSnapshot значение *GlobalRoots
436 Объявляет — FMarkStackVisitor Visitor(MyMarkStack);
437 Перебор — for (FGlobalHeapRoot* Root : RootsSnapshot)
439   Вызывает Root->Visit(Visitor)
443 Объявляет — TUniqueLock Lock(Mutex);
444 Вызывает MarkStack->Append(MoveTemp(MyMarkStack))
```

<a id="sym-1249260"></a>

## Verse::FHeap::Mark

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 448 · function

```
void Verse::FHeap::Mark(FIOContext Context)
```

AST · строки 448–472

```
450 Объявляет — using namespace UE;
451 Вызывает V_DIE_UNLESS(State == EState::Marking)
452 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::Inactive)
453 Вызывает V_DIE_IF(bIsTerminated)
454 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
455 Цикл — for (;;)
457   Объявляет — FMarkStack MyMarkStack;
459   Объявляет — TUniqueLock Lock(Mutex);
460   Вызывает MyMarkStack.Append(MoveTemp(*MarkStack))
462   Если (MyMarkStack.IsEmpty())
464     Выходит из ближайшего цикла или switch — break;
466   Объявляет — FMarkStackVisitor Visitor(MyMarkStack);
467   Цикл с условием — while (VCell* Cell = MyMarkStack.Pop())
469     Вызывает Cell->VisitReferences(Visitor)
```

<a id="sym-1249261"></a>

## Verse::FHeap::Terminate

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 474 · function

```
void Verse::FHeap::Terminate()
```

AST · строки 474–505

```
476 Вызывает V_DIE_IF(bIsTerminated)
477 Вызывает V_DIE_UNLESS(Mutex.IsLocked())
478 Вызывает V_DIE_UNLESS(MarkStack->IsEmpty())
481 Вызывает V_DIE_IF(NumThreadsToScanStackManually)
482 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
483 Вызывает V_DIE_IF(bIsGCReadyForExternalMarking)
484 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
491 Вызывает AUTORTFM_SANITIZER_ONLY(V_DIE_IF(AutoRTFM::Sanitizer::AnyTransactionsInFlight()))
493 Записывает в State значение EState::PostMarking
494 Записывает в bIsGCTerminatingExternally значение false
495 Записывает в WeakBarrierState значение EWeakBarrierState::CheckMarkedOnRead
497 Вызывает CheckCycleTriggerInvariants()
498 Вызывает V_DIE_UNLESS(CompletedMarkingCycleVersion == CompletedCycleVersion)
499 Операция — CompletedMarkingCycleVersion++
500 Вызывает CheckCycleTriggerInvariants()
501 Вызывает V_DIE_UNLESS(CompletedMarkingCycleVersion == CompletedCycleVersion + 1)
503 Записывает в bIsTerminated значение true
504 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1249262"></a>

## Verse::FHeap::CancelTermination

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 507 · function

```
void Verse::FHeap::CancelTermination()
```

AST · строки 507–511

```
509 Записывает в bIsGCTerminationWaitingForExternalSignal значение false
510 Записывает в WeakBarrierState значение EWeakBarrierState::Inactive
```

<a id="sym-1249263"></a>

## Verse::FHeap::AttemptToTerminate

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 513 · function

```
bool Verse::FHeap::AttemptToTerminate(FIOContext Context)
```

AST · строки 513–658

```
515 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8416")
517 Объявляет — using namespace UE;
518 Вызывает V_DIE_IF(bIsTerminated)
519 Вызывает V_DIE_UNLESS(State == EState::Marking)
520 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
523 Объявляет — TUniqueLock Lock(Mutex);
524 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::Inactive)
525 Записывает в WeakBarrierState значение EWeakBarrierState::AttemptingToTerminate
528 Вызывает Context.SoftHandshake([](FHandshakeContext TargetContext) { if (TargetContext.UsesManualStackScanning()) { if (IsWithoutThreadingDuringCollection()) { // If UE is in -nothreading mode before fork, then we assume that: // // - There is only one context. // - That context uses manual stack scanning (since it's the UE context and that one always uses manual stack scanning).
				// - The GC is only triggered at points where there is no stack.
				// - We aren't in a transaction. V_DIE_IF(TargetContext.CurrentTransaction()); } else { // FIXME: Really, what we want, is that this thread isn't even part of the soft handshake. We just tell the thread to do this // using normal locking protocol. But this is good enough for now! TUniqueLock Lock(Mutex); FContextImpl* Impl = TargetContext.GetImpl(); V_DIE_UNLESS(Impl->StateMutex.IsLocked()); V_DIE_IF(Impl->bManualStackScanRequested && Impl->bIsInManuallyEmptyStack); if (!Impl->bManualStackScanRequested && !Impl->bIsInManuallyEmptyStack) { NumThreadsToScanStackManually++; Impl->bManualStackScanRequested = true; } } } else { TargetContext.MarkConservativeStack(); } TargetContext.MarkReferencedCells(); // FIXME: Need a test for this in the UsesManualStackScanning() case (i.e. barrier execution). TUniqueLock Lock(Mutex); MarkStack->Append(MoveTemp(TargetContext.GetMarkStack())); ConditionVariable.NotifyAll(); })
569 Если (FSamplingProfiler* SamplingProfiler = GetSamplingProfiler())
571   Объявляет — FMarkStack TempMarkStack;
572   Вызывает SamplingProfiler->MarkReferencedCells(TempMarkStack)
574   Объявляет — TUniqueLock Lock(Mutex);
575   Вызывает MarkStack->Append(MoveTemp(TempMarkStack))
579 Объявляет — TUniqueLock Lock(Mutex);
580 Если (MarkStack->IsEmpty() && WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
601   Если (IsWithoutThreadingDuringCollection())
603     Вызывает V_DIE_IF(NumThreadsToScanStackManually)
605     Если (bIsExternallyControlled)
607       Записывает в bIsGCTerminationWaitingForExternalSignal значение true
608       Возвращает false
611   Иначе
613     Если (bIsExternallyControlled)
615       Записывает в bIsGCTerminationWaitingForExternalSignal значение true
616       Вызывает V_DIE_IF(bIsGCTerminatingExternally)
636     Цикл с условием — while (!bIsTerminated && MarkStack->IsEmpty() && (NumThreadsToScanStackManually || bIsGCTerminationWaitingForExternalSignal) && WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
638       Вызывает ConditionVariable.Wait(Mutex)
642 Если (bIsTerminated)
646   Возвращает true
648 Иначе
648   Если (MarkStack->IsEmpty() && WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
650     Вызывает Terminate()
651     Возвращает true
653   Иначе
655     Вызывает CancelTermination()
656     Возвращает false
```

<a id="sym-1249264"></a>

## Verse::FHeap::AttemptToTerminate::__anon56c9b8850302

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 528 · function

```
Verse::FHeap::AttemptToTerminate::__anon56c9b8850302(FHandshakeContext TargetContext)
```

Лямбда AST · строки 528–567

```
528 Захват лямбды — []
529 Если (TargetContext.UsesManualStackScanning())
531   Если (IsWithoutThreadingDuringCollection())
539     Вызывает V_DIE_IF(TargetContext.CurrentTransaction())
541   Иначе
545     Объявляет — TUniqueLock Lock(Mutex);
546     Объявляет — FContextImpl* Impl = TargetContext.GetImpl();
547     Вызывает V_DIE_UNLESS(Impl->StateMutex.IsLocked())
548     Вызывает V_DIE_IF(Impl->bManualStackScanRequested && Impl->bIsInManuallyEmptyStack)
549     Если (!Impl->bManualStackScanRequested && !Impl->bIsInManuallyEmptyStack)
551       Операция — NumThreadsToScanStackManually++
552       Записывает в Impl->bManualStackScanRequested значение true
556 Иначе
558   Вызывает TargetContext.MarkConservativeStack()
561 Вызывает TargetContext.MarkReferencedCells()
564 Объявляет — TUniqueLock Lock(Mutex);
565 Вызывает MarkStack->Append(MoveTemp(TargetContext.GetMarkStack()))
566 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1249265"></a>

## Verse::FHeap::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 660 · function

```
void Verse::FHeap::ConductCensus(FIOContext Context)
```

AST · строки 660–711

```
662 Объявляет — using namespace UE;
664 Вызывает V_DIE_UNLESS(State == EState::Census)
665 Вызывает V_DIE_UNLESS(bIsTerminated)
666 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead)
675 Объявляет — TArray<FHeapPageHeader*> MyWeakKeyMapsByHeader;
677 Объявляет — TUniqueLock Lock(WeakKeyMapsMutex);
678 Вызывает MyWeakKeyMapsByHeader.Append(MoveTemp(*WeakKeyMapsByHeader))
680 Вызывает MyWeakKeyMapsByHeader.RemoveAll([](FHeapPageHeader* Header) -> bool { FWeakKeyMapGuard Guard(Header); return Guard.ConductCensus(); })
684 Если (!MyWeakKeyMapsByHeader.IsEmpty())
686   Объявляет — TUniqueLock Lock(WeakKeyMapsMutex);
687   Вызывает MyWeakKeyMapsByHeader.Append(*WeakKeyMapsByHeader)
688   Записывает в *WeakKeyMapsByHeader значение MoveTemp(MyWeakKeyMapsByHeader)
693 Объявляет — TUniqueLock Lock(GlobalCensusRootMutex);
694 Перебор — for (FGlobalHeapCensusRoot* Root : *GlobalCensusRoots)
696   Вызывает Root->ConductCensus()
700 Вызывает CensusIterationSet->StartIterateBeforeHandshake()
701 Вызывает Context.SoftHandshake([](FHandshakeContext TargetContext) { TargetContext.StopAllocators(); })
704 Объявляет — size_t IterationSize = CensusIterationSet->StartIterateAfterHandshake();
709 Вызывает CensusIterationSet->IterateRange(0, IterationSize, verse_heap_iterate_marked, CensusCallback, nullptr)
710 Вызывает CensusIterationSet->EndIterate()
```

<a id="sym-1249266"></a>

## Verse::FHeap::ConductCensus::__anon56c9b8850402

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 680 · function

```
bool Verse::FHeap::ConductCensus::__anon56c9b8850402(FHeapPageHeader* Header)
```

Лямбда AST · строки 680–683

```
680 Захват лямбды — []
681 Объявляет — FWeakKeyMapGuard Guard(Header);
682 Возвращает Guard.ConductCensus()
```

<a id="sym-1249267"></a>

## Verse::FHeap::ConductCensus::__anon56c9b8850502

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 701 · function

```
Verse::FHeap::ConductCensus::__anon56c9b8850502(FHandshakeContext TargetContext)
```

Лямбда AST · строки 701–703

```
701 Захват лямбды — []
702 Вызывает TargetContext.StopAllocators()
```

<a id="sym-1249268"></a>

## Verse::FHeap::RunDestructors

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 713 · function

```
void Verse::FHeap::RunDestructors(FIOContext Context)
```

AST · строки 713–727

```
715 Вызывает V_DIE_UNLESS(State == EState::Destroying)
716 Вызывает V_DIE_UNLESS(bIsTerminated)
717 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead)
718 Вызывает DestructorIterationSet->StartIterateBeforeHandshake()
719 Вызывает Context.SoftHandshake([](FHandshakeContext TargetContext) { TargetContext.StopAllocators(); })
722 Объявляет — size_t IterationSize = DestructorIterationSet->StartIterateAfterHandshake();
724 Вызывает DestructorIterationSet->IterateRange( 0, IterationSize, verse_heap_iterate_unmarked, DestructorCallback, nullptr)
726 Вызывает DestructorIterationSet->EndIterate()
```

<a id="sym-1249269"></a>

## Verse::FHeap::RunDestructors::__anon56c9b8850602

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 719 · function

```
Verse::FHeap::RunDestructors::__anon56c9b8850602(FHandshakeContext TargetContext)
```

Лямбда AST · строки 719–721

```
719 Захват лямбды — []
720 Вызывает TargetContext.StopAllocators()
```

<a id="sym-1249270"></a>

## Verse::FHeap::Sweep

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 729 · function

```
void Verse::FHeap::Sweep(FIOContext Context)
```

AST · строки 729–748

```
731 Объявляет — using namespace UE;
732 Вызывает V_DIE_UNLESS(State == EState::Sweeping)
733 Вызывает V_DIE_UNLESS(bIsTerminated)
735 Объявляет — TUniqueLock Lock(Mutex);
736 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead)
737 Записывает в WeakBarrierState значение EWeakBarrierState::Inactive
739 Вызывает verse_heap_start_sweep_before_handshake()
740 Вызывает Context.SoftHandshake([](FHandshakeContext TargetContext) { TargetContext.StopAllocators(); })
743 Объявляет — size_t SweepSize = verse_heap_start_sweep_after_handshake();
746 Вызывает verse_heap_sweep_range(0, SweepSize)
747 Вызывает verse_heap_end_sweep()
```

<a id="sym-1249271"></a>

## Verse::FHeap::Sweep::__anon56c9b8850702

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 740 · function

```
Verse::FHeap::Sweep::__anon56c9b8850702(FHandshakeContext TargetContext)
```

Лямбда AST · строки 740–742

```
740 Захват лямбды — []
741 Вызывает TargetContext.StopAllocators()
```

<a id="sym-1249272"></a>

## Verse::FHeap::EndCollection

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 750 · function

```
void Verse::FHeap::EndCollection(FIOContext Context)
```

AST · строки 750–812

```
752 Объявляет — using namespace UE;
753 Вызывает V_DIE_UNLESS(State == EState::Finishing)
754 Вызывает V_DIE_UNLESS(bIsTerminated)
757 Вызывает verse_heap_mark_bits_page_commit_controller_unlock()
759 Объявляет — TUniqueLock Lock(Mutex);
760 Вызывает V_DIE_UNLESS(RequestedCycleVersion > CompletedCycleVersion)
761 Вызывает V_DIE_UNLESS(verse_heap_live_bytes_trigger_threshold == SIZE_MAX)
762 Операция — CompletedCycleVersion++
772 Объявляет — size_t SweptBytes = verse_heap_swept_bytes;
773 Объявляет — size_t SurvivingCellBytes = LiveCellBytesAtStart - SweptBytes;
774 Объявляет — size_t SurvivingBytes = SurvivingCellBytes + MarkedNativeBytes;
775 Объявляет — size_t LiveBytes = verse_heap_live_bytes + LiveNativeBytes;
777 Вызывает V_DIE_UNLESS((intptr_t)SurvivingCellBytes >= 0)
778 Вызывает V_DIE_UNLESS((intptr_t)SurvivingBytes >= 0)
780 Если (CompletedCycleVersion == RequestedCycleVersion)
782   Объявляет — size_t NewTrigger = static_cast<size_t>(static_cast<double>(SurvivingBytes) * 1.5);
783   Вызывает V_DIE_UNLESS(NewTrigger >= SurvivingBytes)
784   Записывает в NewTrigger значение std::max(NewTrigger, static_cast<size_t>(CVarHeapMinimumTrigger.GetValueOnAnyThread()))
785   Если (LiveBytes >= NewTrigger)
787     Операция — RequestedCycleVersion++
788     Вызывает UE_LOGF( LogVerseGC, Verbose, "Swept bytes %zu, kept native %zu, survived %zu, new live %zu, beginning another GC immediately (due to new trigger %zu)", SweptBytes, MarkedNativeBytes.load(), SurvivingBytes, LiveBytes, NewTrigger)
793   Иначе
795     Записывает в verse_heap_live_bytes_trigger_threshold значение NewTrigger
796     Вызывает UE_LOGF( LogVerseGC, Verbose, "Swept bytes %zu, kept native %zu, survived %zu, new live %zu, new trigger %zu", SweptBytes, MarkedNativeBytes.load(), SurvivingBytes, LiveBytes, verse_heap_live_bytes_trigger_threshold)
802 Иначе
804   Вызывает UE_LOGF( LogVerseGC, Verbose, "Swept bytes %zu, kept native %zu, survived %zu, new live %zu, beginning another GC immediately (per pending request)", SweptBytes, MarkedNativeBytes.load(), SurvivingBytes, LiveBytes)
809 Вызывает CheckCycleTriggerInvariants()
810 Записывает в State значение EState::Idle
811 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1249273"></a>

## Verse::FHeap::CheckCycleTriggerInvariants

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 814 · function

```
void Verse::FHeap::CheckCycleTriggerInvariants()
```

AST · строки 814–831

```
816 Вызывает V_DIE_UNLESS(RequestedCycleVersion >= CompletedCycleVersion)
817 Вызывает V_DIE_UNLESS(RequestedCycleVersion >= CompletedMarkingCycleVersion)
818 Вызывает V_DIE_UNLESS(CompletedMarkingCycleVersion == CompletedCycleVersion || CompletedMarkingCycleVersion == CompletedCycleVersion + 1)
819 Если (RequestedCycleVersion > CompletedCycleVersion)
823   Вызывает V_DIE_UNLESS(verse_heap_live_bytes_trigger_threshold == SIZE_MAX)
825 Иначе
829   Вызывает V_DIE_UNLESS(verse_heap_live_bytes_trigger_threshold < SIZE_MAX)
```

<a id="sym-1249274"></a>

## Verse::FHeap::StartCollectingIfNotCollecting

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 833 · function

```
FCollectionCycleRequest Verse::FHeap::StartCollectingIfNotCollecting()
```

Возвращает результат RequestCollectionCycle с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает RequestCollectionCycle(1)
```

<a id="sym-1249275"></a>

## Verse::FHeap::RequestFreshCollectionCycle

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 838 · function

```
FCollectionCycleRequest Verse::FHeap::RequestFreshCollectionCycle()
```

Возвращает результат RequestCollectionCycle с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает RequestCollectionCycle(2)
```

<a id="sym-1249276"></a>

## Verse::FHeap::RequestCollectionCycle

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 843 · function

```
FCollectionCycleRequest Verse::FHeap::RequestCollectionCycle(uint64 DesiredRequestCompleteDelta)
```

AST · строки 843–857

```
845 Объявляет — using namespace UE;
846 Объявляет — TUniqueLock Lock(Mutex);
847 Вызывает CheckCycleTriggerInvariants()
848 Если (RequestedCycleVersion < CompletedCycleVersion + DesiredRequestCompleteDelta)
850   Операция — RequestedCycleVersion++
851   Записывает в verse_heap_live_bytes_trigger_threshold значение SIZE_MAX
852   Вызывает ConditionVariable.NotifyAll()
854 Вызывает CheckCycleTriggerInvariants()
855 Вызывает UE_LOGF(LogVerseGC, Verbose, "Requested cycle %llu", RequestedCycleVersion)
856 Возвращает FCollectionCycleRequest(RequestedCycleVersion)
```

<a id="sym-1249277"></a>

## Verse::FHeap::LiveBytesTriggerCallback

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 859 · function

```
void Verse::FHeap::LiveBytesTriggerCallback()
```

AST · строки 859–865

```
861 Вызывает UE_LOGF(LogVerseGC, Verbose, "Trigger callback called with live bytes %zu, trigger %zu", verse_heap_live_bytes, verse_heap_live_bytes_trigger_threshold)
864 Вызывает StartCollectingIfNotCollecting()
```

<a id="sym-1249278"></a>

## Verse::FHeap::CensusCallback

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 867 · function

```
void Verse::FHeap::CensusCallback(void * Object,void * Arg)
```

AST · строки 867–871

```
869 Объявляет — VCell* Cell = static_cast<VCell*>(Object);
870 Вызывает Cell->ConductCensus()
```

<a id="sym-1249279"></a>

## Verse::FHeap::DestructorCallback

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 873 · function

```
void Verse::FHeap::DestructorCallback(void * Object,void * Arg)
```

AST · строки 873–877

```
875 Объявляет — VCell* Cell = static_cast<VCell*>(Object);
876 Вызывает Cell->RunDestructor()
```

<a id="sym-1249280"></a>

## Verse::FHeap::EnableExternalControl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 879 · function

```
void Verse::FHeap::EnableExternalControl(FIOContext Context)
```

AST · строки 879–900

```
885 Вызывает V_DIE_UNLESS(!Context.UsesManualStackScanning() || Context.IsInManuallyEmptyStack())
887 Объявляет — using namespace UE;
888 Объявляет — TUniqueLock Lock(Mutex);
889 Вызывает V_DIE_IF(bIsExternallyControlled)
890 Вызывает NormalizeWithoutThreadingAtCollectionStart()
891 Цикл с условием — while (!bIsTerminated || RequestedCycleVersion > CompletedCycleVersion)
893   Вызывает ConditionVariable.Wait(Mutex)
895 Записывает в bIsExternallyControlled значение true
896 Вызывает V_DIE_IF(bIsGCReadyForExternalMarking)
897 Вызывает V_DIE_IF(bIsGCMarkingExternallySignaled)
898 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
899 Вызывает V_DIE_IF(State == EState::Marking)
```

<a id="sym-1249281"></a>

## Verse::FHeap::DisableExternalControl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 902 · function

```
void Verse::FHeap::DisableExternalControl()
```

AST · строки 902–914

```
904 Объявляет — using namespace UE;
905 Объявляет — TUniqueLock Lock(Mutex);
906 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
907 Вызывает NormalizeWithoutThreadingAtCollectionStart()
908 Записывает в bIsExternallyControlled значение false
909 Записывает в bIsGCReadyForExternalMarking значение false
910 Записывает в bIsGCMarkingExternallySignaled значение false
911 Записывает в bIsGCTerminationWaitingForExternalSignal значение false
912 Записывает в bIsGCTerminatingExternally значение false
913 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1249282"></a>

## Verse::FHeap::MarkForExternalControlWithoutThreading

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 916 · function

```
void Verse::FHeap::MarkForExternalControlWithoutThreading(FIOContext Context)
```

AST · строки 916–941

```
918 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
919 Вызывает V_DIE_UNLESS(IsWithoutThreadingDuringCollection())
920 Вызывает V_DIE_UNLESS(State == EState::Marking)
922 Тело цикла — do
924   Вызывает Mark(Context)
932   Объявляет — bool bDidTerminate = AttemptToTerminate(Context);
933   Вызывает V_DIE_IF(bDidTerminate)
934   Вызывает V_DIE_UNLESS(MarkStack->IsEmpty() == bIsGCTerminationWaitingForExternalSignal)
922 Условие продолжения — (!bIsGCTerminationWaitingForExternalSignal)
938 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
939 Вызывает V_DIE_UNLESS(IsWithoutThreadingDuringCollection())
940 Вызывает V_DIE_UNLESS(State == EState::Marking)
```

<a id="sym-1249283"></a>

## Verse::FHeap::IsGCStartPendingExternalSignal

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 943 · function

```
bool Verse::FHeap::IsGCStartPendingExternalSignal()
```

AST · строки 943–947

```
945 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
946 Возвращает !bIsGCMarkingExternallySignaled && RequestedCycleVersion > CompletedCycleVersion
```

<a id="sym-1249284"></a>

## Verse::FHeap::ExternallySynchronouslyStartGC

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 949 · function

```
void Verse::FHeap::ExternallySynchronouslyStartGC(FIOContext Context)
```

AST · строки 949–1006

```
951 Объявляет — using namespace UE;
953 Вызывает NormalizeWithoutThreadingAtCollectionStart()
956 Объявляет — TUniqueLock Lock(Mutex);
957 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
958 Вызывает V_DIE_IF(bIsGCMarkingExternallySignaled)
959 Вызывает V_DIE_IF(bIsGCTerminationWaitingForExternalSignal)
961 Если (IsWithoutThreadingDuringCollection())
963   Вызывает V_DIE_IF(bIsGCTerminatingExternally)
965 Иначе
969   Цикл с условием — while (bIsGCTerminatingExternally)
971     Вызывает ConditionVariable.Wait(Mutex)
975 Записывает в bIsGCMarkingExternallySignaled значение true
977 Вызывает CheckCycleTriggerInvariants()
978 Если (RequestedCycleVersion == CompletedMarkingCycleVersion)
980   Вызывает UE_LOGF(LogVerseGC, Verbose, "RequestedCycleVersion = %llu, CompletedMarkingCycleVersion = %llu, CompletedCycleVersion = %llu, incrementing RequestedCycleVersion", RequestedCycleVersion, CompletedMarkingCycleVersion, CompletedCycleVersion)
981   Операция — RequestedCycleVersion++
982   Записывает в verse_heap_live_bytes_trigger_threshold значение SIZE_MAX
984 Иначе
986   Вызывает UE_LOGF(LogVerseGC, Verbose, "RequestedCycleVersion = %llu, CompletedMarkingCycleVersion = %llu, CompletedCycleVersion = %llu, not incrementing anything", RequestedCycleVersion, CompletedMarkingCycleVersion, CompletedCycleVersion)
988 Вызывает CheckCycleTriggerInvariants()
990 Вызывает ConditionVariable.NotifyAll()
992 Если (!IsWithoutThreadingDuringCollection())
994   Цикл с условием — while (!bIsGCReadyForExternalMarking)
996     Вызывает ConditionVariable.Wait(Mutex)
1001 Если (IsWithoutThreadingDuringCollection())
1003   Вызывает RunPreMarking(Context)
1004   Вызывает MarkForExternalControlWithoutThreading(Context)
```

<a id="sym-1249285"></a>

## Verse::FHeap::IsGCTerminationPendingExternalSignalImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1008 · function

```
bool Verse::FHeap::IsGCTerminationPendingExternalSignalImpl()
```

AST · строки 1008–1013

```
1010 Вызывает V_DIE_UNLESS(Mutex.IsLocked())
1011 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
1012 Возвращает bIsGCTerminationWaitingForExternalSignal && MarkStack->IsEmpty() && !NumThreadsToScanStackManually && WeakBarrierState == EWeakBarrierState::AttemptingToTerminate
```

<a id="sym-1249286"></a>

## Verse::FHeap::IsGCTerminationPendingExternalSignal

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1015 · function

```
bool Verse::FHeap::IsGCTerminationPendingExternalSignal(FIOContext Context)
```

AST · строки 1015–1034

```
1017 Объявляет — using namespace UE;
1019 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
1021 Объявляет — auto IsTerminationPending = []() { TUniqueLock Lock(Mutex); return IsGCTerminationPendingExternalSignalImpl(); };
1028 Если (IsWithoutThreadingDuringCollection() && !IsTerminationPending())
1030   Вызывает MarkForExternalControlWithoutThreading(Context)
1033 Возвращает IsTerminationPending()
```

<a id="sym-1249287"></a>

## Verse::FHeap::IsGCTerminationPendingExternalSignal::__anon56c9b8850802

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1021 · function

```
Verse::FHeap::IsGCTerminationPendingExternalSignal::__anon56c9b8850802()
```

Лямбда AST · строки 1021–1024

```
1021 Захват лямбды — []
1022 Объявляет — TUniqueLock Lock(Mutex);
1023 Возвращает IsGCTerminationPendingExternalSignalImpl()
```

<a id="sym-1249288"></a>

## Verse::FHeap::TryToExternallySynchronouslyTerminateGC

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1036 · function

```
bool Verse::FHeap::TryToExternallySynchronouslyTerminateGC(FIOContext Context)
```

AST · строки 1036–1067

```
1038 Объявляет — using namespace UE;
1041 Объявляет — TUniqueLock Lock(Mutex);
1042 Если (!IsGCTerminationPendingExternalSignalImpl())
1044   Возвращает false
1046 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
1047 Вызывает V_DIE_UNLESS(bIsGCReadyForExternalMarking)
1048 Вызывает V_DIE_UNLESS(bIsGCTerminationWaitingForExternalSignal)
1049 Вызывает V_DIE_UNLESS(bIsGCMarkingExternallySignaled)
1050 Вызывает V_DIE_UNLESS(MarkStack->IsEmpty())
1051 Вызывает V_DIE_IF(NumThreadsToScanStackManually)
1052 Записывает в bIsGCTerminationWaitingForExternalSignal значение false
1053 Записывает в bIsGCReadyForExternalMarking значение false
1054 Записывает в bIsGCMarkingExternallySignaled значение false
1055 Записывает в bIsGCTerminatingExternally значение true
1056 Вызывает ConditionVariable.NotifyAll()
1058 Вызывает Terminate()
1061 Если (IsWithoutThreadingDuringCollection())
1063   Вызывает RunPostMarking(Context)
1066 Возвращает true
```

<a id="sym-1249289"></a>

## Verse::FHeap::ExternallySynchronouslyTerminateGC

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1069 · function

```
void Verse::FHeap::ExternallySynchronouslyTerminateGC(FIOContext Context)
```

AST · строки 1069–1072

```
1071 Вызывает V_DIE_UNLESS(TryToExternallySynchronouslyTerminateGC(Context))
```

<a id="sym-1249290"></a>

## Verse::FHeap::AddExternalMarkStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1074 · function

```
void Verse::FHeap::AddExternalMarkStack(FMarkStack && InMarkStack)
```

AST · строки 1074–1091

```
1076 Объявляет — using namespace UE;
1078 Если (InMarkStack.IsEmpty())
1080   Завершает вызов без значения
1083 Объявляет — TUniqueLock Lock(Mutex);
1084 Вызывает V_DIE_UNLESS(State == EState::Marking)
1085 Вызывает V_DIE_UNLESS(bIsExternallyControlled)
1087 Вызывает MarkStack->Append(MoveTemp(InMarkStack))
1088 Вызывает V_DIE_IF(MarkStack->IsEmpty())
1089 Вызывает CancelTermination()
1090 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1249291"></a>

## Verse::FHeap::OwnsAddress

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeap.cpp, строка 1093 · function

```
bool Verse::FHeap::OwnsAddress(void * Ptr)
```

AST · строки 1093–1096

```
1095 Возвращает verse_heap_owns_address(BitCast<uintptr_t>(Ptr))
```

<a id="sym-1249292"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 63 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VHeapInt)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249293"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 64 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VHeapInt)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249294"></a>

## Verse::__anon6b8ab2b00111::Pow

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 69 · function

```
uint32 Verse::__anon6b8ab2b00111::Pow(uint32 Left,uint32 Right)
```

AST · строки 69–77

```
71 Объявляет — uint32 Result = 1;
72 Цикл — for (auto I = Right; I != 0; --I)
74   Обновляет Result операцией *= с Left
76 Возвращает Result
```

<a id="sym-1249295"></a>

## Verse::__anon6b8ab2b00111::Parse

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 79 · function

```
VHeapInt & Verse::__anon6b8ab2b00111::Parse(FAllocationContext Context,FUtf8StringView Text)
```

Границы Ctags · строки 79–138

```
81 Записывает в Text значение Text.TrimStartAndEnd()
84 Объявляет — bool Sign = false;
85 Если (Text.Len() > 0)
87   Если (Text[0] == '-')
89     Записывает в Sign значение true
90     Записывает в Text значение Text.RightChop(1).TrimStart()
92   Иначе
92     Если (Text[0] == '+')
94       Записывает в Text значение Text.RightChop(1).TrimStart()
99 Если (Text.Len() > 0 && Text[Text.Len() - 1] == 'h')
101   Записывает в Text значение Text.LeftChop(1).TrimEnd()
105 Если (Text.Len() == 1 && Text[0] == '0')
107   Возвращает *VHeapInt::CreateZero(Context)
111 Объявляет — TArray<VHeapInt::Digit> Digits;
112 Вызывает Digits.Reserve(8)
113 Цикл с условием — while (Text.Len() > 0)
115   Объявляет — int32 DigitEnd;
116   Если (!Text.FindChar(UTF8CHAR(' '), DigitEnd))
118     Записывает в DigitEnd значение Text.Len()
120   Объявляет — FUtf8StringView Digit = Text.Left(DigitEnd);
121   Записывает в Text значение Text.RightChop(DigitEnd).TrimStart()
123   Объявляет — FString NullText(Digit);
124   Объявляет — TCHAR* End;
125   Объявляет — uint64 DigitValue = FCString::Strtoui64(*NullText, &End, 16);
126   Вызывает Digits.Add(static_cast<VHeapInt::Digit>(DigitValue))
131 Цикл — for (int32 Lhs = 0, Rhs = Digits.Num() - 1; Lhs < Rhs; ++Lhs, --Rhs)
133   Вызывает Swap(Digits[Lhs], Digits[Rhs])
137 Возвращает VHeapInt::New(Context, Sign, TArrayView<VHeapInt::Digit>(Digits))
```

<a id="sym-1249296"></a>

## Verse::VHeapInt::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 142 · function

```
void Verse::VHeapInt::SerializeLayout(FAllocationContext Context,VHeapInt * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 142–157

```
144 Если (Visitor.IsLoading())
146   Объявляет — FUtf8String Text;
147   Вызывает Visitor.Visit(Text, TEXT("Value"))
148   Записывает в This значение &Parse(Context, Text)
150 Иначе
152   Объявляет — TUtf8StringBuilder<128> Builder;
153   Вызывает This->AppendHexToString(Builder)
154   Объявляет — FUtf8String Text(Builder.ToView());
155   Вызывает Visitor.Visit(Text, TEXT("Value"))
```

<a id="sym-1249297"></a>

## Verse::VHeapInt::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 159 · function

```
void Verse::VHeapInt::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-1249298"></a>

## Verse::VHeapInt::AppendDecimalToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 163 · function

```
void Verse::VHeapInt::AppendDecimalToString(FUtf8StringBuilderBase & Builder,FAllocationContext Context)
```

AST с фрагментами · строки 163–190

```
165 Операция — #define NUM_DIGITS 9
166 Объявляет — constexpr uint32 Base = Pow(10, NUM_DIGITS);
167 Объявляет — TArray<uint32, TInlineAllocator<4>> Blocks;
168 Объявляет — auto [Quotient, Remainder] = VHeapInt::DivideModulo(Context, *this, Base);
169 Цикл с условием — while (!Quotient->IsZero())
171   Вызывает Blocks.Add(Remainder)
172   Объявляет — auto Result = VHeapInt::DivideModulo(Context, *Quotient, Base);
173   Записывает в Quotient значение Result.Get<0>()
174   Записывает в Remainder значение Result.Get<1>()
176 Если (GetSign())
178   Вызывает Builder.AppendChar(UTF8TEXT('-'))
180 Вызывает Builder.Appendf(UTF8TEXT("%" PRIu32), Remainder)
181 Цикл — for (auto Last = Blocks.GetData(), I = Last + Blocks.Num(); I != Last; --I)
183   Операция — #define STRINGIFY2(Arg) #Arg
184   Операция — #define STRINGIFY(Arg) STRINGIFY2(Arg)
185   Вызывает Builder.Appendf(UTF8TEXT("%0" STRINGIFY(NUM_DIGITS) PRIu32), *(I - 1))
186   Операция — #undef STRINGIFY
187   Операция — #undef STRINGIFY2
188   Операция — #undef NUM_DIGITS
```

<a id="sym-1249299"></a>

## Verse::VHeapInt::AppendHexToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 192 · function

```
void Verse::VHeapInt::AppendHexToString(FUtf8StringBuilderBase & Builder)
```

AST · строки 192–209

```
194 Вызывает Builder.AppendChar(GetSign() ? UTF8TEXT('-') : UTF8TEXT('+'))
196 Если (IsZero())
198   Вызывает Builder.AppendChar(UTF8TEXT('0'))
200 Иначе
202   Цикл — for (int32 I = GetLength() - 1; I >= 0; --I)
204     Вызывает Builder.Appendf(UTF8TEXT(" %08X"), GetDigit(I))
208 Вызывает Builder.Append(UTF8TEXT("h"))
```

<a id="sym-1249300"></a>

## Verse::VHeapInt::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 211 · function

```
void Verse::VHeapInt::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 211–221

```
213 Если (IsCellFormat(Format))
215   Вызывает AppendHexToString(Builder)
217 Иначе
219   Вызывает AppendDecimalToString(Builder, Context)
```

<a id="sym-1249301"></a>

## Verse::VHeapInt::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 223 · function

```
TSharedPtr<FJsonValue> Verse::VHeapInt::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 223–232

```
225 Если (IsInt32())
227   Возвращает Int64ToJson(AsInt32())
229 Объявляет — TUtf8StringBuilder<256> Builder;
230 Вызывает AppendDecimalToString(Builder, Context)
231 Возвращает MakeShared<FJsonValueNumberString>(FString(Builder))
```

<a id="sym-1249302"></a>

## Verse::VHeapInt::IsInt32

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 234 · function

```
bool Verse::VHeapInt::IsInt32() const
```

AST · строки 234–243

```
236 Операция — static_assert(sizeof(Digit) == 4);
237 Если (!IsInt64())
239   Возвращает false
241 Объявляет — const int64 I64 = AsInt64();
242 Возвращает I64 >= INT32_MIN && I64 <= INT32_MAX
```

<a id="sym-1249303"></a>

## Verse::VHeapInt::AsInt32

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 245 · function

```
int32 Verse::VHeapInt::AsInt32() const
```

AST · строки 245–251

```
247 Операция — static_assert(sizeof(Digit) == 4);
248 Вызывает check(IsInt32())
249 Объявляет — const int64 I64 = AsInt64();
250 Возвращает static_cast<int32>(I64)
```

<a id="sym-1249304"></a>

## Verse::VHeapInt::IsInt64

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 253 · function

```
bool Verse::VHeapInt::IsInt64() const
```

AST · строки 253–271

```
255 Операция — static_assert(sizeof(Digit) == 4);
257 Выбор ветви — switch (GetLength())
259   Ветка 0
260   Ветка 1
261     Возвращает true
262   Ветка 2
263     Если (GetSign())
265       Возвращает (GetDigit(1) < 0x80000000) || (GetDigit(1) == 0x80000000 && GetDigit(0) == 0x00000000)
267     Возвращает GetDigit(1) < 0x80000000
268   Ветка default
269     Возвращает false
```

<a id="sym-1249305"></a>

## Verse::VHeapInt::AsInt64

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 273 · function

```
int64 Verse::VHeapInt::AsInt64() const
```

AST · строки 273–297

```
275 Операция — static_assert(sizeof(Digit) == 4);
276 Вызывает checkSlow(IsInt64())
278 Если (GetLength() == 0)
280   Возвращает 0
283 Если (GetLength() == 1)
285   Объявляет — int64 Result64 = int64(GetDigit(0));
287   Возвращает GetSign() ? -Result64 : Result64
290 Если (GetSign())
292   Объявляет — const uint64 U64 = uint64(GetDigit(0)) | (uint64(GetDigit(1)) << 32);
293   Возвращает -static_cast<int64>(U64 - 1) - 1
296 Возвращает int64(GetDigit(0)) | (int64(GetDigit(1)) << 32)
```

<a id="sym-1249306"></a>

## Verse::VHeapInt::ConvertToFloat

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 300 · function

```
VFloat Verse::VHeapInt::ConvertToFloat() const
```

AST · строки 300–411

```
302 Операция — static_assert(sizeof(Digit) == 4, "We assume a digit size of 32 bit in the code below or else it will malfunction.");
304 Объявляет — constexpr uint32 IEEEMantissaBits = 53;
305 Объявляет — constexpr uint32 IEEEMaxValidExp = 2046;
306 Объявляет — constexpr uint32 IEEEExpBias = 1023;
309 Если (IsInt64())
311   Возвращает VFloat(double(AsInt64()))
314 Вызывает checkSlow(Length >= 2)
316 Объявляет — const Digit* TopDigit = &Digits[Length];
319 Объявляет — uint64 Top1 = *--TopDigit;
322 Объявляет — constexpr int32 ShiftOffset = IEEEMantissaBits - 32;
323 Объявляет — int32 Shift = int32(FMath::CountLeadingZeros(int32(Top1))) + (ShiftOffset + 1);
326 Объявляет — uint64 Exponent = uint64(Length) * 32 + (IEEEExpBias + ShiftOffset) - Shift;
327 Если (Exponent > IEEEMaxValidExp)
330   Возвращает VFloat(Sign ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity())
334 Объявляет — uint64 Top2 = *--TopDigit;
335 Объявляет — uint64 Top3 = 0;
336 Если (Length > 2 && Shift > 32)
338   Записывает в Top3 значение *--TopDigit
342 Объявляет — uint64 Mantissa = Top1 << Shift;
343 Если (Shift <= 32)
345   Обновляет Mantissa операцией |= с Top2 >> (32 - Shift)
347 Иначе
349   Обновляет Mantissa операцией |= с (Top2 << (Shift - 32)) | (Top3 >> (64 - Shift))
354 Объявляет — bool bRoundUp = ((Mantissa & 1) != 0);
357 Если ((Mantissa & 3) == 1)
360   Объявляет — bool bHasBitsFollowingTheBitBelowLSB;
361   Если (Shift <= 32)
363     Записывает в bHasBitsFollowingTheBitBelowLSB значение (Top2 & ((1ull << (32 - Shift)) - 1)) != 0
365   Иначе
367     Записывает в bHasBitsFollowingTheBitBelowLSB значение (Top3 & ((1ull << (64 - Shift)) - 1)) != 0
370   Если (!bHasBitsFollowingTheBitBelowLSB)
373     Цикл с условием — while (TopDigit > Digits)
375       Если (*--TopDigit != 0)
377         Записывает в bHasBitsFollowingTheBitBelowLSB значение true
378         Выходит из ближайшего цикла или switch — break;
382     Записывает в bRoundUp значение bHasBitsFollowingTheBitBelowLSB
387 Обновляет Mantissa операцией >>= с 1
389 Если (bRoundUp)
392   Операция — ++Mantissa
394   Если (Mantissa == (1ull << IEEEMantissaBits))
397     Обновляет Mantissa операцией >>= с 1
398     Операция — ++Exponent
399     Если (Exponent > IEEEMaxValidExp)
402       Возвращает VFloat(Sign ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity())
408 Объявляет — uint64 BitResult = (Mantissa - (uint64(1) << 52)) | (Exponent << 52) | (uint64(Sign) << 63);
409 Объявляет — double Result = BitCast<double>(BitResult);
410 Возвращает VFloat(Result)
```

<a id="sym-1249307"></a>

## Verse::VHeapInt::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 413 · function

```
void Verse::VHeapInt::Initialize(InitializationType InitType)
```

AST · строки 413–419

```
415 Если (InitType == InitializationType::WithZero)
417   Вызывает memset(DataStorage(), 0, GetLength() * sizeof(Digit))
```

<a id="sym-1249308"></a>

## Verse::VHeapInt::CreateZero

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 421 · function

```
VHeapInt * Verse::VHeapInt::CreateZero(FAllocationContext Context)
```

Возвращает результат CreateWithLength с аргументами Context, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает CreateWithLength(Context, 0)
```

<a id="sym-1249309"></a>

## Verse::VHeapInt::CreateWithLength

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 426 · function

```
VHeapInt * Verse::VHeapInt::CreateWithLength(FAllocationContext Context,uint32 Length)
```

AST · строки 426–437

```
428 Вызывает check(Length <= MaxLength)
430 Объявляет — VHeapInt* BigInt = new (Context.AllocateFastCell(offsetof(VHeapInt, Digits) + sizeof(Digits[0]) * Length)) VHeapInt{Context, Length};
434 Вызывает check(BigInt)
436 Возвращает BigInt
```

<a id="sym-1249310"></a>

## Verse::VHeapInt::CreateWithDigits

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 439 · function

```
VHeapInt * Verse::VHeapInt::CreateWithDigits(FAllocationContext Context,bool Sign,TArrayView<Digit> Digits)
```

AST · строки 439–448

```
441 Объявляет — VHeapInt* BigInt = CreateWithLength(Context, Digits.Num());
442 Вызывает BigInt->SetSign(Sign)
443 Цикл — for (uint32 Index = 0, EIndex = Digits.Num(); Index < EIndex; ++Index)
445   Вызывает BigInt->SetDigit(Index, Digits[Index])
447 Возвращает BigInt
```

<a id="sym-1249311"></a>

## Verse::VHeapInt::CreateFromImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 450 · function

```
VHeapInt * Verse::VHeapInt::CreateFromImpl(FAllocationContext Context,uint64 Value,bool Sign)
```

AST · строки 450–483

```
454 Если (!Value)
456   Возвращает CreateZero(Context)
462 Если (sizeof(Digit) == 8 || Value <= UINT32_MAX)
464   Объявляет — VHeapInt* BigInt = CreateWithLength(Context, 1);
465   Вызывает BigInt->SetDigit(0, static_cast<Digit>(Value))
466   Вызывает BigInt->SetSign(Sign)
467   Возвращает BigInt
470 Вызывает check(sizeof(Digit) == 4)
471 Объявляет — VHeapInt* BigInt = CreateWithLength(Context, 2);
473 Объявляет — Digit LowBits = static_cast<Digit>(Value & 0xffffffff);
474 Объявляет — Digit HighBits = static_cast<Digit>((Value >> 32) & 0xffffffff);
476 Вызывает check(HighBits)
478 Вызывает BigInt->SetDigit(0, LowBits)
479 Вызывает BigInt->SetDigit(1, HighBits)
480 Вызывает BigInt->SetSign(Sign)
482 Возвращает BigInt
```

<a id="sym-1249312"></a>

## Verse::VHeapInt::CreateFrom

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 485 · function

```
VHeapInt * Verse::VHeapInt::CreateFrom(FAllocationContext Context,int64 Value)
```

AST · строки 485–499

```
487 Объявляет — uint64_t UnsignedValue;
488 Объявляет — bool Sign = false;
489 Если (Value < 0)
491   Записывает в UnsignedValue значение static_cast<uint64_t>(-(Value + 1)) + 1
492   Записывает в Sign значение true
494 Иначе
496   Записывает в UnsignedValue значение Value
498 Возвращает CreateFromImpl(Context, UnsignedValue, Sign)
```

<a id="sym-1249313"></a>

## Verse::Zero

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 501 · function

```
AUTORTFM_DISABLE VHeapInt * Verse::Zero(FAllocationContext Context)
```

Возвращает результат VHeapInt::CreateZero с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает VHeapInt::CreateZero(Context)
```

<a id="sym-1249314"></a>

## Verse::VHeapInt::Multiply

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 506 · function

```
VHeapInt * Verse::VHeapInt::Multiply(FAllocationContext Context,VHeapInt & X,VHeapInt & Y)
```

AST · строки 506–529

```
508 Если (X.IsZero())
510   Возвращает &X
512 Если (Y.IsZero())
514   Возвращает &Y
517 Объявляет — uint32 ResultLength = X.GetLength() + Y.GetLength();
518 Объявляет — VHeapInt* Result = VHeapInt::CreateWithLength(Context, ResultLength);
520 Вызывает Result->Initialize(InitializationType::WithZero)
522 Цикл — for (uint32 I = 0; I < X.GetLength(); I++)
524   Вызывает MultiplyAccumulate(Y, X.GetDigit(I), Result, I)
527 Вызывает Result->SetSign(X.GetSign() != Y.GetSign())
528 Возвращает Result->RightTrim(Context)
```

<a id="sym-1249315"></a>

## Verse::VHeapInt::Divide

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 531 · function

```
VHeapInt * Verse::VHeapInt::Divide(FAllocationContext Context,VHeapInt & X,VHeapInt & Y,bool * bOutHasNonZeroRemainder)
```

AST · строки 531–587

```
534 Если (Y.IsZero())
537   Если (bOutHasNonZeroRemainder)
539     Записывает в *bOutHasNonZeroRemainder значение false
541   Возвращает nullptr
544 Если (VHeapInt::AbsoluteCompare(X, Y) == ComparisonResult::LessThan)
546   Если (bOutHasNonZeroRemainder)
548     Записывает в *bOutHasNonZeroRemainder значение !X.IsZero()
550   Возвращает CreateZero(Context)
553 Объявляет — VHeapInt* Result = nullptr;
554 Объявляет — bool ResultSign = X.GetSign() != Y.GetSign();
555 Если (Y.GetLength() == 1)
557   Объявляет — Digit Divisor = Y.GetDigit(0);
558   Если (Divisor == 1)
560     Если (bOutHasNonZeroRemainder)
562       Записывает в *bOutHasNonZeroRemainder значение false
564     Если (ResultSign == X.GetSign())
566       Возвращает Copy(Context, X)
568     Возвращает VHeapInt::UnaryMinus(Context, X)
571   Объявляет — Digit Remainder;
572   Вызывает AbsoluteDivWithDigitDivisor(Context, X, Divisor, &Result, Remainder)
573   Если (bOutHasNonZeroRemainder)
575     Записывает в *bOutHasNonZeroRemainder значение (Remainder != 0)
578 Иначе
580   Вызывает AbsoluteDivWithHeapIntDivisor(Context, X, Y, &Result, nullptr, bOutHasNonZeroRemainder)
583 Вызывает Result->SetSign(ResultSign)
586 Возвращает Result->RightTrim(Context)
```

<a id="sym-1249316"></a>

## Verse::VHeapInt::AbsoluteDivWithDigitDivisor

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 596 · function

```
bool Verse::VHeapInt::AbsoluteDivWithDigitDivisor(FAllocationContext Context,const VHeapInt & X,Digit Divisor,VHeapInt ** Quotient,Digit & Remainder)
```

AST · строки 596–634

```
598 Записывает в Remainder значение 0
599 Если (Divisor == 1)
601   Если (Quotient)
603     Объявляет — VHeapInt* Result = Copy(Context, X);
604     Если (UNLIKELY(!Result))
605       Возвращает false
606     Записывает в *Quotient значение Result
608   Возвращает true
611 Объявляет — uint32 Length = X.GetLength();
612 Если (Quotient)
614   Если (*Quotient == nullptr)
616     Объявляет — VHeapInt* Result = CreateWithLength(Context, Length);
617     Если (UNLIKELY(!Result))
618       Возвращает false
619     Записывает в *Quotient значение Result
622   Цикл — for (int32 I = Length - 1; I >= 0; I--)
624     Объявляет — Digit Q = DigitDiv(Remainder, X.GetDigit(I), Divisor, Remainder);
625     Вызывает (*Quotient)->SetDigit(I, Q)
628 Иначе
630   Цикл — for (int I = Length - 1; I >= 0; I--)
631     Вызывает DigitDiv(Remainder, X.GetDigit(I), Divisor, Remainder)
633 Возвращает true
```

<a id="sym-1249317"></a>

## Verse::VHeapInt::AbsoluteDivWithHeapIntDivisor

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 642 · function

```
void Verse::VHeapInt::AbsoluteDivWithHeapIntDivisor(FAllocationContext Context,const VHeapInt & Dividend,const VHeapInt & Divisor,VHeapInt ** Quotient,VHeapInt ** Remainder,bool * bOutHasNonZeroRemainder)
```

AST · строки 642–755

```
644 Вызывает check(Divisor.GetLength() >= 2)
645 Вызывает check(Dividend.GetLength() >= Divisor.GetLength())
651 Объявляет — uint32 N = Divisor.GetLength();
652 Объявляет — uint32 M = Dividend.GetLength() - N;
655 Объявляет — VHeapInt* Q = nullptr;
656 Если (Quotient != nullptr)
658   Записывает в Q значение CreateWithLength(Context, M + 1)
663 Объявляет — VHeapInt* QHatV = CreateWithLength(Context, N + 1);
669 Объявляет — Digit LastDigit = Divisor.GetDigit(N - 1);
670 Объявляет — uint32 Shift = FMath::CountLeadingZeros(LastDigit);
671 Объявляет — const VHeapInt* ShiftedDivisor = &Divisor;
672 Если (Shift > 0)
674   Записывает в ShiftedDivisor значение AbsoluteLeftShiftAlwaysCopy(Context, Divisor, Shift, LeftShiftMode::SameSizeResult)
679 Объявляет — VHeapInt* U = AbsoluteLeftShiftAlwaysCopy(Context, Dividend, Shift, LeftShiftMode::AlwaysAddOneDigit);
683 Объявляет — Digit Vn1 = ShiftedDivisor->GetDigit(N - 1);
684 Цикл — for (int J = M; J >= 0; J--)
688   Объявляет — Digit QHat = std::numeric_limits<Digit>::max();
691   Объявляет — Digit Ujn = U->GetDigit(J + N);
692   Если (Ujn != Vn1)
695     Объявляет — Digit Rhat = 0;
700     Записывает в QHat значение DigitDiv(Ujn, U->GetDigit(J + N - 1), Vn1, Rhat)
705     Объявляет — Digit Vn2 = ShiftedDivisor->GetDigit(N - 2);
706     Объявляет — Digit Ujn2 = U->GetDigit(J + N - 2);
707     Цикл с условием — while (ProductGreaterThan(QHat, Vn2, Rhat, Ujn2))
709       Операция — QHat--
710       Объявляет — Digit PrevRhat = Rhat;
711       Обновляет Rhat операцией += с Vn1
713       Если (Rhat < PrevRhat)
715         Выходит из ближайшего цикла или switch — break;
724   Вызывает InternalMultiplyAdd(*ShiftedDivisor, QHat, 0, N, QHatV)
725   Объявляет — Digit C = U->AbsoluteInplaceSub(*QHatV, J);
726   Если (C)
728     Записывает в C значение U->AbsoluteInplaceAdd(*ShiftedDivisor, J)
729     Вызывает U->SetDigit(J + N, U->GetDigit(J + N) + C)
730     Операция — QHat--
733   Если (Quotient != nullptr)
735     Вызывает Q->SetDigit(J, QHat)
739 Если (Quotient != nullptr)
742   Записывает в *Quotient значение Q
745 Если (Remainder != nullptr)
747   Вызывает U->InplaceRightShift(Shift)
748   Записывает в *Remainder значение U
751 Если (bOutHasNonZeroRemainder != nullptr)
753   Записывает в *bOutHasNonZeroRemainder значение !U->IsZero()
```

<a id="sym-1249318"></a>

## Verse::VHeapInt::Modulo

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 757 · function

```
VHeapInt * Verse::VHeapInt::Modulo(FAllocationContext Context,VHeapInt & X,VHeapInt & Y)
```

AST · строки 757–791

```
759 Если (Y.IsZero())
761   Возвращает nullptr
764 Если (VHeapInt::AbsoluteCompare(X, Y) == ComparisonResult::LessThan)
766   Возвращает &X
769 Объявляет — VHeapInt* Remainder = nullptr;
770 Объявляет — VHeapInt* Result = nullptr;
771 Если (Y.GetLength() == 1)
773   Объявляет — Digit Divisor = Y.GetDigit(0);
774   Если (Divisor == 1)
776     Возвращает CreateZero(Context)
779   Объявляет — Digit RemainderDigit;
780   Вызывает AbsoluteDivWithDigitDivisor(Context, X, Divisor, nullptr, RemainderDigit)
781   Записывает в Remainder значение CreateWithLength(Context, 1)
782   Вызывает Remainder->SetDigit(0, RemainderDigit)
784 Иначе
786   Вызывает AbsoluteDivWithHeapIntDivisor(Context, X, Y, nullptr, &Remainder)
789 Вызывает Remainder->SetSign(X.GetSign())
790 Возвращает Remainder->RightTrim(Context)
```

<a id="sym-1249319"></a>

## Verse::VHeapInt::DivideModulo

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 793 · function

```
TTuple<VHeapInt *,VHeapInt::Digit> Verse::VHeapInt::DivideModulo(FAllocationContext Context,VHeapInt & X,Digit Y)
```

AST · строки 793–812

```
795 Если (Y == 0)
797   Возвращает {nullptr, 0}
799 Если (VHeapInt::AbsoluteCompare(X, Y) == ComparisonResult::LessThan)
801   Возвращает {CreateZero(Context), X.GetDigit(0)}
803 Если (Y == 1)
805   Возвращает {&X, 0}
807 Объявляет — VHeapInt* Quotient = nullptr;
808 Объявляет — Digit Remainder;
809 Вызывает AbsoluteDivWithDigitDivisor(Context, X, Y, &Quotient, Remainder)
810 Вызывает Quotient->SetSign(X.GetSign())
811 Возвращает {Quotient->RightTrim(Context), Remainder}
```

<a id="sym-1249320"></a>

## Verse::VHeapInt::ProductGreaterThan

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 815 · function

```
bool Verse::VHeapInt::ProductGreaterThan(Digit Factor1,Digit Factor2,Digit High,Digit Low)
```

AST · строки 815–820

```
817 Объявляет — Digit ResultHigh;
818 Объявляет — Digit ResultLow = DigitMul(Factor1, Factor2, ResultHigh);
819 Возвращает ResultHigh > High || (ResultHigh == High && ResultLow > Low)
```

<a id="sym-1249321"></a>

## Verse::VHeapInt::AbsoluteInplaceAdd

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 824 · function

```
VHeapInt::Digit Verse::VHeapInt::AbsoluteInplaceAdd(const VHeapInt & Summand,uint32 StartIndex)
```

AST · строки 824–839

```
826 Объявляет — Digit Carry = 0;
827 Объявляет — uint32 N = Summand.GetLength();
828 Вызывает check(GetLength() >= StartIndex + N)
829 Цикл — for (uint32 I = 0; I < N; I++)
831   Объявляет — Digit NewCarry = 0;
832   Объявляет — Digit Sum = DigitAdd(GetDigit(StartIndex + I), Summand.GetDigit(I), NewCarry);
833   Записывает в Sum значение DigitAdd(Sum, Carry, NewCarry)
834   Вызывает SetDigit(StartIndex + I, Sum)
835   Записывает в Carry значение NewCarry
838 Возвращает Carry
```

<a id="sym-1249322"></a>

## Verse::VHeapInt::AbsoluteInplaceSub

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 843 · function

```
VHeapInt::Digit Verse::VHeapInt::AbsoluteInplaceSub(const VHeapInt & Subtrahend,uint32 StartIndex)
```

AST · строки 843–858

```
845 Объявляет — Digit Borrow = 0;
846 Объявляет — uint32 N = Subtrahend.GetLength();
847 Вызывает check(GetLength() >= StartIndex + N)
848 Цикл — for (uint32 I = 0; I < N; I++)
850   Объявляет — Digit NewBorrow = 0;
851   Объявляет — Digit Difference = DigitSub(GetDigit(StartIndex + I), Subtrahend.GetDigit(I), NewBorrow);
852   Записывает в Difference значение DigitSub(Difference, Borrow, NewBorrow)
853   Вызывает SetDigit(StartIndex + I, Difference)
854   Записывает в Borrow значение NewBorrow
857 Возвращает Borrow
```

<a id="sym-1249323"></a>

## Verse::VHeapInt::InplaceRightShift

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 860 · function

```
void Verse::VHeapInt::InplaceRightShift(uint32 Shift)
```

AST · строки 860–877

```
862 Вызывает check(Shift < DigitBits)
863 Вызывает check(!(GetDigit(0) & ((static_cast<Digit>(1) << Shift) - 1)))
865 Если (!Shift)
866   Завершает вызов без значения
868 Объявляет — Digit Carry = GetDigit(0) >> Shift;
869 Объявляет — uint32 Last = GetLength() - 1;
870 Цикл — for (uint32 I = 0; I < Last; I++)
872   Объявляет — Digit D = GetDigit(I + 1);
873   Вызывает SetDigit(I, (D << (DigitBits - Shift)) | Carry)
874   Записывает в Carry значение D >> Shift
876 Вызывает SetDigit(Last, Carry)
```

<a id="sym-1249324"></a>

## Verse::VHeapInt::InternalMultiplyAdd

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 881 · function

```
void Verse::VHeapInt::InternalMultiplyAdd(const VHeapInt & Source,Digit Factor,Digit Summand,uint32 N,VHeapInt * Result)
```

AST · строки 881–919

```
883 Вызывает check(Source.GetLength() >= N)
884 Вызывает check(Result->GetLength() >= N)
886 Объявляет — Digit Carry = Summand;
887 Объявляет — Digit High = 0;
888 Цикл — for (uint32 I = 0; I < N; I++)
890   Объявляет — Digit Current = Source.GetDigit(I);
891   Объявляет — Digit NewCarry = 0;
894   Объявляет — Digit NewHigh = 0;
895   Записывает в Current значение DigitMul(Current, Factor, NewHigh)
898   Записывает в Current значение DigitAdd(Current, High, NewCarry)
899   Записывает в Current значение DigitAdd(Current, Carry, NewCarry)
902   Вызывает Result->SetDigit(I, Current)
903   Записывает в Carry значение NewCarry
904   Записывает в High значение NewHigh
907 Если (Result->GetLength() > N)
909   Вызывает Result->SetDigit(N++, Carry + High)
912   Цикл с условием — while (N < Result->GetLength())
913     Вызывает Result->SetDigit(N++, 0)
915 Иначе
917   Вызывает check(!(Carry + High))
```

<a id="sym-1249325"></a>

## Verse::VHeapInt::AbsoluteLeftShiftAlwaysCopy

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 922 · function

```
VHeapInt * Verse::VHeapInt::AbsoluteLeftShiftAlwaysCopy(FAllocationContext Context,const VHeapInt & X,uint32 Shift,LeftShiftMode Mode)
```

AST · строки 922–960

```
924 Вызывает check(Shift < DigitBits)
925 Вызывает check(!X.IsZero())
927 Объявляет — uint32 N = X.GetLength();
928 Объявляет — uint32 ResultLength = Mode == LeftShiftMode::AlwaysAddOneDigit ? N + 1 : N;
929 Объявляет — VHeapInt* Result = CreateWithLength(Context, ResultLength);
931 Если (!Shift)
933   Цикл — for (uint32 I = 0; I < N; I++)
934     Вызывает Result->SetDigit(I, X.GetDigit(I))
935   Если (Mode == LeftShiftMode::AlwaysAddOneDigit)
936     Вызывает Result->SetDigit(N, 0)
938   Возвращает Result
941 Объявляет — Digit Carry = 0;
942 Цикл — for (uint32 I = 0; I < N; I++)
944   Объявляет — Digit D = X.GetDigit(I);
945   Вызывает Result->SetDigit(I, (D << Shift) | Carry)
946   Записывает в Carry значение D >> (DigitBits - Shift)
949 Если (Mode == LeftShiftMode::AlwaysAddOneDigit)
951   Вызывает Result->SetDigit(N, Carry)
953 Иначе
955   Вызывает check(Mode == LeftShiftMode::SameSizeResult)
956   Вызывает check(!Carry)
959 Возвращает Result
```

<a id="sym-1249326"></a>

## Verse::VHeapInt::DigitDiv

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 964 · function

```
VHeapInt::Digit Verse::VHeapInt::DigitDiv(Digit High,Digit Low,Digit Divisor,Digit & Remainder)
```

AST · строки 964–1017

```
966 Объявляет — static constexpr Digit HalfDigitBase = 1ull << HalfDigitBits;
968 Объявляет — uint32 S = FMath::CountLeadingZeros(Divisor);
971 Вызывает check(S != DigitBits)
972 Обновляет Divisor операцией <<= с S
974 Объявляет — Digit VN1 = Divisor >> HalfDigitBits;
975 Объявляет — Digit VN0 = Divisor & HalfDigitMask;
984 Операция — static_assert(sizeof(SignedDigit) == sizeof(Digit));
985 Объявляет — Digit sZeroMask = static_cast<Digit>((-static_cast<SignedDigit>(S)) >> (DigitBits - 1));
986 Объявляет — static constexpr uint32 ShiftMask = DigitBits - 1;
987 Объявляет — Digit UN32 = (High << S) | ((Low >> ((DigitBits - S) & ShiftMask)) & sZeroMask);
989 Объявляет — Digit UN10 = Low << S;
990 Объявляет — Digit UN1 = UN10 >> HalfDigitBits;
991 Объявляет — Digit UN0 = UN10 & HalfDigitMask;
992 Объявляет — Digit Q1 = UN32 / VN1;
993 Объявляет — Digit Rhat = UN32 - Q1 * VN1;
995 Цикл с условием — while (Q1 >= HalfDigitBase || Q1 * VN0 > Rhat * HalfDigitBase + UN1)
997   Операция — Q1--
998   Обновляет Rhat операцией += с VN1
999   Если (Rhat >= HalfDigitBase)
1000     Выходит из ближайшего цикла или switch — break;
1003 Объявляет — Digit Un21 = UN32 * HalfDigitBase + UN1 - Q1 * Divisor;
1004 Объявляет — Digit Q0 = Un21 / VN1;
1005 Записывает в Rhat значение Un21 - Q0 * VN1
1007 Цикл с условием — while (Q0 >= HalfDigitBase || Q0 * VN0 > Rhat * HalfDigitBase + UN0)
1009   Операция — Q0--
1010   Обновляет Rhat операцией += с VN1
1011   Если (Rhat >= HalfDigitBase)
1012     Выходит из ближайшего цикла или switch — break;
1015 Записывает в Remainder значение (Un21 * HalfDigitBase + UN0 - Q0 * Divisor) >> S
1016 Возвращает Q1 * HalfDigitBase + Q0
```

<a id="sym-1249327"></a>

## Verse::VHeapInt::Copy

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1019 · function

```
VHeapInt * Verse::VHeapInt::Copy(FAllocationContext Context,const VHeapInt & X)
```

AST · строки 1019–1031

```
1021 Вызывает check(!X.IsZero())
1023 Объявляет — VHeapInt* Result = CreateWithLength(Context, X.GetLength());
1025 Цикл — for (uint32 I = 0; I < Result->GetLength(); ++I)
1027   Вызывает Result->SetDigit(I, X.GetDigit(I))
1029 Вызывает Result->SetSign(X.GetSign())
1030 Возвращает Result
```

<a id="sym-1249328"></a>

## Verse::VHeapInt::UnaryMinus

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1033 · function

```
VHeapInt * Verse::VHeapInt::UnaryMinus(FAllocationContext Context,VHeapInt & X)
```

AST · строки 1033–1043

```
1035 Если (X.IsZero())
1037   Возвращает Zero(Context)
1040 Объявляет — VHeapInt* Result = Copy(Context, X);
1041 Вызывает Result->SetSign(!X.GetSign())
1042 Возвращает Result
```

<a id="sym-1249329"></a>

## Verse::VHeapInt::Add

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1045 · function

```
VHeapInt * Verse::VHeapInt::Add(FAllocationContext Context,VHeapInt & X,VHeapInt & Y)
```

AST · строки 1045–1065

```
1047 Объявляет — bool XSign = X.GetSign();
1051 Если (XSign == Y.GetSign())
1053   Возвращает AbsoluteAdd(Context, X, Y, XSign)
1058 Объявляет — ComparisonResult ComparisonResult = AbsoluteCompare(X, Y);
1059 Если (ComparisonResult == ComparisonResult::GreaterThan || ComparisonResult == ComparisonResult::Equal)
1061   Возвращает AbsoluteSub(Context, X, Y, XSign)
1064 Возвращает AbsoluteSub(Context, Y, X, !XSign)
```

<a id="sym-1249330"></a>

## Verse::VHeapInt::Sub

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1067 · function

```
VHeapInt * Verse::VHeapInt::Sub(FAllocationContext Context,VHeapInt & X,VHeapInt & Y)
```

AST · строки 1067–1085

```
1069 Объявляет — bool XSign = X.GetSign();
1070 Если (XSign != Y.GetSign())
1074   Возвращает AbsoluteAdd(Context, X, Y, XSign)
1078 Объявляет — ComparisonResult ComparisonResult = AbsoluteCompare(X, Y);
1079 Если (ComparisonResult == ComparisonResult::GreaterThan || ComparisonResult == ComparisonResult::Equal)
1081   Возвращает AbsoluteSub(Context, X, Y, XSign)
1084 Возвращает AbsoluteSub(Context, Y, X, !XSign)
```

<a id="sym-1249331"></a>

## Verse::VHeapInt::DigitAdd

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1092 · function

```
VHeapInt::Digit Verse::VHeapInt::DigitAdd(Digit A,Digit B,Digit & Carry)
```

AST · строки 1092–1097

```
1094 Объявляет — Digit Result = A + B;
1095 Обновляет Carry операцией += с static_cast<bool>(Result < A)
1096 Возвращает Result
```

<a id="sym-1249332"></a>

## Verse::VHeapInt::DigitSub

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1101 · function

```
VHeapInt::Digit Verse::VHeapInt::DigitSub(Digit A,Digit B,Digit & Borrow)
```

AST · строки 1101–1106

```
1103 Объявляет — Digit Result = A - B;
1104 Обновляет Borrow операцией += с static_cast<bool>(Result > A)
1105 Возвращает Result
```

<a id="sym-1249333"></a>

## Verse::VHeapInt::DigitMul

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1109 · function

```
VHeapInt::Digit Verse::VHeapInt::DigitMul(Digit A,Digit B,Digit & High)
```

AST · строки 1109–1114

```
1111 Объявляет — TwoDigit Result = static_cast<TwoDigit>(A) * static_cast<TwoDigit>(B);
1112 Записывает в High значение static_cast<Digit>(Result >> DigitBits)
1113 Возвращает static_cast<Digit>(Result)
```

<a id="sym-1249334"></a>

## Verse::VHeapInt::MultiplyAccumulate

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1116 · function

```
void Verse::VHeapInt::MultiplyAccumulate(const VHeapInt & Multiplicand,Digit Multiplier,VHeapInt * Accumulator,uint32 AccumulatorIndex)
```

AST · строки 1116–1157

```
1118 Вызывает check(Accumulator->GetLength() > Multiplicand.GetLength() + AccumulatorIndex)
1119 Если (!Multiplier)
1121   Завершает вызов без значения
1124 Объявляет — Digit Carry = 0;
1125 Объявляет — Digit High = 0;
1126 Цикл — for (uint32 I = 0; I < Multiplicand.GetLength(); I++, AccumulatorIndex++)
1128   Объявляет — Digit Acc = Accumulator->GetDigit(AccumulatorIndex);
1129   Объявляет — Digit NewCarry = 0;
1132   Записывает в Acc значение DigitAdd(Acc, High, NewCarry)
1133   Записывает в Acc значение DigitAdd(Acc, Carry, NewCarry)
1136   Объявляет — Digit MultiplicandDigit = Multiplicand.GetDigit(I);
1137   Объявляет — Digit Low = DigitMul(Multiplier, MultiplicandDigit, High);
1138   Записывает в Acc значение DigitAdd(Acc, Low, NewCarry)
1141   Вызывает Accumulator->SetDigit(AccumulatorIndex, Acc)
1142   Записывает в Carry значение NewCarry
1145 Цикл с условием — while (Carry || High)
1147   Вызывает check(AccumulatorIndex < Accumulator->GetLength())
1148   Объявляет — Digit Acc = Accumulator->GetDigit(AccumulatorIndex);
1149   Объявляет — Digit NewCarry = 0;
1150   Записывает в Acc значение DigitAdd(Acc, High, NewCarry)
1151   Записывает в High значение 0
1152   Записывает в Acc значение DigitAdd(Acc, Carry, NewCarry)
1153   Вызывает Accumulator->SetDigit(AccumulatorIndex, Acc)
1154   Записывает в Carry значение NewCarry
1155   Операция — AccumulatorIndex++
```

<a id="sym-1249335"></a>

## Verse::VHeapInt::Equals

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1159 · function

```
bool Verse::VHeapInt::Equals(VHeapInt & X,VHeapInt & Y)
```

AST · строки 1159–1180

```
1161 Если (X.GetSign() != Y.GetSign())
1163   Возвращает false
1166 Если (X.GetLength() != Y.GetLength())
1168   Возвращает false
1171 Цикл — for (uint32 I = 0; I < X.GetLength(); I++)
1173   Если (X.GetDigit(I) != Y.GetDigit(I))
1175     Возвращает false
1179 Возвращает true
```

<a id="sym-1249336"></a>

## Verse::VHeapInt::AbsoluteCompare

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1182 · function

```
VHeapInt::ComparisonResult Verse::VHeapInt::AbsoluteCompare(const VHeapInt & X,const VHeapInt & Y)
```

AST · строки 1182–1205

```
1184 Вызывает check(!X.GetLength() || X.GetDigit(X.GetLength() - 1))
1185 Вызывает check(!Y.GetLength() || Y.GetDigit(Y.GetLength() - 1))
1187 Объявляет — int Diff = X.GetLength() - Y.GetLength();
1188 Если (Diff)
1190   Возвращает Diff < 0 ? ComparisonResult::LessThan : ComparisonResult::GreaterThan
1193 Объявляет — int I = X.GetLength() - 1;
1194 Цикл с условием — while (I >= 0 && X.GetDigit(I) == Y.GetDigit(I))
1196   Операция — I--
1199 Если (I < 0)
1201   Возвращает ComparisonResult::Equal
1204 Возвращает X.GetDigit(I) > Y.GetDigit(I) ? ComparisonResult::GreaterThan : ComparisonResult::LessThan
```

<a id="sym-1249337"></a>

## Verse::VHeapInt::Compare

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1207 · function

```
VHeapInt::ComparisonResult Verse::VHeapInt::Compare(VHeapInt & X,VHeapInt & Y)
```

AST · строки 1207–1227

```
1209 Объявляет — bool XSign = X.GetSign();
1211 Если (XSign != Y.GetSign())
1213   Возвращает XSign ? ComparisonResult::LessThan : ComparisonResult::GreaterThan
1216 Объявляет — ComparisonResult Result = AbsoluteCompare(X, Y);
1217 Если (Result == ComparisonResult::GreaterThan)
1219   Возвращает XSign ? ComparisonResult::LessThan : ComparisonResult::GreaterThan
1221 Если (Result == ComparisonResult::LessThan)
1223   Возвращает XSign ? ComparisonResult::GreaterThan : ComparisonResult::LessThan
1226 Возвращает ComparisonResult::Equal
```

<a id="sym-1249338"></a>

## Verse::VHeapInt::AbsoluteCompare

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1229 · function

```
VHeapInt::ComparisonResult Verse::VHeapInt::AbsoluteCompare(const VHeapInt & X,Digit Y)
```

AST · строки 1229–1245

```
1231 Вызывает check(!X.GetLength() || X.GetDigit(X.GetLength() - 1))
1232 Если (X.GetLength() - 1)
1234   Возвращает ComparisonResult::GreaterThan
1236 Если (X.GetDigit(0) == Y)
1238   Возвращает ComparisonResult::Equal
1240 Если (X.GetDigit(0) > Y)
1242   Возвращает ComparisonResult::GreaterThan
1244 Возвращает ComparisonResult::LessThan
```

<a id="sym-1249339"></a>

## Verse::VHeapInt::AbsoluteAdd

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1247 · function

```
VHeapInt * Verse::VHeapInt::AbsoluteAdd(FAllocationContext Context,VHeapInt & X,VHeapInt & Y,bool ResultSign)
```

AST · строки 1247–1297

```
1252 Если (X.GetLength() < Y.GetLength())
1254   Возвращает AbsoluteAdd(Context, Y, X, ResultSign)
1257 Если (X.IsZero())
1259   Вызывает check(Y.IsZero())
1260   Возвращает &X
1263 Если (Y.IsZero())
1265   Если (ResultSign == X.GetSign())
1267     Возвращает &X
1269   Возвращает UnaryMinus(Context, X)
1272 Объявляет — VHeapInt* Result = CreateWithLength(Context, X.GetLength() + 1);
1274 Объявляет — Digit Carry = 0;
1275 Объявляет — uint32 I = 0;
1276 Цикл — for (; I < Y.GetLength(); I++)
1278   Объявляет — Digit NewCarry = 0;
1279   Объявляет — Digit Sum = DigitAdd(X.GetDigit(I), Y.GetDigit(I), NewCarry);
1280   Записывает в Sum значение DigitAdd(Sum, Carry, NewCarry)
1281   Вызывает Result->SetDigit(I, Sum)
1282   Записывает в Carry значение NewCarry
1285 Цикл — for (; I < X.GetLength(); I++)
1287   Объявляет — Digit NewCarry = 0;
1288   Объявляет — Digit Sum = DigitAdd(X.GetDigit(I), Carry, NewCarry);
1289   Вызывает Result->SetDigit(I, Sum)
1290   Записывает в Carry значение NewCarry
1293 Вызывает Result->SetDigit(I, Carry)
1294 Вызывает Result->SetSign(ResultSign)
1296 Возвращает Result->RightTrim(Context)
```

<a id="sym-1249340"></a>

## Verse::VHeapInt::AbsoluteSub

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1299 · function

```
VHeapInt * Verse::VHeapInt::AbsoluteSub(FAllocationContext Context,VHeapInt & X,VHeapInt & Y,bool ResultSign)
```

AST · строки 1299–1350

```
1302 Объявляет — ComparisonResult ComparisonResult = AbsoluteCompare(X, Y);
1303 Вызывает check(X.GetLength() >= Y.GetLength())
1304 Вызывает check(ComparisonResult == ComparisonResult::GreaterThan || ComparisonResult == ComparisonResult::Equal)
1306 Если (X.IsZero())
1308   Вызывает check(Y.IsZero())
1309   Возвращает &X
1312 Если (Y.IsZero())
1314   Если (ResultSign == X.GetSign())
1316     Возвращает &X
1318   Возвращает VHeapInt::UnaryMinus(Context, X)
1321 Если (ComparisonResult == ComparisonResult::Equal)
1323   Возвращает Zero(Context)
1326 Объявляет — VHeapInt* Result = CreateWithLength(Context, X.GetLength());
1328 Объявляет — Digit Borrow = 0;
1329 Объявляет — uint32 I = 0;
1330 Цикл — for (; I < Y.GetLength(); I++)
1332   Объявляет — Digit NewBorrow = 0;
1333   Объявляет — Digit Difference = DigitSub(X.GetDigit(I), Y.GetDigit(I), NewBorrow);
1334   Записывает в Difference значение DigitSub(Difference, Borrow, NewBorrow)
1335   Вызывает Result->SetDigit(I, Difference)
1336   Записывает в Borrow значение NewBorrow
1339 Цикл — for (; I < X.GetLength(); I++)
1341   Объявляет — Digit NewBorrow = 0;
1342   Объявляет — Digit Difference = DigitSub(X.GetDigit(I), Borrow, NewBorrow);
1343   Вызывает Result->SetDigit(I, Difference)
1344   Записывает в Borrow значение NewBorrow
1347 Вызывает check(!Borrow)
1348 Вызывает Result->SetSign(ResultSign)
1349 Возвращает Result->RightTrim(Context)
```

<a id="sym-1249341"></a>

## Verse::VHeapInt::RightTrim

Source/Runtime/CoreUObject/Private/VerseVM/VVMHeapInt.cpp, строка 1352 · function

```
VHeapInt * Verse::VHeapInt::RightTrim(FAllocationContext Context)
```

AST · строки 1352–1384

```
1354 Если (IsZero())
1356   Вызывает check(!GetSign())
1357   Возвращает this
1360 Объявляет — int NonZeroIndex = Length - 1;
1361 Цикл с условием — while (NonZeroIndex >= 0 && !GetDigit(NonZeroIndex))
1363   Операция — NonZeroIndex--
1366 Если (NonZeroIndex < 0)
1368   Возвращает CreateZero(Context)
1371 Если (NonZeroIndex == static_cast<int>(Length - 1))
1373   Возвращает this
1376 Объявляет — uint32 NewLength = NonZeroIndex + 1;
1377 Объявляет — VHeapInt* TrimmedBigInt = CreateWithLength(Context, NewLength);
1379 Вызывает memcpy(TrimmedBigInt->DataStorage(), DataStorage(), NewLength * sizeof(DataStorage()[0]))
1381 Вызывает TrimmedBigInt->SetSign(this->GetSign())
1383 Возвращает TrimmedBigInt
```

<a id="sym-1249342"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 17 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VIntType)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249343"></a>

## Verse::VIntType::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 21 · function

```
void Verse::VIntType::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 21–25

```
23 Вызывает Visitor.Visit(Min, TEXT("Min"))
24 Вызывает Visitor.Visit(Max, TEXT("Max"))
```

<a id="sym-1249344"></a>

## Verse::VIntType::SubsumesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 27 · function

```
bool Verse::VIntType::SubsumesImpl(FAllocationContext Context,VValue Value)
```

AST · строки 27–45

```
29 Объявляет — auto SubsumesInt = [&](VInt Int) -> bool { return (GetMin().IsUninitialized() || VInt::Lte(Context, GetMin(), Int)) && (GetMax().IsUninitialized() || VInt::Gte(Context, GetMax(), Int)); };
33 Если (Value.IsInt())
35   Возвращает SubsumesInt(Value.AsInt())
37 Иначе
37   Если (VRational* Rational = Value.DynamicCast<VRational>())
39     Если (Rational->Denominator.Get() == VInt(1))
41       Возвращает SubsumesInt(Rational->Numerator.Get())
44 Возвращает false
```

<a id="sym-1249345"></a>

## Verse::VIntType::SubsumesImpl::__anon55d5e2740102

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 29 · function

```
bool Verse::VIntType::SubsumesImpl::__anon55d5e2740102(VInt Int)
```

Лямбда AST · строки 29–32

```
29 Захват лямбды — [&]
30 Возвращает (GetMin().IsUninitialized() || VInt::Lte(Context, GetMin(), Int)) && (GetMax().IsUninitialized() || VInt::Gte(Context, GetMax(), Int))
```

<a id="sym-1249346"></a>

## Verse::VIntType::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 47 · function

```
void Verse::VIntType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 47–82

```
49 Если (GetMin().IsUninitialized() && GetMax().IsUninitialized())
51   Операция — Builder << UTF8TEXT("int")
53 Иначе
53   Если (GetMax().IsUninitialized() && GetMin().IsZero())
55     Операция — Builder << UTF8TEXT("nat")
57   Иначе
59     Операция — Builder << UTF8TEXT("type{")
60     Если (GetMin().IsUninitialized())
62       Операция — Builder << UTF8TEXT(":int<=")
63       Вызывает GetMax().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
65     Иначе
65       Если (GetMax().IsUninitialized())
67         Операция — Builder << UTF8TEXT(":int>=")
68         Вызывает GetMin().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
70       Иначе
70         Если (GetMin() == GetMax())
72           Вызывает GetMin().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
74         Иначе
76           Вызывает GetMin().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
77           Операция — Builder << UTF8TEXT("..")
78           Вызывает GetMax().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
80     Операция — Builder << UTF8TEXT('}')
```

<a id="sym-1249347"></a>

## Verse::VIntType::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 84 · function

```
TSharedPtr<FJsonValue> Verse::VIntType::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 84–107

```
86 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
87 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::IntegerString)
88 Если (GetMin())
90   Объявляет — TSharedPtr<FJsonValue> MinJson = GetMin().ToJSON(Context, Format);
91   Если (!MinJson)
93     Возвращает nullptr
95   Вызывает Object->SetField(JSON_FIELD(Minimum), MinJson)
97 Если (GetMax())
99   Объявляет — TSharedPtr<FJsonValue> MaxJson = GetMax().ToJSON(Context, Format);
100   Если (!MaxJson)
102     Возвращает nullptr
104   Вызывает Object->SetField(JSON_FIELD(Maximum), MaxJson)
106 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1249348"></a>

## Verse::VIntType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 109 · function

```
VValue Verse::VIntType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat,FFromJsonCallback)
```

AST · строки 109–123

```
111 Объявляет — int64 IntValue;
112 Если (!TryGetInt64(JsonValue, IntValue))
114   Возвращает VValue()
117 Объявляет — VInt Result = VInt(Context, IntValue);
118 Если ((GetMin() && VInt::Lt(Context, Result, GetMin())) || (GetMax() && VInt::Gt(Context, Result, GetMax())))
120   Возвращает VValue()
122 Возвращает Result
```

<a id="sym-1249349"></a>

## Verse::VIntType::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 125 · function

```
void Verse::VIntType::SerializeLayout(FAllocationContext Context,VIntType * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 125–131

```
127 Если (Visitor.IsLoading())
129   Записывает в This значение &VIntType::New(Context, VInt(), VInt())
```

<a id="sym-1249350"></a>

## Verse::VIntType::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntType.cpp, строка 133 · function

```
void Verse::VIntType::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor & Visitor)
```

AST · строки 133–137

```
135 Вызывает Visitor.Visit(Min, TEXT("Min"))
136 Вызывает Visitor.Visit(Max, TEXT("Max"))
```

<a id="sym-1249351"></a>

## Verse::__anon84751cdb0111::FExecutionState::FExecutionState

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 240 · function

```
Verse::__anon84751cdb0111::FExecutionState::FExecutionState(FOp * PC,VFrame * Frame)
```

AST · строки 240–248

```
241 Инициализирует — : PC(PC) , Frame(Frame) , Constants(Frame->Procedure->GetConstantsBegin()) , Registers(Frame->Registers) , Operands(Frame->Procedure->GetOperandsBegin()) , Labels(Frame->Procedure->GetLabelsBegin())
247 Пустое тело функции.
```

<a id="sym-1249352"></a>

## Verse::__anon84751cdb0111::FExecutionState::FExecutionState

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 250 · prototype

```
Verse::__anon84751cdb0111::FExecutionState::FExecutionState()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1249353"></a>

## Verse::__anon84751cdb0111::FExecutionState::FExecutionState

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 251 · prototype

```
Verse::__anon84751cdb0111::FExecutionState::FExecutionState(const FExecutionState &)
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1249354"></a>

## Verse::__anon84751cdb0111::FExecutionState::FExecutionState

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 252 · prototype

```
Verse::__anon84751cdb0111::FExecutionState::FExecutionState(FExecutionState &&)
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1249355"></a>

## Verse::__anon84751cdb0111::FExecutionState::operator =

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 253 · prototype

```
FExecutionState & Verse::__anon84751cdb0111::FExecutionState::operator =(const FExecutionState &)
```

Явное объявление · строки 253–253

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1249356"></a>

## Verse::__anon84751cdb0111::CopyPositionalArguments

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 260 · function

```
AUTORTFM_DISABLE void Verse::__anon84751cdb0111::CopyPositionalArguments(FAllocationContext Context,uint32 NumArgs,ArgFunction GetArg,StoreFunction StoreArg)
```

AST · строки 260–271

```
267 Цикл — for (uint32 Arg = 0; Arg < NumArgs; ++Arg)
269   Вызывает StoreArg(Arg, GetArg(Arg))
```

<a id="sym-1249357"></a>

## Verse::__anon84751cdb0111::CopyPositionalArguments

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 274 · function

```
AUTORTFM_DISABLE void Verse::__anon84751cdb0111::CopyPositionalArguments(FAllocationContext Context,uint32 NumParams,uint32 NumArgs,ArgFunction GetArg,StoreFunction StoreArg)
```

AST · строки 274–309

```
281 Если (NumArgs == NumParams)
283   Вызывает CopyPositionalArguments(Context, NumArgs, GetArg, StoreArg)
285 Иначе
285   Если (NumArgs == 1)
288     Объявляет — VValue IncomingArg = GetArg(0);
289     Объявляет — VArrayBase& Args = IncomingArg.StaticCast<VArrayBase>();
291     Вызывает V_DIE_UNLESS(NumParams == Args.Num())
292     Цикл — for (uint32 Param = 0; Param < NumParams; ++Param)
294       Вызывает StoreArg(Param, Args.GetValue(Param))
297   Иначе
297     Если (NumParams == 1)
302       Объявляет — VArray& ArgArray = VArray::New(Context, NumArgs, GetArg);
303       Вызывает StoreArg(0, ArgArray)
305     Иначе
307       Вызывает V_DIE("Unexpected parameter/argument count mismatch")
```

<a id="sym-1249358"></a>

## Verse::__anon84751cdb0111::CopyNamedArguments

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 312 · function

```
AUTORTFM_DISABLE void Verse::__anon84751cdb0111::CopyNamedArguments(FAllocationContext Context,uint32 NumNamedParams,FNamedParam * NamedParams,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,NamedArgFunction GetNamedArg,NamedStoreFunction StoreNamedArg)
```

AST · строки 312–334

```
320 Объявляет — const uint32 NumNamedArgs = NamedArgs.Num();
321 Цикл — for (uint32 NamedParamIdx = 0; NamedParamIdx < NumNamedParams; ++NamedParamIdx)
323   Объявляет — VValue ValueToStore;
324   Цикл — for (uint32 NamedArgIdx = 0; NamedArgIdx < NumNamedArgs; ++NamedArgIdx)
326     Если (NamedParams[NamedParamIdx].Name.Get() == NamedArgs[NamedArgIdx].Get())
328       Записывает в ValueToStore значение GetNamedArg(NamedArgIdx)
329       Выходит из ближайшего цикла или switch — break;
332   Вызывает StoreNamedArg(NamedParamIdx, ValueToStore)
```

<a id="sym-1249359"></a>

## Verse::__anon84751cdb0111::CopyArguments

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 337 · function

```
AUTORTFM_DISABLE void Verse::__anon84751cdb0111::CopyArguments(FAllocationContext Context,uint32 NumParams,uint32 NumNamedParams,uint32 NumArgs,FNamedParam * NamedParams,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,ArgFunction GetArg,StoreFunction StoreArg,NamedArgFunction GetNamedArg,NamedStoreFunction StoreNamedArg)
```

AST · строки 337–351

```
349 Вызывает CopyPositionalArguments(Context, NumParams, NumArgs, GetArg, StoreArg)
350 Вызывает CopyNamedArguments(Context, NumNamedParams, NamedParams, NamedArgs, GetNamedArg, StoreNamedArg)
```

<a id="sym-1249360"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 354 · function

```
AUTORTFM_DISABLE V_FORCEINLINE VFrame & Verse::__anon84751cdb0111::MakeFrameForCallee(FRunningContext Context,FOp * CallerPC,VFrame * CallerFrame,ReturnSlotType ReturnSlot,VProcedure & Procedure,VValue Self,VScope * Scope)
```

Границы Ctags · строки 354–371

```
363 Объявляет — VFrame& Frame = VFrame::New(Context, CallerPC, CallerFrame, ReturnSlot, Procedure);
365 Вызывает check(FRegisterIndex::PARAMETER_START + Procedure.NumPositionalParameters + Procedure.NumNamedParameters <= Procedure.NumRegisters)
367 Вызывает Frame.Registers[FRegisterIndex::SELF].Set(Context, Self)
368 Вызывает Frame.Registers[FRegisterIndex::SCOPE].Set(Context, Scope ? VValue(*Scope) : VValue(GlobalFalse()))
370 Возвращает Frame
```

<a id="sym-1249361"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 374 · function

```
AUTORTFM_DISABLE V_FORCEINLINE VFrame & Verse::__anon84751cdb0111::MakeFrameForCallee(FRunningContext Context,FOp * CallerPC,VFrame * CallerFrame,ReturnSlotType ReturnSlot,VProcedure & Procedure,VValue Self,VScope * Scope,ArgFunction GetArg)
```

Границы Ctags · строки 374–394

```
384 Объявляет — VFrame& Frame = MakeFrameForCallee(Context, CallerPC, CallerFrame, ReturnSlot, Procedure, Self, Scope);
386 Вызывает CopyPositionalArguments( Context, Procedure.NumPositionalParameters, GetArg, [&](uint32 Param, VValue Value) { Frame.Registers[FRegisterIndex::PARAMETER_START + Param].Set(Context, Value); })
393 Возвращает Frame
```

<a id="sym-1249362"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 389 · function

```
Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0202(uint32 Param, VValue Value)
```

Лямбда AST · строки 389–391

```
389 Захват лямбды — [&]
390 Вызывает Frame.Registers[FRegisterIndex::PARAMETER_START + Param].Set(Context, Value)
```

<a id="sym-1249363"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 397 · function

```
AUTORTFM_DISABLE V_FORCEINLINE VFrame & Verse::__anon84751cdb0111::MakeFrameForCallee(FRunningContext Context,FOp * CallerPC,VFrame * CallerFrame,ReturnSlotType ReturnSlot,VProcedure & Procedure,VValue Self,VScope * Scope,const uint32 NumArgs,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,ArgFunction GetArg,NamedArgFunction GetNamedArg)
```

Границы Ctags · строки 397–424

```
410 Объявляет — VFrame& Frame = MakeFrameForCallee(Context, CallerPC, CallerFrame, ReturnSlot, Procedure, Self, Scope);
412 Вызывает CopyArguments( Context, Procedure.NumPositionalParameters, Procedure.NumNamedParameters, NumArgs, Procedure.GetNamedParamsBegin(), NamedArgs, GetArg, [&](uint32 Param, VValue Value) { Frame.Registers[FRegisterIndex::PARAMETER_START + Param].Set(Context, Value); }, GetNamedArg, [&](uint32 NamedParam, VValue Value) { Frame.Registers[Procedure.GetNamedParamsBegin()[NamedParam].Index.Index].Set(Context, Value); })
423 Возвращает Frame
```

<a id="sym-1249364"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 415 · function

```
Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0302(uint32 Param, VValue Value)
```

Лямбда AST · строки 415–417

```
415 Захват лямбды — [&]
416 Вызывает Frame.Registers[FRegisterIndex::PARAMETER_START + Param].Set(Context, Value)
```

<a id="sym-1249365"></a>

## Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0402

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 419 · function

```
Verse::__anon84751cdb0111::MakeFrameForCallee::__anon84751cdb0402(uint32 NamedParam, VValue Value)
```

Лямбда AST · строки 419–421

```
419 Захват лямбды — [&]
420 Вызывает Frame.Registers[Procedure.GetNamedParamsBegin()[NamedParam].Index.Index].Set(Context, Value)
```

<a id="sym-1249366"></a>

## Verse::ShouldTrace

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 431 · function

```
bool Verse::ShouldTrace()
```

AST · строки 431–434

```
433 Возвращает CVarTrace.GetValueOnAnyThread() && GetTraceFuncList().IsEmpty()
```

<a id="sym-1249367"></a>

## Verse::ShouldTrace

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 436 · function

```
bool Verse::ShouldTrace(VProcedure & Procedure)
```

AST · строки 436–444

```
438 Объявляет — const TArray<FString>& FuncList = GetTraceFuncList();
439 Если (FuncList.IsEmpty() || FuncList.Contains(Procedure.Name->AsString()))
441   Возвращает true
443 Возвращает false
```

<a id="sym-1249368"></a>

## Verse::FInterpreter::PushReusableFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 484 · function

```
void Verse::FInterpreter::PushReusableFailureContext()
```

AST · строки 484–494

```
486 Вызывает checkSlow(NumUnescapedFailureContexts > 0)
487 Обновляет NumUnescapedFailureContexts операцией -= с 1
489 Если (NumCachedFailureContexts < CachedFailureContextsCapacity)
491   Записывает в CachedFailureContexts[NumCachedFailureContexts] значение _FailureContext
492   Операция — ++NumCachedFailureContexts
```

<a id="sym-1249369"></a>

## Verse::FInterpreter::PopReusableFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 496 · function

```
VFailureContext * Verse::FInterpreter::PopReusableFailureContext()
```

AST · строки 496–510

```
498 Если (!NumCachedFailureContexts)
500   Возвращает nullptr
503 Если (DoStats)
505   Обновляет NumReuses операцией += с 1.0
508 Операция — --NumCachedFailureContexts
509 Возвращает CachedFailureContexts[NumCachedFailureContexts]
```

<a id="sym-1249370"></a>

## Verse::FInterpreter::EscapeFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 512 · function

```
void Verse::FInterpreter::EscapeFailureContext()
```

Выполняет присваивание NumUnescapedFailureContexts из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–515

```
514 Записывает в NumUnescapedFailureContexts значение 0
```

<a id="sym-1249371"></a>

## Verse::FInterpreter::FailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 517 · function

```
VFailureContext * Verse::FInterpreter::FailureContext()
```

AST · строки 517–521

```
519 Вызывает EscapeFailureContext()
520 Возвращает _FailureContext
```

<a id="sym-1249372"></a>

## Verse::FInterpreter::GetOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 523 · function

```
V_FORCEINLINE VValue Verse::FInterpreter::GetOperand(FValueOperand Operand)
```

AST · строки 523–537

```
525 Если (Operand.IsRegister())
527   Возвращает State.Registers[Operand.AsRegister().Index].Get(Context)
529 Иначе
529   Если (Operand.IsConstant())
531     Возвращает State.Constants[Operand.AsConstant().Index].Get().Follow()
533   Иначе
535     Возвращает VValue()
```

<a id="sym-1249373"></a>

## Verse::FInterpreter::GetOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 539 · function

```
VValue Verse::FInterpreter::GetOperand(VValue Value)
```

Возвращает результат Value.Follow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает Value.Follow()
```

<a id="sym-1249374"></a>

## Verse::FInterpreter::GetOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 544 · function

```
VValue Verse::FInterpreter::GetOperand(const TWriteBarrier<VValue> & Value)
```

AST · строки 544–547

```
546 Возвращает GetOperand(Value.Get())
```

<a id="sym-1249375"></a>

## Verse::FInterpreter::GetOperands

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 549 · function

```
TArrayView<FValueOperand> Verse::FInterpreter::GetOperands(TOperandRange<FValueOperand> Operands)
```

AST · строки 549–552

```
551 Возвращает TArrayView<FValueOperand>(State.Operands + Operands.Index, Operands.Num)
```

<a id="sym-1249376"></a>

## Verse::FInterpreter::GetOperands

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 555 · function

```
TArrayView<TWriteBarrier<CellType>> Verse::FInterpreter::GetOperands(TOperandRange<TWriteBarrier<CellType>> Immediates)
```

AST · строки 555–559

```
557 Объявляет — TWriteBarrier<CellType>* Constants = BitCast<TWriteBarrier<CellType>*>(State.Constants);
558 Возвращает TArrayView<TWriteBarrier<CellType>>{Constants + Immediates.Index, Immediates.Num}
```

<a id="sym-1249377"></a>

## Verse::FInterpreter::GetOperands

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 561 · function

```
TArrayView<TWriteBarrier<VValue>> Verse::FInterpreter::GetOperands(TArray<TWriteBarrier<VValue>> & Operands)
```

AST · строки 561–564

```
563 Возвращает TArrayView<TWriteBarrier<VValue>>(Operands)
```

<a id="sym-1249378"></a>

## Verse::FInterpreter::GetConstants

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 566 · function

```
TArrayView<FLabelOffset> Verse::FInterpreter::GetConstants(TOperandRange<FLabelOffset> Constants)
```

AST · строки 566–569

```
568 Возвращает TArrayView<FLabelOffset>(State.Labels + Constants.Index, Constants.Num)
```

<a id="sym-1249379"></a>

## Verse::FInterpreter::MakeReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 582 · function

```
auto Verse::FInterpreter::MakeReturnSlot(OpType & Op)
```

Возвращает результат MakeReturnSlot с аргументами Op, HasDest<OpType>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает MakeReturnSlot(Op, HasDest<OpType>{})
```

<a id="sym-1249380"></a>

## Verse::FInterpreter::MakeReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 588 · function

```
VRestValue * Verse::FInterpreter::MakeReturnSlot(OpType & Op,std::false_type)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 588–591

```
590 Возвращает nullptr
```

<a id="sym-1249381"></a>

## Verse::FInterpreter::MakeReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 594 · function

```
auto Verse::FInterpreter::MakeReturnSlot(OpType & Op,std::true_type)
```

Возвращает результат MakeOperandReturnSlot с аргументами Op.Dest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает MakeOperandReturnSlot(Op.Dest)
```

<a id="sym-1249382"></a>

## Verse::FInterpreter::MakeOperandReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 600 · function

```
VRestValue * Verse::FInterpreter::MakeOperandReturnSlot(VRestValue * Dest)
```

AST · строки 600–603

```
602 Возвращает Dest
```

<a id="sym-1249383"></a>

## Verse::FInterpreter::MakeOperandReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 605 · function

```
VRestValue * Verse::FInterpreter::MakeOperandReturnSlot(FRegisterIndex Dest)
```

AST · строки 605–608

```
607 Возвращает &State.Frame->Registers[Dest.Index]
```

<a id="sym-1249384"></a>

## Verse::FInterpreter::MakeOperandReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 610 · function

```
VValue Verse::FInterpreter::MakeOperandReturnSlot(const TWriteBarrier<VValue> & Dest)
```

Возвращает результат GetOperand с аргументами Dest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает GetOperand(Dest)
```

<a id="sym-1249385"></a>

## Verse::FInterpreter::AssertMayYield

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 616 · function

```
void Verse::FInterpreter::AssertMayYield(OpType & Op)
```

AST · строки 616–622

```
618 Если (!OpType::bYields)
620   Вызывает V_DIE("Unexpected yield")
```

<a id="sym-1249386"></a>

## Verse::FInterpreter::AssertMayYield

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 624 · function

```
void Verse::FInterpreter::AssertMayYield(FOpCall & Op)
```

Передаёт управление V_DIE_UNLESS с аргументами Op.bCalleeYields. Сам вызов записан как отдельная инструкция.

AST · строки 624–624

```
624 Вызывает V_DIE_UNLESS(Op.bCalleeYields)
```

<a id="sym-1249387"></a>

## Verse::FInterpreter::AssertMayYield

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 625 · function

```
void Verse::FInterpreter::AssertMayYield(FOpCallWithSelf & Op)
```

Передаёт управление V_DIE_UNLESS с аргументами Op.bCalleeYields. Сам вызов записан как отдельная инструкция.

AST · строки 625–625

```
625 Вызывает V_DIE_UNLESS(Op.bCalleeYields)
```

<a id="sym-1249388"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 630 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,FRegisterIndex Operand)
```

AST · строки 630–640

```
632 Если (Operand.Index == FRegisterIndex::UNINITIALIZED)
634   Обновляет String операцией += с "(UNINITIALIZED)"
636 Иначе
638   Обновляет String операцией += с State.Frame->Registers[Operand.Index].ToString(Context, EValueStringFormat::CellsWithAddresses)
```

<a id="sym-1249389"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 642 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,FValueOperand Operand)
```

AST · строки 642–656

```
644 Если (Operand.IsRegister())
646   Обновляет String операцией += с State.Frame->Registers[Operand.AsRegister().Index].ToString(Context, EValueStringFormat::CellsWithAddresses)
648 Иначе
648   Если (Operand.IsConstant())
650     Обновляет String операцией += с State.Constants[Operand.AsConstant().Index].Get().ToString(Context, EValueStringFormat::CellsWithAddresses)
652   Иначе
654     Обновляет String операцией += с "Empty"
```

<a id="sym-1249390"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 659 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,TWriteBarrier<T> & Operand)
```

AST · строки 659–676

```
661 Если (std::is_same_v<T, VValue>)
663   Обновляет String операцией += с Operand.Get().ToString(Context, EValueStringFormat::CellsWithAddresses)
665 Иначе
667   Если (Operand)
669     Обновляет String операцией += с Operand->ToString(Context, EValueStringFormat::CellsWithAddresses)
671   Иначе
673     Обновляет String операцией += с "(NULL)"
```

<a id="sym-1249391"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 678 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,TOperandRange<FValueOperand> Operands)
```

AST · строки 678–689

```
680 Обновляет String операцией += с TEXT("(")
681 Объявляет — const TCHAR* Separator = TEXT("");
682 Цикл — for (int32 Index = 0; Index < Operands.Num; ++Index)
684   Обновляет String операцией += с Separator
685   Записывает в Separator значение TEXT(", ")
686   Вызывает PrintOperandOrValue(String, State.Operands[Operands.Index + Index])
688 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1249392"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 692 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,TOperandRange<TWriteBarrier<T>> Operands)
```

AST · строки 692–704

```
694 Объявляет — TWriteBarrier<T>* Constants = BitCast<TWriteBarrier<T>*>(State.Constants);
695 Обновляет String операцией += с TEXT("(")
696 Объявляет — const TCHAR* Separator = TEXT("");
697 Цикл — for (int32 Index = 0; Index < Operands.Num; ++Index)
699   Обновляет String операцией += с Separator
700   Записывает в Separator значение TEXT(", ")
701   Вызывает PrintOperandOrValue(String, Constants[Operands.Index + Index])
703 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1249393"></a>

## Verse::FInterpreter::PrintOperandOrValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 707 · function

```
void Verse::FInterpreter::PrintOperandOrValue(FString & String,TArray<TWriteBarrier<T>> & Operands)
```

AST · строки 707–718

```
709 Обновляет String операцией += с TEXT("(")
710 Объявляет — const TCHAR* Separator = TEXT("");
711 Перебор — for (TWriteBarrier<T>& Operand : Operands)
713   Обновляет String операцией += с Separator
714   Записывает в Separator значение TEXT(", ")
715   Вызывает PrintOperandOrValue(String, Operand)
717 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1249394"></a>

## Verse::FInterpreter::TraceOperandsImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 721 · function

```
FString Verse::FInterpreter::TraceOperandsImpl(OpOrCaptures & Op,TArray<EOperandRole> RolesToPrint)
```

AST · строки 721–736

```
723 Объявляет — FString String;
724 Объявляет — const TCHAR* Separator = TEXT("");
725 Вызывает Op.ForEachOperand([&](EOperandRole Role, auto& OperandOrValue, const TCHAR* Name) { AutoRTFM::UnreachableIfClosed("#jira SOL-8465"); if (RolesToPrint.Find(Role) != INDEX_NONE) { String += Separator; Separator = TEXT(", "); String.Append(Name).Append("="); PrintOperandOrValue(String, OperandOrValue); } })
735 Возвращает String
```

<a id="sym-1249395"></a>

## Verse::FInterpreter::TraceOperandsImpl::__anon84751cdb0502

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 725 · function

```
Verse::FInterpreter::TraceOperandsImpl::__anon84751cdb0502(EOperandRole Role, auto& OperandOrValue, const TCHAR* Name)
```

Лямбда AST · строки 725–734

```
725 Захват лямбды — [&]
726 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8465")
727 Если (RolesToPrint.Find(Role) != INDEX_NONE)
729   Обновляет String операцией += с Separator
730   Записывает в Separator значение TEXT(", ")
731   Вызывает String.Append(Name).Append("=")
732   Вызывает PrintOperandOrValue(String, OperandOrValue)
```

<a id="sym-1249396"></a>

## Verse::FInterpreter::TraceInputs

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 739 · function

```
FString Verse::FInterpreter::TraceInputs(OpOrCaptures & Op)
```

Возвращает результат TraceOperandsImpl с аргументами Op, {EOperandRole::Use, EOperandRole::Immediate}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает TraceOperandsImpl(Op, {EOperandRole::Use, EOperandRole::Immediate})
```

<a id="sym-1249397"></a>

## Verse::FInterpreter::TraceOutputs

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 745 · function

```
FString Verse::FInterpreter::TraceOutputs(OpOrCaptures & Op)
```

Возвращает результат TraceOperandsImpl с аргументами Op, {EOperandRole::UnifyDef, EOperandRole::ClobberDef}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает TraceOperandsImpl(Op, {EOperandRole::UnifyDef, EOperandRole::ClobberDef})
```

<a id="sym-1249398"></a>

## Verse::FInterpreter::TracePrefix

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 750 · function

```
FString Verse::FInterpreter::TracePrefix(VProcedure * Procedure,VRestValue * CurrentEffectToken,EOpcode Opcode,uint32 BytecodeOffset,bool bLenient)
```

AST · строки 750–767

```
752 Объявляет — FString String;
753 Обновляет String операцией += с FString::Printf(TEXT("%p"), Procedure)
754 Обновляет String операцией += с FString::Printf(TEXT("#%u|"), BytecodeOffset)
755 Если (CurrentEffectToken)
757   Обновляет String операцией += с TEXT("EffectToken=")
758   Обновляет String операцией += с CurrentEffectToken->ToString(Context, EValueStringFormat::CellsWithAddresses)
759   Обновляет String операцией += с TEXT("|")
761 Если (bLenient)
763   Обновляет String операцией += с TEXT("Lenient|")
765 Обновляет String операцией += с ToString(Opcode)
766 Возвращает String
```

<a id="sym-1249399"></a>

## Verse::FInterpreter::BeginTrace

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 769 · function

```
void Verse::FInterpreter::BeginTrace()
```

AST с фрагментами · строки 769–813

```
771 Записывает в SavedStateForTracing значение State
772 Если (!ShouldTrace(*State.Frame->Procedure))
774   Завершает вызов без значения
777 Если (CVarTraceSingleStep.GetValueOnAnyThread())
779   Вызывает getchar()
782 Если (State.PC == &StopInterpreterSentry)
784   Вызывает UE_LOGF(LogVerseVM, Display, "StoppingExecution, encountered StopInterpreterSentry")
785   Завершает вызов без значения
788 Если (State.PC == &ThrowRuntimeErrorSentry)
790   Вызывает UE_LOGF(LogVerseVM, Display, "StoppingExecution, encountered ThrowRuntimeErrorSentry")
791   Завершает вызов без значения
794 Записывает в ExecutionTrace значение TEXT("StartingOpcode|")
795 Обновляет ExecutionTrace операцией += с TracePrefix(State.Frame->Procedure.Get(), &EffectToken, State.PC->Opcode, State.Frame->Procedure->BytecodeOffset(*State.PC), false)
796 Обновляет ExecutionTrace операцией += с TEXT("(")
798 Операция — #define VISIT_OP(Name) \ case EOpcode::Name: \ { \ ExecutionTrace += TraceInputs(*static_cast<FOp##Name*>(State.PC)); \ break; \ }
805 Выбор ветви — switch (State.PC->Opcode)
807   Вызывает VERSE_ENUM_OPS(VISIT_OP)
808   Операция — #undef VISIT_OP
811 Обновляет ExecutionTrace операцией += с TEXT(")")
812 Вызывает UE_LOGF(LogVerseVM, Display, "%ls", *ExecutionTrace)
```

<a id="sym-1249400"></a>

## Verse::FInterpreter::BeginTrace

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 816 · function

```
void Verse::FInterpreter::BeginTrace(CaptureType & Captures,VBytecodeSuspension & Suspension)
```

AST · строки 816–834

```
818 Если (!ShouldTrace(*State.Frame->Procedure))
820   Завершает вызов без значения
823 Если (CVarTraceSingleStep.GetValueOnAnyThread())
825   Вызывает getchar()
828 Записывает в ExecutionTrace значение TEXT("StartingOpcode|")
829 Обновляет ExecutionTrace операцией += с TracePrefix(Suspension.Procedure.Get(), nullptr, Suspension.Opcode, Suspension.BytecodeOffset, true)
830 Обновляет ExecutionTrace операцией += с TEXT("(")
831 Обновляет ExecutionTrace операцией += с TraceInputs(Captures)
832 Обновляет ExecutionTrace операцией += с TEXT(")")
833 Вызывает UE_LOGF(LogVerseVM, Display, "%ls", *ExecutionTrace)
```

<a id="sym-1249401"></a>

## Verse::FInterpreter::EndTrace

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 836 · function

```
void Verse::FInterpreter::EndTrace(bool bSuspended,bool bFailed)
```

AST с фрагментами · строки 836–883

```
838 Если (!ShouldTrace(*State.Frame->Procedure))
840   Завершает вызов без значения
843 Объявляет — FExecutionState CurrentState = State;
844 Записывает в State значение SavedStateForTracing
846 Объявляет — FString Temp;
848 Операция — #define VISIT_OP(Name) \ case EOpcode::Name: \ { \ Temp = TraceOutputs(*static_cast<FOp##Name*>(State.PC)); \ break; \ }
855 Выбор ветви — switch (State.PC->Opcode)
857   Вызывает VERSE_ENUM_OPS(VISIT_OP)
858   Операция — #undef VISIT_OP
861 Записывает в ExecutionTrace значение TEXT("EndingOpcode  |")
862 Обновляет ExecutionTrace операцией += с TracePrefix(State.Frame->Procedure.Get(), &EffectToken, State.PC->Opcode, State.Frame->Procedure->BytecodeOffset(*State.PC), false)
864 Если (!Temp.IsEmpty())
866   Обновляет ExecutionTrace операцией += с TEXT("|")
867   Обновляет ExecutionTrace операцией += с Temp
870 Если (bSuspended)
872   Обновляет ExecutionTrace операцией += с TEXT("|Suspending")
875 Если (bFailed)
877   Обновляет ExecutionTrace операцией += с TEXT("|Failed")
880 Вызывает UE_LOGF(LogVerseVM, Display, "%ls", *ExecutionTrace)
882 Записывает в State значение CurrentState
```

<a id="sym-1249402"></a>

## Verse::FInterpreter::EndTraceWithCaptures

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 886 · function

```
void Verse::FInterpreter::EndTraceWithCaptures(CaptureType & Captures,VBytecodeSuspension & Suspension,bool bSuspended,bool bFailed)
```

AST · строки 886–907

```
888 Если (!ShouldTrace(*State.Frame->Procedure))
890   Завершает вызов без значения
893 Записывает в ExecutionTrace значение TEXT("EndingOpcode  |")
894 Обновляет ExecutionTrace операцией += с TracePrefix(Suspension.Procedure.Get(), nullptr, Suspension.Opcode, Suspension.BytecodeOffset, true)
895 Обновляет ExecutionTrace операцией += с TEXT("|")
896 Обновляет ExecutionTrace операцией += с TraceOutputs(Captures)
897 Если (bSuspended)
899   Обновляет ExecutionTrace операцией += с TEXT("|Suspending")
902 Если (bFailed)
904   Обновляет ExecutionTrace операцией += с TEXT("|Failed")
906 Вызывает UE_LOGF(LogVerseVM, Display, "%ls", *ExecutionTrace)
```

<a id="sym-1249403"></a>

## Verse::FInterpreter::AddSuspension

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 909 · function

```
void Verse::FInterpreter::AddSuspension(FAllocationContext Context,VSuspension * & SuspensionQueue,VSuspension * Suspension)
```

AST · строки 909–919

```
911 Если (SuspensionQueue)
913   Вызывает SuspensionQueue->Last().Next.Set(Context, Suspension)
915 Иначе
917   Записывает в SuspensionQueue значение Suspension
```

<a id="sym-1249404"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 921 · function

```
ECompares Verse::FInterpreter::Def(FRunningContext Context,FTrail & Trail,VValue ResultSlot,VValue Value,VSuspension * & SuspensionsToFire)
```

AST · строки 921–948

```
924 Возвращает VValue::Equal(Context, ResultSlot, Value, [&](VValue Left, VValue Right) { // Given how the interpreter is structured, we know these must be resolved // to placeholders. They can't be pointing to values or we should be using // the value they point to. AutoRTFM::UnreachableIfClosed("#jira SOL-8465"); checkSlow(!Left.IsPlaceholder() || Left.Follow().IsPlaceholder()); checkSlow(!Right.IsPlaceholder() || Right.Follow().IsPlaceholder()); if (Left.IsPlaceholder()) { if (Right.IsPlaceholder()) { Left.GetRootPlaceholder().Unify(Context, Trail, Right.GetRootPlaceholder()); } else { AddSuspension(Context, SuspensionsToFire, Left.GetRootPlaceholder().SetValue(Context, Right)); } } else { AddSuspension(Context, SuspensionsToFire, Right.GetRootPlaceholder().SetValue(Context, Left)); } })
```

<a id="sym-1249405"></a>

## Verse::FInterpreter::Def::__anon84751cdb0602

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 924 · function

```
Verse::FInterpreter::Def::__anon84751cdb0602(VValue Left, VValue Right)
```

Лямбда AST · строки 924–947

```
924 Захват лямбды — [&]
928 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8465")
929 Вызывает checkSlow(!Left.IsPlaceholder() || Left.Follow().IsPlaceholder())
930 Вызывает checkSlow(!Right.IsPlaceholder() || Right.Follow().IsPlaceholder())
932 Если (Left.IsPlaceholder())
934   Если (Right.IsPlaceholder())
936     Вызывает Left.GetRootPlaceholder().Unify(Context, Trail, Right.GetRootPlaceholder())
938   Иначе
940     Вызывает AddSuspension(Context, SuspensionsToFire, Left.GetRootPlaceholder().SetValue(Context, Right))
943 Иначе
945   Вызывает AddSuspension(Context, SuspensionsToFire, Right.GetRootPlaceholder().SetValue(Context, Left))
```

<a id="sym-1249406"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 950 · function

```
ECompares Verse::FInterpreter::Def(FTrail & Trail,VValue ResultSlot,VValue Value)
```

Возвращает результат Def с аргументами Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает Def(Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue)
```

<a id="sym-1249407"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 955 · function

```
ECompares Verse::FInterpreter::Def(FTrail & Trail,const TWriteBarrier<VValue> & ResultSlot,VValue Value)
```

AST · строки 955–958

```
957 Возвращает Def(Trail, GetOperand(ResultSlot), Value)
```

<a id="sym-1249408"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 960 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::Def(FRunningContext Context,FTrail & Trail,VRestValue & ResultSlot,VValue Value,VSuspension * & SuspensionsToFire)
```

AST · строки 960–971

```
963 Если (LIKELY(ResultSlot.CanDefQuickly()))
967   Вызывает ResultSlot.Set(Context, Value)
968   Возвращает ECompares::Eq
970 Возвращает Def(Context, Trail, ResultSlot.Get(Context), Value, SuspensionsToFire)
```

<a id="sym-1249409"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 973 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::Def(FTrail & Trail,VRestValue & ResultSlot,VValue Value)
```

Возвращает результат Def с аргументами Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает Def(Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue)
```

<a id="sym-1249410"></a>

## Verse::FInterpreter::DefTrailed

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 978 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::DefTrailed(FRunningContext Context,FTrail & Trail,VRestValue & ResultSlot,VValue Value,VSuspension * & SuspensionsToFire)
```

AST · строки 978–987

```
981 Если (LIKELY(ResultSlot.CanDefQuickly()))
983   Вызывает ResultSlot.SetTrailed(Context, Trail, Value)
984   Возвращает ECompares::Eq
986 Возвращает Def(Context, Trail, ResultSlot.Get(Context), Value, SuspensionsToFire)
```

<a id="sym-1249411"></a>

## Verse::FInterpreter::DefTrailed

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 989 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::DefTrailed(FTrail & Trail,VRestValue & ResultSlot,VValue Value)
```

Возвращает результат DefTrailed с аргументами Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает DefTrailed(Context, Trail, ResultSlot, Value, UnblockedSuspensionQueue)
```

<a id="sym-1249412"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 994 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::Def(FTrail & Trail,FRegisterIndex ResultSlot,VValue Value)
```

Возвращает результат Def с аргументами Trail, State.Frame->Registers[ResultSlot.Index], Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает Def(Trail, State.Frame->Registers[ResultSlot.Index], Value)
```

<a id="sym-1249413"></a>

## Verse::FInterpreter::DefTrailed

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 999 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::DefTrailed(FTrail & Trail,FRegisterIndex ResultSlot,VValue Value)
```

Возвращает результат DefTrailed с аргументами Trail, State.Frame->Registers[ResultSlot.Index], Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1002

```
1001 Возвращает DefTrailed(Trail, State.Frame->Registers[ResultSlot.Index], Value)
```

<a id="sym-1249414"></a>

## Verse::FInterpreter::Def

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1005 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::Def(FTrail & Trail,VRestValue * ResultSlot,VValue Value)
```

AST · строки 1005–1015

```
1007 Если (ResultSlot)
1009   Возвращает Def(Context, Trail, *ResultSlot, Value, UnblockedSuspensionQueue)
1011 Иначе
1013   Возвращает ECompares::Eq
```

<a id="sym-1249415"></a>

## Verse::FInterpreter::DefReturnSlotImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1018 · function

```
V_FORCEINLINE ECompares Verse::FInterpreter::DefReturnSlotImpl(FRunningContext Context,FTrail & Trail,VReturnSlot & ReturnSlot,VValue Value,VSuspension * & SuspensionsToFire)
```

AST · строки 1018–1044

```
1020 Если (ReturnSlot.Kind == VReturnSlot::EReturnKind::RestValue)
1022   Если (ReturnSlot.RestValue)
1024     Если (bTrailed)
1026       Возвращает DefTrailed(Context, Trail, *ReturnSlot.RestValue, Value, SuspensionsToFire)
1028     Иначе
1030       Возвращает Def(Context, Trail, *ReturnSlot.RestValue, Value, SuspensionsToFire)
1033   Иначе
1035     Возвращает ECompares::Eq
1038 Иначе
1040   Вызывает checkSlow(ReturnSlot.Kind == VReturnSlot::EReturnKind::Value)
1042   Возвращает Def(Context, Trail, ReturnSlot.Value.Get(), Value, SuspensionsToFire)
```

<a id="sym-1249416"></a>

## Verse::FInterpreter::DefReturnSlotTrailed

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1046 · function

```
ECompares Verse::FInterpreter::DefReturnSlotTrailed(FTrail & Trail,VReturnSlot & ReturnSlot,VValue Value)
```

AST · строки 1046–1049

```
1048 Возвращает DefReturnSlotImpl<true>(Context, Trail, ReturnSlot, Value, UnblockedSuspensionQueue)
```

<a id="sym-1249417"></a>

## Verse::FInterpreter::DefReturnSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1051 · function

```
ECompares Verse::FInterpreter::DefReturnSlot(FTrail & Trail,VReturnSlot & ReturnSlot,VValue Value)
```

AST · строки 1051–1054

```
1053 Возвращает DefReturnSlotImpl<false>(Context, Trail, ReturnSlot, Value, UnblockedSuspensionQueue)
```

<a id="sym-1249418"></a>

## Verse::FInterpreter::ValueForOp

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1060 · function

```
V_FORCEINLINE TWriteBarrier<VValue> & Verse::FInterpreter::ValueForOp(TWriteBarrier<VValue> & Op)
```

Границы Ctags · строки 1060–1063

```
1062 Возвращает Op
```

<a id="sym-1249419"></a>

## Verse::FInterpreter::ValueForOp

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1064 · function

```
V_FORCEINLINE VRestValue & Verse::FInterpreter::ValueForOp(FRegisterIndex Op)
```

Возвращает результат индексирования State.Frame->Registers значением Op.Index. Проверка допустимости индекса внутри оператора [] зависит от типа State.Frame->Registers.

Границы Ctags · строки 1064–1067

```
1066 Возвращает State.Frame->Registers[Op.Index]
```

<a id="sym-1249420"></a>

## Verse::FInterpreter::GetTrailFor

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1069 · function

```
V_FORCEINLINE FTrail & Verse::FInterpreter::GetTrailFor(FOp &)
```

Границы Ctags · строки 1069–1072

```
1071 Возвращает _FailureContext->Trail
```

<a id="sym-1249421"></a>

## Verse::FInterpreter::GetTrailFor

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1075 · function

```
V_FORCEINLINE FTrail & Verse::FInterpreter::GetTrailFor(CapturesType & Captures)
```

Границы Ctags · строки 1075–1078

```
1077 Возвращает VBytecodeSuspension::FromCaptures(Captures).FailureContext->Trail
```

<a id="sym-1249422"></a>

## Verse::FInterpreter::BumpEffectEpoch

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1080 · function

```
void Verse::FInterpreter::BumpEffectEpoch()
```

Передаёт управление EffectToken.Reset с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает EffectToken.Reset(0)
```

<a id="sym-1249423"></a>

## Verse::FInterpreter::FinishedExecutingFailureContextLeniently

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1085 · function

```
FOpResult::EKind Verse::FInterpreter::FinishedExecutingFailureContextLeniently(VFailureContext & FailureContext,FOp * StartPC,FOp * EndPC,VValue NextEffectToken)
```

AST · строки 1085–1148

```
1091 Объявляет — VFailureContext* ParentFailure = FailureContext.Parent.Get();
1093 Объявляет — FOpResult::EKind Result = FOpResult::Return;
1095 Если (StartPC < EndPC)
1097   Объявляет — VFrame* Frame = FailureContext.Frame.Get();
1102   Вызывает V_DIE_IF(Frame->CallerFrame || Frame->CallerPC)
1104   Вызывает V_DIE_UNLESS(ParentFailure)
1106   Объявляет — FInterpreter Interpreter( Context, FExecutionState(StartPC, Frame), NextEffectToken, ParentFailure, FailureContext.Task.Get(), FailureContext.BatchedRefs.Get(), EndPC);
1114   Записывает в Result значение Interpreter.Execute()
1115   Если (Result == FOpResult::Error)
1117     Возвращает Result
1119   Если (Result != FOpResult::Fail)
1121     Вызывает ParentFailure->Trail.Exit(Context)
1132   Вызывает Def(ParentFailure->Trail, FailureContext.DoneEffectToken, Interpreter.EffectToken.Get(Context))
1134 Иначе
1137   Вызывает Def(ParentFailure->Trail, FailureContext.DoneEffectToken, NextEffectToken)
1140 Если (ParentFailure && !ParentFailure->bFailed)
1145   Возвращает FinishedExecutingSuspensionIn(*ParentFailure)
1147 Возвращает Result
```

<a id="sym-1249424"></a>

## Verse::FInterpreter::FinishedExecutingSuspensionIn

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1150 · function

```
FOpResult::EKind Verse::FInterpreter::FinishedExecutingSuspensionIn(VFailureContext & FailureContext)
```

AST · строки 1150–1206

```
1170 Если (FailureContext.bFailed)
1172   Возвращает FOpResult::Fail
1175 Вызывает V_DIE_IF(FailureContext.bFailed)
1177 Вызывает V_DIE_UNLESS(FailureContext.SuspensionCount)
1178 Объявляет — uint32 RemainingCount = --FailureContext.SuspensionCount;
1179 Если (RemainingCount)
1181   Возвращает FOpResult::Return
1184 Если (LIKELY(!FailureContext.bExecutedEndFailureContextOpcode))
1186   Возвращает FOpResult::Return
1189 Вызывает FailureContext.FinishedExecuting(Context)
1190 Объявляет — FOp* StartPC = FailureContext.ThenPC;
1191 Объявляет — FOp* EndPC = FailureContext.DonePC;
1193 Объявляет — VValue NextEffectToken = FailureContext.BeforeThenEffectToken.Get(Context);
1194 Если (NextEffectToken.IsPlaceholder())
1196   Объявляет — VValue NewNextEffectToken = VValue::Placeholder(VPlaceholder::New(Context, 0));
1197   Вызывает DoTransactionActionWhenEffectTokenIsConcrete<TransactAction::Commit>(FailureContext, *FailureContext.Task, NextEffectToken, NewNextEffectToken)
1198   Записывает в NextEffectToken значение NewNextEffectToken
1200 Иначе
1202   Вызывает FailureContext.Transaction.Commit(Context)
1205 Возвращает FinishedExecutingFailureContextLeniently(FailureContext, StartPC, EndPC, NextEffectToken)
```

<a id="sym-1249425"></a>

## Verse::FInterpreter::Fail

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1208 · function

```
FOpResult::EKind Verse::FInterpreter::Fail()
```

AST · строки 1208–1219

```
1210 Ветка препроцессора — #if DO_GUARD_SLOW
1211   Если (NumUnescapedFailureContexts)
1213     Вызывает V_DIE_IF(_FailureContext->SuspensionCount)
1214     Вызывает V_DIE_IF(_FailureContext->bExecutedEndFailureContextOpcode)
1218 Возвращает Fail(*_FailureContext)
```

<a id="sym-1249426"></a>

## Verse::FInterpreter::Fail

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1221 · function

```
FOpResult::EKind Verse::FInterpreter::Fail(VFailureContext & FailureContext)
```

AST · строки 1221–1248

```
1223 Если (FailureContext.bFailed)
1230   Возвращает FOpResult::Return
1233 Вызывает V_DIE_UNLESS(Task == FailureContext.Task.Get())
1235 Вызывает FailureContext.Fail(Context)
1236 Вызывает FailureContext.FinishedExecuting(Context)
1238 Если (LIKELY(!FailureContext.bExecutedEndFailureContextOpcode))
1240   Возвращает FOpResult::Return
1243 Объявляет — FOp* StartPC = FailureContext.FailurePC;
1244 Объявляет — FOp* EndPC = FailureContext.DonePC;
1245 Объявляет — VValue NextEffectToken = FailureContext.IncomingEffectToken.Get();
1247 Возвращает FinishedExecutingFailureContextLeniently(FailureContext, StartPC, EndPC, NextEffectToken)
```

<a id="sym-1249427"></a>

## Verse::FInterpreter::UnwindIfNeeded

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1252 · function

```
bool Verse::FInterpreter::UnwindIfNeeded()
```

AST · строки 1252–1311

```
1254 Если (NumUnescapedFailureContexts)
1263   Ветка препроцессора — #if DO_GUARD_SLOW
1265     Объявляет — VFailureContext* FailureContext = _FailureContext->Parent.Get();
1266     Цикл — for (uint32 I = 0; I < NumUnescapedFailureContexts - 1; ++I)
1268       Вызывает V_DIE_IF(FailureContext->bFailed)
1269       Записывает в FailureContext значение FailureContext->Parent.Get()
1274   Если (_FailureContext->bFailed)
1276     Вызывает PushReusableFailureContext()
1277     Записывает в State значение FExecutionState(_FailureContext->FailurePC, _FailureContext->Frame.Get())
1278     Вызывает EffectToken.Set(Context, _FailureContext->IncomingEffectToken.Get())
1279     Записывает в _FailureContext значение _FailureContext->Parent.Get()
1282   Возвращает true
1285 Если (!FailureContext()->bFailed)
1287   Возвращает true
1290 Объявляет — VFailureContext* FailedContext = FailureContext();
1291 Цикл с условием — while (true)
1293   Если (FailedContext == OutermostFailureContext)
1295     Возвращает false
1298   Объявляет — VFailureContext* Parent = FailedContext->Parent.Get();
1299   Если (!Parent->bFailed)
1301     Выходит из ближайшего цикла или switch — break;
1303   Записывает в FailedContext значение Parent
1306 Записывает в State значение FExecutionState(FailedContext->FailurePC, FailedContext->Frame.Get())
1307 Записывает в _FailureContext значение FailedContext->Parent.Get()
1308 Вызывает EffectToken.Set(Context, FailedContext->IncomingEffectToken.Get())
1310 Возвращает true
```

<a id="sym-1249428"></a>

## Verse::FInterpreter::Suspend

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1314 · function

```
void Verse::FInterpreter::Suspend(VTask & SuspendingTask,ReturnSlotType ResumeSlot)
```

AST · строки 1314–1318

```
1316 Вызывает SuspendingTask.Suspend(Context)
1317 Вызывает SuspendingTask.ResumeSlot.SetTransactionally(Context, ResumeSlot)
```

<a id="sym-1249429"></a>

## Verse::FInterpreter::YieldIfNeeded

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1322 · function

```
bool Verse::FInterpreter::YieldIfNeeded(FOp * NextPC)
```

AST · строки 1322–1378

```
1324 Цикл с условием — while (true)
1326   Если (Task->bRunning)
1329     Если (Task->Phase != VTask::EPhase::CancelStarted)
1331       Возвращает true
1334     Если (Task->CancelChildren(Context))
1336       Вызывает BeginUnwind(NextPC)
1337       Возвращает true
1340     Вызывает Task->Suspend(Context)
1342   Иначе
1344     Если (Task->Phase == VTask::EPhase::CancelRequested)
1346       Вызывает Task->SetPhaseTransactionally(VTask::EPhase::CancelStarted)
1347       Если (Task->CancelChildren(Context))
1349         Вызывает Task->Resume(Context)
1350         Вызывает BeginUnwind(NextPC)
1351         Возвращает true
1356   Объявляет — VTask* SuspendedTask = Task;
1359   Вызывает SuspendedTask->SetResumePCTransactionally(NextPC)
1360   Вызывает SuspendedTask->ResumeFrame.SetTransactionally(Context, State.Frame)
1363   Записывает в State значение FExecutionState(SuspendedTask->YieldPC, SuspendedTask->YieldFrame.Get())
1364   Записывает в Task значение SuspendedTask->YieldTask.Get()
1367   Вызывает SuspendedTask->SetYieldPCTransactionally(&StopInterpreterSentry)
1368   Вызывает SuspendedTask->YieldFrame.SetTransactionally(Context, VFrame::GlobalEmptyFrame.Get())
1369   Вызывает SuspendedTask->YieldTask.ResetTransactionally()
1371   Если (SuspendedTask == OutermostTask)
1373     Возвращает false
1376   Записывает в NextPC значение State.PC
```

<a id="sym-1249430"></a>

## Verse::FInterpreter::BeginUnwind

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1382 · function

```
void Verse::FInterpreter::BeginUnwind(FOp * PC)
```

AST · строки 1382–1408

```
1384 Вызывает V_DIE_UNLESS(Task->bRunning)
1386 Вызывает Task->SetPhaseTransactionally(VTask::EPhase::CancelUnwind)
1387 Вызывает Task->ExecNativeDefer(Context)
1389 Цикл — for (VFrame* Frame = State.Frame; Frame != nullptr; PC = Frame->CallerPC, Frame = Frame->CallerFrame.Get())
1391   Объявляет — VProcedure* Procedure = Frame->Procedure.Get();
1392   Объявляет — int32 Offset = Procedure->BytecodeOffset(PC);
1394   Цикл — for ( FUnwindEdge* UnwindEdge = Procedure->GetUnwindEdgesBegin(); UnwindEdge != Procedure->GetUnwindEdgesEnd() && UnwindEdge->Begin < Offset; ++UnwindEdge)
1399     Если (Offset <= UnwindEdge->End)
1401       Записывает в State значение FExecutionState(UnwindEdge->OnUnwind.GetLabeledPC(), Frame)
1402       Завершает вызов без значения
1407 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249431"></a>

## Verse::FInterpreter::DoTransactionActionWhenEffectTokenIsConcrete

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1417 · function

```
void Verse::FInterpreter::DoTransactionActionWhenEffectTokenIsConcrete(VFailureContext & FailureContext,VTask & TaskContext,VValue IncomingEffectToken,VValue NextEffectToken)
```

AST · строки 1417–1436

```
1419 Объявляет — VLambdaSuspension& Suspension = VLambdaSuspension::New( Context, FailureContext, TaskContext, [](FRunningContext TheContext, VLambdaSuspension& LambdaSuspension, VSuspension*& SuspensionsToFire) { if constexpr (Action == TransactAction::Start) { LambdaSuspension.FailureContext->Transaction.Start(TheContext); } else { LambdaSuspension.FailureContext->Transaction.Commit(TheContext); } VValue NextEffectToken = LambdaSuspension.Args()[0].Get(); FInterpreter::Def(TheContext, LambdaSuspension.FailureContext->Parent->Trail, NextEffectToken, VValue::EffectDoneMarker(), SuspensionsToFire); }, NextEffectToken);
1435 Вызывает IncomingEffectToken.EnqueueSuspension(Context, Suspension)
```

<a id="sym-1249432"></a>

## Verse::FInterpreter::DoTransactionActionWhenEffectTokenIsConcrete::__anon84751cdb0702

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1421 · function

```
Verse::FInterpreter::DoTransactionActionWhenEffectTokenIsConcrete::__anon84751cdb0702(FRunningContext TheContext, VLambdaSuspension& LambdaSuspension, VSuspension*& SuspensionsToFire)
```

Лямбда AST · строки 1421–1432

```
1421 Захват лямбды — []
1422 Если (Action == TransactAction::Start)
1424   Вызывает LambdaSuspension.FailureContext->Transaction.Start(TheContext)
1426 Иначе
1428   Вызывает LambdaSuspension.FailureContext->Transaction.Commit(TheContext)
1430 Объявляет — VValue NextEffectToken = LambdaSuspension.Args()[0].Get();
1431 Вызывает FInterpreter::Def(TheContext, LambdaSuspension.FailureContext->Parent->Trail, NextEffectToken, VValue::EffectDoneMarker(), SuspensionsToFire)
```

<a id="sym-1249433"></a>

## Verse::FInterpreter::UpdateIndicatorForSuspend

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1528 · function

```
V_FORCEINLINE VFastFailureContext & Verse::FInterpreter::UpdateIndicatorForSuspend(FTrail & Trail,Token LeniencyIndicator,FOp * OnFailure)
```

Границы Ctags · строки 1528–1556

```
1530 Объявляет — VValue LeniencyIndicatorValue = GetOperand(LeniencyIndicator);
1531 Если (std::is_same_v<Token, FRegisterIndex>)
1533   Объявляет — VFastFailureContext* FastContext;
1534   Если (!LeniencyIndicatorValue.IsPlaceholder())
1536     Записывает в FastContext значение &LeniencyIndicatorValue.StaticCast<VFastFailureContext>()
1538   Иначе
1540     Записывает в FastContext значение &VFastFailureContext::New(Context)
1541     Вызывает FastContext->BatchedRefs.Set(Context, BatchedRefs)
1542     Вызывает FastContext->IncomingEffectToken.Set(Context, EffectToken.Get(Context))
1544   Операция — FastContext->Suspensions++
1545   Вызывает checkSlow(!FastContext->FailurePC || FastContext->FailurePC == OnFailure)
1546   Записывает в FastContext->FailurePC значение OnFailure
1547   Вызывает Def(Trail, State.Registers[LeniencyIndicator.Index], VValue(*FastContext))
1548   Возвращает *FastContext
1550 Иначе
1552   Объявляет — VFastFailureContext& FastContext = LeniencyIndicatorValue.StaticCast<VFastFailureContext>();
1553   Операция — FastContext.Suspensions++
1554   Возвращает FastContext
```

<a id="sym-1249434"></a>

## Verse::FInterpreter::SuspendOnLeniencyIndicator

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1559 · function

```
V_FORCEINLINE FOpResult Verse::FInterpreter::SuspendOnLeniencyIndicator(OpType & Op,VValue ToSuspendOn)
```

AST · строки 1559–1563

```
1561 Вызывает UpdateIndicatorForSuspend(GetTrailFor(Op), Op.LeniencyIndicator, Op.OnFailure.GetLabeledPC())
1562 Вызывает ENQUEUE_SUSPENSION(ToSuspendOn)
```

<a id="sym-1249435"></a>

## Verse::FInterpreter::FastFailHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1566 · function

```
V_FORCEINLINE FOpResult Verse::FInterpreter::FastFailHelper(OpType & Op,FOp * & NextPC,LVal VLhs,RVal VRhs,Exec F)
```

AST · строки 1566–1619

```
1568 Объявляет — VValue Lhs = GetOperand(VLhs);
1569 Если (UNLIKELY(Lhs.IsPlaceholder()))
1571   Возвращает SuspendOnLeniencyIndicator(Op, Lhs)
1573 Объявляет — VValue Rhs = GetOperand(VRhs);
1574 Если (UNLIKELY(Rhs.IsPlaceholder()))
1576   Возвращает SuspendOnLeniencyIndicator(Op, Rhs)
1579 Объявляет — FOpResult Ret = F(Lhs, Rhs);
1580 Если (Ret.Kind != FOpResult::Fail)
1582   Если (HasDest<OpType>::value)
1584     Вызывает DEF(Op.Dest, Ret.Value)
1587 Иначе
1589   Записывает в NextPC значение Op.OnFailure.GetLabeledPC()
1590   Объявляет — VValue LeniencyIndicator = GetOperand(Op.LeniencyIndicator);
1591   Если (!LeniencyIndicator.IsPlaceholder())
1593     Объявляет — VFastFailureContext& FastFailureContext = LeniencyIndicator.StaticCast<VFastFailureContext>();
1594     Записывает в FastFailureContext.bFailed значение true
1596     Если (std::is_base_of_v<FOp, OpType>)
1598       Вызывает checkSlow(!FastFailureContext.FailurePC || FastFailureContext.FailurePC == Op.OnFailure.GetLabeledPC())
1599       Записывает в FastFailureContext.FailurePC значение Op.OnFailure.GetLabeledPC()
1601       Если (FastFailureContext.DidExecuteEndFastFailureContext())
1608         Объявляет — FOpResult Result = ExecuteFastFailureThenOrElseLeniently(FastFailureContext);
1609         Если (Result.Kind == FOpResult::Error)
1611           Возвращает Result
1613         Записывает в NextPC значение &StopInterpreterSentry
1618 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249436"></a>

## Verse::FInterpreter::ExecuteFastFailureThenOrElseLeniently

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1621 · function

```
V_FORCEINLINE FOpResult Verse::FInterpreter::ExecuteFastFailureThenOrElseLeniently(VFastFailureContext & FastFailureContext)
```

AST · строки 1621–1664

```
1623 Объявляет — FOp* NextPC = FastFailureContext.bFailed ? FastFailureContext.FailurePC : FastFailureContext.ThenPC;
1624 Объявляет — FOpResult::EKind Result;
1626 Объявляет — VFailureContext* EnclosingFailureContext = FastFailureContext.EnclosingFailureContext.Get();
1627 Объявляет — FInterpreter Interpreter( Context, FExecutionState(NextPC, FastFailureContext.Frame.Get()), // Because we don't allow <writes> in a fast failure context, it's OK to use this effect token both for the then/else. FastFailureContext.IncomingEffectToken.Get(Context), EnclosingFailureContext, Task, FastFailureContext.BatchedRefs.Get(), FastFailureContext.DonePC);
1636 Записывает в Result значение Interpreter.Execute()
1638 Если (Result == FOpResult::Error)
1640   Возвращает FOpResult{FOpResult::Error}
1643 Если (Result != FOpResult::Fail)
1645   Вызывает EnclosingFailureContext->Trail.Exit(Context)
1649 Вызывает Def(EnclosingFailureContext->Trail, FastFailureContext.DoneEffectToken, Interpreter.EffectToken.Get(Context))
1654 Если (VFastFailureContext* Parent = FastFailureContext.Parent.Get(); Parent && !Parent->bFailed && --Parent->Suspensions == 0 && Parent->DidExecuteEndFastFailureContext())
1660   Операция — [[clang::musttail]] return ExecuteFastFailureThenOrElseLeniently(*FastFailureContext.Parent);
1663 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249437"></a>

## Verse::FInterpreter::FastFailSuspensionHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1667 · function

```
V_FORCEINLINE FOpResult Verse::FInterpreter::FastFailSuspensionHelper(OpType & Op,Exec F)
```

AST · строки 1667–1698

```
1669 Объявляет — VValue LeniencyIndicator = Op.LeniencyIndicator.Get();
1670 Вызывает checkSlow(!LeniencyIndicator.IsPlaceholder())
1671 Объявляет — VFastFailureContext& FastFailContext = LeniencyIndicator.StaticCast<VFastFailureContext>();
1672 Если (FastFailContext.bFailed)
1674   Возвращает FOpResult{FOpResult::Return}
1677 Объявляет — FOp* NextPC = nullptr;
1678 Объявляет — FOpResult Ret = F(Op, NextPC);
1679 Если (Ret.Kind == FOpResult::Block)
1681   Возвращает Ret
1685 Если (FastFailContext.bFailed)
1687   Возвращает ExecuteFastFailureThenOrElseLeniently(FastFailContext)
1690 Вызывает V_DIE_UNLESS(FastFailContext.Suspensions > 0)
1692 Если (--FastFailContext.Suspensions == 0 && FastFailContext.DidExecuteEndFastFailureContext())
1694   Возвращает ExecuteFastFailureThenOrElseLeniently(FastFailContext)
1697 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249438"></a>

## Verse::FInterpreter::PrepareRationalSourceHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1700 · function

```
VRational & Verse::FInterpreter::PrepareRationalSourceHelper(VValue & Source)
```

Границы Ctags · строки 1700–1710

```
1702 Если (VRational* RationalSource = Source.DynamicCast<VRational>())
1704   Возвращает *RationalSource
1707 Вызывает V_DIE_UNLESS_MSG(Source.IsInt(), "Unsupported operands were passed to a Rational operation!")
1709 Возвращает VRational::New(Context, Source.AsInt(), VInt(Context, 1))
```

<a id="sym-1249439"></a>

## Verse::FInterpreter::AddImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1713 · function

```
FOpResult Verse::FInterpreter::AddImpl(OpType & Op)
```

AST · строки 1713–1751

```
1715 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1716 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1717 Вызывает REQUIRE_CONCRETE(LeftSource)
1718 Вызывает REQUIRE_CONCRETE(RightSource)
1720 Если (LeftSource.IsInt() && RightSource.IsInt())
1722   Вызывает DEF(Op.Dest, VInt::Add(Context, LeftSource.AsInt(), RightSource.AsInt()))
1724 Иначе
1724   Если (LeftSource.IsFloat() && RightSource.IsFloat())
1726     Вызывает DEF(Op.Dest, LeftSource.AsFloat() + RightSource.AsFloat())
1728   Иначе
1728     Если (LeftSource.IsCellOfType<VRational>() || RightSource.IsCellOfType<VRational>())
1730       Объявляет — VRational& LeftRational = PrepareRationalSourceHelper(LeftSource);
1731       Объявляет — VRational& RightRational = PrepareRationalSourceHelper(RightSource);
1733       Вызывает DEF(Op.Dest, VRational::Add(Context, LeftRational, RightRational).StaticCast<VCell>())
1735     Иначе
1735       Если (LeftSource.IsCellOfType<VArrayBase>() && RightSource.IsCellOfType<VArrayBase>())
1738         Объявляет — VArrayBase& LeftArray = LeftSource.StaticCast<VArrayBase>();
1739         Объявляет — VArrayBase& RightArray = RightSource.StaticCast<VArrayBase>();
1741         Вызывает DEF(Op.Dest, VArray::Concat(Context, LeftArray, RightArray))
1743       Иначе
1745         Объявляет — auto LeftString = LeftSource.ToString(Context, EValueStringFormat::VerseSyntax);
1746         Объявляет — auto RightString = RightSource.ToString(Context, EValueStringFormat::VerseSyntax);
1747         Вызывает V_DIE("Unsupported operands %hs and %hs were passed to a `Add` operation!", ToCStr(LeftString), ToCStr(RightString))
1750 Возвращает {FOpResult::Return}
```

<a id="sym-1249440"></a>

## Verse::FInterpreter::MutableAddImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1756 · function

```
FOpResult Verse::FInterpreter::MutableAddImpl(OpType & Op)
```

AST · строки 1756–1777

```
1758 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1759 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1760 Вызывает REQUIRE_CONCRETE(LeftSource)
1761 Вызывает REQUIRE_CONCRETE(RightSource)
1763 Если (LeftSource.IsCellOfType<VArrayBase>() && RightSource.IsCellOfType<VArrayBase>())
1766   Объявляет — VArrayBase& LeftArray = LeftSource.StaticCast<VArrayBase>();
1767   Объявляет — VArrayBase& RightArray = RightSource.StaticCast<VArrayBase>();
1769   Вызывает DEF(Op.Dest, VMutableArray::Concat(Context, LeftArray, RightArray))
1771 Иначе
1773   Вызывает V_DIE("Unsupported operands were passed to a `MutableAdd` operation!")
1776 Возвращает {FOpResult::Return}
```

<a id="sym-1249441"></a>

## Verse::FInterpreter::CanFastAppendToArrayFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1779 · function

```
FOpResult Verse::FInterpreter::CanFastAppendToArrayFastFailImplHelper(VValue Ref,VValue MaybeMutableArray)
```

AST · строки 1779–1804

```
1783 Если (VRef* RealRef = Ref.DynamicCast<VRef>())
1785   Если (RealRef->GetDomain())
1787     Возвращает FOpResult{FOpResult::Fail}
1790 Иначе
1799 Если (MaybeMutableArray.IsCellOfType<VMutableArray>())
1801   Возвращает FOpResult{FOpResult::Return}
1803 Возвращает FOpResult{FOpResult::Fail}
```

<a id="sym-1249442"></a>

## Verse::FInterpreter::FastAppendToArrayImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1807 · function

```
FOpResult Verse::FInterpreter::FastAppendToArrayImpl(OpType & Op,FOp * & NextPC,VValue IncomingEffectToken)
```

AST · строки 1807–1842

```
1809 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1810 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1811 Вызывает REQUIRE_CONCRETE(LeftSource)
1812 Вызывает REQUIRE_CONCRETE(RightSource)
1814 Объявляет — VArrayBase* Right = RightSource.DynamicCast<VArrayBase>();
1815 Вызывает V_DIE_UNLESS(Right)
1816 Объявляет — VMutableArray& MutableArray = LeftSource.StaticCast<VMutableArray>();
1826 Вызывает MutableArray.ConvertDataToVValues<EWriteMode::NonTransactional>(Context)
1827 Цикл — for (uint32 Num = Right->Num(), I = 0; I < Num; ++I)
1829   Объявляет — VValue MeltedValue = VValue::Melt(Context, Right->GetValue(I));
1830   Если (MeltedValue.IsPlaceholder())
1832     Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
1835     Вызывает MutableArray.Truncate(I)
1836     Вызывает REQUIRE_CONCRETE(MeltedValue)
1837     Вызывает VERSE_UNREACHABLE()
1839   Вызывает MutableArray.AddValueTransactionally(Context, MeltedValue)
1841 Возвращает {FOpResult::Return}
```

<a id="sym-1249443"></a>

## Verse::FInterpreter::SubImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1845 · function

```
FOpResult Verse::FInterpreter::SubImpl(OpType & Op)
```

AST · строки 1845–1873

```
1847 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1848 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1849 Вызывает REQUIRE_CONCRETE(LeftSource)
1850 Вызывает REQUIRE_CONCRETE(RightSource)
1852 Если (LeftSource.IsInt() && RightSource.IsInt())
1854   Вызывает DEF(Op.Dest, VInt::Sub(Context, LeftSource.AsInt(), RightSource.AsInt()))
1856 Иначе
1856   Если (LeftSource.IsFloat() && RightSource.IsFloat())
1858     Вызывает DEF(Op.Dest, LeftSource.AsFloat() - RightSource.AsFloat())
1860   Иначе
1860     Если (LeftSource.IsCellOfType<VRational>() || RightSource.IsCellOfType<VRational>())
1862       Объявляет — VRational& LeftRational = PrepareRationalSourceHelper(LeftSource);
1863       Объявляет — VRational& RightRational = PrepareRationalSourceHelper(RightSource);
1865       Вызывает DEF(Op.Dest, VRational::Sub(Context, LeftRational, RightRational).StaticCast<VCell>())
1867     Иначе
1869       Вызывает V_DIE("Unsupported operands were passed to a `Sub` operation!")
1872 Возвращает {FOpResult::Return}
```

<a id="sym-1249444"></a>

## Verse::FInterpreter::MulImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1876 · function

```
FOpResult Verse::FInterpreter::MulImpl(OpType & Op)
```

AST · строки 1876–1920

```
1878 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1879 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1880 Вызывает REQUIRE_CONCRETE(LeftSource)
1881 Вызывает REQUIRE_CONCRETE(RightSource)
1883 Если (LeftSource.IsInt())
1885   Если (RightSource.IsInt())
1887     Вызывает DEF(Op.Dest, VInt::Mul(Context, LeftSource.AsInt(), RightSource.AsInt()))
1888     Возвращает {FOpResult::Return}
1890   Иначе
1890     Если (RightSource.IsFloat())
1892       Вызывает DEF(Op.Dest, LeftSource.AsInt().ConvertToFloat() * RightSource.AsFloat())
1893       Возвращает {FOpResult::Return}
1896 Иначе
1896   Если (LeftSource.IsFloat())
1898     Если (RightSource.IsInt())
1900       Вызывает DEF(Op.Dest, LeftSource.AsFloat() * RightSource.AsInt().ConvertToFloat())
1901       Возвращает {FOpResult::Return}
1903     Иначе
1903       Если (RightSource.IsFloat())
1905         Вызывает DEF(Op.Dest, LeftSource.AsFloat() * RightSource.AsFloat())
1906         Возвращает {FOpResult::Return}
1910 Если (LeftSource.IsCellOfType<VRational>() || RightSource.IsCellOfType<VRational>())
1912   Объявляет — VRational& LeftRational = PrepareRationalSourceHelper(LeftSource);
1913   Объявляет — VRational& RightRational = PrepareRationalSourceHelper(RightSource);
1915   Вызывает DEF(Op.Dest, VRational::Mul(Context, LeftRational, RightRational).StaticCast<VCell>())
1916   Возвращает {FOpResult::Return}
1919 Вызывает V_DIE("Unsupported operands were passed to a `Mul` operation!")
```

<a id="sym-1249445"></a>

## Verse::FInterpreter::DivImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1923 · function

```
FOpResult Verse::FInterpreter::DivImpl(OpType & Op)
```

AST · строки 1923–1960

```
1925 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1926 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1927 Вызывает REQUIRE_CONCRETE(LeftSource)
1928 Вызывает REQUIRE_CONCRETE(RightSource)
1930 Если (LeftSource.IsInt() && RightSource.IsInt())
1932   Если (RightSource.AsInt().IsZero())
1934     Вызывает FAIL()
1937   Вызывает DEF(Op.Dest, VRational::New(Context, LeftSource.AsInt(), RightSource.AsInt()).StaticCast<VCell>())
1939 Иначе
1939   Если (LeftSource.IsFloat() && RightSource.IsFloat())
1941     Вызывает DEF(Op.Dest, LeftSource.AsFloat() / RightSource.AsFloat())
1943   Иначе
1943     Если (LeftSource.IsCellOfType<VRational>() || RightSource.IsCellOfType<VRational>())
1945       Объявляет — VRational& LeftRational = PrepareRationalSourceHelper(LeftSource);
1946       Объявляет — VRational& RightRational = PrepareRationalSourceHelper(RightSource);
1947       Если (RightRational.IsZero())
1949         Вызывает FAIL()
1952       Вызывает DEF(Op.Dest, VRational::Div(Context, LeftRational, RightRational).StaticCast<VCell>())
1954     Иначе
1956       Вызывает V_DIE("Unsupported operands were passed to a `Div` operation!")
1959 Возвращает {FOpResult::Return}
```

<a id="sym-1249446"></a>

## Verse::FInterpreter::ModImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1963 · function

```
FOpResult Verse::FInterpreter::ModImpl(OpType & Op)
```

AST · строки 1963–1986

```
1965 Объявляет — VValue LeftSource = GetOperand(Op.LeftSource);
1966 Объявляет — VValue RightSource = GetOperand(Op.RightSource);
1967 Вызывает REQUIRE_CONCRETE(LeftSource)
1968 Вызывает REQUIRE_CONCRETE(RightSource)
1970 Если (LeftSource.IsInt() && RightSource.IsInt())
1972   Если (RightSource.AsInt().IsZero())
1974     Вызывает FAIL()
1977   Вызывает DEF(Op.Dest, VInt::Mod(Context, LeftSource.AsInt(), RightSource.AsInt()))
1980 Иначе
1982   Вызывает V_DIE("Unsupported operands were passed to a `Mod` operation!")
1985 Возвращает {FOpResult::Return}
```

<a id="sym-1249447"></a>

## Verse::FInterpreter::NegImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 1989 · function

```
FOpResult Verse::FInterpreter::NegImpl(OpType & Op)
```

AST · строки 1989–2012

```
1991 Объявляет — VValue Source = GetOperand(Op.Source);
1992 Вызывает REQUIRE_CONCRETE(Source)
1994 Если (Source.IsInt())
1996   Вызывает DEF(Op.Dest, VInt::Neg(Context, Source.AsInt()))
1998 Иначе
1998   Если (Source.IsFloat())
2000     Вызывает DEF(Op.Dest, -(Source.AsFloat()))
2002   Иначе
2002     Если (Source.IsCellOfType<VRational>())
2004       Вызывает DEF(Op.Dest, VRational::Neg(Context, Source.StaticCast<VRational>()))
2006     Иначе
2008       Вызывает V_DIE("Unimplemented type passed to VM `Neg` operation")
2011 Возвращает {FOpResult::Return}
```

<a id="sym-1249448"></a>

## Verse::FInterpreter::QueryImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2014 · function

```
FOpResult Verse::FInterpreter::QueryImplHelper(VValue Source)
```

AST · строки 2014–2030

```
2016 Если (Source.ExtractCell() == GlobalFalsePtr.Get())
2018   Возвращает FOpResult{FOpResult::Fail}
2020 Иначе
2020   Если (VOption* Option = Source.DynamicCast<VOption>())
2022     Возвращает FOpResult{FOpResult::Return, Option->GetValue()}
2024   Иначе
2024     Если (!Source.IsUObject())
2026       Вызывает V_DIE("Unimplemented type passed to VM `Query` operation")
2029 Возвращает {FOpResult::Return}
```

<a id="sym-1249449"></a>

## Verse::FInterpreter::QueryImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2033 · function

```
FOpResult Verse::FInterpreter::QueryImpl(OpType & Op)
```

AST · строки 2033–2046

```
2035 Объявляет — VValue Source = GetOperand(Op.Source);
2036 Вызывает REQUIRE_CONCRETE(Source)
2037 Объявляет — FOpResult Value = QueryImplHelper(Source);
2039 Если (Value.IsReturn())
2041   Вызывает DEF(Op.Dest, Value.Value)
2042   Возвращает {FOpResult::Return}
2045 Вызывает FAIL()
```

<a id="sym-1249450"></a>

## Verse::FInterpreter::MapKeyImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2049 · function

```
FOpResult Verse::FInterpreter::MapKeyImpl(OpType & Op)
```

AST · строки 2049–2065

```
2051 Объявляет — VValue Map = GetOperand(Op.Map);
2052 Объявляет — VValue Index = GetOperand(Op.Index);
2053 Вызывает REQUIRE_CONCRETE(Map)
2054 Вызывает REQUIRE_CONCRETE(Index)
2056 Если (Map.IsCellOfType<VMapBase>() && Index.IsInt())
2058   Вызывает DEF(Op.Dest, Map.StaticCast<VMapBase>().GetKey(Index.AsInt32()))
2060 Иначе
2062   Вызывает V_DIE("Unimplemented type passed to VM `MapKey` operation!")
2064 Возвращает {FOpResult::Return}
```

<a id="sym-1249451"></a>

## Verse::FInterpreter::MapValueImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2068 · function

```
FOpResult Verse::FInterpreter::MapValueImpl(OpType & Op)
```

AST · строки 2068–2084

```
2070 Объявляет — VValue Map = GetOperand(Op.Map);
2071 Объявляет — VValue Index = GetOperand(Op.Index);
2072 Вызывает REQUIRE_CONCRETE(Map)
2073 Вызывает REQUIRE_CONCRETE(Index)
2075 Если (Map.IsCellOfType<VMapBase>() && Index.IsInt())
2077   Вызывает DEF(Op.Dest, Map.StaticCast<VMapBase>().GetValue(Index.AsInt32()))
2079 Иначе
2081   Вызывает V_DIE("Unimplemented type passed to VM `MapValue` operation!")
2083 Возвращает {FOpResult::Return}
```

<a id="sym-1249452"></a>

## Verse::FInterpreter::LengthImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2087 · function

```
FOpResult Verse::FInterpreter::LengthImpl(OpType & Op)
```

AST · строки 2087–2107

```
2089 Объявляет — const VValue Container = GetOperand(Op.Container);
2092 Вызывает REQUIRE_CONCRETE(Container)
2093 Если (const VArrayBase* Array = Container.DynamicCast<VArrayBase>())
2095   Вызывает DEF(Op.Dest, VInt{static_cast<int32>(Array->Num())})
2097 Иначе
2097   Если (const VMapBase* Map = Container.DynamicCast<VMapBase>())
2099     Вызывает DEF(Op.Dest, VInt{static_cast<int32>(Map->Num())})
2101   Иначе
2103     Вызывает V_DIE("Unsupported container type passed!")
2106 Возвращает {FOpResult::Return}
```

<a id="sym-1249453"></a>

## Verse::FInterpreter::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2116 · function

```
FOpResult Verse::FInterpreter::MeltImpl(OpType & Op)
```

AST · строки 2116–2123

```
2118 Объявляет — VValue Value = GetOperand(Op.Value);
2119 Объявляет — VValue Result = VValue::Melt(Context, Value);
2120 Вызывает REQUIRE_CONCRETE(Result)
2121 Вызывает DEF(Op.Dest, Result)
2122 Возвращает {FOpResult::Return}
```

<a id="sym-1249454"></a>

## Verse::FInterpreter::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2126 · function

```
FOpResult Verse::FInterpreter::FreezeImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2126–2144

```
2128 Объявляет — VValue Value = GetOperand(Op.Value);
2129 Вызывает REQUIRE_CONCRETE(Value)
2130 Если (VAccessorRef* AccessorRef = Value.DynamicCast<VAccessorRef>())
2132   Возвращает CallGetter(Op, *AccessorRef, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2134 Иначе
2136   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2137   Объявляет — FOpResult Result = VValue::Freeze(Context, Value, Task);
2138   Если (Result.IsReturn())
2140     Вызывает DEF(Op.Dest, Result.Value)
2142   Возвращает Result.Kind
```

<a id="sym-1249455"></a>

## Verse::FInterpreter::RefGetImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2147 · function

```
FOpResult Verse::FInterpreter::RefGetImpl(OpType & Op,FOp * & NextPC,VValue IncomingEffectToken)
```

AST · строки 2147–2175

```
2149 Объявляет — VValue RefValue = GetOperand(Op.Ref);
2150 Вызывает REQUIRE_CONCRETE(RefValue)
2151 Объявляет — VValue Result;
2152 Если (VRef* Ref = RefValue.DynamicCast<VRef>())
2154   Если (Task->AwaitPC)
2156     Вызывает Ref->AddAwaitTask(Context, *Task)
2158   Записывает в Result значение Ref->Get(Context)
2160 Иначе
2160   Если (VNativeRef* NativeRef = RefValue.DynamicCast<VNativeRef>())
2162     Записывает в Result значение *NativeRef
2164   Иначе
2164     Если (VAccessorRef* AccessorRef = RefValue.DynamicCast<VAccessorRef>())
2166       Записывает в Result значение *AccessorRef
2168     Иначе
2170       Объявляет — VCell* Cell = RefValue.ExtractCell();
2171       Вызывает V_DIE("Unexpected ref type %s", Cell ? *Cell->DebugName() : TEXT("VValue"))
2173 Вызывает DEF(Op.Dest, Result)
2174 Возвращает {FOpResult::Return}
```

<a id="sym-1249456"></a>

## Verse::FInterpreter::EndBatch

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2177 · function

```
bool Verse::FInterpreter::EndBatch(VBatchedRefs & CurrentBatchedRefs)
```

AST · строки 2177–2199

```
2179 Вызывает CurrentBatchedRefs.EndBatch()
2180 Если (CurrentBatchedRefs.Batched())
2182   Возвращает true
2184 Объявляет — TSet<VTask*> AwaitTasks;
2185 Вызывает CurrentBatchedRefs.ForEach([&](VRef& BatchedRef) { BatchedRef.ForEachAwaitTask([&](VTask& AwaitTask) { AwaitTasks.Add(&AwaitTask); }); })
2190 Перебор — for (VTask* AwaitTask : AwaitTasks)
2192   Если (!SignalAwaiter(VValue::EffectDoneMarker(), *AwaitTask, &CurrentBatchedRefs))
2194     Возвращает false
2197 Вызывает CurrentBatchedRefs.Reset(Context)
2198 Возвращает true
```

<a id="sym-1249457"></a>

## Verse::FInterpreter::EndBatch::__anon84751cdb0802

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2185 · function

```
Verse::FInterpreter::EndBatch::__anon84751cdb0802(VRef& BatchedRef)
```

Лямбда AST · строки 2185–2189

```
2185 Захват лямбды — [&]
2186 Вызывает BatchedRef.ForEachAwaitTask([&](VTask& AwaitTask) { AwaitTasks.Add(&AwaitTask); })
```

<a id="sym-1249458"></a>

## Verse::FInterpreter::EndBatch::__anon84751cdb0802::__anon84751cdb0902

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2186 · function

```
Verse::FInterpreter::EndBatch::__anon84751cdb0802::__anon84751cdb0902(VTask& AwaitTask)
```

Лямбда AST · строки 2186–2188

```
2186 Захват лямбды — [&]
2187 Вызывает AwaitTasks.Add(&AwaitTask)
```

<a id="sym-1249459"></a>

## Verse::FInterpreter::CancelLiveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2201 · function

```
bool Verse::FInterpreter::CancelLiveTask(VRef & Ref,VValue CurrentLiveTask)
```

AST · строки 2201–2226

```
2203 Объявляет — VTask* LiveTask = Ref.GetLiveTask();
2204 Если (!LiveTask)
2206   Возвращает true
2208 Если (CurrentLiveTask && LiveTask == &CurrentLiveTask.StaticCast<VTask>())
2210   Возвращает true
2212 Объявляет — FOpResult Result = Spawn(Context, [&] { return LiveTask->Cancel(Context); });
2213 Выбор ветви — switch (Result.Kind)
2215   Ветка FOpResult::Return
2216   Ветка FOpResult::Block
2217   Ветка FOpResult::Yield
2218     Возвращает true
2219   Ветка FOpResult::Fail
2220     Вызывает V_DIE("Illegal failure at `live` right-hand side")
2221   Ветка FOpResult::Error
2222     Возвращает false
2223   Ветка default
2224     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249460"></a>

## Verse::FInterpreter::CancelLiveTask::__anon84751cdb0a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2212 · function

```
Verse::FInterpreter::CancelLiveTask::__anon84751cdb0a02
```

Лямбда AST · строки 2212–2212

```
2212 Захват лямбды — [&]
2212 Возвращает LiveTask->Cancel(Context)
```

<a id="sym-1249461"></a>

## Verse::FInterpreter::SignalAwaiter

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2228 · function

```
bool Verse::FInterpreter::SignalAwaiter(VValue IncomingEffectToken,VTask & AwaitTask,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2228–2251

```
2230 Объявляет — FOpResult::EKind Result = Context.PushNativeFrame( FailureContext(), Task, CurrentBatchedRefs, IncomingEffectToken, nullptr, nullptr, nullptr, [&] { return Resume(Context, GlobalFalse(), AwaitTask, AwaitTask.ResumePC); });
2239 Выбор ветви — switch (Result)
2241   Ветка FOpResult::Return
2242   Ветка FOpResult::Yield
2243     Возвращает true
2244   Ветка FOpResult::Error
2245     Возвращает false
2246   Ветка FOpResult::Block
2247   Ветка FOpResult::Fail
2248   Ветка default
2249     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249462"></a>

## Verse::FInterpreter::SignalAwaiter::__anon84751cdb0b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2238 · function

```
Verse::FInterpreter::SignalAwaiter::__anon84751cdb0b02
```

Лямбда AST · строки 2238–2238

```
2238 Захват лямбды — [&]
2238 Возвращает Resume(Context, GlobalFalse(), AwaitTask, AwaitTask.ResumePC)
```

<a id="sym-1249463"></a>

## Verse::FInterpreter::SignalAwaiters

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2253 · function

```
bool Verse::FInterpreter::SignalAwaiters(VRef & Ref,VValue IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2253–2263

```
2255 Если (CurrentBatchedRefs && CurrentBatchedRefs->Batched())
2257   Вызывает CurrentBatchedRefs->Add(Context, Ref)
2258   Возвращает true
2260 Возвращает !Ref.AnyAwaitTask([&](VTask& AwaitTask) { return !SignalAwaiter(IncomingEffectToken, AwaitTask, CurrentBatchedRefs); })
```

<a id="sym-1249464"></a>

## Verse::FInterpreter::SignalAwaiters::__anon84751cdb0c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2260 · function

```
Verse::FInterpreter::SignalAwaiters::__anon84751cdb0c02(VTask& AwaitTask)
```

Лямбда AST · строки 2260–2262

```
2260 Захват лямбды — [&]
2261 Возвращает !SignalAwaiter(IncomingEffectToken, AwaitTask, CurrentBatchedRefs)
```

<a id="sym-1249465"></a>

## Verse::FInterpreter::RefSetImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2265 · function

```
FOpResult Verse::FInterpreter::RefSetImpl(VRef & Ref,VValue Value,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs,VValue CurrentLiveTask)
```

AST · строки 2265–2287

```
2272 Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2273 Если (!CancelLiveTask(Ref, CurrentLiveTask))
2275   Вызывает RUNTIME_ERROR()
2277 Если (CurrentLiveTask)
2279   Вызывает Ref.SetLiveTask(Context, &CurrentLiveTask.StaticCast<VTask>())
2281 Вызывает Ref.Set(Context, Value)
2282 Если (!SignalAwaiters(Ref, IncomingEffectToken, CurrentBatchedRefs))
2284   Вызывает RUNTIME_ERROR()
2286 Возвращает {FOpResult::Return}
```

<a id="sym-1249466"></a>

## Verse::FInterpreter::RefSetImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2290 · function

```
FOpResult Verse::FInterpreter::RefSetImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs,VValue CurrentLiveTask)
```

AST · строки 2290–2317

```
2297 Объявляет — VValue RefValue = GetOperand(Op.Ref);
2298 Объявляет — VValue Value = GetOperand(Op.Value);
2299 Вызывает REQUIRE_CONCRETE(RefValue)
2300 Если (VRef* Ref = RefValue.DynamicCast<VRef>())
2302   Возвращает RefSetImpl(*Ref, Value, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
2304 Если (VNativeRef* NativeRef = RefValue.DynamicCast<VNativeRef>())
2306   Вызывает V_DIE_IF(CurrentLiveTask)
2307   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2308   Возвращает NativeRef->Set(Context, Value)
2310 Если (VAccessorRef* AccessorRef = RefValue.DynamicCast<VAccessorRef>())
2312   Вызывает V_DIE_IF(CurrentLiveTask)
2313   Возвращает CallSetter(Op, *AccessorRef, Value, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2315 Объявляет — VCell* Cell = RefValue.ExtractCell();
2316 Вызывает V_DIE("Unexpected ref type %s", Cell ? *Cell->DebugName() : TEXT("VValue"))
```

<a id="sym-1249467"></a>

## Verse::FInterpreter::CallSetImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2320 · function

```
FOpResult Verse::FInterpreter::CallSetImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs,VValue CurrentLiveTask)
```

AST · строки 2320–2416

```
2327 Объявляет — const VValue Container = GetOperand(Op.Container);
2328 Объявляет — const VValue Argument = GetOperand(Op.Index);
2329 Объявляет — const VValue ValueToSet = GetOperand(Op.ValueToSet);
2330 Вызывает REQUIRE_CONCRETE(Container)
2331 Вызывает REQUIRE_CONCRETE(Argument)
2333 Если (VAccessorRef* AccessorRef = Container.DynamicCast<VAccessorRef>())
2335   Вызывает V_DIE_IF(CurrentLiveTask)
2336   Объявляет — VAccessorRef& NewAccessorRef = VAccessorRef::New(Context, *AccessorRef, Argument);
2337   Возвращает CallSetter(Op, NewAccessorRef, ValueToSet, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2339 Если (VNativeRef* NativeRef = Container.DynamicCast<VNativeRef>())
2341   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2342   Объявляет — FOpResult Result = NativeRef->Call(Context, Argument, /*bSet*/ true);
2343   Вызывает OP_RESULT_HELPER(Result)
2344   Возвращает Result.Value.StaticCast<VNativeRef>().Set(Context, ValueToSet)
2346 Если (VMutableArray* Array = Container.DynamicCast<VMutableArray>())
2348   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2350   Если (!Argument.IsUint32())
2352     Вызывает FAIL()
2354   Объявляет — uint32 Index = Argument.AsUint32();
2355   Если (!Array->IsInBounds(Index))
2357     Вызывает FAIL()
2359   Вызывает Array->ConvertDataToVValues<EWriteMode::NonTransactional>(Context)
2360   Если (VRef* Ref = Array->GetValue(Index).ExtractTransparentRef())
2362     Возвращает RefSetImpl(*Ref, ValueToSet, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
2364   Вызывает Array->SetValueTransactionally(Context, Index, ValueToSet)
2365   Возвращает {FOpResult::Return}
2368 Если (VPersistentMap* PMap = Container.DynamicCast<VPersistentMap>())
2370   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2371   Если (!VerseVM::GetEngineEnvironment()->IsValidWeakMapKey(Argument))
2373     Вызывает RAISE_VERSE_RUNTIME_ERROR_CODE(ERuntimeDiagnostic::ErrRuntime_WeakMapInvalidKey)
2374     Возвращает {FOpResult::Error}
2377   Объявляет — VValue ExistingValue = PMap->Find(Context, Argument);
2378   Если (VRef* Ref = ExistingValue.ExtractTransparentRef())
2380     Возвращает RefSetImpl(*Ref, ValueToSet, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
2382   Вызывает PMap->AddTransactionally(Context, Argument, ValueToSet)
2384   Если (ExistingValue.IsUninitialized())
2386     Объявляет — VFunction& Function = GlobalProgram->GetUpdatePersistentWeakMapPlayer();
2387     Объявляет — VRestValue* Dest = nullptr;
2388     Объявляет — TArray<TWriteBarrier<VValue>> ArgumentArray = {TWriteBarrier<VValue>(Context, *PMap), TWriteBarrier<VValue>(Context, Argument)};
2389     Объявляет — TArrayView<TWriteBarrier<VValue>> Arguments = ArgumentArray;
2390     Вызывает CallFunction( Op, Function, Function.Self.Follow(), Arguments, TArrayView<TWriteBarrier<VUniqueString>>{}, TArrayView<TWriteBarrier<VValue>>{}, Dest, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2403   Возвращает {FOpResult::Return}
2405 Если (VMutableMap* Map = Container.DynamicCast<VMutableMap>())
2407   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
2408   Если (VRef* Ref = Map->Find(Context, Argument).ExtractTransparentRef())
2410     Возвращает RefSetImpl(*Ref, ValueToSet, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
2412   Вызывает Map->AddTransactionally(Context, Argument, ValueToSet)
2413   Возвращает {FOpResult::Return}
2415 Вызывает V_DIE("Unsupported container type passed!")
```

<a id="sym-1249468"></a>

## Verse::FInterpreter::RefCallDomainImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2419 · function

```
FOpResult Verse::FInterpreter::RefCallDomainImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2419–2458

```
2421 Объявляет — VValue RefValue = GetOperand(Op.Ref);
2422 Вызывает REQUIRE_CONCRETE(RefValue)
2423 Объявляет — VValue Argument = GetOperand(Op.Argument);
2424 Если (VRef* Ref = RefValue.DynamicCast<VRef>())
2426   Объявляет — TArrayView<VValue> Arguments{&Argument, 1};
2427   Объявляет — VValue Domain = Ref->GetDomain();
2428   Если (!Domain)
2430     Вызывает DEF(Op.Dest, Argument)
2431     Возвращает {FOpResult::Return}
2433   Объявляет — VFunction& Function = Domain.StaticCast<VFunction>();
2434   Возвращает CallFunction( Op, Function, Function.Self.Get(), Arguments, TArrayView<TWriteBarrier<VUniqueString>>{}, TArrayView<TWriteBarrier<VValue>>{}, Op.Dest, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2446 Если (VNativeRef* NativeRef = RefValue.DynamicCast<VNativeRef>())
2448   Вызывает DEF(Op.Dest, Argument)
2449   Возвращает {FOpResult::Return}
2451 Если (VAccessorRef* Ref = RefValue.DynamicCast<VAccessorRef>())
2453   Вызывает DEF(Op.Dest, Argument)
2454   Возвращает {FOpResult::Return}
2456 Объявляет — VCell* Cell = RefValue.ExtractCell();
2457 Вызывает V_DIE("Unexpected ref type %s", Cell ? *Cell->DebugName() : TEXT("VValue"))
```

<a id="sym-1249469"></a>

## Verse::FInterpreter::CallFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2463 · function

```
FOpResult Verse::FInterpreter::CallFunction(OpType & Op,VFunction & Function,VValue Self,TArrayView<ArgumentType> Arguments,TArrayView<NamedArgumentType> NamedArguments,TArrayView<NamedArgumentValueType> NamedArgumentValues,DestOperandType Dest,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2463–2528

```
2475 Если (VProcedure* Procedure = Function.Procedure.Get().DynamicCast<VProcedure>())
2477   Если (NextPC)
2479     Объявляет — VFrame& NewFrame = MakeFrameForCallee( Context, NextPC, State.Frame, MakeOperandReturnSlot(Dest), *Procedure, Self, Function.ParentScope.Get(), Arguments.Num(), NamedArguments, [&](uint32 Arg) { return GetOperand(Arguments[Arg]); }, [&](uint32 NamedArg) { return GetOperand(NamedArgumentValues[NamedArg]); });
2484     Объявляет — auto UpdateExecutionState = [&](FOp* PC, VFrame* Frame) { State = FExecutionState(PC, Frame); NextPC = PC; };
2488     Вызывает UpdateExecutionState(Procedure->GetOpsBegin(), &NewFrame)
2489     Возвращает {FOpResult::Return}
2491   Иначе
2493     Объявляет — FOp* CallerPC = nullptr;
2494     Объявляет — VFrame* CallerFrame = nullptr;
2495     Объявляет — VFrame& NewFrame = MakeFrameForCallee( Context, CallerPC, CallerFrame, MakeOperandReturnSlot(Dest), *Procedure, Self, Function.ParentScope.Get(), Arguments.Num(), NamedArguments, [&](uint32 Arg) { return GetOperand(Arguments[Arg]); }, [&](uint32 NamedArg) { return GetOperand(NamedArgumentValues[NamedArg]); });
2500     Объявляет — FInterpreter Interpreter( Context, FExecutionState(Procedure->GetOpsBegin(), &NewFrame), IncomingEffectToken, FailureContext(), Task, CurrentBatchedRefs);
2507     Объявляет — FOpResult::EKind Result = Interpreter.Execute();
2508     Записывает в IncomingEffectToken значение Interpreter.EffectToken.Get(Context)
2509     Возвращает Result
2512 Иначе
2512   Если (VNativeProcedure* NativeProcedure = Function.Procedure.Get().DynamicCast<VNativeProcedure>())
2514     Возвращает CallNativeFunction( Op, NativeProcedure, Self, Arguments, Dest, NextPC, IncomingEffectToken, CurrentBatchedRefs)
2524   Иначе
2526     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249470"></a>

## Verse::FInterpreter::CallFunction::__anon84751cdb0d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2482 · function

```
Verse::FInterpreter::CallFunction::__anon84751cdb0d02(uint32 Arg)
```

Лямбда AST · строки 2482–2482

```
2482 Захват лямбды — [&]
2482 Возвращает GetOperand(Arguments[Arg])
```

<a id="sym-1249471"></a>

## Verse::FInterpreter::CallFunction::__anon84751cdb0e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2483 · function

```
Verse::FInterpreter::CallFunction::__anon84751cdb0e02(uint32 NamedArg)
```

Лямбда AST · строки 2483–2483

```
2483 Захват лямбды — [&]
2483 Возвращает GetOperand(NamedArgumentValues[NamedArg])
```

<a id="sym-1249472"></a>

## Verse::FInterpreter::CallFunction::__anon84751cdb0f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2484 · function

```
Verse::FInterpreter::CallFunction::__anon84751cdb0f02(FOp* PC, VFrame* Frame)
```

Лямбда AST · строки 2484–2487

```
2484 Захват лямбды — [&]
2485 Записывает в State значение FExecutionState(PC, Frame)
2486 Записывает в NextPC значение PC
```

<a id="sym-1249473"></a>

## Verse::FInterpreter::CallFunction::__anon84751cdb1002

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2498 · function

```
Verse::FInterpreter::CallFunction::__anon84751cdb1002(uint32 Arg)
```

Лямбда AST · строки 2498–2498

```
2498 Захват лямбды — [&]
2498 Возвращает GetOperand(Arguments[Arg])
```

<a id="sym-1249474"></a>

## Verse::FInterpreter::CallFunction::__anon84751cdb1102

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2499 · function

```
Verse::FInterpreter::CallFunction::__anon84751cdb1102(uint32 NamedArg)
```

Лямбда AST · строки 2499–2499

```
2499 Захват лямбды — [&]
2499 Возвращает GetOperand(NamedArgumentValues[NamedArg])
```

<a id="sym-1249475"></a>

## Verse::FInterpreter::CallNativeFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2531 · function

```
FOpResult Verse::FInterpreter::CallNativeFunction(OpType & Op,VNativeProcedure * NativeProcedure,VValue Self,TArrayView<ArgumentType> Arguments,DestOperandType Dest,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2531–2583

```
2541 Вызывает REQUIRE_CONCRETE(Self)
2543 Объявляет — VFunction::Args Args;
2544 Вызывает Args.AddUninitialized(NativeProcedure->NumPositionalParameters)
2545 Вызывает CopyPositionalArguments( Context, NativeProcedure->NumPositionalParameters, Arguments.Num(), [&](uint32 Arg) { return GetOperand(Arguments[Arg]); }, [&](uint32 Param, VValue Value) { Args[Param] = Value; })
2550 Объявляет — VValue OpEffectToken = IncomingEffectToken;
2553 Объявляет — FNativeCallResult Result = Context.PushNativeFrame( FailureContext(), Task, CurrentBatchedRefs, IncomingEffectToken, NativeProcedure, State.PC, State.Frame, [&] { Context.CheckForHandshake([&] { if (FSamplingProfiler* Sampler = GetRunningSamplingProfiler()) { bool bExpected = true; if (Sampler->SampleRequested.compare_exchange_weak(bExpected, false, std::memory_order_relaxed)) { // We have sample here to know when we are in a native func Sampler->Sample(Context, nullptr, nullptr, Task); } } }); return (*NativeProcedure->Thunk)(Context, Self, Args); });
2577 Вызывает V_DIE_UNLESS(IncomingEffectToken == OpEffectToken)
2580 Вызывает OP_RESULT_HELPER(Result)
2581 Вызывает DEF(Dest, Result.Value)
2582 Возвращает {FOpResult::Return}
```

<a id="sym-1249476"></a>

## Verse::FInterpreter::CallNativeFunction::__anon84751cdb1202

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2547 · function

```
Verse::FInterpreter::CallNativeFunction::__anon84751cdb1202(uint32 Arg)
```

Лямбда AST · строки 2547–2547

```
2547 Захват лямбды — [&]
2547 Возвращает GetOperand(Arguments[Arg])
```

<a id="sym-1249477"></a>

## Verse::FInterpreter::CallNativeFunction::__anon84751cdb1302

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2548 · function

```
Verse::FInterpreter::CallNativeFunction::__anon84751cdb1302(uint32 Param, VValue Value)
```

Лямбда AST · строки 2548–2548

```
2548 Захват лямбды — [&]
2548 Записывает в Args[Param] значение Value
```

<a id="sym-1249478"></a>

## Verse::FInterpreter::CallNativeFunction::__anon84751cdb1402

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2561 · function

```
Verse::FInterpreter::CallNativeFunction::__anon84751cdb1402
```

Лямбда AST · строки 2561–2574

```
2561 Захват лямбды — [&]
2562 Вызывает Context.CheckForHandshake([&] { if (FSamplingProfiler* Sampler = GetRunningSamplingProfiler()) { bool bExpected = true; if (Sampler->SampleRequested.compare_exchange_weak(bExpected, false, std::memory_order_relaxed)) { // We have sample here to know when we are in a native func Sampler->Sample(Context, nullptr, nullptr, Task); } } })
2573 Возвращает (*NativeProcedure->Thunk)(Context, Self, Args)
```

<a id="sym-1249479"></a>

## Verse::FInterpreter::CallNativeFunction::__anon84751cdb1402::__anon84751cdb1502

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2562 · function

```
Verse::FInterpreter::CallNativeFunction::__anon84751cdb1402::__anon84751cdb1502
```

Лямбда AST · строки 2562–2572

```
2562 Захват лямбды — [&]
2563 Если (FSamplingProfiler* Sampler = GetRunningSamplingProfiler())
2565   Объявляет — bool bExpected = true;
2566   Если (Sampler->SampleRequested.compare_exchange_weak(bExpected, false, std::memory_order_relaxed))
2569     Вызывает Sampler->Sample(Context, nullptr, nullptr, Task)
```

<a id="sym-1249480"></a>

## Verse::FInterpreter::CallImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2586 · function

```
FOpResult Verse::FInterpreter::CallImpl(OpType & Op,VValue Callee)
```

AST · строки 2586–2693

```
2589 Вызывает check(!Callee.IsPlaceholder())
2591 Объявляет — auto Arguments = GetOperands(Op.Arguments);
2592 Вызывает V_DIE_UNLESS(Arguments.Num() == 1)
2594 Объявляет — VValue Argument = GetOperand(Arguments[0]);
2595 Если (VAccessorRef* AccessorRef = Callee.DynamicCast<VAccessorRef>())
2597   Объявляет — VAccessorRef& NewAccessorRef = VAccessorRef::New(Context, *AccessorRef, Argument);
2598   Вызывает DEF(Op.Dest, NewAccessorRef)
2600 Иначе
2600   Если (VNativeRef* NativeRef = Callee.DynamicCast<VNativeRef>())
2602     Вызывает REQUIRE_CONCRETE(Argument)
2603     Объявляет — FOpResult Result = NativeRef->Call(Context, Argument, /*bSet*/ false);
2604     Вызывает OP_RESULT_HELPER(Result)
2605     Вызывает DEF(Op.Dest, Result.Value)
2607   Иначе
2607     Если (VArray* Array = Callee.DynamicCast<VArray>())
2609       Вызывает REQUIRE_CONCRETE(Argument)
2611       Если (Argument.IsUint32() && Array->IsInBounds(Argument.AsUint32()))
2613         Вызывает DEF(Op.Dest, Array->GetValue(Argument.AsUint32()))
2615       Иначе
2617         Вызывает FAIL()
2620     Иначе
2620       Если (VMutableArray* MutableArray = Callee.DynamicCast<VMutableArray>())
2622         Вызывает REQUIRE_CONCRETE(Argument)
2624         Если (!Argument.IsUint32())
2626           Вызывает FAIL()
2628         Объявляет — uint32 Index = Argument.AsUint32();
2629         Если (!MutableArray->IsInBounds(Index))
2631           Вызывает FAIL()
2633         Объявляет — VValue Element = UnwrapTransparentRef(Context, MutableArray->GetValue(Index), Task, [&](VValue Element) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); MutableArray->SetValue(Context, Index, Element); });
2637         Вызывает DEF(Op.Dest, Element)
2639       Иначе
2639         Если (VMap* Map = Callee.DynamicCast<VMap>())
2642           Вызывает REQUIRE_CONCRETE(Argument)
2643           Если (VValue Result = Map->Find(Context, Argument))
2645             Вызывает DEF(Op.Dest, Result)
2647           Иначе
2649             Вызывает FAIL()
2652         Иначе
2652           Если (VMutableMap* MutableMap = Callee.DynamicCast<VMutableMap>())
2655             Вызывает REQUIRE_CONCRETE(Argument)
2657             Если (Callee.IsCellOfType<VPersistentMap>() && !VerseVM::GetEngineEnvironment()->IsValidWeakMapKey(Argument))
2659               Вызывает RAISE_VERSE_RUNTIME_ERROR_CODE(ERuntimeDiagnostic::ErrRuntime_WeakMapInvalidKey)
2660               Возвращает {FOpResult::Error}
2663             Объявляет — VMutableMap::SequenceType Slot;
2664             Объявляет — VValue WrappedValue = MutableMap->FindWithSlot(Context, Argument, &Slot);
2665             Если (!WrappedValue)
2667               Вызывает FAIL()
2669             Объявляет — VValue Value = UnwrapTransparentRef(Context, WrappedValue, Task, [&](VValue Value) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); MutableMap->GetPairTable()[Slot].Value.Set(Context, Value); });
2673             Вызывает DEF(Op.Dest, Value)
2675           Иначе
2675             Если (VType* Type = Callee.DynamicCast<VType>())
2677               Вызывает REQUIRE_CONCRETE(Argument)
2678               Если (Type->Subsumes(Context, Argument))
2680                 Вызывает DEF(Op.Dest, Argument)
2682               Иначе
2684                 Вызывает FAIL()
2687             Иначе
2689               Вызывает V_DIE("Unknown callee")
2692 Возвращает {FOpResult::Return}
```

<a id="sym-1249481"></a>

## Verse::FInterpreter::CallImpl::__anon84751cdb1602

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2633 · function

```
Verse::FInterpreter::CallImpl::__anon84751cdb1602(VValue Element)
```

Лямбда AST · строки 2633–2636

```
2633 Захват лямбды — [&]
2634 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
2635 Вызывает MutableArray->SetValue(Context, Index, Element)
```

<a id="sym-1249482"></a>

## Verse::FInterpreter::CallImpl::__anon84751cdb1702

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2669 · function

```
Verse::FInterpreter::CallImpl::__anon84751cdb1702(VValue Value)
```

Лямбда AST · строки 2669–2672

```
2669 Захват лямбды — [&]
2670 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
2671 Вызывает MutableMap->GetPairTable()[Slot].Value.Set(Context, Value)
```

<a id="sym-1249483"></a>

## Verse::FInterpreter::CallGetter

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2698 · function

```
FOpResult Verse::FInterpreter::CallGetter(OpType & Op,VAccessorRef & AccessorRef,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2698–2711

```
2705 Объявляет — auto& Dest = Op.Dest;
2706 Объявляет — TArray<TWriteBarrier<VValue>> Arguments;
2707 Объявляет — VAccessorRef& Field = AccessorRef.Flatten(Context, Arguments, 0);
2708 Объявляет — VAccessor& Accessor = Field.Member.Get().StaticCast<VAccessor>();
2709 Объявляет — VUniqueString& FieldName = *Accessor.FindGetter(Arguments.Num());
2710 Возвращает CallAccessor(Op, Dest, Field.Base.Follow(), FieldName, Arguments, NextPC, IncomingEffectToken, CurrentBatchedRefs)
```

<a id="sym-1249484"></a>

## Verse::FInterpreter::CallSetter

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2716 · function

```
FOpResult Verse::FInterpreter::CallSetter(OpType & Op,VAccessorRef & AccessorRef,VValue Value,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2716–2731

```
2724 Объявляет — VRestValue* Dest = nullptr;
2725 Объявляет — TArray<TWriteBarrier<VValue>> Arguments;
2726 Объявляет — VAccessorRef& Field = AccessorRef.Flatten(Context, Arguments, 1);
2727 Вызывает Arguments.Emplace(Context, Value)
2728 Объявляет — VAccessor& Accessor = Field.Member.Get().StaticCast<VAccessor>();
2729 Объявляет — VUniqueString& FieldName = *Accessor.FindSetter(Arguments.Num());
2730 Возвращает CallAccessor(Op, Dest, Field.Base.Follow(), FieldName, Arguments, NextPC, IncomingEffectToken, CurrentBatchedRefs)
```

<a id="sym-1249485"></a>

## Verse::FInterpreter::CallAccessor

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2736 · function

```
FOpResult Verse::FInterpreter::CallAccessor(OpType & Op,DestOperandType Dest,VValue Self,VUniqueString & FieldName,TArrayView<TWriteBarrier<VValue>> Arguments,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 2736–2777

```
2746 Вызывает REQUIRE_CONCRETE(Self)
2748 Объявляет — VValue Callee;
2749 Если (VValueObject* Object = Self.DynamicCast<VValueObject>())
2751   Объявляет — VEmergentType* EmergentType = Object->GetEmergentType();
2752   Объявляет — const VShape::VEntry* Field = EmergentType->Shape->GetField(FieldName);
2753   Вызывает V_DIE_UNLESS(Field && Field->Type == EFieldType::Constant)
2754   Записывает в Callee значение Field->Value.Get()
2756 Иначе
2756   Если (UObject* UEObject = Self.ExtractUObject())
2758     Объявляет — VShape& Shape = UVerseClass::GetShapeForLoadField(Context, UEObject->GetClass());
2759     Объявляет — const VShape::VEntry* Field = Shape.GetField(FieldName);
2760     Вызывает V_DIE_UNLESS(Field && Field->Type == EFieldType::Constant)
2761     Записывает в Callee значение Field->Value.Get()
2763 Вызывает V_DIE_IF(Callee.IsUninitialized())
2765 Объявляет — VFunction& Function = Callee.StaticCast<VFunction>();
2766 Возвращает CallFunction( Op, Function, Self, Arguments, TArrayView<TWriteBarrier<VUniqueString>>{}, TArrayView<TWriteBarrier<VValue>>{}, Dest, NextPC, IncomingEffectToken, CurrentBatchedRefs)
```

<a id="sym-1249486"></a>

## Verse::FInterpreter::NewArrayImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2780 · function

```
FOpResult Verse::FInterpreter::NewArrayImpl(OpType & Op)
```

AST · строки 2780–2787

```
2782 Объявляет — auto Values = GetOperands(Op.Values);
2783 Объявляет — const uint32 NumValues = Values.Num();
2784 Объявляет — VArray& NewArray = VArray::New(Context, NumValues, [this, &Values](uint32 Index) { return GetOperand(Values[Index]); });
2785 Вызывает DEF(Op.Dest, NewArray)
2786 Возвращает {FOpResult::Return}
```

<a id="sym-1249487"></a>

## Verse::FInterpreter::NewArrayImpl::__anon84751cdb1802

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2784 · function

```
Verse::FInterpreter::NewArrayImpl::__anon84751cdb1802(uint32 Index)
```

Лямбда AST · строки 2784–2784

```
2784 Захват лямбды — [this, &Values]
2784 Возвращает GetOperand(Values[Index])
```

<a id="sym-1249488"></a>

## Verse::FInterpreter::NewMutableArrayImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2790 · function

```
FOpResult Verse::FInterpreter::NewMutableArrayImpl(OpType & Op)
```

AST · строки 2790–2797

```
2792 Объявляет — auto Values = GetOperands(Op.Values);
2793 Объявляет — const uint32 NumValues = Values.Num();
2794 Объявляет — VMutableArray& NewArray = VMutableArray::New(Context, NumValues, [this, &Values](uint32 Index) { return GetOperand(Values[Index]); });
2795 Вызывает DEF(Op.Dest, NewArray)
2796 Возвращает {FOpResult::Return}
```

<a id="sym-1249489"></a>

## Verse::FInterpreter::NewMutableArrayImpl::__anon84751cdb1902

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2794 · function

```
Verse::FInterpreter::NewMutableArrayImpl::__anon84751cdb1902(uint32 Index)
```

Лямбда AST · строки 2794–2794

```
2794 Захват лямбды — [this, &Values]
2794 Возвращает GetOperand(Values[Index])
```

<a id="sym-1249490"></a>

## Verse::FInterpreter::NewMutableArrayWithCapacityImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2800 · function

```
FOpResult Verse::FInterpreter::NewMutableArrayWithCapacityImpl(OpType & Op)
```

AST · строки 2800–2812

```
2802 Объявляет — const VValue Size = GetOperand(Op.Size);
2803 Вызывает REQUIRE_CONCRETE(Size)
2809 Вызывает DEF(Op.Dest, VMutableArray::New(Context, 0, static_cast<uint32>(Size.AsInt32()), EArrayType::None))
2811 Возвращает {FOpResult::Return}
```

<a id="sym-1249491"></a>

## Verse::FInterpreter::ArrayAddImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2815 · function

```
FOpResult Verse::FInterpreter::ArrayAddImpl(OpType & Op)
```

AST · строки 2815–2830

```
2817 Объявляет — const VValue Container = GetOperand(Op.Container);
2818 Объявляет — const VValue ValueToAdd = GetOperand(Op.ValueToAdd);
2819 Вызывает REQUIRE_CONCRETE(Container)
2820 Если (VMutableArray* Array = Container.DynamicCast<VMutableArray>())
2822   Вызывает Array->AddValue(Context, ValueToAdd)
2824 Иначе
2826   Вызывает V_DIE("Unimplemented type passed to VM `ArrayAdd` operation!")
2828 Вызывает DEF(Op.Dest, Container)
2829 Возвращает {FOpResult::Return}
```

<a id="sym-1249492"></a>

## Verse::FInterpreter::InPlaceMakeImmutableImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2833 · function

```
FOpResult Verse::FInterpreter::InPlaceMakeImmutableImpl(OpType & Op)
```

AST · строки 2833–2849

```
2835 Объявляет — const VValue Container = GetOperand(Op.Container);
2836 Вызывает REQUIRE_CONCRETE(Container)
2837 Если (VMutableArray* MutableArray = Container.DynamicCast<VMutableArray>())
2839   Вызывает GetTrailFor(Op).LogEmergentTypeBeforeWrite(Context, MutableArray)
2840   Вызывает MutableArray->InPlaceMakeImmutable(Context)
2841   Вызывает checkSlow(Container.IsCellOfType<VArray>() && !Container.IsCellOfType<VMutableArray>())
2843 Иначе
2845   Вызывает V_DIE("Unimplemented type passed to VM `InPlaceMakeImmutable` operation!")
2847 Вызывает DEF(Op.Dest, Container)
2848 Возвращает {FOpResult::Return}
```

<a id="sym-1249493"></a>

## Verse::FInterpreter::NewOptionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2852 · function

```
FOpResult Verse::FInterpreter::NewOptionImpl(OpType & Op)
```

AST · строки 2852–2859

```
2854 Объявляет — VValue Value = GetOperand(Op.Value);
2856 Вызывает DEF(Op.Dest, VOption::New(Context, Value))
2858 Возвращает {FOpResult::Return}
```

<a id="sym-1249494"></a>

## Verse::FInterpreter::NewMapImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2862 · function

```
FOpResult Verse::FInterpreter::NewMapImpl(OpType & Op)
```

AST · строки 2862–2883

```
2864 Объявляет — auto Keys = GetOperands(Op.Keys);
2865 Объявляет — auto Values = GetOperands(Op.Values);
2867 Объявляет — const uint32 NumKeys = Keys.Num();
2868 Вызывает V_DIE_UNLESS(NumKeys == static_cast<uint32>(Values.Num()))
2871 Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
2873   Вызывает REQUIRE_CONCRETE(GetOperand(Keys[Index]))
2876 Объявляет — VMapBase& NewMap = VMapBase::New<VMap>(Context, NumKeys, [this, &Keys, &Values](uint32 Index) { return TPair<VValue, VValue>(GetOperand(Keys[Index]), GetOperand(Values[Index])); });
2880 Вызывает DEF(Op.Dest, NewMap)
2882 Возвращает {FOpResult::Return}
```

<a id="sym-1249495"></a>

## Verse::FInterpreter::NewMapImpl::__anon84751cdb1a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2876 · function

```
Verse::FInterpreter::NewMapImpl::__anon84751cdb1a02(uint32 Index)
```

Лямбда AST · строки 2876–2878

```
2876 Захват лямбды — [this, &Keys, &Values]
2877 Возвращает TPair<VValue, VValue>(GetOperand(Keys[Index]), GetOperand(Values[Index]))
```

<a id="sym-1249496"></a>

## Verse::FInterpreter::NewClassImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2886 · function

```
FOpResult Verse::FInterpreter::NewClassImpl(OpType & Op)
```

AST · строки 2886–2966

```
2888 Объявляет — auto AttrIndices = GetOperands(Op.AttributeIndices);
2889 Объявляет — auto Attrs = GetOperands(Op.Attributes);
2890 Объявляет — VArray* AttrIndicesValue = nullptr;
2891 Объявляет — VArray* AttrsValue = nullptr;
2892 Если (Attrs.Num() > 0)
2894   Записывает в AttrIndicesValue значение &VArray::New(Context, AttrIndices.Num(), [this, &AttrIndices](uint32 Index) { return AttrIndices[Index].Get(); })
2897   Записывает в AttrsValue значение &VArray::New(Context, Attrs.Num(), [this, &Attrs](uint32 Index) { return GetOperand(Attrs[Index]); })
2901 Объявляет — VValue ImportStruct = GetOperand(Op.ImportStruct);
2903 Объявляет — bool bNativeRepresentation = Op.bNativeBound;
2904 Объявляет — bool bPredicts = false;
2906 Объявляет — auto Inherited = GetOperands(Op.Inherited);
2907 Объявляет — TArray<VClass*> InheritedClasses;
2908 Объявляет — int32 NumInherited = Inherited.Num();
2909 Вызывает InheritedClasses.Reserve(NumInherited)
2910 Цикл — for (int32 Index = 0; Index < NumInherited; ++Index)
2912   Объявляет — const VValue CurrentArg = GetOperand(Inherited[Index]);
2913   Вызывает REQUIRE_CONCRETE(CurrentArg)
2914   Объявляет — VClass& Class = CurrentArg.StaticCast<VClass>();
2915   Обновляет bNativeRepresentation операцией |= с Class.IsNativeRepresentation()
2916   Обновляет bPredicts операцией |= с Class.IsPredicts()
2917   Вызывает InheritedClasses.Add(&Class)
2920 Цикл — for (int32 Index = 0; Index < Op.Archetype->NumEntries; ++Index)
2922   Объявляет — VArchetype::VEntry& Entry = Op.Archetype->Entries[Index];
2923   Обновляет bNativeRepresentation операцией |= с EnumHasAnyFlags(Entry.Flags, EArchetypeEntryFlags::NativeRepresentation)
2924   Обновляет bPredicts операцией |= с EnumHasAnyFlags(Entry.Flags, EArchetypeEntryFlags::Predicts)
2927 Объявляет — VClass::EFlags Flags = Op.Flags;
2928 Если (bNativeRepresentation || bPredicts)
2930   Вызывает EnumAddFlags(Flags, VClass::EFlags::NativeRepresentation)
2932 Если (bPredicts)
2934   Вызывает EnumAddFlags(Flags, VClass::EFlags::Predicts)
2938 Вызывает REQUIRE_CONCRETE(Op.Archetype->NextArchetype.Get(Context))
2939 Объявляет — VClass& NewClass = VClass::New( Context, Op.Package.Get(), Op.RelativePath.Get(), Op.ClassName.Get(), AttrIndicesValue, AttrsValue, ImportStruct, Op.bNativeBound, Op.ClassKind, Flags, InheritedClasses, *Op.Archetype, *Op.ConstructorBody, Op.Blocks.Get());
2955 Вызывает DEF(Op.ClassDest, NewClass)
2956 Вызывает DEF(Op.ArchetypeDest, NewClass.GetArchetype())
2957 Вызывает DEF(Op.ConstructorDest, NewClass.GetConstructor())
2958 Если (!CVarUObjectLeniency.GetValueOnAnyThread())
2960   Если (Op.ClassKind == VClass::EKind::Class)
2962     Вызывает DEF(Op.BlocksDest, NewClass.GetBlocks())
2965 Возвращает {FOpResult::Return}
```

<a id="sym-1249497"></a>

## Verse::FInterpreter::NewClassImpl::__anon84751cdb1b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2894 · function

```
Verse::FInterpreter::NewClassImpl::__anon84751cdb1b02(uint32 Index)
```

Лямбда AST · строки 2894–2896

```
2894 Захват лямбды — [this, &AttrIndices]
2895 Возвращает AttrIndices[Index].Get()
```

<a id="sym-1249498"></a>

## Verse::FInterpreter::NewClassImpl::__anon84751cdb1c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2897 · function

```
Verse::FInterpreter::NewClassImpl::__anon84751cdb1c02(uint32 Index)
```

Лямбда AST · строки 2897–2899

```
2897 Захват лямбды — [this, &Attrs]
2898 Возвращает GetOperand(Attrs[Index])
```

<a id="sym-1249499"></a>

## Verse::FInterpreter::BindNativeClassImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 2969 · function

```
FOpResult Verse::FInterpreter::BindNativeClassImpl(OpType & Op)
```

AST · строки 2969–3026

```
2971 Объявляет — VValue ClassValue = GetOperand(Op.Class);
2972 Вызывает REQUIRE_CONCRETE(ClassValue)
2974 Объявляет — VClass& Class = ClassValue.StaticCast<VClass>();
2976 Если (Class.Attributes)
2978   Объявляет — const uint32 NumAttributes = Class.Attributes->Num();
2979   Цикл — for (uint32 Index = 0; Index < NumAttributes; ++Index)
2981     Объявляет — VValue AttributeValue = Class.Attributes->GetValue(Index);
2982     Вызывает REQUIRE_CONCRETE(AttributeValue)
2986 Объявляет — FOpResult Result = RequireConcreteClassLayout(Class);
2987 Если (!Result.IsReturn())
2989   Возвращает Result
2993 Вызывает REQUIRE_CONCRETE(Class.NativeType.Follow())
2994 Объявляет — UStruct* Struct = Class.GetOrCreateNativeType(Context);
2995 Объявляет — FOpResult ShapeResult = Class.BindNativeClass(Context, Op.bImported);
2996 Если (!ShapeResult.IsReturn())
2998   Возвращает ShapeResult
3001 Объявляет — VRestValue* StructShape = nullptr;
3002 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Struct))
3004   Записывает в StructShape значение &VerseClass->Shape
3006 Иначе
3006   Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct))
3008     Записывает в StructShape значение &VerseStruct->Shape
3011 Если (StructShape)
3013   Объявляет — VShape& Shape = ShapeResult.Value.StaticCast<VShape>();
3014   Объявляет — ECompares Compares = DefTrailed(GetTrailFor(Op), *StructShape, Shape);
3015   Вызывает V_DIE_UNLESS(Compares == ECompares::Eq)
3017   Если (GUObjectArray.IsDisregardForGC(Struct))
3020     Вызывает StructShape->SetTrailed(Context, GetTrailFor(Op), Shape)
3021     Вызывает Shape.AddRef(Context)
3025 Возвращает {FOpResult::Return}
```

<a id="sym-1249500"></a>

## Verse::FInterpreter::RequireConcreteClassLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3028 · function

```
FOpResult Verse::FInterpreter::RequireConcreteClassLayout(VClass & Class)
```

AST · строки 3028–3056

```
3030 Объявляет — auto Inherited = Class.GetInherited();
3031 Если (Inherited.Num() > 0 && Inherited[0]->GetKind() == VClass::EKind::Class)
3033   Вызывает REQUIRE_CONCRETE(Inherited[0]->NativeType.Follow())
3034   Объявляет — UStruct* Super = Inherited[0]->GetOrCreateNativeType(Context);
3035   Если (UVerseClass* VerseSuper = Cast<UVerseClass>(Super))
3037     Вызывает REQUIRE_CONCRETE(VerseSuper->Shape.Get(Context))
3041 Объявляет — const uint32 NumArchetypeEntries = Class.GetArchetype().NumEntries;
3042 Цикл — for (uint32 Index = 0; Index < NumArchetypeEntries; ++Index)
3044   Объявляет — VArchetype::VEntry& Entry = Class.GetArchetype().Entries[Index];
3045   Если (VValue FieldType = Entry.Type.Follow(); !FieldType.IsUninitialized())
3047     Объявляет — FOpResult Result = RequireConcreteFieldLayout(Entry.IsNativeRepresentation(), Entry.Type.Follow());
3048     Если (!Result.IsReturn())
3050       Возвращает Result
3055 Возвращает {FOpResult::Return}
```

<a id="sym-1249501"></a>

## Verse::FInterpreter::RequireConcreteFieldLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3058 · function

```
FOpResult Verse::FInterpreter::RequireConcreteFieldLayout(bool bNativeRepresentation,VValue Type)
```

AST · строки 3058–3130

```
3060 Вызывает REQUIRE_CONCRETE(Type)
3061 Если (VTypeType* TypeType = Type.DynamicCast<VTypeType>())
3063   Возвращает RequireConcreteFieldLayout(bNativeRepresentation, TypeType->PositiveType.Follow())
3065 Иначе
3065   Если (VClass* ClassType = Type.DynamicCast<VClass>())
3067     Если (bNativeRepresentation)
3069       Вызывает REQUIRE_CONCRETE(ClassType->NativeType.Follow())
3071     Если (ClassType->IsStruct())
3073       Вызывает REQUIRE_CONCRETE(ClassType->NativeType.Follow())
3074       Объявляет — UStruct* Struct = ClassType->GetOrCreateNativeType(Context);
3075       Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct))
3077         Вызывает REQUIRE_CONCRETE(VerseStruct->Shape.Get(Context))
3081   Иначе
3081     Если (VConcreteType* ConcreteType = Type.DynamicCast<VConcreteType>())
3083       Возвращает RequireConcreteFieldLayout(bNativeRepresentation, ConcreteType->SuperType.Follow())
3085     Иначе
3085       Если (VCastableType* CastableType = Type.DynamicCast<VCastableType>())
3087         Возвращает RequireConcreteFieldLayout(bNativeRepresentation, CastableType->SuperType.Follow())
3089       Иначе
3089         Если (VArrayType* ArrayType = Type.DynamicCast<VArrayType>())
3091           Возвращает RequireConcreteFieldLayout(bNativeRepresentation, ArrayType->ElementType.Follow())
3093         Иначе
3093           Если (VGeneratorType* GeneratorType = Type.DynamicCast<VGeneratorType>())
3095             Возвращает RequireConcreteFieldLayout(bNativeRepresentation, GeneratorType->ElementType.Follow())
3097           Иначе
3097             Если (VMapType* MapType = Type.DynamicCast<VMapType>())
3099               Объявляет — FOpResult KeyResult = RequireConcreteFieldLayout(bNativeRepresentation, MapType->KeyType.Follow());
3100               Если (!KeyResult.IsReturn())
3102                 Возвращает KeyResult
3104               Объявляет — FOpResult ValueResult = RequireConcreteFieldLayout(bNativeRepresentation, MapType->ValueType.Follow());
3105               Если (!ValueResult.IsReturn())
3107                 Возвращает ValueResult
3110             Иначе
3110               Если (VPointerType* PointerType = Type.DynamicCast<VPointerType>())
3112                 Возвращает RequireConcreteFieldLayout(bNativeRepresentation, PointerType->ValueType.Follow())
3114               Иначе
3114                 Если (VOptionType* OptionType = Type.DynamicCast<VOptionType>())
3116                   Возвращает RequireConcreteFieldLayout(bNativeRepresentation, OptionType->ValueType.Follow())
3118                 Иначе
3118                   Если (VTupleType* Tuple = Type.DynamicCast<VTupleType>())
3120                     Перебор — for (TWriteBarrier<VValue>& Element : Tuple->GetElements())
3122                       Объявляет — FOpResult Result = RequireConcreteFieldLayout(bNativeRepresentation, Element.Follow());
3123                       Если (!Result.IsReturn())
3125                         Возвращает Result
3129 Возвращает {FOpResult::Return}
```

<a id="sym-1249502"></a>

## Verse::FInterpreter::EndModuleDataImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3133 · function

```
FOpResult Verse::FInterpreter::EndModuleDataImpl(OpType & Op)
```

AST · строки 3133–3151

```
3135 Объявляет — const VValue Operand = GetOperand(Op.Value);
3139 Вызывает REQUIRE_CONCRETE(Operand)
3141 Объявляет — UObject* Module = FInstantiationScope::Context.Outer;
3142 Объявляет — VUniqueString& FieldName = *Op.FieldName.Get();
3144 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3145   Вызывает UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField(Context, Module, Operand)
3148 Вызывает UVerseClass::RenameSubobjectsOfGlobalField(Context, Module, FString(FieldName.AsStringView()), Operand)
3150 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249503"></a>

## Verse::FInterpreter::LoadConstructorImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3154 · function

```
FOpResult Verse::FInterpreter::LoadConstructorImpl(OpType & Op)
```

AST · строки 3154–3161

```
3156 Объявляет — VValue ClassOperand = GetOperand(Op.Class);
3157 Вызывает REQUIRE_CONCRETE(ClassOperand)
3158 Объявляет — VClass& Class = ClassOperand.StaticCast<VClass>();
3159 Вызывает DEF(Op.Dest, Class.GetConstructor())
3160 Возвращает {FOpResult::Return}
```

<a id="sym-1249504"></a>

## Verse::FInterpreter::NewObjectImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3164 · function

```
FOpResult Verse::FInterpreter::NewObjectImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST · строки 3164–3265

```
3166 Объявляет — VValue ArchetypeOperand = GetOperand(Op.Archetype);
3167 Вызывает REQUIRE_CONCRETE(ArchetypeOperand)
3168 Объявляет — VArchetype& Archetype = ArchetypeOperand.StaticCast<VArchetype>();
3170 Объявляет — VValue ClassOperand = GetOperand(Op.Class);
3171 Вызывает REQUIRE_CONCRETE(ClassOperand)
3172 Объявляет — VClass& Class = ClassOperand.StaticCast<VClass>();
3176 Вызывает REQUIRE_CONCRETE(Archetype.NextArchetype.Get(Context))
3179 Объявляет — bool bNativeRepresentation = Class.IsNativeRepresentation();
3180 Если (!Class.IsStruct())
3183   Обновляет bNativeRepresentation операцией |= с EnumHasAnyFlags(FInstantiationScope::Context.Flags, RF_DefaultSubObject)
3185   Если (!EnumHasAnyFlags(Class.Flags, VClass::EFlags::CustomAttribute))
3188     Обновляет bNativeRepresentation операцией |= с FInstantiationScope::Context.bModuleTopLevel
3192     Если (!bNativeRepresentation)
3194       Объявляет — const float UObjectProbability = CVarUObjectProbability.GetValueOnAnyThread();
3195       Записывает в bNativeRepresentation значение UObjectProbability > 0.0f && (UObjectProbability > RandomUObjectProbability.FRand())
3200 Если (std::is_same_v<OpType, FOpNewObjectICClass>)
3203   Если (Op.CachedClass == &Class && !bNativeRepresentation)
3205     Объявляет — VValue NewObject = Class.NewVObjectOfEmergentType(Context, *FHeap::EmergentTypeOffsetToPtr(Op.EmergentTypeOffset));
3206     Вызывает DEF(Op.Dest, NewObject)
3207     Возвращает {FOpResult::Return}
3211 Объявляет — VValue NewObject;
3212 Если (bNativeRepresentation)
3214   Если (Class.IsStruct())
3216     Вызывает REQUIRE_CONCRETE(Class.NativeType.Follow())
3217     Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Class.GetOrCreateNativeType(Context)))
3219       Вызывает REQUIRE_CONCRETE(VerseStruct->Shape.Get(Context))
3222     Записывает в NewObject значение Class.NewNativeStruct(Context)
3224   Иначе
3226     Вызывает REQUIRE_CONCRETE(Class.NativeType.Follow())
3227     Объявляет — UStruct* Struct = Class.GetOrCreateNativeType(Context);
3228     Если (UVerseClass* VerseClass = Cast<UVerseClass>(Struct))
3230       Вызывает REQUIRE_CONCRETE(VerseClass->Shape.Get(Context))
3233     Если (!verse::CanAllocateUObjects())
3235       Вызывает RAISE_RUNTIME_ERROR_FORMAT(Context, ERuntimeDiagnostic::ErrRuntime_MemoryLimitExceeded, TEXT("Ran out of memory for allocating `UObject`s while attempting to construct a Verse object of type %s!"), *Class.GetBaseName().AsString())
3236       Возвращает {FOpResult::Error}
3240     Объявляет — FOpResult Result = Context.PushNativeFrame(FailureContext(), Task, CurrentBatchedRefs, IncomingEffectToken, /*Callee*/ nullptr, State.PC, State.Frame, [&] { return Class.NewUObject(Context, Archetype); });
3243     Если (!Result.IsReturn())
3245       Возвращает Result
3247     Записывает в NewObject значение Result.Value
3250 Иначе
3252   Объявляет — VEmergentType& EmergentType = Class.GetOrCreateEmergentTypeForVObject(Context, &VValueObject::StaticCppClassInfo, Archetype);
3253   Записывает в NewObject значение Class.NewVObjectOfEmergentType(Context, EmergentType)
3254   Если (!std::is_same_v<OpType, FNewObjectSuspensionCaptures> && !std::is_same_v<OpType, FNewObjectICClassSuspensionCaptures>)
3256     Записывает в Op.EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(&EmergentType)
3257     Записывает в Op.CachedClass значение &Class
3258     Вызывает StoreStoreFence()
3259     Записывает в Op.Opcode значение EOpcode::NewObjectICClass
3262 Вызывает DEF(Op.Dest, NewObject)
3264 Возвращает {FOpResult::Return}
```

<a id="sym-1249505"></a>

## Verse::FInterpreter::NewObjectImpl::__anon84751cdb1d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3240 · function

```
Verse::FInterpreter::NewObjectImpl::__anon84751cdb1d02
```

Лямбда AST · строки 3240–3242

```
3240 Захват лямбды — [&]
3241 Возвращает Class.NewUObject(Context, Archetype)
```

<a id="sym-1249506"></a>

## Verse::FInterpreter::LoadFieldImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3268 · function

```
FOpResult Verse::FInterpreter::LoadFieldImpl(OpType & Op)
```

AST · строки 3268–3436

```
3270 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
3271 Вызывает REQUIRE_CONCRETE(ObjectOperand)
3272 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
3275 Если ( std::is_same_v<OpType, FOpLoadFieldICOffset> || std::is_same_v<OpType, FOpLoadFieldICConstant> || std::is_same_v<OpType, FOpLoadFieldICFunction> || std::is_same_v<OpType, FOpLoadFieldICAccessor>)
3282   Если (ObjectOperand.IsCell())
3284     Объявляет — VCell& Cell = ObjectOperand.AsCell();
3285     Если (Cell.EmergentTypeOffset == Op.EmergentTypeOffset)
3287       Объявляет — VValue Result;
3288       Если (std::is_same_v<OpType, FOpLoadFieldICOffset>)
3290         Объявляет — VRestValue* RestValue = BitCast<VRestValue*>(BitCast<char*>(&Cell) + Op.ICPayload);
3291         Записывает в Result значение UnwrapTransparentRef(Context, RestValue->Get(Context), Task, [&](VValue Value) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); RestValue->Set(Context, Value); })
3296       Если (std::is_same_v<OpType, FOpLoadFieldICConstant>)
3298         Записывает в Result значение VValue::Decode(Op.ICPayload)
3300       Если (std::is_same_v<OpType, FOpLoadFieldICFunction>)
3302         Записывает в Result значение BitCast<VFunction*>(Op.ICPayload)->Bind(Context, Cell.StaticCast<VObject>())
3304       Если (std::is_same_v<OpType, FOpLoadFieldICAccessor>)
3306         Записывает в Result значение VAccessorRef::New(Context, Cell, *BitCast<VAccessor*>(Op.ICPayload))
3308       Вызывает DEF(Op.Dest, Result)
3309       Возвращает {FOpResult::Return}
3314 Объявляет — VValue Self = ObjectOperand;
3315 Объявляет — VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>();
3316 Если (Wrapper)
3318   Записывает в ObjectOperand значение Wrapper->WrappedObject()
3319   Записывает в Self значение Wrapper->SelfPlaceholder.Get(Context)
3322 Если (VAccessorRef* AccessorRef = ObjectOperand.DynamicCast<VAccessorRef>())
3328   Объявляет — VUniqueString& Field = VUniqueString::New(Context, Verse::Names::RemoveQualifier(FieldName.AsStringView()));
3329   Объявляет — VAccessorRef& NewAccessorRef = VAccessorRef::New(Context, *AccessorRef, Field);
3330   Вызывает DEF(Op.Dest, NewAccessorRef)
3331   Возвращает {FOpResult::Return}
3333 Иначе
3333   Если (VNativeRef* NativeRef = ObjectOperand.DynamicCast<VNativeRef>())
3335     Объявляет — FOpResult Result = NativeRef->LoadField(Context, FieldName);
3336     Вызывает OP_RESULT_HELPER(Result)
3337     Вызывает DEF(Op.Dest, Result.Value)
3338     Возвращает {FOpResult::Return}
3340   Иначе
3340     Если (VObject* Object = ObjectOperand.DynamicCast<VObject>())
3342       Объявляет — VEmergentType* EmergentType = Object->GetEmergentType();
3343       Объявляет — VShape& Shape = *EmergentType->Shape;
3344       Объявляет — int32 FieldIndex = Shape.GetFieldIndex(FieldName);
3345       Объявляет — const VShape::VEntry& Field = Shape.GetField(FieldIndex);
3346       Если (Wrapper)
3348         Если (VValue Placeholder = Wrapper->LoadField(Context, FieldIndex))
3350           Вызывает DEF(Op.Dest, Placeholder)
3351           Возвращает {FOpResult::Return}
3355       Объявляет — FLoadFieldCacheCase CacheCase;
3356       Объявляет — FOpResult FieldResult = Object->LoadField(Context, *EmergentType, &Field, Self, &CacheCase);
3357       Если (!FieldResult.IsReturn())
3359         Вызывает V_DIE_UNLESS(FieldResult.IsError())
3360         Возвращает {FOpResult::Error}
3363       Если (std::is_same_v<OpType, FOpLoadField>)
3365         Если (CacheCase)
3367           Записывает в Op.EmergentTypeOffset значение CacheCase.EmergentTypeOffset
3368           Объявляет — EOpcode NewOpcode;
3369           Выбор ветви — switch (CacheCase.Kind)
3371             Ветка FLoadFieldCacheCase::EKind::Offset
3372               Записывает в Op.ICPayload значение CacheCase.U.Offset
3373               Записывает в NewOpcode значение EOpcode::LoadFieldICOffset
3374               Выходит из ближайшего цикла или switch — break;
3375             Ветка FLoadFieldCacheCase::EKind::ConstantValue
3376               Записывает в Op.ICPayload значение CacheCase.U.Value.Encode()
3377               Записывает в NewOpcode значение EOpcode::LoadFieldICConstant
3378               Выходит из ближайшего цикла или switch — break;
3379             Ветка FLoadFieldCacheCase::EKind::ConstantFunction
3380               Записывает в Op.ICPayload значение BitCast<uint64>(CacheCase.U.Function)
3381               Записывает в NewOpcode значение EOpcode::LoadFieldICFunction
3382               Выходит из ближайшего цикла или switch — break;
3383             Ветка FLoadFieldCacheCase::EKind::Accessor
3384               Записывает в Op.ICPayload значение BitCast<uint64>(CacheCase.U.Accessor)
3385               Записывает в NewOpcode значение EOpcode::LoadFieldICAccessor
3386               Выходит из ближайшего цикла или switch — break;
3387             Ветка default
3388               Вызывает VERSE_UNREACHABLE()
3390           Вызывает StoreStoreFence()
3391           Записывает в Op.Opcode значение NewOpcode
3395       Объявляет — VValue Result = FieldResult.Value;
3396       Если (Field.Type != EFieldType::Constant)
3398         Записывает в Result значение UnwrapTransparentRef(Context, Result, Task, [&](VValue Value) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); Object->SetField(Context, FieldName, Value); })
3404       Вызывает DEF(Op.Dest, Result)
3405       Возвращает {FOpResult::Return}
3407     Иначе
3407       Если (UObject* NativeObject = ObjectOperand.ExtractUObject())
3409         Если (Wrapper)
3413           Объявляет — VShape* Shape = UVerseClass::GetShape(Context, NativeObject->GetClass());
3414           Объявляет — int32 FieldIndex = Shape->GetFieldIndex(FieldName);
3415           Если (VValue Placeholder = Wrapper->LoadField(Context, FieldIndex))
3417             Вызывает DEF(Op.Dest, Placeholder)
3418             Возвращает {FOpResult::Return}
3422         Объявляет — FOpResult FieldResult = UVerseClass::LoadField(Context, NativeObject, FieldName, Self);
3423         Если (FieldResult.IsReturn())
3425           Вызывает DEF(Op.Dest, FieldResult.Value)
3426           Возвращает {FOpResult::Return}
3428         Иначе
3430           Вызывает V_DIE_UNLESS(FieldResult.IsError())
3431           Возвращает {FOpResult::Error}
3435 Вызывает V_DIE("Unsupported operand to a `LoadField` operation when loading: %s!", *FieldName.AsString())
```

<a id="sym-1249507"></a>

## Verse::FInterpreter::LoadFieldImpl::__anon84751cdb1e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3291 · function

```
Verse::FInterpreter::LoadFieldImpl::__anon84751cdb1e02(VValue Value)
```

Лямбда AST · строки 3291–3294

```
3291 Захват лямбды — [&]
3292 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
3293 Вызывает RestValue->Set(Context, Value)
```

<a id="sym-1249508"></a>

## Verse::FInterpreter::LoadFieldImpl::__anon84751cdb1f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3398 · function

```
Verse::FInterpreter::LoadFieldImpl::__anon84751cdb1f02(VValue Value)
```

Лямбда AST · строки 3398–3401

```
3398 Захват лямбды — [&]
3399 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
3400 Вызывает Object->SetField(Context, FieldName, Value)
```

<a id="sym-1249509"></a>

## Verse::FInterpreter::LoadFieldFromSuperImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3439 · function

```
FOpResult Verse::FInterpreter::LoadFieldFromSuperImpl(OpType & Op)
```

AST · строки 3439–3495

```
3441 Объявляет — const VValue ScopeOperand = GetOperand(Op.Scope);
3442 Вызывает REQUIRE_CONCRETE(ScopeOperand)
3444 Объявляет — const VValue SelfOperand = GetOperand(Op.Self);
3445 Вызывает REQUIRE_CONCRETE(SelfOperand)
3447 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
3450 Вызывает V_DIE_UNLESS(SelfOperand.IsCellOfType<VValueObject>() || SelfOperand.IsUObject())
3451 Если (VValueObject* SelfValueObject = SelfOperand.DynamicCast<VValueObject>())
3453   Вызывает V_DIE_IF(SelfValueObject->IsStruct())
3459 Объявляет — VScope& Scope = ScopeOperand.StaticCast<VScope>().GetRootScope();
3460 Вызывает V_DIE_UNLESS(Scope.NumCaptures == 1)
3462 Объявляет — VValue ArchetypeValue = Scope.Captures[0].Get();
3463 Вызывает REQUIRE_CONCRETE(ArchetypeValue)
3464 Объявляет — VArchetype& Archetype = ArchetypeValue.StaticCast<VArchetype>();
3465 Объявляет — VValue ArchetypeClassValue = Archetype.Class.Get(Context);
3466 Вызывает REQUIRE_CONCRETE(ArchetypeClassValue)
3467 Объявляет — VClass& ArchetypeClass = ArchetypeClassValue.StaticCast<VClass>();
3469 Объявляет — VValue FunctionWithSelf;
3470 Объявляет — int32 BaseIndex{0};
3471 Вызывает VClass::WalkArchetypeFields(Context, Archetype, ArchetypeClass, Archetype.NextArchetype.Get(Context).DynamicCast<Verse::VArchetype>(), BaseIndex, {}, [&](VArchetype::VEntry& Entry, int32, VClass& Class) { if (&Class == &ArchetypeClass) { return; } if (!FunctionWithSelf) { // TODO: we'll probably want to teach // `WalkArchetypeFields` how to stop iterating FunctionWithSelf = Class.Archetype->LoadFunction(Context, FieldName, SelfOperand); } })
3491 Вызывает V_DIE_UNLESS(FunctionWithSelf)
3492 Вызывает DEF(Op.Dest, FunctionWithSelf)
3494 Возвращает {FOpResult::Return}
```

<a id="sym-1249510"></a>

## Verse::FInterpreter::LoadFieldFromSuperImpl::__anon84751cdb2002

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3477 · function

```
Verse::FInterpreter::LoadFieldFromSuperImpl::__anon84751cdb2002(VArchetype::VEntry& Entry, int32, VClass& Class)
```

Лямбда AST · строки 3477–3489

```
3477 Захват лямбды — [&]
3478 Если (&Class == &ArchetypeClass)
3480   Завершает вызов без значения
3483 Если (!FunctionWithSelf)
3487   Записывает в FunctionWithSelf значение Class.Archetype->LoadFunction(Context, FieldName, SelfOperand)
```

<a id="sym-1249511"></a>

## Verse::FInterpreter::NewScopeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3498 · function

```
FOpResult Verse::FInterpreter::NewScopeImpl(OpType & Op)
```

AST · строки 3498–3511

```
3500 Объявляет — VValue ParentScopeValue = GetOperand(Op.ParentScope);
3501 Объявляет — VScope* ParentScope = ParentScopeValue.DynamicCast<VScope>();
3502 Объявляет — auto Captures = GetOperands(Op.Captures);
3503 Объявляет — VScope& Scope = VScope::New(Context, ParentScope, Captures.Num());
3504 Объявляет — auto J = Scope.Captures;
3505 Цикл — for (auto I = Captures.begin(), Last = Captures.end(); I != Last; ++I, ++J)
3507   Вызывает J->Set(Context, GetOperand(*I))
3509 Вызывает DEF(Op.Dest, Scope)
3510 Возвращает {FOpResult::Return}
```

<a id="sym-1249512"></a>

## Verse::FInterpreter::NewFunctionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3514 · function

```
FOpResult Verse::FInterpreter::NewFunctionImpl(OpType & Op)
```

AST · строки 3514–3525

```
3516 Объявляет — VValue ProcedureValue = GetOperand(Op.Procedure);
3517 Вызывает REQUIRE_CONCRETE(ProcedureValue)
3518 Объявляет — VProcedure& Procedure = ProcedureValue.StaticCast<VProcedure>();
3519 Объявляет — VValue ParentScopeValue = GetOperand(Op.ParentScope);
3520 Вызывает REQUIRE_CONCRETE(ParentScopeValue)
3521 Объявляет — VScope* ParentScope = ParentScopeValue.DynamicCast<VScope>();
3522 Объявляет — VFunction& Function = VFunction::New(Context, Procedure, GetOperand(Op.Self), ParentScope);
3523 Вызывает DEF(Op.Dest, Function)
3524 Возвращает {FOpResult::Return}
```

<a id="sym-1249513"></a>

## Verse::FInterpreter::LoadParentScopeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3528 · function

```
FOpResult Verse::FInterpreter::LoadParentScopeImpl(OpType & Op)
```

AST · строки 3528–3536

```
3530 Объявляет — VValue ScopeValue = GetOperand(Op.Scope);
3531 Вызывает REQUIRE_CONCRETE(ScopeValue)
3532 Объявляет — VScope& Scope = ScopeValue.StaticCast<VScope>();
3533 Вызывает V_DIE_UNLESS(Scope.ParentScope)
3534 Вызывает DEF(Op.Dest, *Scope.ParentScope)
3535 Возвращает {FOpResult::Return}
```

<a id="sym-1249514"></a>

## Verse::FInterpreter::LoadCaptureImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3539 · function

```
FOpResult Verse::FInterpreter::LoadCaptureImpl(OpType & Op)
```

AST · строки 3539–3547

```
3541 Объявляет — VValue ScopeValue = GetOperand(Op.Scope);
3542 Вызывает REQUIRE_CONCRETE(ScopeValue)
3543 Объявляет — VScope& Scope = ScopeValue.StaticCast<VScope>();
3544 Вызывает checkSlow(Op.Index < Scope.NumCaptures)
3545 Вызывает DEF(Op.Dest, Scope.Captures[Op.Index].Get())
3546 Возвращает {FOpResult::Return}
```

<a id="sym-1249515"></a>

## Verse::FInterpreter::UnifyFieldImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3550 · function

```
FOpResult Verse::FInterpreter::UnifyFieldImpl(OpType & Op,FOp * & NextPC,const VValue & IncomingEffectToken,EExecutionLoopKind ExecutionLoopKind)
```

AST · строки 3550–3691

```
3556 Если (ExecutionLoopKind == EExecutionLoopKind::Main && !CVarUObjectLeniency.GetValueOnAnyThread())
3558   Вызывает BumpEffectEpoch()
3559   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
3562 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
3563 Вызывает REQUIRE_CONCRETE(ObjectOperand)
3564 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
3565 Объявляет — VValue ValueOperand = GetOperand(Op.Value);
3567 Объявляет — VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>();
3568 Если (Wrapper)
3570   Записывает в ObjectOperand значение Wrapper->WrappedObject()
3573 Если (VObject* Object = ObjectOperand.DynamicCast<VObject>())
3575   Объявляет — const VEmergentType* EmergentType = Object->GetEmergentType();
3576   Объявляет — VShape* Shape = EmergentType->Shape.Get();
3577   Объявляет — int32 FieldIndex = Shape->GetFieldIndex(FieldName);
3578   Объявляет — const VShape::VEntry& Field = Shape->GetField(FieldIndex);
3579   Выбор ветви — switch (Field.Type)
3581     Ветка EFieldType::Offset
3582       Вызывает checkSlow(Object->IsA<VValueObject>())
3583       Вызывает DEF(Object->GetFieldData(*EmergentType->CppClassInfo)[Field.Index], ValueOperand)
3584       Выходит из ближайшего цикла или switch — break;
3587     Ветка EFieldType::FProperty
3589       Вызывает checkSlow(Wrapper && Object->IsA<VNativeStruct>())
3590       Объявляет — void* ObjectData = Object->GetData(*EmergentType->CppClassInfo);
3591       Объявляет — FOpResult Result = CVarUObjectLeniency.GetValueOnAnyThread() ? VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, ObjectData, Field.UProperty, ValueOperand) : VNativeRef::Set<EWriteMode::Transactional>(Context, nullptr, ObjectData, Field.UProperty, ValueOperand);
3594       Вызывает OP_RESULT_HELPER(Result)
3595       Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3597         Вызывает DEF(Placeholder, ValueOperand)
3599       Выходит из ближайшего цикла или switch — break;
3602     Ветка EFieldType::FVerseProperty
3604       Вызывает checkSlow(Wrapper && Object->IsA<VNativeStruct>())
3605       Объявляет — VRestValue& Slot = *Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Object->GetData(*EmergentType->CppClassInfo));
3606       Если (CVarUObjectLeniency.GetValueOnAnyThread())
3608         Вызывает DEF(Slot, ValueOperand)
3610       Иначе
3612         Вызывает Slot.SetTransactionally(Context, ValueOperand)
3614       Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3616         Вызывает DEF(Placeholder, ValueOperand)
3618       Выходит из ближайшего цикла или switch — break;
3621     Ветка EFieldType::FPropertyVar
3622     Ветка EFieldType::Constant
3623       Вызывает V_DIE("Field %s has an unsupported type; cannot unify!", *FieldName.AsString())
3624       Выходит из ближайшего цикла или switch — break;
3627 Иначе
3627   Если (UObject* NativeObject = ObjectOperand.ExtractUObject())
3629     Объявляет — UVerseClass* Class = CastChecked<UVerseClass>(NativeObject->GetClass());
3630     Объявляет — VShape& Shape = Class->Shape.Get(Context).StaticCast<VShape>();
3631     Объявляет — int32 FieldIndex = Shape.GetFieldIndex(FieldName);
3632     Объявляет — const VShape::VEntry& Field = Shape.GetField(FieldIndex);
3633     Выбор ветви — switch (Field.Type)
3636       Ветка EFieldType::FProperty
3638         Объявляет — FOpResult Result = CVarUObjectLeniency.GetValueOnAnyThread() ? VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, NativeObject, Field.UProperty, ValueOperand) : VNativeRef::Set<EWriteMode::Transactional>(Context, nullptr, NativeObject, Field.UProperty, ValueOperand);
3641         Вызывает OP_RESULT_HELPER(Result)
3642         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3644           Вызывает DEF(Placeholder, ValueOperand)
3646         Выходит из ближайшего цикла или switch — break;
3649       Ветка EFieldType::FVerseProperty
3651         Объявляет — VRestValue& Slot = *Field.UProperty->ContainerPtrToValuePtr<VRestValue>(NativeObject);
3652         Если (LIKELY(Slot.CanDefQuickly()) && ValueOperand.IsCell() && GUObjectArray.IsDisregardForGC(NativeObject))
3654           Вызывает ValueOperand.AsCell().AddRef(Context)
3657         Если (CVarUObjectLeniency.GetValueOnAnyThread())
3659           Вызывает DEF(Slot, ValueOperand)
3661         Иначе
3663           Вызывает V_DIE_UNLESS(Slot.CanDefQuickly())
3664           Вызывает Slot.SetTransactionally(Context, ValueOperand)
3667         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3669           Вызывает DEF(Placeholder, ValueOperand)
3671         Выходит из ближайшего цикла или switch — break;
3674       Ветка EFieldType::Offset
3675       Ветка EFieldType::FPropertyVar
3676       Ветка EFieldType::Constant
3677         Вызывает V_DIE("Field: %s has an unsupported type; cannot unify!", *FieldName.AsString())
3678         Выходит из ближайшего цикла или switch — break;
3681   Иначе
3683     Вызывает V_DIE("Unsupported object operand to UnifyField")
3686 Если (ExecutionLoopKind == EExecutionLoopKind::Main && !CVarUObjectLeniency.GetValueOnAnyThread())
3688   Вызывает DEF(EffectToken, IncomingEffectToken)
3690 Возвращает {FOpResult::Return}
```

<a id="sym-1249516"></a>

## Verse::FInterpreter::InitializeVarImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3694 · function

```
FOpResult Verse::FInterpreter::InitializeVarImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs,EExecutionLoopKind ExecutionLoopKind)
```

AST · строки 3694–3918

```
3701 Если (ExecutionLoopKind == EExecutionLoopKind::Main && !CVarUObjectLeniency.GetValueOnAnyThread())
3703   Вызывает BumpEffectEpoch()
3704   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
3707 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
3708 Вызывает REQUIRE_CONCRETE(ObjectOperand)
3709 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
3710 Объявляет — VValue ValueOperand = GetOperand(Op.Value);
3711 Объявляет — VValue ValueDomainOperand = GetOperand(Op.ValueDomain);
3713 Объявляет — VValue Self = ObjectOperand;
3714 Объявляет — VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>();
3715 Если (Wrapper)
3717   Записывает в ObjectOperand значение Wrapper->WrappedObject()
3718   Записывает в Self значение Wrapper->SelfPlaceholder.Get(Context)
3721 Если (UNLIKELY(Verse::FInstantiationScope::Context.bModuleTopLevel) && Op.bCheckIfVariableAllocationIsAllowed)
3724   Вызывает RAISE_RUNTIME_ERROR_FORMAT(Context, ERuntimeDiagnostic::ErrRuntime_UnimplementedGlobalVariable, TEXT("Can't allocate mutable var field %s while initializing module."), *FieldName.AsString())
3728   Возвращает {FOpResult::Error}
3733 Объявляет — auto& TokenDestValue = ValueForOp(Op.TokenDest);
3734 Объявляет — VValue TokenOperand = GetOperand(Op.Token);
3736 Если (VObject* Object = ObjectOperand.DynamicCast<VObject>())
3738   Объявляет — const VEmergentType* EmergentType = Object->GetEmergentType();
3739   Объявляет — VShape* Shape = EmergentType->Shape.Get();
3740   Объявляет — int32 FieldIndex = Shape->GetFieldIndex(FieldName);
3741   Объявляет — const VShape::VEntry& Field = Shape->GetField(FieldIndex);
3742   Выбор ветви — switch (Field.Type)
3744     Ветка EFieldType::Offset
3746       Вызывает checkSlow(Object->IsA<VValueObject>())
3747       Объявляет — VRef& Var = VRef::New(Context, ValueDomainOperand);
3748       Вызывает Var.SetNonTransactionally(Context, ValueOperand)
3749       Вызывает DEF(Object->GetFieldData(*EmergentType->CppClassInfo)[Field.Index], Var)
3750       Выходит из ближайшего цикла или switch — break;
3753     Ветка EFieldType::FVerseProperty
3755       Вызывает checkSlow(Wrapper && Object->IsA<VNativeStruct>())
3756       Объявляет — VRef& Var = VRef::New(Context, ValueDomainOperand);
3757       Вызывает Var.SetNonTransactionally(Context, ValueOperand)
3759       Объявляет — VRestValue& Slot = *Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Object->GetData(*EmergentType->CppClassInfo));
3760       Если (CVarUObjectLeniency.GetValueOnAnyThread())
3762         Вызывает DEF(Slot, Var)
3764       Иначе
3766         Вызывает Slot.SetTransactionally(Context, Var)
3769       Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3771         Вызывает DEF(Placeholder, Var)
3773       Выходит из ближайшего цикла или switch — break;
3776     Ветка EFieldType::Constant
3778       Объявляет — VAccessor& Accessor = Field.Value.Get().StaticCast<VAccessor>();
3779       Объявляет — VAccessorRef& Ref = VAccessorRef::New(Context, Self, Accessor);
3780       Если (CVarUObjectLeniency.GetValueOnAnyThread())
3782         Объявляет — FOpResult Result = CallSetter(Op, Ref, ValueOperand, NextPC, IncomingEffectToken, CurrentBatchedRefs);
3783         Вызывает OP_RESULT_HELPER(Result)
3785       Иначе
3787         Объявляет — VAccessorSuspension& Setter = VAccessorSuspension::New(Context, Ref, ValueOperand);
3788         Если (TokenOperand == VValue::CreateFieldMarker())
3790           Записывает в TokenOperand значение Setter
3792         Иначе
3794           Вызывает TokenOperand.StaticCast<VAccessorSuspension>().Append(Context, Setter)
3797       Если (Wrapper)
3799         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3801           Вызывает DEF(Placeholder, Ref)
3804       Выходит из ближайшего цикла или switch — break;
3807     Ветка EFieldType::FProperty
3808     Ветка EFieldType::FPropertyVar
3809       Вызывает V_DIE("Field %s has an unsupported type; cannot initialize!", *FieldName.AsString())
3810       Выходит из ближайшего цикла или switch — break;
3813 Иначе
3813   Если (UObject* NativeObject = ObjectOperand.ExtractUObject())
3815     Объявляет — UVerseClass* Class = CastChecked<UVerseClass>(NativeObject->GetClass());
3816     Объявляет — VShape& Shape = Class->Shape.Get(Context).StaticCast<VShape>();
3817     Объявляет — int32 FieldIndex = Shape.GetFieldIndex(FieldName);
3818     Объявляет — const VShape::VEntry& Field = Shape.GetField(FieldIndex);
3819     Выбор ветви — switch (Field.Type)
3821       Ветка EFieldType::FPropertyVar
3823         Объявляет — FOpResult Result = CVarUObjectLeniency.GetValueOnAnyThread() ? VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, NativeObject, Field.UProperty, ValueOperand) : VNativeRef::Set<EWriteMode::Transactional>(Context, nullptr, NativeObject, Field.UProperty, ValueOperand);
3826         Вызывает OP_RESULT_HELPER(Result)
3827         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3829           Вызывает DEF(Placeholder, VNativeRef::New(Context, NativeObject, Field.UProperty))
3831         Выходит из ближайшего цикла или switch — break;
3834       Ветка EFieldType::FVerseProperty
3836         Объявляет — VRef& Var = VRef::New(Context, ValueDomainOperand);
3837         Вызывает Var.SetNonTransactionally(Context, ValueOperand)
3838         Объявляет — VRestValue& Slot = *Field.UProperty->ContainerPtrToValuePtr<VRestValue>(NativeObject);
3839         Если (LIKELY(Slot.CanDefQuickly()) && GUObjectArray.IsDisregardForGC(NativeObject))
3841           Вызывает Var.AddRef(Context)
3843           Если (CVarUObjectLeniency.GetValueOnAnyThread())
3845             Вызывает Slot.Set(Context, Var)
3847           Иначе
3849             Вызывает Slot.SetTransactionally(Context, Var)
3852         Иначе
3854           Если (CVarUObjectLeniency.GetValueOnAnyThread())
3856             Вызывает DEF(Slot, Var)
3858           Иначе
3860             Вызывает V_DIE_UNLESS(Slot.CanDefQuickly())
3861             Вызывает Slot.SetTransactionally(Context, Var)
3864         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3866           Вызывает DEF(Placeholder, Var)
3868         Выходит из ближайшего цикла или switch — break;
3871       Ветка EFieldType::Constant
3873         Объявляет — VAccessor& Accessor = Field.Value.Get().StaticCast<VAccessor>();
3874         Объявляет — VAccessorRef& Ref = VAccessorRef::New(Context, Self, Accessor);
3875         Если (CVarUObjectLeniency.GetValueOnAnyThread())
3877           Объявляет — FOpResult Result = CallSetter(Op, Ref, ValueOperand, NextPC, IncomingEffectToken, CurrentBatchedRefs);
3878           Вызывает OP_RESULT_HELPER(Result)
3880         Иначе
3882           Объявляет — VAccessorSuspension& Setter = VAccessorSuspension::New(Context, Ref, ValueOperand);
3883           Если (TokenOperand == VValue::CreateFieldMarker())
3885             Записывает в TokenOperand значение Setter
3887           Иначе
3889             Вызывает TokenOperand.StaticCast<VAccessorSuspension>().Append(Context, Setter)
3892         Если (VValue Placeholder = Wrapper->UnifyField(Context, FieldIndex))
3894           Вызывает DEF(Placeholder, Ref)
3896         Выходит из ближайшего цикла или switch — break;
3899       Ветка EFieldType::Offset
3900       Ветка EFieldType::FProperty
3901         Вызывает V_DIE("Field %s has an unsupported type; cannot initialize!", *FieldName.AsString())
3902         Выходит из ближайшего цикла или switch — break;
3905   Иначе
3907     Вызывает V_DIE("Unsupported object operand to InitializeVar")
3916 Вызывает DEF(TokenDestValue, TokenOperand)
3917 Возвращает {FOpResult::Return}
```

<a id="sym-1249517"></a>

## Verse::FInterpreter::SetFieldImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 3921 · function

```
FOpResult Verse::FInterpreter::SetFieldImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs,VValue CurrentLiveTask)
```

AST · строки 3921–3998

```
3928 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
3929 Вызывает REQUIRE_CONCRETE(ObjectOperand)
3930 Объявляет — VValue Value = GetOperand(Op.Value);
3931 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
3936 Если (VObject* Object = ObjectOperand.DynamicCast<VObject>())
3938   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
3940   Объявляет — const VEmergentType* EmergentType = Object->GetEmergentType();
3941   Объявляет — VShape* Shape = EmergentType->Shape.Get();
3942   Объявляет — const VShape::VEntry* Field = Shape->GetField(FieldName);
3943   Если (Field->Type == EFieldType::Offset)
3945     Объявляет — VRestValue& FieldValue = Object->GetFieldData(*EmergentType->CppClassInfo)[Field->Index];
3946     Если (VRef* Ref = FieldValue.GetRaw().ExtractTransparentRef())
3948       Возвращает RefSetImpl(*Ref, Value, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
3950     Вызывает FieldValue.SetTransactionally(Context, Value)
3951     Возвращает FOpResult{FOpResult::Return}
3953   Объявляет — VNativeStruct& NativeStruct = ObjectOperand.StaticCast<VNativeStruct>();
3954   Если (Field->Type == EFieldType::FProperty)
3956     Объявляет — FOpResult Result = VNativeRef::Set<EWriteMode::Transactional>(Context, &NativeStruct, NativeStruct.GetData(*EmergentType->CppClassInfo), Field->UProperty, Value);
3957     Вызывает OP_RESULT_HELPER(Result)
3959   Иначе
3959     Если (Field->Type == EFieldType::FVerseProperty)
3961       Объявляет — VRestValue* FieldValue = Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Object->GetData(*EmergentType->CppClassInfo));
3962       Если (VRef* Ref = FieldValue->GetRaw().ExtractTransparentRef())
3964         Возвращает RefSetImpl(*Ref, Value, IncomingEffectToken, CurrentBatchedRefs, CurrentLiveTask)
3966       Вызывает FieldValue->SetTransactionally(Context, Value)
3968     Иначе
3970       Вызывает V_DIE("Field %s has an unsupported type; cannot set!", *FieldName.AsString())
3972   Возвращает FOpResult{FOpResult::Return}
3974 Если (ObjectOperand.IsUObject())
3976   Вызывает REQUIRE_CONCRETE(IncomingEffectToken)
3979   Вызывает VERSE_UNREACHABLE()
3981 Если (VAccessorRef* AccessorRef = ObjectOperand.DynamicCast<VAccessorRef>())
3987   Объявляет — VUniqueString& Field = VUniqueString::New(Context, Verse::Names::RemoveQualifier(FieldName.AsStringView()));
3988   Объявляет — VAccessorRef& NewAccessorRef = VAccessorRef::New(Context, *AccessorRef, Field);
3989   Возвращает CallSetter(Op, NewAccessorRef, Value, NextPC, IncomingEffectToken, CurrentBatchedRefs)
3991 Если (VNativeRef* NativeRef = ObjectOperand.DynamicCast<VNativeRef>())
3993   Объявляет — FOpResult Result = NativeRef->LoadField(Context, FieldName);
3994   Вызывает OP_RESULT_HELPER(Result)
3995   Возвращает Result.Value.StaticCast<VNativeRef>().Set(Context, Value)
3997 Вызывает V_DIE("Unsupported operand to a `SetField` operation!")
```

<a id="sym-1249518"></a>

## Verse::FInterpreter::CreateFieldImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4001 · function

```
FOpResult Verse::FInterpreter::CreateFieldImpl(OpType & Op,FOp * & NextPC,const VValue & IncomingEffectToken,EExecutionLoopKind ExecutionLoopKind)
```

AST с фрагментами · строки 4001–4156

```
4007 Если (ExecutionLoopKind == EExecutionLoopKind::Main && !CVarUObjectLeniency.GetValueOnAnyThread())
4009   Вызывает BumpEffectEpoch()
4010   Если (UNLIKELY(IncomingEffectToken.IsPlaceholder()))
4012     Возвращает SuspendOnLeniencyIndicator(Op, IncomingEffectToken)
4016 Объявляет — VValue TokenOperand = GetOperand(Op.Token);
4017 Если (UNLIKELY(TokenOperand.IsPlaceholder()))
4019   Возвращает SuspendOnLeniencyIndicator(Op, TokenOperand)
4021 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
4022 Если (UNLIKELY(ObjectOperand.IsPlaceholder()))
4024   Возвращает SuspendOnLeniencyIndicator(Op, ObjectOperand)
4026 Объявляет — VValue LeniencyIndicator = GetOperand(Op.LeniencyIndicator);
4028 Объявляет — auto DoImpl = [&] { V_DIE_UNLESS_MSG(ObjectOperand.IsCell(), "Unsupported object operand to a `CreateField` operation!") VCell& Cell = ObjectOperand.AsCell(); uint32 InEmergentType = Cell.EmergentTypeOffset; // The result of CreateField indicates whether the field has already been created, either // by a previous initializer or as a constant entry in the object's shape.
			//
			// For VValueObjects, this state is currently tracked in the fields themselves, using the
			// uninitialized `VValue()`. Native types don't have sentinel values like this, so they are // wrapped in VNativeConstructorWrapper which uses a separate map. // // Constructors and class bodies use JumpIfInitialized on this result to skip overridden // initializers, so the uninitialized `VValue()` indicates that the field is new. if constexpr (std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>) { if (VValueObject* Object = Cell.DynamicCast<VValueObject>(); Object && InEmergentType == Op.SourceEmergentTypeOffset) { constexpr FCreateFieldCacheCase::EKind Kind = std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> ? FCreateFieldCacheCase::EKind::ValueObjectConstant : FCreateFieldCacheCase::EKind::ValueObjectField; if (!Object->CreateFieldCached(Context, {Kind, Op.FieldIndex, Op.NextEmergentTypeOffset})) { NextPC = Op.OnFailure.GetLabeledPC(); if (!LeniencyIndicator.IsPlaceholder()) { LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed = true; } } return FOpResult{FOpResult::Return}; } } if constexpr (std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICUObject>) { if (VNativeConstructorWrapper* WrappedObject = Cell.DynamicCast<VNativeConstructorWrapper>(); WrappedObject && InEmergentType == Op.SourceEmergentTypeOffset) { constexpr FCreateFieldCacheCase::EKind Kind = std::is_same_v<OpType, FOpCreateFieldICNativeStruct> ? FCreateFieldCacheCase::EKind::NativeStruct : FCreateFieldCacheCase::EKind::UObject; if (!WrappedObject->CreateFieldCached(Context, {Kind, Op.FieldIndex, Op.NextEmergentTypeOffset})) { NextPC = Op.OnFailure.GetLabeledPC(); if (!LeniencyIndicator.IsPlaceholder()) { LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed = true; } } return FOpResult{FOpResult::Return}; } } VUniqueString& FieldName = *Op.Name.Get(); FCreateFieldCacheCase CacheCase; if (VNativeConstructorWrapper* WrappedObject = Cell.DynamicCast<VNativeConstructorWrapper>()) { if (!WrappedObject->CreateField(Context, FieldName, &CacheCase)) { NextPC = Op.OnFailure.GetLabeledPC(); if (!LeniencyIndicator.IsPlaceholder()) { LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed = true; } } } else if (VValueObject* Object = Cell.DynamicCast<VValueObject>()) { if (!Object->CreateField(Context, FieldName, &CacheCase)) { NextPC = Op.OnFailure.GetLabeledPC(); if (!LeniencyIndicator.IsPlaceholder()) { LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed = true; } } } else { V_DIE("Unsupported object operand to a `CreateField` operation!"); } // clang-format off if constexpr ( std::is_same_v<OpType, FOpCreateField> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICUObject>) // clang-format on { EOpcode NewOpcode; switch (CacheCase.Kind) { case FCreateFieldCacheCase::EKind::ValueObjectConstant: NewOpcode = EOpcode::CreateFieldICValueObjectConstant; break; case FCreateFieldCacheCase::EKind::ValueObjectField: NewOpcode = EOpcode::CreateFieldICValueObjectField; break; case FCreateFieldCacheCase::EKind::NativeStruct: NewOpcode = EOpcode::CreateFieldICNativeStruct; break; case FCreateFieldCacheCase::EKind::UObject: NewOpcode = EOpcode::CreateFieldICUObject; break; case FCreateFieldCacheCase::EKind::Invalid: return FOpResult{FOpResult::Return}; } Op.SourceEmergentTypeOffset = InEmergentType; Op.FieldIndex = CacheCase.FieldIndex; Op.NextEmergentTypeOffset = CacheCase.NextEmergentTypeOffset; StoreStoreFence(); Op.Opcode = NewOpcode; } return FOpResult{FOpResult::Return}; };
4148 Объявляет — FOpResult Result = DoImpl();
4150 Если (Result.IsReturn() && ExecutionLoopKind == EExecutionLoopKind::Main && !CVarUObjectLeniency.GetValueOnAnyThread())
4152   Вызывает DEF(EffectToken, IncomingEffectToken)
4155 Возвращает Result
```

<a id="sym-1249519"></a>

## Verse::FInterpreter::CreateFieldImpl::__anon84751cdb2102

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4028 · function

```
Verse::FInterpreter::CreateFieldImpl::__anon84751cdb2102
```

Лямбда AST с фрагментами · строки 4028–4146

```
4028 Захват лямбды — [&]
4029 Операция — V_DIE_UNLESS_MSG(ObjectOperand.IsCell(), "Unsupported object operand to a `CreateField` operation!") VCell& Cell = ObjectOperand.AsCell()
4031 Объявляет — uint32 InEmergentType = Cell.EmergentTypeOffset;
4042 Если (std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>)
4044   Если (VValueObject* Object = Cell.DynamicCast<VValueObject>(); Object && InEmergentType == Op.SourceEmergentTypeOffset)
4047     Объявляет — constexpr FCreateFieldCacheCase::EKind Kind = std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> ? FCreateFieldCacheCase::EKind::ValueObjectConstant : FCreateFieldCacheCase::EKind::ValueObjectField;
4050     Если (!Object->CreateFieldCached(Context, {Kind, Op.FieldIndex, Op.NextEmergentTypeOffset}))
4052       Записывает в NextPC значение Op.OnFailure.GetLabeledPC()
4053       Если (!LeniencyIndicator.IsPlaceholder())
4055         Записывает в LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed значение true
4058     Возвращает FOpResult{FOpResult::Return}
4062 Если (std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICUObject>)
4064   Если (VNativeConstructorWrapper* WrappedObject = Cell.DynamicCast<VNativeConstructorWrapper>(); WrappedObject && InEmergentType == Op.SourceEmergentTypeOffset)
4067     Объявляет — constexpr FCreateFieldCacheCase::EKind Kind = std::is_same_v<OpType, FOpCreateFieldICNativeStruct> ? FCreateFieldCacheCase::EKind::NativeStruct : FCreateFieldCacheCase::EKind::UObject;
4070     Если (!WrappedObject->CreateFieldCached(Context, {Kind, Op.FieldIndex, Op.NextEmergentTypeOffset}))
4072       Записывает в NextPC значение Op.OnFailure.GetLabeledPC()
4073       Если (!LeniencyIndicator.IsPlaceholder())
4075         Записывает в LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed значение true
4078     Возвращает FOpResult{FOpResult::Return}
4082 Объявляет — VUniqueString& FieldName = *Op.Name.Get();
4083 Объявляет — FCreateFieldCacheCase CacheCase;
4084 Если (VNativeConstructorWrapper* WrappedObject = Cell.DynamicCast<VNativeConstructorWrapper>())
4086   Если (!WrappedObject->CreateField(Context, FieldName, &CacheCase))
4088     Записывает в NextPC значение Op.OnFailure.GetLabeledPC()
4089     Если (!LeniencyIndicator.IsPlaceholder())
4091       Записывает в LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed значение true
4095 Иначе
4095   Если (VValueObject* Object = Cell.DynamicCast<VValueObject>())
4097     Если (!Object->CreateField(Context, FieldName, &CacheCase))
4099       Записывает в NextPC значение Op.OnFailure.GetLabeledPC()
4100       Если (!LeniencyIndicator.IsPlaceholder())
4102         Записывает в LeniencyIndicator.StaticCast<VFastFailureContext>().bFailed значение true
4106   Иначе
4108     Вызывает V_DIE("Unsupported object operand to a `CreateField` operation!")
4112 Если ( std::is_same_v<OpType, FOpCreateField> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICUObject>)
4120   Объявляет — EOpcode NewOpcode;
4121   Выбор ветви — switch (CacheCase.Kind)
4123     Ветка FCreateFieldCacheCase::EKind::ValueObjectConstant
4124       Записывает в NewOpcode значение EOpcode::CreateFieldICValueObjectConstant
4125       Выходит из ближайшего цикла или switch — break;
4126     Ветка FCreateFieldCacheCase::EKind::ValueObjectField
4127       Записывает в NewOpcode значение EOpcode::CreateFieldICValueObjectField
4128       Выходит из ближайшего цикла или switch — break;
4129     Ветка FCreateFieldCacheCase::EKind::NativeStruct
4130       Записывает в NewOpcode значение EOpcode::CreateFieldICNativeStruct
4131       Выходит из ближайшего цикла или switch — break;
4132     Ветка FCreateFieldCacheCase::EKind::UObject
4133       Записывает в NewOpcode значение EOpcode::CreateFieldICUObject
4134       Выходит из ближайшего цикла или switch — break;
4135     Ветка FCreateFieldCacheCase::EKind::Invalid
4136       Возвращает FOpResult{FOpResult::Return}
4138   Записывает в Op.SourceEmergentTypeOffset значение InEmergentType
4139   Записывает в Op.FieldIndex значение CacheCase.FieldIndex
4140   Записывает в Op.NextEmergentTypeOffset значение CacheCase.NextEmergentTypeOffset
4141   Вызывает StoreStoreFence()
4142   Записывает в Op.Opcode значение NewOpcode
4145 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249520"></a>

## Verse::FInterpreter::CreateFieldSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4159 · function

```
FOpResult Verse::FInterpreter::CreateFieldSuspensionImpl(OpType & Op,FOp * & NextPC,const VValue & IncomingEffectToken)
```

AST · строки 4159–4164

```
4161 Возвращает FastFailSuspensionHelper(Op, [&](auto& Op, auto NextPC) { return CreateFieldImpl(Op, NextPC, IncomingEffectToken, EExecutionLoopKind::Suspension); })
```

<a id="sym-1249521"></a>

## Verse::FInterpreter::CreateFieldSuspensionImpl::__anon84751cdb2202

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4161 · function

```
Verse::FInterpreter::CreateFieldSuspensionImpl::__anon84751cdb2202(auto& Op, auto NextPC)
```

Лямбда AST · строки 4161–4163

```
4161 Захват лямбды — [&]
4162 Возвращает CreateFieldImpl(Op, NextPC, IncomingEffectToken, EExecutionLoopKind::Suspension)
```

<a id="sym-1249522"></a>

## Verse::FInterpreter::UnifyNativeObjectImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4167 · function

```
FOpResult Verse::FInterpreter::UnifyNativeObjectImpl(OpType & Op,FOp * & NextPC,VValue & IncomingEffectToken,VBatchedRefs * CurrentBatchedRefs)
```

AST с фрагментами · строки 4167–4246

```
4169 Объявляет — VValue TokenOperand = GetOperand(Op.Token);
4170 Вызывает REQUIRE_CONCRETE(TokenOperand)
4172 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
4173 Вызывает REQUIRE_CONCRETE(ObjectOperand)
4175 Если (VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>())
4177   Цикл — for (int32 FieldIndex = 0; FieldIndex < Wrapper->NumFields; ++FieldIndex)
4179     Вызывает REQUIRE_CONCRETE(Wrapper->Fields[FieldIndex].Get(Context))
4181   Вызывает DEF(Wrapper->SelfPlaceholder, Wrapper->WrappedObject())
4184 Если (!CVarUObjectLeniency.GetValueOnAnyThread())
4187   Объявляет — FOp* NullNextPC = nullptr;
4190   Если (VAccessorSuspension* Setters = TokenOperand.DynamicCast<VAccessorSuspension>())
4192     Объявляет — VAccessorSuspension* Setter = Setters;
4193     Тело цикла — do
4195       Объявляет — FOpResult Result = CallSetter(Op, *Setter->Ref, Setter->Value.Get(), NullNextPC, IncomingEffectToken, CurrentBatchedRefs);
4196       Вызывает OP_RESULT_HELPER(Result)
4198       Записывает в Setter значение Setter->Next.Get()
4193     Условие продолжения — (Setter != Setters)
4204   Объявляет — VClass* Class = nullptr;
4205   Если (VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>())
4207     Записывает в ObjectOperand значение Wrapper->WrappedObject()
4209   Если (VObject* Object = ObjectOperand.DynamicCast<VObject>())
4211     Записывает в Class значение &Object->GetEmergentType()->Type->StaticCast<VClass>()
4213   Иначе
4213     Если (UObject* NativeObject = ObjectOperand.ExtractUObject())
4215       Объявляет — UClass* NativeClass = NativeObject->GetClass();
4216       Если (UVerseClass* VerseClass = Cast<UVerseClass>(NativeClass))
4218         Записывает в Class значение VerseClass->Class.Get()
4220       Иначе
4222         Записывает в Class значение &GlobalProgram->LookupImport(Context, NativeClass)->StaticCast<VClass>()
4225   Если (Class->Kind == VClass::EKind::Class)
4227     Объявляет — VRestValue* Dest = nullptr;
4228     Объявляет — TArrayView<FValueOperand> Arguments;
4229     Объявляет — TArrayView<TWriteBarrier<VUniqueString>> NamedArguments;
4230     Объявляет — TArrayView<FValueOperand> NamedArgumentValues;
4231     Объявляет — FOpResult Result = CallFunction( Op, Class->GetBlocks(), ObjectOperand, Arguments, NamedArguments, NamedArgumentValues, Dest, NullNextPC, IncomingEffectToken, CurrentBatchedRefs);
4242     Вызывает OP_RESULT_HELPER(Result)
4245 Возвращает {FOpResult::Return}
```

<a id="sym-1249523"></a>

## Verse::FInterpreter::UnwrapNativeConstructorWrapperImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4249 · function

```
FOpResult Verse::FInterpreter::UnwrapNativeConstructorWrapperImpl(OpType & Op)
```

AST · строки 4249–4275

```
4252 Объявляет — const VValue ObjectOperand = GetOperand(Op.Object);
4253 Вызывает REQUIRE_CONCRETE(ObjectOperand)
4255 Если (VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>())
4257   Вызывает DEF(Op.Dest, Wrapper->SelfPlaceholder.Get(Context))
4259 Иначе
4259   Если (VObject* VerseObject = ObjectOperand.DynamicCast<VObject>())
4261     Вызывает DEF(Op.Dest, *VerseObject)
4263   Иначе
4263     Если (UObject* UEObject = ObjectOperand.ExtractUObject())
4265       Вызывает DEF(Op.Dest, UEObject)
4267     Иначе
4269       Объявляет — auto Got = ObjectOperand.ToString(Context, EValueStringFormat::VerseSyntax);
4270       Вызывает V_DIE("The `UnwrapNativeConstructorWrapper` opcode only wrapped/unwrapped objects; unrecognized operand type (%hs) indicates a problem in the codegen!", ToCStr(Got))
4274 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249524"></a>

## Verse::FInterpreter::BeginProfileBlockImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4278 · function

```
FOpResult Verse::FInterpreter::BeginProfileBlockImpl(OpType & Op)
```

AST · строки 4278–4285

```
4280 Вызывает DEF(Op.Dest, VInt(Context, BitCast<int64>(FPlatformTime::Cycles64())))
4282 Вызывает FVerseProfilingDelegates::RaiseBeginProfilingEvent()
4284 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249525"></a>

## Verse::FInterpreter::EndProfileBlockImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4288 · function

```
FOpResult Verse::FInterpreter::EndProfileBlockImpl(OpType & Op)
```

AST · строки 4288–4314

```
4290 Объявляет — const uint64_t WallTimeEnd = FPlatformTime::Cycles64();
4292 Объявляет — const uint64_t WallTimeStart = BitCast<uint64_t>(GetOperand(Op.WallTimeStart).AsInt().AsInt64());
4293 Объявляет — const double WallTimeTotal = FPlatformTime::ToMilliseconds64(WallTimeEnd - WallTimeStart);
4296 Объявляет — const VUniqueString* SnippetPath = Op.SnippetPath.Get();
4297 Объявляет — TOptional<FUtf8String> SnippetPathStr = SnippetPath->AsOptionalUtf8String();
4299 Объявляет — const FProfileLocus Locus = { .BeginRow = GetOperand(Op.BeginRow).AsUint32(), .BeginColumn = GetOperand(Op.BeginColumn).AsUint32(), .EndRow = GetOperand(Op.EndRow).AsUint32(), .EndColumn = GetOperand(Op.EndColumn).AsUint32(), .SnippetPath = SnippetPathStr ? SnippetPathStr.GetValue() : "", };
4307 Объявляет — const VValue UserTag = GetOperand(Op.UserTag);
4308 Объявляет — const VCell& UserTagCell = UserTag.AsCell();
4309 Объявляет — const FUtf8StringView UserTagStr = UserTag.AsCell().StaticCast<VArray>().AsStringView();
4311 Вызывает FVerseProfilingDelegates::RaiseEndProfilingEvent(UserTagStr.Len() ? reinterpret_cast<const char*>(UserTagStr.GetData()) : "", WallTimeTotal, Locus)
4313 Возвращает FOpResult{FOpResult::Return}
```

<a id="sym-1249526"></a>

## Verse::FInterpreter::BeginAwaitImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4317 · function

```
FOpResult Verse::FInterpreter::BeginAwaitImpl(OpType & Op,FOp * & NextPC,VValue IncomingEffectToken)
```

AST · строки 4317–4324

```
4319 Вызывает V_DIE_IF(Task->bAwaitInitializing)
4320 Вызывает V_DIE_IF(Task->AwaitPC)
4321 Записывает в Task->bAwaitInitializing значение true
4322 Записывает в Task->AwaitPC значение NextPC
4323 Возвращает {FOpResult::Return}
```

<a id="sym-1249527"></a>

## Verse::FInterpreter::AwaitSuccessImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4327 · function

```
FOpResult Verse::FInterpreter::AwaitSuccessImpl(OpType & Op,FOp * & NextPC,VValue IncomingEffectToken)
```

AST · строки 4327–4338

```
4329 Если (Task->bAwaitInitializing)
4331   Вызывает FAIL()
4333 Иначе
4335   Записывает в Task->AwaitPC значение nullptr
4337 Возвращает {FOpResult::Return}
```

<a id="sym-1249528"></a>

## Verse::FInterpreter::EndAwaitImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4341 · function

```
FOpResult Verse::FInterpreter::EndAwaitImpl(OpType & Op,FOp * & NextPC,VValue IncomingEffectToken)
```

AST · строки 4341–4347

```
4343 Вызывает V_DIE_UNLESS(Task->AwaitPC)
4344 Записывает в Task->bAwaitInitializing значение false
4345 Записывает в Task->AwaitPC значение nullptr
4346 Возвращает {FOpResult::Return}
```

<a id="sym-1249529"></a>

## Verse::FInterpreter::EqFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4349 · function

```
bool Verse::FInterpreter::EqFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4349–4353

```
4351 Объявляет — ECompares Cmp = VValue::Equal(Context, Lhs, Rhs, [](VValue Left, VValue Right) {});
4352 Возвращает Cmp == ECompares::Eq
```

<a id="sym-1249530"></a>

## Verse::FInterpreter::EqFastFailImplHelper::__anon84751cdb2302

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4351 · function

```
Verse::FInterpreter::EqFastFailImplHelper::__anon84751cdb2302(VValue Left, VValue Right)
```

Лямбда AST · строки 4351–4351

```
4351 Захват лямбды — []
4351 Пустое тело функции.
```

<a id="sym-1249531"></a>

## Verse::FInterpreter::NeqFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4355 · function

```
bool Verse::FInterpreter::NeqFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4355–4359

```
4357 Объявляет — ECompares Cmp = VValue::Equal(Context, Lhs, Rhs, [](VValue Left, VValue Right) {});
4358 Возвращает Cmp == ECompares::Neq
```

<a id="sym-1249532"></a>

## Verse::FInterpreter::NeqFastFailImplHelper::__anon84751cdb2402

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4357 · function

```
Verse::FInterpreter::NeqFastFailImplHelper::__anon84751cdb2402(VValue Left, VValue Right)
```

Лямбда AST · строки 4357–4357

```
4357 Захват лямбды — []
4357 Пустое тело функции.
```

<a id="sym-1249533"></a>

## Verse::FInterpreter::LtFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4361 · function

```
bool Verse::FInterpreter::LtFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4361–4392

```
4363 Если (Lhs.IsInt() && Rhs.IsInt())
4365   Если (!VInt::Lt(Context, Lhs.AsInt(), Rhs.AsInt()))
4367     Возвращает false
4370 Иначе
4370   Если (Lhs.IsFloat() && Rhs.IsFloat())
4372     Если (!(Lhs.AsFloat() < Rhs.AsFloat()))
4374       Возвращает false
4377   Иначе
4377     Если (Lhs.IsCellOfType<VRational>() && Rhs.IsCellOfType<VRational>())
4379       Объявляет — VRational& LeftRational = Lhs.StaticCast<VRational>();
4380       Объявляет — VRational& RightRational = Rhs.StaticCast<VRational>();
4381       Если (!VRational::Lt(Context, LeftRational, RightRational))
4383         Возвращает false
4386     Иначе
4388       Вызывает V_DIE("Unsupported operands were passed to a `Lt` operation!")
4391 Возвращает true
```

<a id="sym-1249534"></a>

## Verse::FInterpreter::LteFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4394 · function

```
bool Verse::FInterpreter::LteFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4394–4425

```
4396 Если (Lhs.IsInt() && Rhs.IsInt())
4398   Если (!VInt::Lte(Context, Lhs.AsInt(), Rhs.AsInt()))
4400     Возвращает false
4403 Иначе
4403   Если (Lhs.IsFloat() && Rhs.IsFloat())
4405     Если (!(Lhs.AsFloat() <= Rhs.AsFloat()))
4407       Возвращает false
4410   Иначе
4410     Если (Lhs.IsCellOfType<VRational>() && Rhs.IsCellOfType<VRational>())
4412       Объявляет — VRational& LeftRational = Lhs.StaticCast<VRational>();
4413       Объявляет — VRational& RightRational = Rhs.StaticCast<VRational>();
4414       Если (!VRational::Lte(Context, LeftRational, RightRational))
4416         Возвращает false
4419     Иначе
4421       Вызывает V_DIE("Unsupported operands were passed to a `Lte` operation!")
4424 Возвращает true
```

<a id="sym-1249535"></a>

## Verse::FInterpreter::GtFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4427 · function

```
bool Verse::FInterpreter::GtFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4427–4458

```
4429 Если (Lhs.IsInt() && Rhs.IsInt())
4431   Если (!VInt::Gt(Context, Lhs.AsInt(), Rhs.AsInt()))
4433     Возвращает false
4436 Иначе
4436   Если (Lhs.IsFloat() && Rhs.IsFloat())
4438     Если (!(Lhs.AsFloat() > Rhs.AsFloat()))
4440       Возвращает false
4443   Иначе
4443     Если (Lhs.IsCellOfType<VRational>() && Rhs.IsCellOfType<VRational>())
4445       Объявляет — VRational& LeftRational = Lhs.StaticCast<VRational>();
4446       Объявляет — VRational& RightRational = Rhs.StaticCast<VRational>();
4447       Если (!VRational::Gt(Context, LeftRational, RightRational))
4449         Возвращает false
4452     Иначе
4454       Вызывает V_DIE("Unsupported operands were passed to a `Gt` operation!")
4457 Возвращает true
```

<a id="sym-1249536"></a>

## Verse::FInterpreter::GteFastFailImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4460 · function

```
bool Verse::FInterpreter::GteFastFailImplHelper(VValue Lhs,VValue Rhs)
```

AST · строки 4460–4491

```
4462 Если (Lhs.IsInt() && Rhs.IsInt())
4464   Если (!VInt::Gte(Context, Lhs.AsInt(), Rhs.AsInt()))
4466     Возвращает false
4469 Иначе
4469   Если (Lhs.IsFloat() && Rhs.IsFloat())
4471     Если (!(Lhs.AsFloat() >= Rhs.AsFloat()))
4473       Возвращает false
4476   Иначе
4476     Если (Lhs.IsCellOfType<VRational>() && Rhs.IsCellOfType<VRational>())
4478       Объявляет — VRational& LeftRational = Lhs.StaticCast<VRational>();
4479       Объявляет — VRational& RightRational = Rhs.StaticCast<VRational>();
4480       Если (!VRational::Gte(Context, LeftRational, RightRational))
4482         Возвращает false
4485     Иначе
4487       Вызывает V_DIE("Unsupported operands were passed to a `Gte` operation!")
4490 Возвращает true
```

<a id="sym-1249537"></a>

## Verse::FInterpreter::NeqImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4493 · function

```
FOpResult Verse::FInterpreter::NeqImplHelper(VValue LeftSource,VValue RightSource)
```

AST · строки 4493–4514

```
4495 Объявляет — VValue ToSuspendOn;
4499 Объявляет — ECompares Cmp = VValue::Equal(Context, LeftSource, RightSource, [&](VValue Left, VValue Right) { AutoRTFM::UnreachableIfClosed("#jira SOL-8465"); checkSlow(Left.IsPlaceholder() || Right.IsPlaceholder()); if (!ToSuspendOn) { ToSuspendOn = Left.IsPlaceholder() ? Left : Right; } });
4508 Если (Cmp == ECompares::Neq)
4510   Возвращает {FOpResult::Return}
4512 Вызывает REQUIRE_CONCRETE(ToSuspendOn)
4513 Вызывает FAIL()
```

<a id="sym-1249538"></a>

## Verse::FInterpreter::NeqImplHelper::__anon84751cdb2502

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4499 · function

```
Verse::FInterpreter::NeqImplHelper::__anon84751cdb2502(VValue Left, VValue Right)
```

Лямбда AST · строки 4499–4506

```
4499 Захват лямбды — [&]
4500 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8465")
4501 Вызывает checkSlow(Left.IsPlaceholder() || Right.IsPlaceholder())
4502 Если (!ToSuspendOn)
4504   Записывает в ToSuspendOn значение Left.IsPlaceholder() ? Left : Right
```

<a id="sym-1249539"></a>

## Verse::FInterpreter::LtImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4516 · function

```
FOpResult Verse::FInterpreter::LtImplHelper(VValue LeftSource,VValue RightSource)
```

AST · строки 4516–4525

```
4518 Вызывает REQUIRE_CONCRETE(LeftSource)
4519 Вызывает REQUIRE_CONCRETE(RightSource)
4520 Если (!LtFastFailImplHelper(LeftSource, RightSource))
4522   Вызывает FAIL()
4524 Возвращает {FOpResult::Return}
```

<a id="sym-1249540"></a>

## Verse::FInterpreter::LteImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4527 · function

```
FOpResult Verse::FInterpreter::LteImplHelper(VValue LeftSource,VValue RightSource)
```

AST · строки 4527–4536

```
4529 Вызывает REQUIRE_CONCRETE(LeftSource)
4530 Вызывает REQUIRE_CONCRETE(RightSource)
4531 Если (!LteFastFailImplHelper(LeftSource, RightSource))
4533   Вызывает FAIL()
4535 Возвращает {FOpResult::Return}
```

<a id="sym-1249541"></a>

## Verse::FInterpreter::GtImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4538 · function

```
FOpResult Verse::FInterpreter::GtImplHelper(VValue LeftSource,VValue RightSource)
```

AST · строки 4538–4547

```
4540 Вызывает REQUIRE_CONCRETE(LeftSource)
4541 Вызывает REQUIRE_CONCRETE(RightSource)
4542 Если (!GtFastFailImplHelper(LeftSource, RightSource))
4544   Вызывает FAIL()
4546 Возвращает {FOpResult::Return}
```

<a id="sym-1249542"></a>

## Verse::FInterpreter::GteImplHelper

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4549 · function

```
FOpResult Verse::FInterpreter::GteImplHelper(VValue LeftSource,VValue RightSource)
```

AST · строки 4549–4558

```
4551 Вызывает REQUIRE_CONCRETE(LeftSource)
4552 Вызывает REQUIRE_CONCRETE(RightSource)
4553 Если (!GteFastFailImplHelper(LeftSource, RightSource))
4555   Вызывает FAIL()
4557 Возвращает {FOpResult::Return}
```

<a id="sym-1249543"></a>

## Verse::FInterpreter::HandleHandshakeSlowpath

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4560 · function

```
FORCENOINLINE void Verse::FInterpreter::HandleHandshakeSlowpath()
```

AST · строки 4560–4582

```
4562 Если (Context.IsRuntimeErrorRequested())
4564   Вызывает Context.ClearRuntimeErrorRequest()
4565   Записывает в State.PC значение &ThrowRuntimeErrorSentry
4566   Завершает вызов без значения
4569 Если (FDebugger* Debugger = GetDebugger(); Debugger && State.PC != &StopInterpreterSentry)
4571   Вызывает Debugger->Notify(Context, *State.PC, *State.Frame, *Task)
4574 Если (FSamplingProfiler* Sampler = GetRunningSamplingProfiler())
4576   Объявляет — bool bExpected = true;
4577   Если (Sampler->SampleRequested.compare_exchange_weak(bExpected, false, std::memory_order_relaxed))
4579     Вызывает Sampler->Sample(Context, State.PC, State.Frame, Task)
```

<a id="sym-1249544"></a>

## Verse::FInterpreter::ArrayIndexFastFailImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4585 · function

```
FOpResult Verse::FInterpreter::ArrayIndexFastFailImpl(OpType & Op,FOp * & NextPC)
```

AST · строки 4585–4617

```
4587 Возвращает FastFailHelper(Op, NextPC, Op.Array, Op.Index, [&](VValue Callee, VValue Argument) { if (VArray* Array = Callee.DynamicCast<VArray>()) { // Bounds check since this index access in Verse is fallible. if (!Argument.IsUint32() || !Array->IsInBounds(Argument.AsUint32())) { FAIL(); } return FOpResult{FOpResult::Return, Array->GetValue(Argument.AsUint32())}; } if (VMutableArray* MutableArray = Callee.DynamicCast<VMutableArray>()) { // Bounds check since this index access in Verse is fallible. if (!Argument.IsUint32()) { FAIL(); } uint32 Index = Argument.AsUint32(); if (!MutableArray->IsInBounds(Index)) { FAIL(); } VValue Element = UnwrapTransparentRef(Context, MutableArray->GetValue(Index), Task, [&](VValue Element) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); MutableArray->SetValue(Context, Index, Element); }); return FOpResult{FOpResult::Return, Element}; } V_DIE("Got non-array for `FOpArrayIndexFastFail`"); })
```

<a id="sym-1249545"></a>

## Verse::FInterpreter::ArrayIndexFastFailImpl::__anon84751cdb2602

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4587 · function

```
Verse::FInterpreter::ArrayIndexFastFailImpl::__anon84751cdb2602(VValue Callee, VValue Argument)
```

Лямбда AST · строки 4587–4616

```
4587 Захват лямбды — [&]
4588 Если (VArray* Array = Callee.DynamicCast<VArray>())
4591   Если (!Argument.IsUint32() || !Array->IsInBounds(Argument.AsUint32()))
4593     Вызывает FAIL()
4595   Возвращает FOpResult{FOpResult::Return, Array->GetValue(Argument.AsUint32())}
4597 Если (VMutableArray* MutableArray = Callee.DynamicCast<VMutableArray>())
4600   Если (!Argument.IsUint32())
4602     Вызывает FAIL()
4604   Объявляет — uint32 Index = Argument.AsUint32();
4605   Если (!MutableArray->IsInBounds(Index))
4607     Вызывает FAIL()
4609   Объявляет — VValue Element = UnwrapTransparentRef(Context, MutableArray->GetValue(Index), Task, [&](VValue Element) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); MutableArray->SetValue(Context, Index, Element); });
4613   Возвращает FOpResult{FOpResult::Return, Element}
4615 Вызывает V_DIE("Got non-array for `FOpArrayIndexFastFail`")
```

<a id="sym-1249546"></a>

## Verse::FInterpreter::ArrayIndexFastFailImpl::__anon84751cdb2602::__anon84751cdb2702

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4609 · function

```
Verse::FInterpreter::ArrayIndexFastFailImpl::__anon84751cdb2602::__anon84751cdb2702(VValue Element)
```

Лямбда AST · строки 4609–4612

```
4609 Захват лямбды — [&]
4610 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
4611 Вызывает MutableArray->SetValue(Context, Index, Element)
```

<a id="sym-1249547"></a>

## Verse::FInterpreter::ArrayIndexFastFailSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4620 · function

```
FOpResult Verse::FInterpreter::ArrayIndexFastFailSuspensionImpl(OpType & Op)
```

AST · строки 4620–4627

```
4622 Возвращает FastFailSuspensionHelper( Op, [&](auto& Op, auto NextPC) { return ArrayIndexFastFailImpl(Op, NextPC); })
```

<a id="sym-1249548"></a>

## Verse::FInterpreter::ArrayIndexFastFailSuspensionImpl::__anon84751cdb2802

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4624 · function

```
Verse::FInterpreter::ArrayIndexFastFailSuspensionImpl::__anon84751cdb2802(auto& Op, auto NextPC)
```

Лямбда AST · строки 4624–4626

```
4624 Захват лямбды — [&]
4625 Возвращает ArrayIndexFastFailImpl(Op, NextPC)
```

<a id="sym-1249549"></a>

## Verse::FInterpreter::QueryFastFailImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4630 · function

```
FOpResult Verse::FInterpreter::QueryFastFailImpl(OpType & Op,FOp * & NextPC)
```

AST · строки 4630–4635

```
4632 Возвращает FastFailHelper(Op, NextPC, Op.Source, FValueOperand(), [&](VValue Source, VValue Dummy) { return QueryImplHelper(Source); })
```

<a id="sym-1249550"></a>

## Verse::FInterpreter::QueryFastFailImpl::__anon84751cdb2902

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4632 · function

```
Verse::FInterpreter::QueryFastFailImpl::__anon84751cdb2902(VValue Source, VValue Dummy)
```

Лямбда AST · строки 4632–4634

```
4632 Захват лямбды — [&]
4633 Возвращает QueryImplHelper(Source)
```

<a id="sym-1249551"></a>

## Verse::FInterpreter::QueryFastFailSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4638 · function

```
FOpResult Verse::FInterpreter::QueryFastFailSuspensionImpl(OpType & Op)
```

AST · строки 4638–4641

```
4640 Возвращает FastFailSuspensionHelper(Op, [&](auto& Op, auto NextPC) { return QueryFastFailImpl(Op, NextPC); })
```

<a id="sym-1249552"></a>

## Verse::FInterpreter::QueryFastFailSuspensionImpl::__anon84751cdb2a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4640 · function

```
Verse::FInterpreter::QueryFastFailSuspensionImpl::__anon84751cdb2a02(auto& Op, auto NextPC)
```

Лямбда AST · строки 4640–4640

```
4640 Захват лямбды — [&]
4640 Возвращает QueryFastFailImpl(Op, NextPC)
```

<a id="sym-1249553"></a>

## Verse::FInterpreter::CanFastAppendToArrayFastFailImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4644 · function

```
FOpResult Verse::FInterpreter::CanFastAppendToArrayFastFailImpl(OpType & Op,FOp * & NextPC)
```

AST · строки 4644–4649

```
4646 Возвращает FastFailHelper(Op, NextPC, Op.Ref, Op.MaybeMutableArray, [&](VValue Ref, VValue MaybeMutableArray) { return CanFastAppendToArrayFastFailImplHelper(Ref, MaybeMutableArray); })
```

<a id="sym-1249554"></a>

## Verse::FInterpreter::CanFastAppendToArrayFastFailImpl::__anon84751cdb2b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4646 · function

```
Verse::FInterpreter::CanFastAppendToArrayFastFailImpl::__anon84751cdb2b02(VValue Ref, VValue MaybeMutableArray)
```

Лямбда AST · строки 4646–4648

```
4646 Захват лямбды — [&]
4647 Возвращает CanFastAppendToArrayFastFailImplHelper(Ref, MaybeMutableArray)
```

<a id="sym-1249555"></a>

## Verse::FInterpreter::CanFastAppendToArrayFastFailSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4652 · function

```
FOpResult Verse::FInterpreter::CanFastAppendToArrayFastFailSuspensionImpl(OpType & Op)
```

AST · строки 4652–4655

```
4654 Возвращает FastFailSuspensionHelper(Op, [&](auto& Op, auto NextPC) { return CanFastAppendToArrayFastFailImpl(Op, NextPC); })
```

<a id="sym-1249556"></a>

## Verse::FInterpreter::CanFastAppendToArrayFastFailSuspensionImpl::__anon84751cdb2c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4654 · function

```
Verse::FInterpreter::CanFastAppendToArrayFastFailSuspensionImpl::__anon84751cdb2c02(auto& Op, auto NextPC)
```

Лямбда AST · строки 4654–4654

```
4654 Захват лямбды — [&]
4654 Возвращает CanFastAppendToArrayFastFailImpl(Op, NextPC)
```

<a id="sym-1249557"></a>

## Verse::FInterpreter::TypeCastFastFailImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4658 · function

```
FOpResult Verse::FInterpreter::TypeCastFastFailImpl(OpType & Op,FOp * & NextPC)
```

AST · строки 4658–4677

```
4660 Возвращает FastFailHelper(Op, NextPC, Op.Type, Op.Value, [&](VValue Type, VValue Value) { if (VType* Ty = Type.DynamicCast<VType>()) { if (Ty->Subsumes(Context, Value)) { return FOpResult{FOpResult::Return, Value}; } else { return FOpResult{FOpResult::Fail}; } } else { V_DIE("Got non-type for `FOpTypeCastFastFail`"); } })
```

<a id="sym-1249558"></a>

## Verse::FInterpreter::TypeCastFastFailImpl::__anon84751cdb2d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4660 · function

```
Verse::FInterpreter::TypeCastFastFailImpl::__anon84751cdb2d02(VValue Type, VValue Value)
```

Лямбда AST · строки 4660–4676

```
4660 Захват лямбды — [&]
4661 Если (VType* Ty = Type.DynamicCast<VType>())
4663   Если (Ty->Subsumes(Context, Value))
4665     Возвращает FOpResult{FOpResult::Return, Value}
4667   Иначе
4669     Возвращает FOpResult{FOpResult::Fail}
4672 Иначе
4674   Вызывает V_DIE("Got non-type for `FOpTypeCastFastFail`")
```

<a id="sym-1249559"></a>

## Verse::FInterpreter::TypeCastFastFailSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4680 · function

```
FOpResult Verse::FInterpreter::TypeCastFastFailSuspensionImpl(OpType & Op)
```

AST · строки 4680–4683

```
4682 Возвращает FastFailSuspensionHelper(Op, [&](auto& Op, auto NextPC) { return TypeCastFastFailImpl(Op, NextPC); })
```

<a id="sym-1249560"></a>

## Verse::FInterpreter::TypeCastFastFailSuspensionImpl::__anon84751cdb2e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4682 · function

```
Verse::FInterpreter::TypeCastFastFailSuspensionImpl::__anon84751cdb2e02(auto& Op, auto NextPC)
```

Лямбда AST · строки 4682–4682

```
4682 Захват лямбды — [&]
4682 Возвращает TypeCastFastFailImpl(Op, NextPC)
```

<a id="sym-1249561"></a>

## Verse::FInterpreter::EqFastFailImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4686 · function

```
FOpResult Verse::FInterpreter::EqFastFailImpl(OpType & Op,FOp * & NextPC)
```

AST · строки 4686–4691

```
4688 Возвращает FastFailHelper(Op, NextPC, Op.Lhs, Op.Rhs, [&](VValue Lhs, VValue Rhs) { return FOpResult{EqFastFailImplHelper(Lhs, Rhs) ? FOpResult::Return : FOpResult::Fail, Lhs}; })
```

<a id="sym-1249562"></a>

## Verse::FInterpreter::EqFastFailImpl::__anon84751cdb2f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4688 · function

```
Verse::FInterpreter::EqFastFailImpl::__anon84751cdb2f02(VValue Lhs, VValue Rhs)
```

Лямбда AST · строки 4688–4690

```
4688 Захват лямбды — [&]
4689 Возвращает FOpResult{EqFastFailImplHelper(Lhs, Rhs) ? FOpResult::Return : FOpResult::Fail, Lhs}
```

<a id="sym-1249563"></a>

## Verse::FInterpreter::EqFastFailSuspensionImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4694 · function

```
FOpResult Verse::FInterpreter::EqFastFailSuspensionImpl(OpType & Op)
```

AST · строки 4694–4697

```
4696 Возвращает FastFailSuspensionHelper(Op, [&](auto& Op, auto NextPC) { return EqFastFailImpl(Op, NextPC); })
```

<a id="sym-1249564"></a>

## Verse::FInterpreter::EqFastFailSuspensionImpl::__anon84751cdb3002

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4696 · function

```
Verse::FInterpreter::EqFastFailSuspensionImpl::__anon84751cdb3002(auto& Op, auto NextPC)
```

Лямбда AST · строки 4696–4696

```
4696 Захват лямбды — [&]
4696 Возвращает EqFastFailImpl(Op, NextPC)
```

<a id="sym-1249565"></a>

## Verse::FInterpreter::DECLARE_COMPARISON_OP_IMPL

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4729 · function

```
Neq Verse::FInterpreter::DECLARE_COMPARISON_OP_IMPL(Lt)
```

Границы Ctags · строки 4729–4785

```
4745 Объявляет — FTrail& Trail = GetTrailFor(Op);
4746 Объявляет — VValue IncomingEffectToken = EffectToken.Get(Context);
4749 Объявляет — ECompares Result;
4750 Если (bTrailed)
4752   Записывает в Result значение DefTrailed(Trail, State.Frame->ReturnSlot.EffectToken, IncomingEffectToken)
4754 Иначе
4756   Записывает в Result значение Def(Trail, State.Frame->ReturnSlot.EffectToken, IncomingEffectToken)
4758 Вызывает checkSlow(Result == ECompares::Eq)
4761 Объявляет — VValue Value = GetOperand(Op.Value);
4762 Объявляет — VFrame* Frame = State.Frame;
4764 Если (VFrame* CallerFrame = Frame->CallerFrame.Get())
4766   Записывает в NextPC значение Frame->CallerPC
4767   Записывает в State значение FExecutionState(NextPC, CallerFrame)
4769 Иначе
4771   Записывает в NextPC значение &StopInterpreterSentry
4775 Объявляет — ECompares Result;
4776 Если (bTrailed)
4778   Записывает в Result значение DefReturnSlotTrailed(Trail, Frame->ReturnSlot, Value)
4780 Иначе
4782   Записывает в Result значение DefReturnSlot(Trail, Frame->ReturnSlot, Value)
4784 Возвращает Result
```

<a id="sym-1249566"></a>

## Verse::FInterpreter::FDispatchInstaller::FDispatchInstaller

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4799 · function

```
Verse::FInterpreter::FDispatchInstaller::FDispatchInstaller(FDispatchArray & DispatchArray,EOpcode Opcode,FDispatchFn Handler)
```

AST · строки 4799–4802

```
4801 Записывает в DispatchArray[static_cast<FOpcodeInt>(Opcode)] значение Handler
```

<a id="sym-1249567"></a>

## Verse::FInterpreter::Dispatch

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4808 · function

```
V_PRESERVE_NONE V_FORCEINLINE FOpResult::EKind Verse::FInterpreter::Dispatch(bool bHasOutermostPCBounds)
```

Границы Ctags с фрагментами · строки 4808–4842

```
4810 Если (bHasOutermostPCBounds)
4812   Если (UNLIKELY(!State.Frame->CallerFrame && State.PC >= OutermostEndPC))
4814     Записывает в State.PC значение &StopInterpreterSentry
4819 Вызывает Context.CheckForHandshake([this] { HandleHandshakeSlowpath(); })
4823 Если (UnblockedSuspensionQueue)
4825   Операция — [[clang::musttail]] return DispatchSuspension<bPrintTrace>(bHasOutermostPCBounds);
4828 Объявляет — EOpcode Opcode = State.PC->Opcode;
4829 Вызывает checkSlow(Opcode < EOpcode::OpcodeCount)
4830 Объявляет — FOpcodeInt OpInt = static_cast<FOpcodeInt>(Opcode);
4831 Объявляет — FDispatchFn Fn;
4832 Если (bPrintTrace)
4834   Записывает в Fn значение TraceDispatchArray[OpInt]
4836 Иначе
4838   Записывает в Fn значение NoTraceDispatchArray[OpInt]
4840 Вызывает checkSlow(Fn)
4841 Операция — [[clang::musttail]] return (this->*Fn)(bHasOutermostPCBounds);
```

<a id="sym-1249568"></a>

## Verse::FInterpreter::Dispatch::__anon84751cdb3102

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4819 · function

```
Verse::FInterpreter::Dispatch::__anon84751cdb3102
```

Лямбда AST · строки 4819–4821

```
4819 Захват лямбды — [this]
4820 Вызывает HandleHandshakeSlowpath()
```

<a id="sym-1249569"></a>

## Verse::FInterpreter::OP

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 4965 · function

```
Add Verse::FInterpreter::OP(Sub)
```

Границы Ctags · строки 4965–5005

```
4996 Если (UNLIKELY(Verse::FInstantiationScope::Context.bModuleTopLevel))
4998   Вызывает RAISE_RUNTIME_ERROR_FORMAT(Context, ERuntimeDiagnostic::ErrRuntime_UnimplementedGlobalVariable, TEXT("Can't create a var at module scope."))
5001   Возвращает FOpResult::Error
5004 Вызывает DEF(Op.Dest, VRef::New(Context, GetOperand(Op.Domain)))
```

<a id="sym-1249570"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5007 · function

```
NewRef Verse::FInterpreter::BEGIN_OP_CASE(NewPersistentOrSessionWeakMapRef)
```

AST · строки 5007–5010

```
5009 Вызывает DEF(Op.Dest, VRef::New(Context))
```

<a id="sym-1249571"></a>

## Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5013 · function

```
NewPersistentOrSessionWeakMapRef Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(RefGet)
```

Границы Ctags · строки 5013–5057

```
5042 Объявляет — VValue ClassValue = GetOperand(Op.Class);
5043 Объявляет — VClass& Class = ClassValue.StaticCast<VClass>();
5044 Объявляет — UStruct* Struct = Class.GetOrCreateNativeType(Context);
5045 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Struct))
5047   Объявляет — VValue IncomingEffectToken = EffectToken.Get(Context);
5048   Объявляет — FOpResult Result = Context.PushNativeFrame(FailureContext(), Task, BatchedRefs, IncomingEffectToken, /*Callee*/ nullptr, State.PC, State.Frame, [&] { return Class.ConstructNativeDefaultObject(Context); });
5051   Если (Result.IsError())
5053     Возвращает Result.Kind
5055   Вызывает V_DIE_UNLESS(Result.IsReturn())
```

<a id="sym-1249572"></a>

## Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN::__anon84751cdb3202

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5048 · function

```
Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN::__anon84751cdb3202
```

Лямбда AST · строки 5048–5050

```
5048 Захват лямбды — [&]
5049 Возвращает Class.ConstructNativeDefaultObject(Context)
```

<a id="sym-1249573"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5059 · function

```
ConstructNativeDefaultObject Verse::FInterpreter::BEGIN_OP_CASE(LoadImport)
```

AST · строки 5059–5073

```
5061 Объявляет — VValue ClassValue = GetOperand(Op.Class);
5062 Объявляет — VClass& Class = ClassValue.StaticCast<VClass>();
5064 Вызывает Context.PushImport(Op.ImportPath)
5066 Вызывает AssertMayYield(Op)
5067 Вызывает Suspend(*Task, Class.NativeType.Follow())
5068 Если (!YieldIfNeeded(NextPC))
5070   Возвращает FOpResult::Yield
5072 Записывает в NextPC значение State.PC
```

<a id="sym-1249574"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5076 · function

```
LoadImport Verse::FInterpreter::BEGIN_OP_CASE(JumpIfDefaultSubObject)
```

AST · строки 5076–5091

```
5078 Объявляет — VValue ObjectOperand = GetOperand(Op.Object);
5079 Вызывает V_DIE_IF(ObjectOperand.IsPlaceholder())
5080 Если (VNativeConstructorWrapper* Wrapper = ObjectOperand.DynamicCast<VNativeConstructorWrapper>())
5082   Записывает в ObjectOperand значение Wrapper->WrappedObject()
5084 Если (UObject* Object = ObjectOperand.ExtractUObject())
5086   Если (Object->HasAnyFlags(RF_DefaultSubObject))
5088     Записывает в NextPC значение Op.OnDefaultSubObject.GetLabeledPC()
```

<a id="sym-1249575"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5095 · function

```
JumpIfDefaultSubObject Verse::FInterpreter::BEGIN_OP_CASE(BeginModule)
```

AST · строки 5095–5142

```
5097 Объявляет — VValue PackageOperand = GetOperand(Op.Package);
5098 Объявляет — VPackage& Package = PackageOperand.StaticCast<VPackage>();
5099 Объявляет — UPackage* Outer = Package.GetOrCreateUPackage(Context);
5100 Объявляет — UClass* Module = nullptr;
5102 Объявляет — const FString ModuleName = FString(Op.ModuleName.Get()->AsStringView());
5103 Вызывает V_DIE_IF(ModuleName.IsEmpty())
5104 Записывает в Module значение FindObject<UClass>(Outer, ModuleName)
5105 Если (!Module)
5107   Записывает в Module значение NewObject<UClass>(Outer, *ModuleName, RF_Public)
5108   Объявляет — UStruct* Super = UObject::StaticClass();
5109   Вызывает Module->SetSuperStruct(Super)
5110   Записывает в Module->PropertyLink значение Super->PropertyLink
5111   Вызывает Module->Bind()
5112   Вызывает Module->StaticLink(/* bRelinkExistingProperties = */ true)
5113   Вызывает Module->CollectBytecodeAndPropertyReferencedObjectsRecursively()
5114   Вызывает Module->AssembleReferenceTokenStream(/* bForce = */ true)
5117 Объявляет — UObject* ModuleCDO = nullptr;
5118 Если (CVarUObjectLeniency.GetValueOnAnyThread())
5120   Записывает в ModuleCDO значение Module->GetDefaultObject()
5122 Иначе
5124   Вызывает V_DIE_IF(EffectToken.Get(Context).IsPlaceholder())
5125   Вызывает V_DIE_UNLESS(Context.NativeFrame()->IsCurrent(Context))
5126   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { ModuleCDO = Module->GetDefaultObject(); });
5129   Если (Status != AutoRTFM::ETransactionStatus::Executing)
5131     Объявляет — FOpResult Result = Context.HandleAutoRTFMFailure(Status);
5132     Вызывает V_DIE_UNLESS(Result.IsError())
5133     Вызывает RUNTIME_ERROR(Result.Value)
5136 Вызывает V_DIE_UNLESS(ModuleCDO)
5138 Вызывает InstantiationContext.Emplace(FInstantiationContext{.Outer = ModuleCDO, .Flags = RF_Public, .bModuleTopLevel = true})
5139 Вызывает PackageContext.Emplace(Context.SetCurrentPackage(&Package))
5141 Вызывает DEF(Op.Dest, Module)
```

<a id="sym-1249576"></a>

## Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3302

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5126 · function

```
Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3302
```

Лямбда AST · строки 5126–5128

```
5126 Захват лямбды — [&]
5127 Записывает в ModuleCDO значение Module->GetDefaultObject()
```

<a id="sym-1249577"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5144 · function

```
BeginModule Verse::FInterpreter::BEGIN_OP_CASE(EndModule)
```

AST · строки 5144–5154

```
5146 Вызывает PackageContext.RemoveAt(PackageContext.Num() - 1)
5147 Вызывает InstantiationContext.RemoveAt(InstantiationContext.Num() - 1)
5149 Объявляет — VValue ModuleOperand = GetOperand(Op.Module);
5150 Объявляет — UClass* Module = CastChecked<UClass>(ModuleOperand.ExtractUObject());
5151 Объявляет — UObject* ModuleCDO = Module->GetDefaultObject();
5153 Вызывает FOverridableManager::Get().Disable(ModuleCDO, /*bPropagateToSubObjects*/ true)
```

<a id="sym-1249578"></a>

## Verse::FInterpreter::OP

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5157 · function

```
EndModule Verse::FInterpreter::OP(LoadConstructor)
```

Границы Ctags · строки 5157–5195

```
5188 Если (&Op == &StopInterpreterSentry)
5190   Возвращает FOpResult::Return
5193 Вызывает RAISE_RUNTIME_ERROR_CODE(Context, ERuntimeDiagnostic::ErrRuntime_Internal)
5194 Возвращает FOpResult::Error
```

<a id="sym-1249579"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5198 · function

```
Err Verse::FInterpreter::BEGIN_OP_CASE(Tracepoint)
```

AST · строки 5198–5202

```
5200 Объявляет — VUniqueString& Name = *Op.Name.Get();
5201 Вызывает UE_LOGF(LogVerseVM, Display, "Hit tracepoint: %ls", *Name.AsString())
```

<a id="sym-1249580"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5205 · function

```
Tracepoint Verse::FInterpreter::BEGIN_OP_CASE(Move)
```

AST · строки 5205–5211

```
5210 Вызывает DEF(Op.Dest, GetOperand(Op.Source))
```

<a id="sym-1249581"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5214 · function

```
Move Verse::FInterpreter::BEGIN_OP_CASE(MoveTrailed)
```

AST · строки 5214–5220

```
5219 Вызывает DEF_RESULT_HELPER(DefTrailed(GetTrailFor(Op), Op.Dest, GetOperand(Op.Source)))
```

<a id="sym-1249582"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5223 · function

```
MoveTrailed Verse::FInterpreter::BEGIN_OP_CASE(MoveNonComparable)
```

AST · строки 5223–5240

```
5228 Выбор ветви — switch (Def(GetTrailFor(Op), Op.Dest, GetOperand(Op.Source)))
5230   Ветка ECompares::Eq
5231     Выходит из ближайшего цикла или switch — break;
5232   Ветка ECompares::Neq
5233   Ветка ECompares::Undecidable
5234     Вызывает FAIL()
5235   Ветка ECompares::RuntimeError
5236     Вызывает RUNTIME_ERROR()
5237   Ветка default
5238     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249583"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5243 · function

```
MoveNonComparable Verse::FInterpreter::BEGIN_OP_CASE(ResetNonTrailed)
```

AST · строки 5243–5246

```
5245 Вызывает State.Frame->Registers[Op.Dest.Index].Reset(0)
```

<a id="sym-1249584"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5249 · function

```
ResetNonTrailed Verse::FInterpreter::BEGIN_OP_CASE(Reset)
```

AST · строки 5249–5252

```
5251 Вызывает State.Frame->Registers[Op.Dest.Index].ResetTrailed(Context, _FailureContext->Trail, 0)
```

<a id="sym-1249585"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5255 · function

```
Reset Verse::FInterpreter::BEGIN_OP_CASE(Jump)
```

AST · строки 5255–5258

```
5257 Записывает в NextPC значение Op.JumpOffset.GetLabeledPC()
```

<a id="sym-1249586"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5261 · function

```
Jump Verse::FInterpreter::BEGIN_OP_CASE(JumpIfInitialized)
```

AST · строки 5261–5268

```
5263 Объявляет — VValue Val = GetOperand(Op.Source);
5264 Если (!Val.IsUninitialized())
5266   Записывает в NextPC значение Op.JumpOffset.GetLabeledPC()
```

<a id="sym-1249587"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5271 · function

```
JumpIfInitialized Verse::FInterpreter::BEGIN_OP_CASE(Switch)
```

AST · строки 5271–5276

```
5273 Объявляет — VValue Which = GetOperand(Op.Which);
5274 Объявляет — TArrayView<FLabelOffset> Offsets = GetConstants(Op.JumpOffsets);
5275 Записывает в NextPC значение Offsets[Which.AsInt32()].GetLabeledPC()
```

<a id="sym-1249588"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5279 · function

```
Switch Verse::FInterpreter::BEGIN_OP_CASE(BeginFailureContext)
```

AST · строки 5279–5314

```
5281 Если (DoStats)
5283   Обновляет TotalNumFailureContexts операцией += с 1.0
5286 Объявляет — VValue IncomingEffectToken = EffectToken.Get(Context);
5288 Операция — static_assert(std::is_trivially_destructible_v<VFailureContext>);
5289 Объявляет — void* Allocation = PopReusableFailureContext();
5290 Если (!Allocation)
5292   Записывает в Allocation значение FAllocationContext(Context).AllocateFastCell(sizeof(VFailureContext))
5294 Записывает в _FailureContext значение new (Allocation) VFailureContext( Context, Task, _FailureContext, *State.Frame, IncomingEffectToken, BatchedRefs, Op.OnFailure.GetLabeledPC())
5303 Если (IncomingEffectToken.IsPlaceholder())
5305   Вызывает BumpEffectEpoch()
5307   Вызывает DoTransactionActionWhenEffectTokenIsConcrete<TransactAction::Start>(*FailureContext(), *Task, IncomingEffectToken, EffectToken.Get(Context))
5309 Иначе
5311   Вызывает _FailureContext->Transaction.Start(Context)
5312   Операция — ++NumUnescapedFailureContexts
```

<a id="sym-1249589"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5317 · function

```
BeginFailureContext Verse::FInterpreter::BEGIN_OP_CASE(EndFailureContext)
```

AST · строки 5317–5371

```
5319 Вызывает V_DIE_IF(_FailureContext->bFailed)
5320 Вызывает V_DIE_UNLESS(_FailureContext->Frame)
5322 Если (_FailureContext->SuspensionCount)
5325   Вызывает V_DIE_UNLESS(NumUnescapedFailureContexts == 0)
5327   Записывает в _FailureContext->bExecutedEndFailureContextOpcode значение true
5328   Записывает в _FailureContext->ThenPC значение NextPC
5329   Записывает в _FailureContext->DonePC значение Op.Done.GetLabeledPC()
5331   Если (_FailureContext->Parent)
5333     Операция — ++_FailureContext->Parent->SuspensionCount
5335   Вызывает _FailureContext->BeforeThenEffectToken.Set(Context, EffectToken.Get(Context))
5336   Вызывает EffectToken.Set(Context, _FailureContext->DoneEffectToken.Get(Context))
5337   Записывает в NextPC значение Op.Done.GetLabeledPC()
5338   Вызывает _FailureContext->Frame.Set(Context, _FailureContext->Frame->CloneWithoutCallerInfo(Context))
5340 Иначе
5342   Вызывает _FailureContext->FinishedExecuting(Context)
5344   Если (VValue IncomingEffectToken = EffectToken.Get(Context); IncomingEffectToken.IsPlaceholder())
5349     Вызывает checkSlow(NumUnescapedFailureContexts == 0)
5350     Вызывает BumpEffectEpoch()
5351     Вызывает DoTransactionActionWhenEffectTokenIsConcrete<TransactAction::Commit>(*FailureContext(), *Task, IncomingEffectToken, EffectToken.Get(Context))
5353   Иначе
5355     Если (NumUnescapedFailureContexts)
5359       Вызывает PushReusableFailureContext()
5361     Вызывает _FailureContext->Transaction.Commit(Context)
5368 Вызывает _FailureContext->Trail.Exit(Context)
5370 Записывает в _FailureContext значение _FailureContext->Parent.Get()
```

<a id="sym-1249590"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5374 · function

```
EndFailureContext Verse::FInterpreter::BEGIN_OP_CASE(EndFastFailureContext)
```

AST · строки 5374–5394

```
5376 Объявляет — VValue LeniencyIndicator = GetOperand(Op.LeniencyIndicator);
5377 Если (!LeniencyIndicator.IsPlaceholder())
5379   Объявляет — VFastFailureContext& FastFailureContext = LeniencyIndicator.StaticCast<VFastFailureContext>();
5380   Если (FastFailureContext.Suspensions)
5382     Записывает в FastFailureContext.ThenPC значение NextPC
5383     Записывает в NextPC значение Op.OnDone.GetLabeledPC()
5384     Записывает в FastFailureContext.DonePC значение NextPC
5385     Вызывает FastFailureContext.Frame.Set(Context, State.Frame->CloneWithoutCallerInfo(Context))
5386     Вызывает FastFailureContext.EnclosingFailureContext.Set(Context, FailureContext())
5388     Объявляет — VFastFailureContext& Parent = UpdateIndicatorForSuspend(GetTrailFor(Op), Op.OuterLeniencyIndicator, nullptr);
5389     Вызывает FastFailureContext.Parent.Set(Context, &Parent)
5391     Вызывает EffectToken.Set(Context, FastFailureContext.DoneEffectToken.Get(Context))
```

<a id="sym-1249591"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5397 · function

```
EndFastFailureContext Verse::FInterpreter::BEGIN_OP_CASE(SelfTask)
```

Передаёт управление DEF с аргументами Op.Dest, *Task. Сам вызов записан как отдельная инструкция.

AST · строки 5397–5400

```
5399 Вызывает DEF(Op.Dest, *Task)
```

<a id="sym-1249592"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5403 · function

```
SelfTask Verse::FInterpreter::BEGIN_OP_CASE(BeginTask)
```

AST · строки 5403–5413

```
5405 Объявляет — VValue ParentValue = GetOperand(Op.Parent);
5406 Объявляет — VTask* Parent = ParentValue ? &ParentValue.StaticCast<VTask>() : nullptr;
5407 Записывает в Task значение &VTask::New(Context, Op.OnYield.GetLabeledPC(), State.Frame, Task, Parent, State.Frame)
5408 Если (Op.bAddToTaskGroup)
5410   Вызывает Task->AddToTaskGroup(Context)
5412 Вызывает DEF(Op.Dest, *Task)
```

<a id="sym-1249593"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5416 · function

```
BeginTask Verse::FInterpreter::BEGIN_OP_CASE(CallTask)
```

AST · строки 5416–5437

```
5418 Объявляет — VValue ParentValue = GetOperand(Op.Parent);
5419 Объявляет — VTask* Parent = ParentValue ? &ParentValue.StaticCast<VTask>() : nullptr;
5421 Объявляет — VValue CalleeValue = GetOperand(Op.Callee);
5422 Объявляет — VFunction& Callee = CalleeValue.StaticCast<VFunction>();
5424 Объявляет — TArrayView<FValueOperand> Arguments = GetOperands(Op.Arguments);
5426 Объявляет — VProcedure& Procedure = Callee.Procedure.Get().StaticCast<VProcedure>();
5427 Объявляет — VFrame& Frame = MakeFrameForCallee( Context, /*CallerPC*/ nullptr, /*CallerFrame*/ nullptr, /*ReturnSlot*/ VValue{}, Procedure, Callee.Self.Follow(), Callee.ParentScope.Get(), [&](uint32 Arg) { return GetOperand(Arguments[Arg]); });
5431 Записывает в Task значение &VTask::New(Context, NextPC, State.Frame, Task, Parent, &Frame)
5432 Вызывает Task->AddToTaskGroup(Context)
5434 Вызывает DEF(Op.Dest, *Task)
5436 Вызывает UPDATE_EXECUTION_STATE(Procedure.GetOpsBegin(), &Frame)
```

<a id="sym-1249594"></a>

## Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3402

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5429 · function

```
Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3402(uint32 Arg)
```

Лямбда AST · строки 5429–5429

```
5429 Захват лямбды — [&]
5429 Возвращает GetOperand(Arguments[Arg])
```

<a id="sym-1249595"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5440 · function

```
CallTask Verse::FInterpreter::BEGIN_OP_CASE(EndTask)
```

AST · строки 5440–5590

```
5442 Вызывает V_DIE_UNLESS(Task->bRunning)
5444 Если (Task->Phase == VTask::EPhase::CancelRequested)
5446   Вызывает Task->SetPhaseTransactionally(VTask::EPhase::CancelStarted)
5449 Объявляет — VValue Result;
5450 Объявляет — VTask* Awaiter;
5451 Объявляет — VTask* SignaledTask = nullptr;
5452 Если (Task->Phase == VTask::EPhase::Active)
5454   Если (!Task->CancelChildren(Context))
5456     Объявляет — VTask* Child = Task->LastChild.Get();
5457     Вызывает Task->Park(Context, Child->LastCancel)
5458     Вызывает Task->DeferOpen(Context, [Child](FAllocationContext Context, VTask* Task) { Task->Unpark(Context, Child->LastCancel); })
5462     Записывает в NextPC значение &Op
5463     Вызывает YIELD()
5466   Записывает в Result значение GetOperand(Op.Value)
5467   Вызывает Task->Result.SetTransactionally(Context, Result)
5470   Если (Op.Write.Index < FRegisterIndex::UNINITIALIZED)
5472     Если (State.Registers[Op.Write.Index].Get(Context).IsUninitialized())
5474       Вызывает State.Registers[Op.Write.Index].SetTrailed(Context, _FailureContext->Trail, Result)
5477       Если (Op.Switch.Index < FRegisterIndex::UNINITIALIZED)
5479         Вызывает V_DIE_UNLESS(State.Registers[Op.Switch.Index].Get(Context).IsUninitialized())
5480         Вызывает State.Registers[Op.Switch.Index].SetTrailed(Context, _FailureContext->Trail, GetOperand(Op.Which))
5484   Если (Op.Signal.IsRegister())
5486     Объявляет — VSemaphore& Semaphore = GetOperand(Op.Signal).StaticCast<VSemaphore>();
5487     Если (Semaphore.IncrementCount(1) == 0)
5489       Вызывает V_DIE_UNLESS(Semaphore.Await.Get())
5490       Записывает в SignaledTask значение Semaphore.Await.Get()
5491       Вызывает Semaphore.Await.ResetTransactionally()
5495   Записывает в Awaiter значение Task->LastAwait.Get()
5496   Вызывает Task->LastAwait.ResetTransactionally()
5498 Иначе
5500   Вызывает V_DIE_UNLESS(VTask::EPhase::CancelStarted <= Task->Phase && Task->Phase < VTask::EPhase::Canceled)
5502   Если (!Task->CancelChildren(Context))
5504     Вызывает V_DIE_UNLESS(Task->Phase == VTask::EPhase::CancelStarted)
5506     Записывает в NextPC значение &Op
5507     Вызывает YIELD()
5510   Вызывает Task->SetPhaseTransactionally(VTask::EPhase::Canceled)
5511   Записывает в Result значение GlobalFalse()
5513   Записывает в Awaiter значение Task->LastCancel.Get()
5514   Вызывает Task->LastCancel.ResetTransactionally()
5516   Если (VTask* Parent = Task->Parent.Get())
5519     Если (Parent->Phase == VTask::EPhase::CancelStarted && Parent->LastChild.Get() == Task)
5521       Записывает в SignaledTask значение Parent
5526 Вызывает Task->ExecNativeAwaits(Context)
5527 Вызывает Task->Suspend(Context)
5528 Вызывает Task->RemoveFromTaskGroup(Context)
5529 Вызывает Task->DetachTransactionally(Context)
5531 Объявляет — VTask* CompletedTask = Task;
5534 Вызывает CompletedTask->SetResumePCTransactionally(&StopInterpreterSentry)
5535 Вызывает CompletedTask->ResumeFrame.SetTransactionally(Context, State.Frame)
5538 Вызывает UPDATE_EXECUTION_STATE(CompletedTask->YieldPC, CompletedTask->YieldFrame.Get())
5539 Записывает в Task значение CompletedTask->YieldTask.Get()
5542 Вызывает CompletedTask->SetYieldPCTransactionally(&StopInterpreterSentry)
5543 Вызывает CompletedTask->YieldFrame.SetTransactionally(Context, *VFrame::GlobalEmptyFrame)
5544 Вызывает CompletedTask->YieldTask.ResetTransactionally()
5546 Объявляет — auto ResumeAwaiter = [&](VTask* Awaiter) { Awaiter->SetYieldPCTransactionally(NextPC); Awaiter->YieldFrame.SetTransactionally(Context, State.Frame); Awaiter->YieldTask.SetTransactionally(Context, Task); Awaiter->Resume(Context); UPDATE_EXECUTION_STATE(Awaiter->ResumePC, Awaiter->ResumeFrame.Get()); if (Task == nullptr) { OutermostTask = Awaiter; } Task = Awaiter; };
5562 Если (SignaledTask && !SignaledTask->bRunning)
5564   Вызывает ResumeAwaiter(SignaledTask)
5566 Цикл — for (VTask* PrevTask; Awaiter != nullptr; Awaiter = PrevTask)
5568   Записывает в PrevTask значение Awaiter->PrevTask.Get()
5571   Если (Awaiter->Phase != VTask::EPhase::Active)
5573     Переходит к следующей итерации — continue;
5576   Вызывает ResumeAwaiter(Awaiter)
5577   Вызывает Task->ExecNativeDefer(Context)
5578   Если (DefReturnSlotTrailed(GetTrailFor(Op), Task->ResumeSlot, Result) != ECompares::Eq)
5580     Вызывает V_DIE("Failed unifying the result of `Await` or `Cancel`")
5585 Если (Task == nullptr || !YieldIfNeeded(NextPC))
5587   Возвращает FOpResult::Yield
5589 Записывает в NextPC значение State.PC
```

<a id="sym-1249596"></a>

## Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3502

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5458 · function

```
Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3502(FAllocationContext Context, VTask* Task)
```

Лямбда AST · строки 5458–5460

```
5458 Захват лямбды — [Child]
5459 Вызывает Task->Unpark(Context, Child->LastCancel)
```

<a id="sym-1249597"></a>

## Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3602

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5546 · function

```
Verse::FInterpreter::BEGIN_OP_CASE::__anon84751cdb3602(VTask* Awaiter)
```

Лямбда AST · строки 5546–5558

```
5546 Захват лямбды — [&]
5547 Вызывает Awaiter->SetYieldPCTransactionally(NextPC)
5548 Вызывает Awaiter->YieldFrame.SetTransactionally(Context, State.Frame)
5549 Вызывает Awaiter->YieldTask.SetTransactionally(Context, Task)
5550 Вызывает Awaiter->Resume(Context)
5552 Вызывает UPDATE_EXECUTION_STATE(Awaiter->ResumePC, Awaiter->ResumeFrame.Get())
5553 Если (Task == nullptr)
5555   Записывает в OutermostTask значение Awaiter
5557 Записывает в Task значение Awaiter
```

<a id="sym-1249598"></a>

## Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5593 · function

```
EndTask Verse::FInterpreter::OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(BeginAwait)
```

Границы Ctags · строки 5593–5610

```
5599 Если (!BatchedRefs)
5606   Записывает в BatchedRefs значение &VBatchedRefs::New(Context)
5608 Вызывает REQUIRE_CONCRETE(EffectToken.Get(Context))
5609 Вызывает BatchedRefs->BeginBatch()
```

<a id="sym-1249599"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5613 · function

```
BeginBatch Verse::FInterpreter::BEGIN_OP_CASE(EndBatch)
```

AST · строки 5613–5621

```
5615 Вызывает V_DIE_UNLESS(BatchedRefs)
5616 Вызывает REQUIRE_CONCRETE(EffectToken.Get(Context))
5617 Если (!EndBatch(*BatchedRefs))
5619   Вызывает RUNTIME_ERROR()
```

<a id="sym-1249600"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5624 · function

```
EndBatch Verse::FInterpreter::BEGIN_OP_CASE(Yield)
```

AST · строки 5624–5628

```
5626 Записывает в NextPC значение Op.ResumeOffset.GetLabeledPC()
5627 Вызывает YIELD()
```

<a id="sym-1249601"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5631 · function

```
Yield Verse::FInterpreter::BEGIN_OP_CASE(NewSemaphore)
```

AST · строки 5631–5635

```
5633 Объявляет — VSemaphore& Semaphore = VSemaphore::New(Context);
5634 Вызывает DEF(Op.Dest, Semaphore)
```

<a id="sym-1249602"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5638 · function

```
NewSemaphore Verse::FInterpreter::BEGIN_OP_CASE(WaitSemaphore)
```

AST · строки 5638–5647

```
5640 Объявляет — VSemaphore& Semaphore = GetOperand(Op.Source).StaticCast<VSemaphore>();
5641 Если (Semaphore.DecrementCount(Op.Count) < 0)
5643   Вызывает V_DIE_IF(Semaphore.Await.Get())
5644   Вызывает Semaphore.Await.SetTransactionally(Context, Task)
5645   Вызывает YIELD()
```

<a id="sym-1249603"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5651 · function

```
WaitSemaphore Verse::FInterpreter::BEGIN_OP_CASE(Call)
```

AST с фрагментами · строки 5651–5681

```
5653 Объявляет — VValue Callee = GetOperand(Op.Callee);
5654 Вызывает REQUIRE_CONCRETE(Callee)
5656 Объявляет — TArrayView<FValueOperand> Arguments = GetOperands(Op.Arguments);
5657 Объявляет — TArrayView<TWriteBarrier<VUniqueString>> NamedArguments = GetOperands(Op.NamedArguments);
5658 Объявляет — TArrayView<FValueOperand> NamedArgumentValues = GetOperands(Op.NamedArgumentValues);
5660 Объявляет — VValue IncomingEffectToken = EffectToken.Get(Context);
5662 Если (VFunction* Function = Callee.DynamicCast<VFunction>())
5664   Объявляет — FOpResult Result = CallFunction( Op, *Function, Function->Self.Follow(), Arguments, NamedArguments, NamedArgumentValues, Op.Dest, NextPC, IncomingEffectToken, BatchedRefs);
5675   Вызывает OP_RESULT_HELPER(Result)
5677 Иначе
5679   Вызывает OP_IMPL_HELPER(CallImpl, Callee)
```

<a id="sym-1249604"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5684 · function

```
Call Verse::FInterpreter::BEGIN_OP_CASE(CallWithSelf)
```

AST с фрагментами · строки 5684–5734

```
5686 Объявляет — VValue Callee = GetOperand(Op.Callee);
5687 Вызывает REQUIRE_CONCRETE(Callee)
5689 Объявляет — VValue Self = GetOperand(Op.Self);
5690 Вызывает REQUIRE_CONCRETE(Self)
5692 Объявляет — TArrayView<FValueOperand> Arguments = GetOperands(Op.Arguments);
5693 Объявляет — TArrayView<TWriteBarrier<VUniqueString>> NamedArguments = GetOperands(Op.NamedArguments);
5694 Объявляет — TArrayView<FValueOperand> NamedArgumentValues = GetOperands(Op.NamedArgumentValues);
5696 Объявляет — VValue IncomingEffectToken = EffectToken.Get(Context);
5698 Если (VFunction* Function = Callee.DynamicCast<VFunction>())
5700   Вызывает V_DIE_IF(Function->HasSelf())
5702   Объявляет — FOpResult Result = CallFunction( Op, *Function, Self, Arguments, NamedArguments, NamedArgumentValues, Op.Dest, NextPC, IncomingEffectToken, BatchedRefs);
5713   Вызывает OP_RESULT_HELPER(Result)
5715 Иначе
5715   Если (VNativeProcedure* NativeProcedure = Callee.DynamicCast<VNativeProcedure>())
5719     Объявляет — FOpResult Result = CallNativeFunction( Op, NativeProcedure, Self, Arguments, Op.Dest, NextPC, IncomingEffectToken, BatchedRefs);
5728     Вызывает OP_RESULT_HELPER(Result)
5730   Иначе
5732     Вызывает V_DIE("Unsupported callee operand type: %s passed to `CallWithSelf`!", *Callee.AsCell().GetEmergentType()->Type->DebugName())
```

<a id="sym-1249605"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5737 · function

```
CallWithSelf Verse::FInterpreter::BEGIN_OP_CASE(Return)
```

AST · строки 5737–5740

```
5739 Вызывает DEF_RESULT_HELPER(ReturnImpl<false>(Op, NextPC))
```

<a id="sym-1249606"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5743 · function

```
Return Verse::FInterpreter::BEGIN_OP_CASE(ReturnTrailed)
```

AST · строки 5743–5746

```
5745 Вызывает DEF_RESULT_HELPER(ReturnImpl<true>(Op, NextPC))
```

<a id="sym-1249607"></a>

## Verse::FInterpreter::BEGIN_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5749 · function

```
ReturnTrailed Verse::FInterpreter::BEGIN_OP_CASE(ResumeUnwind)
```

AST · строки 5749–5753

```
5751 Вызывает BeginUnwind(NextPC)
5752 Записывает в NextPC значение State.PC
```

<a id="sym-1249608"></a>

## Verse::FInterpreter::END_OP_CASE

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 5754 · function

```
Verse::FInterpreter::END_OP_CASE(ResumeUnwind)
```

Границы Ctags с фрагментами · строки 5754–6105

```
5841 Вызывает check(!!UnblockedSuspensionQueue)
5843 Вызывает EscapeFailureContext()
5845 Тело цикла — do
5850   Объявляет — VSuspension* CurrentSuspension = UnblockedSuspensionQueue;
5851   Записывает в UnblockedSuspensionQueue значение UnblockedSuspensionQueue->Next.Get()
5852   Вызывает CurrentSuspension->Next.Set(Context, nullptr)
5854   Если (CurrentSuspension->FailureContext->bFailed)
5856     Переходит к следующей итерации — continue;
5859   Ветка препроцессора — #if WITH_EDITORONLY_DATA
5860     Объявляет — FPackageScope PackageScope = Context.SetCurrentPackage(CurrentSuspension->CurrentPackage.Get());
5862   Объявляет — FInstantiationScope InitCtx(FInstantiationContext(CurrentSuspension->CurrentOuter.Get().ExtractUObject(), CurrentSuspension->CurrentFlags));
5863   Объявляет — TGuardValue<VFailureContext*> GuardFailureContext(_FailureContext, CurrentSuspension->FailureContext.Get());
5864   Объявляет — TGuardValue<VTask*> GuardTask(Task, CurrentSuspension->Task.Get());
5866   Если (VLambdaSuspension* LambdaSuspension = CurrentSuspension->DynamicCast<VLambdaSuspension>())
5868     Вызывает LambdaSuspension->Callback(Context, *LambdaSuspension, UnblockedSuspensionQueue)
5869     Переходит к следующей итерации — continue;
5872   Объявляет — VBytecodeSuspension& BytecodeSuspension = CurrentSuspension->StaticCast<VBytecodeSuspension>();
5874   Выбор ветви — switch (BytecodeSuspension.Opcode)
5876     Фрагмент с неоднозначным синтаксисом — OP(Add) OP(Sub) OP(Mul) OP(Div) OP(Mod) OP(Neg) OP(MutableAdd) OP(Neq) OP(Lt) OP(Lte) OP(Gt) OP(Gte) OP_WITH_IMPL(LtFastFail, LtFastFailSuspensionImpl) OP_WITH_IMPL(LteFastFail, LteFastFailSuspensionImpl) OP_WITH_IMPL(GtFastFail, GtFastFailSuspensionImpl) OP_WITH_IMPL(GteFastFail, GteFastFailSuspensionImpl) OP_WITH_IMPL(EqFastFail, EqFastFailSuspensionImpl) OP_WITH_IMPL(NeqFastFail, NeqFastFailSuspensionImpl) OP_WITH_IMPL(ArrayIndexFastFail, ArrayIndexFastFailSuspensionImpl) OP_WITH_IMPL(TypeCastFastFail, TypeCastFastFailSuspensionImpl) OP_WITH_IMPL(QueryFastFail, QueryFastFailSuspensionImpl) OP(Query) OP(Melt) OP_IMPL_CAPTURES_EFFECT_TOKENS(Freeze, Op.BatchedRefs.Get()) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(RefGet) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(RefSet, RefSetImpl, Op.BatchedRefs.Get(), {}) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(RefSetLive, RefSetImpl, Op.BatchedRefs.Get(), GetOperand(Op.Task)) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(SetField, SetFieldImpl, Op.BatchedRefs.Get(), {}) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(SetFieldLive, SetFieldImpl, Op.BatchedRefs.Get(), GetOperand(Op.Task)) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(CallSet, CallSetImpl, Op.BatchedRefs.Get(), {}) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(CallSetLive, CallSetImpl, Op.BatchedRefs.Get(), GetOperand(Op.Task)) OP_IMPL_CAPTURES_EFFECT_TOKENS(RefCallDomain, Op.BatchedRefs.Get()) OP_WITH_IMPL(CanFastAppendToArrayFastFail, CanFastAppendToArrayFastFailSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(FastAppendToArray) OP(Length) OP(NewMutableArrayWithCapacity) OP(ArrayAdd) OP(InPlaceMakeImmutable) OP(NewMap) OP(MapKey) OP(MapValue) OP(NewClass) OP(BindNativeClass) OP(EndModuleData) OP(LoadConstructor) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(NewObject, NewObjectImpl, Op.BatchedRefs.Get()) OP_IMPL_CAPTURES_EFFECT_TOKENS_WITH_IMPL(NewObjectICClass, NewObjectImpl, Op.BatchedRefs.Get()) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(CreateField, CreateFieldSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(CreateFieldICValueObjectConstant, CreateFieldSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(CreateFieldICValueObjectField, CreateFieldSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(CreateFieldICNativeStruct, CreateFieldSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(CreateFieldICUObject, CreateFieldSuspensionImpl) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN_WITH_IMPL(UnifyField, UnifyFieldImpl, EExecutionLoopKind::Suspension) OP_IMPL_CAPTURES_EFFECT_TOKENS(InitializeVar, Op.BatchedRefs.Get(), EExecutionLoopKind::Suspension) OP_IMPL_CAPTURES_EFFECT_TOKENS(UnifyNativeObject, Op.BatchedRefs.Get()) OP(UnwrapNativeConstructorWrapper) OP_WITH_IMPL(LoadField, LoadFieldImpl) OP_WITH_IMPL(LoadFieldICOffset, LoadFieldImpl) OP_WITH_IMPL(LoadFieldICConstant, LoadFieldImpl) OP_WITH_IMPL(LoadFieldICFunction, LoadFieldImpl) OP_WITH_IMPL(LoadFieldICAccessor, LoadFieldImpl) OP(LoadFieldFromSuper) OP(NewScope) OP(NewFunction) OP(LoadParentScope) OP(LoadCapture) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(BeginAwait) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(AwaitSuccess) OP_IMPL_CAPTURES_RETURN_EFFECT_TOKEN(EndAwait)
5960     Вложенное определение — BEGIN_OP_CASE(Call)
6004     Вызывает END_OP_CASE(Call)
6006     Вложенное определение — BEGIN_OP_CASE(CallWithSelf)
6070     Вызывает END_OP_CASE(CallWithSelf)
6072     Вложенное определение — BEGIN_OP_CASE(BeginBatch)
6077     Вызывает END_OP_CASE(BeginBatch)
6079     Вложенное определение — BEGIN_OP_CASE(EndBatch)
6087     Вызывает END_OP_CASE(EndBatch)
6089     Ветка default
6090       Вызывает V_DIE("Invalid opcode: %u", static_cast<FOpcodeInt>(State.PC->Opcode))
5845 Условие продолжения — (UnblockedSuspensionQueue)
6095 Если (!UnwindIfNeeded())
6097   Возвращает FOpResult::Fail
6099 Если (!YieldIfNeeded(State.PC))
6101   Возвращает FOpResult::Yield
6104 Операция — [[clang::musttail]] return Dispatch<bPrintTrace>(bHasOutermostPCBounds);
```

<a id="sym-1249609"></a>

## Verse::FInterpreter::FInterpreter

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6123 · function

```
Verse::FInterpreter::FInterpreter(FRunningContext Context,FExecutionState State,VValue IncomingEffectToken,VFailureContext * FailureContext,VTask * Task,VBatchedRefs * BatchedRefs,FOp * EndPC=nullptr)
```

AST · строки 6123–6142

```
6131 Инициализирует — : Context(Context) , State(State) , EffectToken(Context, IncomingEffectToken) , OutermostFailureContext(FailureContext) , OutermostTask(Task) , OutermostEndPC(EndPC) , Task(Task) , BatchedRefs(BatchedRefs) , _FailureContext(FailureContext)
6141 Вызывает V_DIE_UNLESS(OutermostFailureContext)
```

<a id="sym-1249610"></a>

## Verse::FInterpreter::~FInterpreter

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6144 · function

```
Verse::FInterpreter::~FInterpreter()
```

Передаёт управление V_DIE_IF с аргументами UnblockedSuspensionQueue. Сам вызов записан как отдельная инструкция.

AST · строки 6144–6147

```
6146 Вызывает V_DIE_IF(UnblockedSuspensionQueue)
```

<a id="sym-1249611"></a>

## Verse::FInterpreter::Execute

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6149 · function

```
FOpResult::EKind Verse::FInterpreter::Execute()
```

AST · строки 6149–6175

```
6151 Вызывает V_DIE_UNLESS(AutoRTFM::IsTransactional())
6153 Если (CVarTrace.GetValueOnAnyThread())
6155   Если (OutermostEndPC)
6157     Возвращает Dispatch<true>(true)
6159   Иначе
6161     Возвращает Dispatch<true>(false)
6164 Иначе
6166   Если (OutermostEndPC)
6168     Возвращает Dispatch<false>(true)
6170   Иначе
6172     Возвращает Dispatch<false>(false)
```

<a id="sym-1249612"></a>

## Verse::FInterpreter::InvokeWithSelf

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6177 · function

```
FOpResult Verse::FInterpreter::InvokeWithSelf(FRunningContext Context,VFunction & Function,VValue Self,VFunction::Args && IncomingArguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs={},TArrayView<VValue> NamedArgVals={},bool bRequireConcreteEffectToken=true)
```

AST · строки 6177–6235

```
6179 Если (VNativeProcedure* NativeProcedure = Function.Procedure.Get().DynamicCast<VNativeProcedure>())
6181   Возвращает NativeProcedure->Thunk(Context, Self, IncomingArguments)
6183 Объявляет — VProcedure& Procedure = Function.Procedure.Get().StaticCast<VProcedure>();
6185 Объявляет — VRestValue ReturnSlot(0);
6189 Вызывает ReturnSlot.Get(Context)
6191 Объявляет — VFunction::Args Arguments = MoveTemp(IncomingArguments);
6193 Объявляет — FOp* CallerPC = &StopInterpreterSentry;
6194 Объявляет — VFrame* CallerFrame = nullptr;
6195 Объявляет — VFrame& Frame = MakeFrameForCallee( Context, CallerPC, CallerFrame, &ReturnSlot, Procedure, Self, Function.ParentScope.Get(), Arguments.Num(), NamedArgs, [&](uint32 Arg) { return Arguments[Arg]; }, [&](uint32 NamedArg) { return NamedArgVals[NamedArg]; });
6202 Объявляет — FNativeFrame* NativeFrame = Context.NativeFrame();
6203 Вызывает V_DIE_UNLESS(NativeFrame)
6205 Объявляет — FInterpreter Interpreter( Context, FExecutionState(Procedure.GetOpsBegin(), &Frame), NativeFrame->EffectToken, NativeFrame->FailureContext, NativeFrame->Task, NativeFrame->BatchedRefs);
6213 Объявляет — FOpResult::EKind Result = Interpreter.Execute();
6216 Если (bRequireConcreteEffectToken && !NativeFrame->EffectToken.IsPlaceholder())
6218   Вызывает V_DIE_IF(Interpreter.EffectToken.Get(Context).IsPlaceholder())
6220 Записывает в NativeFrame->EffectToken значение Interpreter.EffectToken.Get(Context)
6222 Если (ShouldTrace())
6224   Вызывает UE_LOGF(LogVerseVM, Display, "\n")
6227 Если (DoStats)
6229   Вызывает UE_LOGF(LogVerseVM, Display, "Num Transactions: %lf", TotalNumFailureContexts)
6230   Вызывает UE_LOGF(LogVerseVM, Display, "Num Reuses: %lf", NumReuses)
6231   Вызывает UE_LOGF(LogVerseVM, Display, "Hit rate: %lf", NumReuses / TotalNumFailureContexts)
6234 Возвращает {Result, Result == FOpResult::Return ? ReturnSlot.Get(Context) : VValue()}
```

<a id="sym-1249613"></a>

## Verse::FInterpreter::InvokeWithSelf::__anon84751cdb3702

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6198 · function

```
Verse::FInterpreter::InvokeWithSelf::__anon84751cdb3702(uint32 Arg)
```

Лямбда AST · строки 6198–6198

```
6198 Захват лямбды — [&]
6198 Возвращает Arguments[Arg]
```

<a id="sym-1249614"></a>

## Verse::FInterpreter::InvokeWithSelf::__anon84751cdb3802

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6199 · function

```
Verse::FInterpreter::InvokeWithSelf::__anon84751cdb3802(uint32 NamedArg)
```

Лямбда AST · строки 6199–6199

```
6199 Захват лямбды — [&]
6199 Возвращает NamedArgVals[NamedArg]
```

<a id="sym-1249615"></a>

## Verse::FInterpreter::Spawn

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6238 · function

```
FOpResult Verse::FInterpreter::Spawn(FRunningContext Context,TFunction F)
```

AST · строки 6238–6266

```
6240 Объявляет — FNativeFrame* NativeFrame = Context.NativeFrame();
6241 Вызывает V_DIE_UNLESS(NativeFrame)
6243 Объявляет — VTask* Task = &VTask::New(Context, &StopInterpreterSentry, VFrame::GlobalEmptyFrame.Get(), /*YieldTask*/ nullptr, /*Parent*/ nullptr);
6244 Вызывает Task->AddToTaskGroup(Context)
6246 Объявляет — VTask::FCallerSpec CallerSpec = VTask::MakeFrameForSpawn(Context);
6248 Объявляет — FOpResult::EKind Result = FOpResult::Return;
6250 Вызывает Task->Suspend(Context)
6251 Вызывает Task->SetResumePCTransactionally(CallerSpec.PC)
6252 Вызывает Task->ResumeFrame.SetTransactionally(Context, CallerSpec.Frame)
6253 Вызывает Task->ResumeSlot.SetTransactionally(Context, CallerSpec.ReturnSlot)
6255 Вызывает Context.PushNativeFrame( NativeFrame->FailureContext, Task, NativeFrame->BatchedRefs, NativeFrame->EffectToken, NativeFrame->Callee, CallerSpec.PC, CallerSpec.Frame, [&] { Result = F().Kind; })
6265 Возвращает {Result, *Task}
```

<a id="sym-1249616"></a>

## Verse::FInterpreter::Spawn::__anon84751cdb3902

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6263 · function

```
Verse::FInterpreter::Spawn::__anon84751cdb3902
```

Лямбда AST · строки 6263–6263

```
6263 Захват лямбды — [&]
6263 Записывает в Result значение F().Kind
```

<a id="sym-1249617"></a>

## Verse::FInterpreter::Spawn

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6268 · function

```
FOpResult Verse::FInterpreter::Spawn(FRunningContext Context,VFunction & Function,VFunction::Args && IncomingArguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,TArrayView<VValue> NamedArgVals)
```

AST · строки 6268–6338

```
6270 Объявляет — FNativeFrame* NativeFrame = Context.NativeFrame();
6271 Вызывает V_DIE_UNLESS(NativeFrame)
6273 Объявляет — VTask* Task = &VTask::New(Context, &StopInterpreterSentry, VFrame::GlobalEmptyFrame.Get(), /*YieldTask*/ nullptr, /*Parent*/ nullptr);
6274 Вызывает Task->AddToTaskGroup(Context)
6276 Объявляет — VTask::FCallerSpec CallerSpec = VTask::MakeFrameForSpawn(Context);
6278 Объявляет — VFunction::Args Arguments = MoveTemp(IncomingArguments);
6280 Объявляет — FOpResult::EKind Result = FOpResult::Return;
6281 Если (VProcedure* Procedure = Function.Procedure.Get().DynamicCast<VProcedure>())
6283   Объявляет — VFrame& Frame = MakeFrameForCallee( Context, CallerSpec.PC, CallerSpec.Frame, CallerSpec.ReturnSlot, *Procedure, Function.Self.Get(), Function.ParentScope.Get(), Arguments.Num(), NamedArgs, [&](uint32 Arg) { return Arguments[Arg]; }, [&](uint32 NamedArg) { return NamedArgVals[NamedArg]; });
6289   Объявляет — FInterpreter Interpreter( Context, FExecutionState(Procedure->GetOpsBegin(), &Frame), NativeFrame->EffectToken, NativeFrame->FailureContext, Task, NativeFrame->BatchedRefs);
6297   Записывает в Result значение Interpreter.Execute()
6300   Если (!NativeFrame->EffectToken.IsPlaceholder())
6302     Вызывает V_DIE_IF(Interpreter.EffectToken.Get(Context).IsPlaceholder())
6304   Записывает в NativeFrame->EffectToken значение Interpreter.EffectToken.Get(Context)
6306 Иначе
6306   Если (VNativeProcedure* NativeCallee = Function.Procedure.Get().DynamicCast<VNativeProcedure>())
6308     Вызывает V_DIE_IF(!NamedArgs.IsEmpty())
6310     Вызывает Task->Suspend(Context)
6311     Вызывает Task->SetResumePCTransactionally(CallerSpec.PC)
6312     Вызывает Task->ResumeFrame.SetTransactionally(Context, CallerSpec.Frame)
6313     Вызывает Task->ResumeSlot.SetTransactionally(Context, CallerSpec.ReturnSlot)
6315     Вызывает Context.PushNativeFrame( NativeFrame->FailureContext, Task, NativeFrame->BatchedRefs, NativeFrame->EffectToken, NativeCallee, CallerSpec.PC, CallerSpec.Frame, [&] { Result = NativeCallee->Thunk(Context, Function.Self.Get(), Arguments).Kind; })
6326 Если (ShouldTrace())
6328   Вызывает UE_LOGF(LogVerseVM, Display, "\n")
6337 Возвращает {Result, *Task}
```

<a id="sym-1249618"></a>

## Verse::FInterpreter::Spawn::__anon84751cdb3a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6286 · function

```
Verse::FInterpreter::Spawn::__anon84751cdb3a02(uint32 Arg)
```

Лямбда AST · строки 6286–6286

```
6286 Захват лямбды — [&]
6286 Возвращает Arguments[Arg]
```

<a id="sym-1249619"></a>

## Verse::FInterpreter::Spawn::__anon84751cdb3b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6287 · function

```
Verse::FInterpreter::Spawn::__anon84751cdb3b02(uint32 NamedArg)
```

Лямбда AST · строки 6287–6287

```
6287 Захват лямбды — [&]
6287 Возвращает NamedArgVals[NamedArg]
```

<a id="sym-1249620"></a>

## Verse::FInterpreter::Spawn::__anon84751cdb3c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6323 · function

```
Verse::FInterpreter::Spawn::__anon84751cdb3c02
```

Лямбда AST · строки 6323–6323

```
6323 Захват лямбды — [&]
6323 Записывает в Result значение NativeCallee->Thunk(Context, Function.Self.Get(), Arguments).Kind
```

<a id="sym-1249621"></a>

## Verse::FInterpreter::Resume

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6340 · function

```
FOpResult::EKind Verse::FInterpreter::Resume(FRunningContext Context,VValue ResumeArgument,VTask & Task,FOp * AwaitPC=nullptr)
```

AST · строки 6340–6406

```
6342 Объявляет — FNativeFrame* NativeFrame = Context.NativeFrame();
6343 Вызывает V_DIE_UNLESS(NativeFrame)
6345 Если (Task.Phase != VTask::EPhase::Active)
6347   Возвращает FOpResult::Return
6350 Если (ShouldTrace())
6352   Вызывает UE_LOGF(LogVerseVM, Display, "")
6353   Вызывает UE_LOGF(LogVerseVM, Display, "Resuming:")
6356 Вызывает checkSlow(Task.YieldFrame == VFrame::GlobalEmptyFrame.Get())
6357 Вызывает checkSlow(Task.YieldTask == nullptr)
6358 Вызывает Task.Resume(Context)
6359 Если (AwaitPC)
6361   Записывает в Task.AwaitPC значение AwaitPC
6364 Объявляет — FInterpreter Interpreter( Context, FExecutionState{Task.ResumePC, Task.ResumeFrame.Get()}, NativeFrame->EffectToken, NativeFrame->FailureContext, &Task, NativeFrame->BatchedRefs);
6372 Вызывает Task.ExecNativeDefer(Context)
6374 Объявляет — bool bExecute = true;
6375 Выбор ветви — switch (Interpreter.DefReturnSlotTrailed(Interpreter.FailureContext()->Trail, Task.ResumeSlot, ResumeArgument))
6377   Ветка ECompares::Eq
6378     Выходит из ближайшего цикла или switch — break;
6379   Ветка ECompares::Neq
6380     Вызывает Interpreter.Fail(*Interpreter.FailureContext())
6381     Записывает в bExecute значение Interpreter.UnwindIfNeeded()
6382     Выходит из ближайшего цикла или switch — break;
6383   Ветка ECompares::Undecidable
6384     Вызывает V_DIE("Undecidable unification")
6385   Ветка ECompares::RuntimeError
6386     Возвращает FOpResult::Error
6387   Ветка default
6388     Вызывает VERSE_UNREACHABLE()
6391 Объявляет — FOpResult::EKind Result = FOpResult::Return;
6392 Если (bExecute)
6394   Записывает в Result значение Interpreter.Execute()
6398 Если (!NativeFrame->EffectToken.IsPlaceholder())
6400   Вызывает V_DIE_IF(Interpreter.EffectToken.Get(Context).IsPlaceholder())
6402 Записывает в NativeFrame->EffectToken значение Interpreter.EffectToken.Get(Context)
6404 Вызывает V_DIE_IF(Result == FOpResult::Fail)
6405 Возвращает Result
```

<a id="sym-1249622"></a>

## Verse::FInterpreter::Unwind

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6408 · function

```
FOpResult::EKind Verse::FInterpreter::Unwind(FRunningContext Context,VTask & Task)
```

AST · строки 6408–6438

```
6410 Объявляет — FNativeFrame* NativeFrame = Context.NativeFrame();
6411 Вызывает V_DIE_UNLESS(NativeFrame)
6413 Вызывает V_DIE_UNLESS(Task.Phase == VTask::EPhase::CancelStarted && !Task.LastChild)
6415 Если (ShouldTrace())
6417   Вызывает UE_LOGF(LogVerseVM, Display, "")
6418   Вызывает UE_LOGF(LogVerseVM, Display, "Unwinding:")
6421 Вызывает Task.Resume(Context)
6423 Объявляет — FInterpreter Interpreter( Context, FExecutionState(Task.ResumePC, Task.ResumeFrame.Get()), NativeFrame->EffectToken, NativeFrame->FailureContext, &Task, NativeFrame->BatchedRefs);
6431 Вызывает Interpreter.BeginUnwind(Interpreter.State.PC)
6432 Объявляет — FOpResult::EKind Result = Interpreter.Execute();
6434 Записывает в NativeFrame->EffectToken значение Interpreter.EffectToken.Get(Context)
6436 Вызывает V_DIE_IF(Result == FOpResult::Fail)
6437 Возвращает Result
```

<a id="sym-1249623"></a>

## Verse::VFunction::InvokeWithSelf

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6441 · function

```
FOpResult Verse::VFunction::InvokeWithSelf(FRunningContext Context,VValue InSelf,Args && Arguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,TArrayView<VValue> NamedArgVals,bool bRequireConcreteEffectToken)
```

AST · строки 6441–6444

```
6443 Возвращает FInterpreter::InvokeWithSelf(Context, *this, InSelf, MoveTemp(Arguments), NamedArgs, NamedArgVals, bRequireConcreteEffectToken)
```

<a id="sym-1249624"></a>

## Verse::VFunction::InvokeWithSelf

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6446 · function

```
FOpResult Verse::VFunction::InvokeWithSelf(FRunningContext Context,VValue InSelf,VValue Argument,TWriteBarrier<VUniqueString> * NamedArg)
```

AST · строки 6446–6455

```
6448 Если (NamedArg)
6450   Объявляет — TArray<TWriteBarrier<VUniqueString>> NamedArgs{*NamedArg};
6451   Объявляет — Args NamedArgVals{Argument};
6452   Возвращает FInterpreter::InvokeWithSelf(Context, *this, InSelf, VFunction::Args{Argument}, NamedArgs, NamedArgVals)
6454 Возвращает FInterpreter::InvokeWithSelf(Context, *this, InSelf, VFunction::Args{Argument})
```

<a id="sym-1249625"></a>

## Verse::VFunction::Spawn

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6457 · function

```
FOpResult Verse::VFunction::Spawn(FRunningContext Context,Args && Arguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs,TArrayView<VValue> NamedArgVals)
```

AST · строки 6457–6460

```
6459 Возвращает FInterpreter::Spawn(Context, *this, MoveTemp(Arguments), NamedArgs, NamedArgVals)
```

<a id="sym-1249626"></a>

## Verse::VTask::Resume

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6462 · function

```
FOpResult::EKind Verse::VTask::Resume(FRunningContext Context,VValue ResumeArgument)
```

Возвращает результат FInterpreter::Resume с аргументами Context, ResumeArgument, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6462–6465

```
6464 Возвращает FInterpreter::Resume(Context, ResumeArgument, *this)
```

<a id="sym-1249627"></a>

## Verse::VTask::Unwind

Source/Runtime/CoreUObject/Private/VerseVM/VVMInterpreter.cpp, строка 6467 · function

```
FOpResult::EKind Verse::VTask::Unwind(FRunningContext Context)
```

Возвращает результат FInterpreter::Unwind с аргументами Context, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6467–6470

```
6469 Возвращает FInterpreter::Unwind(Context, *this)
```

<a id="sym-1249628"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 28 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VIntrinsics)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249629"></a>

## Verse::VIntrinsics::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 31 · function

```
void Verse::VIntrinsics::Initialize(FAllocationContext Context)
```

AST · строки 31–52

```
34 Объявляет — FUtf8StringView VersePackageName = "$BuiltIn";
35 Объявляет — FUtf8StringView RootPath = "/Verse.org/Verse";
36 Объявляет — VPackage& BuiltInPackage = VPackage::New(Context, VUniqueString::New(Context, VersePackageName), VUniqueString::New(Context, RootPath), 4);
37 Вызывает GlobalProgram->AddPackage(Context, BuiltInPackage.GetName(), BuiltInPackage)
41 Если (IsRunningCookCommandlet())
43   Вызывает BuiltInPackage.AssociatedUPackage.Set(Context, VValue(FindPackage(nullptr, TEXT("/Script/CoreUObject"))))
46 Объявляет — FPackageScope PackageScope = Context.SetCurrentPackage(&BuiltInPackage);
47 Вызывает BuiltInPackage.RecordCells(Context)
49 Вызывает GlobalProgram->AddIntrinsics(Context, VIntrinsics::New(Context, BuiltInPackage))
51 Вызывает NotifyScriptVersePackage(&BuiltInPackage)
```

<a id="sym-1249630"></a>

## Verse::VIntrinsics::VIntrinsics

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 54 · function

```
Verse::VIntrinsics::VIntrinsics(FAllocationContext Context,VPackage & BuiltInPackage)
```

AST · строки 54–88

```
55 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context))
57 Объявляет — auto MakeFunction = [](FAllocationContext Context, uint32 NumPositionalParameters, VNativeProcedure::FThunkFn Thunk, FUtf8StringView QualifiedName) -> VFunction& { VNativeProcedure& NativeProcedure = VNativeProcedure::New(Context, NumPositionalParameters, Thunk, VUniqueString::New(Context, QualifiedName)); return VFunction::New(Context, NativeProcedure, GlobalFalse()); };
62 Вызывает Abs.Set(Context, MakeFunction(Context, 1, &AbsImpl, "(/Verse.org/Verse:)Abs"))
63 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)Abs:)Native"), *Abs)
65 Вызывает Ceil.Set(Context, MakeFunction(Context, 1, &CeilImpl, "(/Verse.org/Verse:)Ceil"))
66 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)Ceil:)Native"), *Ceil)
68 Вызывает Floor.Set(Context, MakeFunction(Context, 1, &FloorImpl, "(/Verse.org/Verse:)Floor"))
69 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)Floor:)Native"), *Floor)
71 Вызывает ConcatenateMaps.Set(Context, MakeFunction(Context, 2, &ConcatenateMapsImpl, "(/Verse.org/Verse:)ConcatenateMaps"))
72 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)ConcatenateMaps:)Native"), *ConcatenateMaps)
74 Вызывает WeakMapType.Set(Context, MakeFunction(Context, 1, &WeakMapTypeImpl, "(/Verse.org/Verse:)weak_map"))
75 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)weak_map:)Native"), *WeakMapType)
77 Вызывает FitsInPlayerMap.Set(Context, MakeFunction(Context, 1, &FitsInPlayerMapImpl, "(/Verse.org/Verse:)FitsInPlayerMap"))
78 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)FitsInPlayerMap:)Native"), *FitsInPlayerMap)
80 Вызывает MakePersistentMap.Set(Context, MakeFunction(Context, 5, &MakePersistentMapImpl, "(/Verse.org/Verse:)MakePersistentMap"))
81 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)MakePersistentMap:)Native"), *MakePersistentMap)
83 Вызывает MakeSessionVar.Set(Context, MakeFunction(Context, 1, &MakeSessionVarImpl, "(/Verse.org/Verse:)MakeSessionVar"))
84 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)MakeSessionVar:)Native"), *MakeSessionVar)
86 Вызывает NotifyPersistentMapMutation.Set(Context, MakeFunction(Context, 3, &NotifyPersistentMapMutationImpl, "(/Verse.org/Verse:)NotifyPersistentMapMutation"))
87 Вызывает BuiltInPackage.AddDefinition(Context, VUniqueString::New(Context, "(/Verse.org/Verse/(/Verse.org/Verse:)NotifyPersistentMapMutation:)Native"), *NotifyPersistentMapMutation)
```

<a id="sym-1249631"></a>

## Verse::VIntrinsics::VIntrinsics::__anon9e76f8cd0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 57 · function

```
VFunction & Verse::VIntrinsics::VIntrinsics::__anon9e76f8cd0102(FAllocationContext Context, uint32 NumPositionalParameters, VNativeProcedure::FThunkFn Thunk, FUtf8StringView QualifiedName)
```

Лямбда AST · строки 57–60

```
57 Захват лямбды — []
58 Объявляет — VNativeProcedure& NativeProcedure = VNativeProcedure::New(Context, NumPositionalParameters, Thunk, VUniqueString::New(Context, QualifiedName));
59 Возвращает VFunction::New(Context, NativeProcedure, GlobalFalse())
```

<a id="sym-1249632"></a>

## Verse::VIntrinsics::AbsImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 90 · function

```
FNativeCallResult Verse::VIntrinsics::AbsImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 90–97

```
92 Вызывает checkSlow(Arguments.Num() == 1)
93 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
94 Вызывает V_RETURN(Arguments[0].IsFloat() ? VValue(VFloat(FMath::Abs(Arguments[0].AsFloat().AsDouble()))) : VValue(VInt::Abs(Context, VInt(Arguments[0]))))
```

<a id="sym-1249633"></a>

## Verse::VIntrinsics::CeilImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 99 · function

```
FNativeCallResult Verse::VIntrinsics::CeilImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 99–105

```
101 Вызывает checkSlow(Arguments.Num() == 1)
102 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
103 Объявляет — VRational& Argument = Arguments[0].StaticCast<VRational>();
104 Вызывает V_RETURN(Argument.Ceil(Context))
```

<a id="sym-1249634"></a>

## Verse::VIntrinsics::FloorImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 107 · function

```
FNativeCallResult Verse::VIntrinsics::FloorImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 107–113

```
109 Вызывает checkSlow(Arguments.Num() == 1)
110 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
111 Объявляет — VRational& Argument = Arguments[0].StaticCast<VRational>();
112 Вызывает V_RETURN(Argument.Floor(Context))
```

<a id="sym-1249635"></a>

## Verse::VIntrinsics::ConcatenateMapsImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 115 · function

```
FNativeCallResult Verse::VIntrinsics::ConcatenateMapsImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 115–130

```
117 Вызывает checkSlow(Arguments.Num() == 2)
118 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
119 Вызывает V_REQUIRE_CONCRETE(Arguments[1])
120 Объявляет — VMap& Lhs = Arguments[0].StaticCast<VMap>();
121 Объявляет — VMap& Rhs = Arguments[1].StaticCast<VMap>();
122 Вызывает V_RETURN(VMapBase::New<VMap>(Context, Lhs.Num() + Rhs.Num(), [&](int32 I) { if (I < Lhs.Num()) { return TPair<VValue, VValue>{Lhs.GetKey(I), Lhs.GetValue(I)}; } checkSlow(I >= Lhs.Num()); return TPair<VValue, VValue>{Rhs.GetKey(I - Lhs.Num()), Rhs.GetValue(I - Lhs.Num())}; }))
```

<a id="sym-1249636"></a>

## Verse::VIntrinsics::ConcatenateMapsImpl::__anon9e76f8cd0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 122 · function

```
Verse::VIntrinsics::ConcatenateMapsImpl::__anon9e76f8cd0202(int32 I)
```

Лямбда AST · строки 122–129

```
122 Захват лямбды — [&]
123 Если (I < Lhs.Num())
125   Возвращает TPair<VValue, VValue>{Lhs.GetKey(I), Lhs.GetValue(I)}
127 Вызывает checkSlow(I >= Lhs.Num())
128 Возвращает TPair<VValue, VValue>{Rhs.GetKey(I - Lhs.Num()), Rhs.GetValue(I - Lhs.Num())}
```

<a id="sym-1249637"></a>

## Verse::VIntrinsics::WeakMapTypeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 132 · function

```
FNativeCallResult Verse::VIntrinsics::WeakMapTypeImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 132–138

```
134 Вызывает checkSlow(Arguments.Num() == 1)
135 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
136 Объявляет — VArray& MapType = Arguments[0].StaticCast<VArray>();
137 Вызывает V_RETURN(VWeakMapType::New(Context, MapType.GetValue(0), MapType.GetValue(1)))
```

<a id="sym-1249638"></a>

## Verse::VIntrinsics::FitsInPlayerMapImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 140 · function

```
FNativeCallResult Verse::VIntrinsics::FitsInPlayerMapImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 140–146

```
142 Вызывает checkSlow(Arguments.Num() == 1)
143 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
144 Вызывает V_FAIL_UNLESS(VerseVM::GetEngineEnvironment()->FitsInPlayerMap(Arguments[0]))
145 Вызывает V_RETURN(VValue())
```

<a id="sym-1249639"></a>

## Verse::VIntrinsics::MakePersistentMapImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 148 · function

```
FNativeCallResult Verse::VIntrinsics::MakePersistentMapImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 148–166

```
150 Вызывает checkSlow(Arguments.Num() == 5)
151 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
152 Вызывает V_REQUIRE_CONCRETE(Arguments[1])
153 Вызывает V_REQUIRE_CONCRETE(Arguments[2])
154 Вызывает V_REQUIRE_CONCRETE(Arguments[3])
155 Вызывает V_REQUIRE_CONCRETE(Arguments[4])
157 Объявляет — VRef& Out = Arguments[0].StaticCast<VRef>();
158 Объявляет — FString Path = FString(Arguments[1].StaticCast<VUniqueString>().AsStringView());
159 Объявляет — FString RelativePath = FString(Arguments[2].StaticCast<VUniqueString>().AsStringView());
160 Объявляет — EPersistenceExternalAccess ExternalAccess = static_cast<EPersistenceExternalAccess>(Arguments[3].AsInt32());
161 Объявляет — UObject* Outer = FInstantiationScope::Context.Outer;
162 Объявляет — VValue ValueType = Arguments[4];
163 Вызывает Out.SetNonTransactionally(Context, VPersistentMap::Register(Context, ::MoveTemp(Path), ::MoveTemp(RelativePath), ExternalAccess, Outer, ValueType))
165 Вызывает V_RETURN(VValue())
```

<a id="sym-1249640"></a>

## Verse::VIntrinsics::MakeSessionVarImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 168 · function

```
FNativeCallResult Verse::VIntrinsics::MakeSessionVarImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 168–177

```
170 Вызывает checkSlow(Arguments.Num() == 1)
171 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
173 Объявляет — VRef& SessionVar = Arguments[0].StaticCast<VRef>();
174 Вызывает FSession::GetSession().AddSessionMap(Context, SessionVar)
176 Вызывает V_RETURN(VValue())
```

<a id="sym-1249641"></a>

## Verse::VIntrinsics::NotifyPersistentMapMutationImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 179 · function

```
FNativeCallResult Verse::VIntrinsics::NotifyPersistentMapMutationImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

AST · строки 179–191

```
181 Вызывает checkSlow(Arguments.Num() == 3)
182 Вызывает V_REQUIRE_CONCRETE(Arguments[0])
183 Вызывает V_REQUIRE_CONCRETE(Arguments[1])
184 Вызывает V_REQUIRE_CONCRETE(Arguments[2])
186 Если (VPersistentMap* Map = Arguments[0].DynamicCast<VPersistentMap>())
188   Вызывает Map->NotifyKeyUpdate(Context, Arguments[1], Arguments[2])
190 Вызывает V_RETURN(VValue())
```

<a id="sym-1249642"></a>

## Verse::VIntrinsics::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMIntrinsics.cpp, строка 194 · function

```
void Verse::VIntrinsics::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 194–205

```
196 Вызывает Visitor.Visit(Abs, TEXT("Abs"))
197 Вызывает Visitor.Visit(Ceil, TEXT("Ceil"))
198 Вызывает Visitor.Visit(Floor, TEXT("Floor"))
199 Вызывает Visitor.Visit(ConcatenateMaps, TEXT("ConcatenateMaps"))
200 Вызывает Visitor.Visit(WeakMapType, TEXT("WeakMapType"))
201 Вызывает Visitor.Visit(FitsInPlayerMap, TEXT("FitsInPlayerMap"))
202 Вызывает Visitor.Visit(MakePersistentMap, TEXT("MakePersistentMap"))
203 Вызывает Visitor.Visit(MakeSessionVar, TEXT("MakeSessionVar"))
204 Вызывает Visitor.Visit(NotifyPersistentMapMutation, TEXT("NotifyPersistentMapMutation"))
```

<a id="sym-1249643"></a>

## Verse::Int64ToJson

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 28 · function

```
TSharedRef<FJsonValue> Verse::Int64ToJson(int64 Arg)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FJsonValueNumberString>(LexToString(Arg))
```

<a id="sym-1249644"></a>

## Verse::TryGetInt64

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 33 · function

```
bool Verse::TryGetInt64(const FJsonValue & JsonValue,int64 & Int64Value)
```

AST · строки 33–60

```
35 Если (JsonValue.TryGetNumber(Int64Value))
37   Возвращает true
42 Объявляет — double DoubleValue;
43 Если (!JsonValue.TryGetNumber(DoubleValue))
45   Возвращает false
47 Если (int64 MinInt64Value = std::numeric_limits<std::int64_t>::min(); DoubleValue < static_cast<double>(MinInt64Value))
49   Записывает в Int64Value значение MinInt64Value
51 Иначе
51   Если (int64 MaxInt64Value = std::numeric_limits<int64>::max(); DoubleValue >= static_cast<double>(MaxInt64Value))
53     Записывает в Int64Value значение MaxInt64Value
55   Иначе
57     Записывает в Int64Value значение static_cast<int64>(DoubleValue)
59 Возвращает true
```

<a id="sym-1249645"></a>

## Verse::Wrap

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 62 · function

```
TSharedPtr<FJsonValue> Verse::Wrap(const TSharedPtr<FJsonValue> & Value,EValueJSONFormat Format)
```

AST · строки 62–69

```
64 Если (Format != EValueJSONFormat::Persistence)
66   Возвращает Value
68 Возвращает Wrap(Value)
```

<a id="sym-1249646"></a>

## Verse::Wrap

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 71 · function

```
TSharedPtr<FJsonValue> Verse::Wrap(const TSharedPtr<FJsonValue> & Value)
```

AST · строки 71–76

```
73 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
74 Вызывает Object->SetField(TEXT(""), Value)
75 Возвращает MakeShared<FJsonValueObject>(::MoveTemp(Object))
```

<a id="sym-1249647"></a>

## Verse::Unwrap

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 78 · function

```
TSharedPtr<FJsonValue> Verse::Unwrap(const TSharedPtr<FJsonValue> & Value,EValueJSONFormat Format)
```

AST · строки 78–85

```
80 Если (Format != EValueJSONFormat::Persistence)
82   Возвращает Value
84 Возвращает Unwrap(*Value)
```

<a id="sym-1249648"></a>

## Verse::Unwrap

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 87 · function

```
TSharedPtr<FJsonValue> Verse::Unwrap(const FJsonValue & Value)
```

AST · строки 87–99

```
89 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
90 Если (!Value.TryGetObject(JsonObject))
92   Возвращает nullptr
94 Если (auto It = (*JsonObject)->Values.CreateConstIterator(); It)
96   Возвращает It.Value()
98 Возвращает nullptr
```

<a id="sym-1249649"></a>

## Verse::VInt::ToJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 102 · function

```
TSharedPtr<FJsonValue> Verse::VInt::ToJSON(FAllocationContext Context,EValueJSONFormat Format) const
```

AST · строки 102–121

```
105 Если (IsInt64())
107   Возвращает Int64ToJson(AsInt64())
112 Если (Format == EValueJSONFormat::Persistence)
114   Вызывает RAISE_VERSE_RUNTIME_ERROR_CODE(ERuntimeDiagnostic::ErrRuntime_IntegerBoundsExceeded)
115   Возвращает nullptr
118 Объявляет — TUtf8StringBuilder<256> Builder;
119 Вызывает AppendDecimalToString(Builder, Context)
120 Возвращает MakeShared<FJsonValueNumberString>(FString(Builder))
```

<a id="sym-1249650"></a>

## Verse::VCell::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 123 · function

```
TSharedPtr<FJsonValue> Verse::VCell::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 123–126

```
125 Возвращает nullptr
```

<a id="sym-1249651"></a>

## Verse::VRestValue::ToJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 128 · function

```
TSharedPtr<FJsonValue> Verse::VRestValue::ToJSON(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs) const
```

AST · строки 128–131

```
130 Возвращает Value.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
```

<a id="sym-1249652"></a>

## Verse::VCell::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 133 · function

```
VValue Verse::VCell::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

AST · строки 133–137

```
135 Вызывает UE_LOGF(LogVerseVM, Warning, "Unsupported VCell type (%ls) calling FromJSON", *GetEmergentType()->CppClassInfo->DebugName())
136 Возвращает VValue()
```

<a id="sym-1249653"></a>

## Verse::ToJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 139 · function

```
TSharedPtr<FJsonValue> Verse::ToJSON(FRunningContext Context,VValue Value,EValueJSONFormat Format,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 139–143

```
141 Объявляет — TMap<const void*, EVisitState> VisitedObjects;
142 Возвращает Value.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
```

<a id="sym-1249654"></a>

## Verse::VCell::ToJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 145 · function

```
TSharedPtr<FJsonValue> Verse::VCell::ToJSON(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 145–162

```
147 Вызывает V_DIE_IF(IsA<VPlaceholder>())
148 Если (this == &GlobalFalse())
150   Возвращает MakeShared<FJsonValueBoolean>(false)
152 Если (this == &GlobalTrue())
154   Возвращает MakeShared<FJsonValueBoolean>(true)
156 Если (Format == EValueJSONFormat::Persistence && IsA<VType>() && !IsA<VOption>())
159   Возвращает nullptr
161 Возвращает GetEmergentType()->CppClassInfo->ToJSON(Context, this, Format, VisitedObjects, Callback, RecursionDepth, Defs)
```

<a id="sym-1249655"></a>

## Verse::VCell::FromJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 164 · function

```
VValue Verse::VCell::FromJSON(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 164–167

```
166 Возвращает GetEmergentType()->CppClassInfo->FromJSON(Context, this, JsonValue, Format, Callback)
```

<a id="sym-1249656"></a>

## Verse::IsVisiting

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 169 · function

```
bool Verse::IsVisiting(VValue Value,TMap<const void *,::Verse::EVisitState> & VisitedObjects)
```

AST · строки 169–181

```
171 Объявляет — EVisitState* VisitState = nullptr;
172 Если (Value.IsCellOfType<VClass>() || Value.IsCellOfType<VObject>())
174   Записывает в VisitState значение VisitedObjects.Find(Value.ExtractCell())
176 Если (Value.IsUObject())
178   Записывает в VisitState значение VisitedObjects.Find(Value.AsUObject())
180 Возвращает VisitState && *VisitState == EVisitState::Visiting
```

<a id="sym-1249657"></a>

## Verse::VValue::ToJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 183 · function

```
TSharedPtr<FJsonValue> Verse::VValue::ToJSON(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 183–237

```
185 Если (TSharedPtr<FJsonValue> Result = Callback(Context, *this, Format, VisitedObjects, RecursionDepth, Defs))
187   Возвращает Result
190 Если (IsVisiting(*this, VisitedObjects))
193   Возвращает nullptr
196 Если (IsInt())
198   Возвращает AsInt().ToJSON(Context, Format)
200 Если (IsCell())
202   Возвращает AsCell().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
204 Если (VRef* Ref = ExtractTransparentRef())
206   Возвращает Ref->ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
208 Если (IsUObject())
211   Возвращает MakeShared<FJsonValueString>(GetFullNameSafe(AsUObject()))
213 Если (IsPlaceholder())
215   Объявляет — VPlaceholder& Placeholder = AsPlaceholder();
216   Объявляет — VValue Root = Follow();
217   Если (Root.IsPlaceholder())
219     Возвращает nullptr
221   Возвращает Root.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
223 Если (IsFloat())
225   Возвращает MakeShared<FJsonValueNumber>(AsFloat().AsDouble())
227 Если (IsChar())
229   Возвращает Int64ToJson(AsChar())
231 Если (IsChar32())
234   Возвращает Int64ToJson(static_cast<int32>(AsChar32()))
236 Возвращает nullptr
```

<a id="sym-1249658"></a>

## Verse::VValue::FromJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 239 · function

```
VValue Verse::VValue::FromJSON(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 239–246

```
241 Если (IsCell())
243   Возвращает AsCell().FromJSON(Context, JsonValue, Format, Callback)
245 Возвращает VValue()
```

<a id="sym-1249659"></a>

## Verse::Persona::InjectLLMDescription

Source/Runtime/CoreUObject/Private/VerseVM/VVMJson.cpp, строка 249 · function

```
void Verse::Persona::InjectLLMDescription(const UStruct * DeclaredIn,FProperty * Property,FJsonObject & FieldObject)
```

AST · строки 249–276

```
251 Объявляет — const FVersePropertyMetadata* PropertyMetadata = nullptr;
252 Если (Property)
254   Если (const UVerseClass* VerseClass = Cast<UVerseClass>(DeclaredIn))
256     Записывает в PropertyMetadata значение VerseClass->PropertyMetadata.Find(Property)
258   Иначе
258     Если (const UVerseStruct* VerseStruct = Cast<UVerseStruct>(DeclaredIn))
260       Записывает в PropertyMetadata значение VerseStruct->PropertyMetadata.Find(Property)
264 Если (PropertyMetadata && !PropertyMetadata->LLMDescription.IsEmpty())
266   Объявляет — FString ExistingDescription;
267   Если (FieldObject.TryGetStringField(Persona::DescriptionString, ExistingDescription) && !ExistingDescription.IsEmpty())
269     Вызывает FieldObject.SetStringField(Persona::DescriptionString, ExistingDescription + TEXT(": ") + PropertyMetadata->LLMDescription)
271   Иначе
273     Вызывает FieldObject.SetStringField(Persona::DescriptionString, PropertyMetadata->LLMDescription)
```

<a id="sym-1249660"></a>

## Verse::AddLeakedObjectForLazyInitialization

Source/Runtime/CoreUObject/Private/VerseVM/VVMLazyInitialized.cpp, строка 14 · function

```
void Verse::AddLeakedObjectForLazyInitialization(void * Object)
```

AST · строки 14–19

```
16 Объявляет — using namespace UE;
17 Объявляет — TUniqueLock Lock(GLeakedObjectsForLazyInitializedMutex);
18 Вызывает GLeakedObjectsForLazyInitialized.Push(Object)
```

<a id="sym-1249661"></a>

## Verse::FLocalAllocator::~FLocalAllocator

Source/Runtime/CoreUObject/Private/VerseVM/VVMLocalAllocator.cpp, строка 11 · function

```
Verse::FLocalAllocator::~FLocalAllocator()
```

Передаёт управление V_DIE_IF_MSG с аргументами bGTrue, "Should never destruct Verse local allocators". Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает V_DIE_IF_MSG(bGTrue, "Should never destruct Verse local allocators")
```

<a id="sym-1249662"></a>

## Verse::FLocalAllocator::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMLocalAllocator.cpp, строка 16 · function

```
void Verse::FLocalAllocator::Initialize(FSubspace * Subspace,size_t Size)
```

AST · строки 16–19

```
18 Вызывает verse_local_allocator_construct(reinterpret_cast<pas_local_allocator*>(this), reinterpret_cast<pas_heap*>(Subspace), Size, sizeof(FLocalAllocator))
```

<a id="sym-1249663"></a>

## Verse::FLocalAllocator::Stop

Source/Runtime/CoreUObject/Private/VerseVM/VVMLocalAllocator.cpp, строка 21 · function

```
void Verse::FLocalAllocator::Stop()
```

AST · строки 21–24

```
23 Вызывает verse_local_allocator_stop(reinterpret_cast<pas_local_allocator*>(this))
```

<a id="sym-1249664"></a>

## Verse::FLocalAllocator::Allocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMLocalAllocator.cpp, строка 26 · function

```
std::byte * Verse::FLocalAllocator::Allocate()
```

AST · строки 26–29

```
28 Возвращает static_cast<std::byte*>(verse_local_allocator_allocate(reinterpret_cast<pas_local_allocator*>(this)))
```

<a id="sym-1249665"></a>

## Verse::FLocalAllocator::TryAllocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMLocalAllocator.cpp, строка 31 · function

```
std::byte * Verse::FLocalAllocator::TryAllocate()
```

AST · строки 31–34

```
33 Возвращает static_cast<std::byte*>(verse_local_allocator_try_allocate(reinterpret_cast<pas_local_allocator*>(this)))
```

<a id="sym-1249666"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/VerseVM/VVMLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogVerseVM)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1249667"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/VerseVM/VVMLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogVerseGC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1249668"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 28 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VMapBase)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249669"></a>

## Verse::VMapBase::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 31 · function

```
void Verse::VMapBase::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 31–44

```
33 Объявляет — FCellUniqueLock Lock(Mutex);
35 Вызывает Visitor.VisitAux(Data.Get().GetPtr(), TEXT("Data"))
36 Вызывает Visitor.VisitAux(SequenceData.Get().GetPtr(), TEXT("SequenceData"))
39 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
41   Объявляет — PairType& Pair = GetPairTable()[GetSequenceTable()[Index]];
42   Вызывает Visitor.Visit(Pair, TEXT(""))
```

<a id="sym-1249670"></a>

## Verse::VMapBase::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 46 · function

```
ECompares Verse::VMapBase::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 46–75

```
48 Если (!Other->IsA<VMapBase>())
50   Возвращает ECompares::Neq
53 Объявляет — VMapBase& OtherMap = Other->StaticCast<VMapBase>();
54 Если (Num() != OtherMap.Num())
56   Возвращает ECompares::Neq
59 Цикл — for (int32 i = 0; i < Num(); ++i)
61   Объявляет — VValue K0 = GetKey(i);
62   Объявляет — VValue K1 = OtherMap.GetKey(i);
63   Объявляет — VValue V0 = GetValue(i);
64   Объявляет — VValue V1 = OtherMap.GetValue(i);
65   Если (ECompares CmpKey = VValue::Equal(Context, K0, K1, HandlePlaceholder); CmpKey != ECompares::Eq)
67     Возвращает CmpKey
69   Если (ECompares CmpVal = VValue::Equal(Context, V0, V1, HandlePlaceholder); CmpVal != ECompares::Eq)
71     Возвращает CmpVal
74 Возвращает ECompares::Eq
```

<a id="sym-1249671"></a>

## Verse::VMapBase::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 77 · function

```
uint32 Verse::VMapBase::GetTypeHashImpl()
```

AST · строки 77–85

```
79 Объявляет — uint32 Result = 0;
80 Перебор — for (auto MapIt : *this)
82   Записывает в Result значение ::HashCombineFast(Result, ::HashCombineFast(GetTypeHash(MapIt.Key), GetTypeHash(MapIt.Value)))
84 Возвращает Result
```

<a id="sym-1249672"></a>

## Verse::VMapBase::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 87 · function

```
void Verse::VMapBase::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 87–96

```
89 Вызывает Visitor.VisitMap([this, &Visitor] { for (TPair<VValue, VValue> Pair : *this) { Visitor.Visit(Pair.Key, "Key"); Visitor.Visit(Pair.Value, "Value"); } })
```

<a id="sym-1249673"></a>

## Verse::VMapBase::VisitMembersImpl::__anond83338650102

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 89 · function

```
Verse::VMapBase::VisitMembersImpl::__anond83338650102
```

Лямбда AST · строки 89–95

```
89 Захват лямбды — [this, &Visitor]
90 Перебор — for (TPair<VValue, VValue> Pair : *this)
92   Вызывает Visitor.Visit(Pair.Key, "Key")
93   Вызывает Visitor.Visit(Pair.Value, "Value")
```

<a id="sym-1249674"></a>

## Verse::VMapBase::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 98 · function

```
void Verse::VMapBase::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 98–120

```
100 Если (!IsCellFormat(Format))
102   Операция — Builder << UTF8TEXT("map{")
105 Объявляет — FUtf8StringView Separator = UTF8TEXT("");
106 Перебор — for (TPair<VValue, VValue> Pair : *this)
108   Операция — Builder << Separator
109   Записывает в Separator значение UTF8TEXT(", ")
111   Вызывает Pair.Key.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
112   Операция — Builder << UTF8TEXT(" => ")
113   Вызывает Pair.Value.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
116 Если (!IsCellFormat(Format))
118   Операция — Builder << UTF8TEXT("}")
```

<a id="sym-1249675"></a>

## Verse::VMapBase::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 122 · function

```
TSharedPtr<FJsonValue> Verse::VMapBase::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 122–147

```
124 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
125 Вызывает Array.Reserve(Num())
126 Объявляет — FString KeyString = Format == EValueJSONFormat::Persistence ? Persistence::KeyKey : TEXT("Key");
127 Объявляет — FString ValueString = Format == EValueJSONFormat::Persistence ? Persistence::ValueKey : TEXT("Value");
128 Перебор — for (auto&& [Key, Value] : *this)
130   Объявляет — TSharedPtr<FJsonValue> JsonKey = Key.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
131   Если (!JsonKey)
133     Возвращает nullptr
135   Объявляет — TSharedPtr<FJsonValue> JsonValue = Value.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
136   Если (!JsonValue)
138     Возвращает nullptr
140   Объявляет — TSharedRef<FJsonObject> Entry = MakeShared<FJsonObject>();
142   Вызывает Entry->SetField(KeyString, Wrap(::MoveTemp(JsonKey), Format))
143   Вызывает Entry->SetField(ValueString, Wrap(::MoveTemp(JsonValue), Format))
144   Вызывает Array.Add(MakeShared<FJsonValueObject>(::MoveTemp(Entry)))
146 Возвращает MakeShared<FJsonValueArray>(::MoveTemp(Array))
```

<a id="sym-1249676"></a>

## Verse::VMapBase::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 149 · function

```
void Verse::VMapBase::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 149–176

```
151 Если (Visitor.IsLoading())
153   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
155   Объявляет — int32 ScratchNumElements = 0;
156   Вызывает Visitor.Visit(ScratchNumElements, TEXT("NumElements"))
157   Вызывает Visitor.VisitArray(TEXT("Elements"), [this, Context, &Visitor, ScratchNumElements] { FCellUniqueLock Lock(Mutex); Reserve(Context, ScratchNumElements * 2); for (uint64 I = 0; I < ScratchNumElements; ++I) { TPair<VValue, VValue> Pair; Visitor.Visit(Pair, TEXT("")); uint32 KeyHash = GetTypeHash(Pair.Key); AddWithoutLocking(Context, KeyHash, Pair.Key, Pair.Value); } })
171 Иначе
173   Вызывает Visitor.Visit(NumElements, TEXT("NumElements"))
174   Вызывает Visitor.Visit(begin(), end(), TEXT("Elements"))
```

<a id="sym-1249677"></a>

## Verse::VMapBase::SerializeImpl::__anond83338650202

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 157 · function

```
Verse::VMapBase::SerializeImpl::__anond83338650202
```

Лямбда AST · строки 157–169

```
157 Захват лямбды — [this, Context, &Visitor, ScratchNumElements]
158 Объявляет — FCellUniqueLock Lock(Mutex);
160 Вызывает Reserve(Context, ScratchNumElements * 2)
161 Цикл — for (uint64 I = 0; I < ScratchNumElements; ++I)
163   Объявляет — TPair<VValue, VValue> Pair;
164   Вызывает Visitor.Visit(Pair, TEXT(""))
166   Объявляет — uint32 KeyHash = GetTypeHash(Pair.Key);
167   Вызывает AddWithoutLocking(Context, KeyHash, Pair.Key, Pair.Value)
```

<a id="sym-1249678"></a>

## Verse::FindInPairDataByHashWithSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 178 · function

```
AUTORTFM_DISABLE VValue Verse::FindInPairDataByHashWithSlot(FAllocationContext Context,VMapBase::PairType * PairData,uint32 Capacity,uint32 Hash,VValue Key,uint32 * OutSlot)
```

AST · строки 178–195

```
180 Вызывает check(Capacity > 0)
181 Объявляет — uint32 HashMask = Capacity - 1;
182 Объявляет — uint32 Slot = Hash & HashMask;
183 Объявляет — uint32 LoopCount = 0;
184 Цикл с условием — while (!PairData[Slot].Key.Get().IsUninitialized() && LoopCount++ < Capacity)
186   Если (ECompares Cmp = VValue::Equal(Context, PairData[Slot].Key.Get(), Key, [](VValue Left, VValue Right) {}); Cmp == ECompares::Eq)
188     Записывает в *OutSlot значение Slot
189     Возвращает PairData[Slot].Value.Get()
191   Записывает в Slot значение (Slot + 1) & HashMask
193 Записывает в *OutSlot значение Slot
194 Возвращает VValue()
```

<a id="sym-1249679"></a>

## Verse::FindInPairDataByHashWithSlot::__anond83338650302

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 186 · function

```
Verse::FindInPairDataByHashWithSlot::__anond83338650302(VValue Left, VValue Right)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Пустое тело функции.
```

<a id="sym-1249680"></a>

## Verse::VMapBase::FindByHashWithSlot

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 197 · function

```
VValue Verse::VMapBase::FindByHashWithSlot(FAllocationContext Context,uint32 Hash,VValue Key,uint32 * OutSlot)
```

AST · строки 197–200

```
199 Возвращает FindInPairDataByHashWithSlot(Context, GetPairTable(), Capacity, Hash, Key, OutSlot)
```

<a id="sym-1249681"></a>

## Verse::VMapBase::Reserve

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 202 · function

```
void Verse::VMapBase::Reserve(FAllocationContext Context,uint32 InCapacity)
```

AST · строки 202–242

```
204 Объявляет — uint32 NewCapacity = FMath::RoundUpToPowerOfTwo(InCapacity < 8 ? 8 : InCapacity);
205 Если (NewCapacity <= Capacity)
207   Завершает вызов без значения
209 Объявляет — TAux<PairType> NewData = TAux<PairType>(Context.AllocateAuxCell(GetPairTableSizeForCapacity(NewCapacity)));
210 Объявляет — TAux<SequenceType> NewSequenceData = TAux<SequenceType>(Context.AllocateAuxCell(GetSequenceTableSizeForCapacity(NewCapacity)));
212 Вызывает FMemory::Memzero(NewData.GetPtr(), GetPairTableSizeForCapacity(NewCapacity))
214 Если (Data)
216   Объявляет — PairType* OldPairTable = GetPairTable();
217   Объявляет — SequenceType* OldSequenceTable = GetSequenceTable();
219   Объявляет — PairType* NewPairTable = static_cast<PairType*>(NewData.GetPtr());
220   Объявляет — SequenceType* NewSequenceTable = static_cast<SequenceType*>(NewSequenceData.GetPtr());
222   Объявляет — int32 NumElementsInsertedIntoNewData = 0;
224   Цикл — for (int32 ElemIdx = 0; ElemIdx < NumElements; ++ElemIdx)
226     Объявляет — PairType* OldPair = OldPairTable + OldSequenceTable[ElemIdx];
227     Объявляет — uint32 NewSlot;
228     Объявляет — VValue ExistingValInNewTable = FindInPairDataByHashWithSlot(Context, NewPairTable, NewCapacity, GetTypeHash(OldPair->Key), OldPair->Key.Get(), &NewSlot);
229     Вызывает check(ExistingValInNewTable.IsUninitialized())
230     Цикл с условием — while (!NewPairTable[NewSlot].Key.Get().IsUninitialized())
232       Записывает в NewSlot значение (NewSlot + 1) & (NewCapacity - 1)
234     Записывает в NewPairTable[NewSlot] значение {OldPair->Key, OldPair->Value}
235     Записывает в NewSequenceTable[NumElementsInsertedIntoNewData++] значение NewSlot
239 Вызывает Data.Set(Context, NewData)
240 Вызывает SequenceData.Set(Context, NewSequenceData)
241 Записывает в Capacity значение NewCapacity
```

<a id="sym-1249682"></a>

## Verse::VMapBase::AddWithoutLocking

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 244 · function

```
TPair<uint32,bool> Verse::VMapBase::AddWithoutLocking(FAllocationContext Context,uint32 KeyHash,VValue Key,VValue Value,bool bTransactional)
```

AST · строки 244–329

```
246 Вызывает checkSlow(!Key.IsUninitialized())
247 Вызывает checkSlow(!Value.IsUninitialized())
249 Объявляет — bool bGrewCapacity = false;
250 Объявляет — uint32 OldCapacity;
251 Объявляет — TAux<PairType> OldData;
252 Объявляет — TAux<SequenceType> OldSequenceData;
254 Если (2 * NumElements >= Capacity)
256   Если (bTransactional)
258     Записывает в bGrewCapacity значение true
259     Записывает в OldCapacity значение Capacity
260     Записывает в OldData значение Data.Get()
261     Записывает в OldSequenceData значение SequenceData.Get()
264   Вызывает Reserve(Context, Capacity * 2)
267 Объявляет — bool bAddedNewEntry = false;
269 Объявляет — uint32 Slot;
270 Объявляет — VValue ExistingVal = FindByHashWithSlot(Context, KeyHash, Key, &Slot);
272 Если (ExistingVal.IsUninitialized())
274   Записывает в GetSequenceTable()[NumElements++] значение Slot
275   Записывает в bAddedNewEntry значение true
278 Если (ExistingVal != Value)
280   Объявляет — PairType* PairTable = GetPairTable();
281   Вызывает checkSlow(PairTable[Slot].Key.Get().IsUninitialized() || ECompares::Eq == VValue::Equal(Context, PairTable[Slot].Key.Get(), Key, [](VValue R, VValue L) {}))
285   Если (bTransactional)
287     Вызывает PairTable[Slot].Get<0>().SetTransactionally(Context, Key)
288     Вызывает PairTable[Slot].Get<1>().SetTransactionally(Context, Value)
290   Иначе
292     Вызывает PairTable[Slot].Get<0>().Set(Context, Key)
293     Вызывает PairTable[Slot].Get<1>().Set(Context, Value)
297 Если (bTransactional && (bGrewCapacity || bAddedNewEntry))
299   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([this, bAddedNewEntry, bGrewCapacity, OldCapacity, OldData, OldSequenceData] { // TODO: Check that `this` always lives long enough! AutoRTFM::OnAbort([this, bAddedNewEntry, bGrewCapacity, OldCapacity, OldData, OldSequenceData] { // It's safe to do this in a different critical section to reverting the // stores to key/value because the pair table is zero initialized. The // GC is guaranteed to visit valid VValues even if we race with it. It // might see uninitialized, the new value, or the old value -- all which // are valid VValues. FCellUniqueLock Lock(Mutex); if (bAddedNewEntry) { --NumElements; } if (bGrewCapacity) { FRunningContext CurrentContext = FRunningContext(FRunningContextPromise()); Capacity = OldCapacity; Data.Set(CurrentContext, OldData); SequenceData.Set(CurrentContext, OldSequenceData); } }); });
324   Вызывает check(AutoRTFM::ETransactionStatus::Executing == Status)
327 Объявляет — bool bReplacedExistingEntry = !bAddedNewEntry;
328 Возвращает {Slot, bReplacedExistingEntry}
```

<a id="sym-1249683"></a>

## Verse::VMapBase::AddWithoutLocking::__anond83338650402

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 281 · function

```
Verse::VMapBase::AddWithoutLocking::__anond83338650402(VValue R, VValue L)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Пустое тело функции.
```

<a id="sym-1249684"></a>

## Verse::VMapBase::AddWithoutLocking::__anond83338650502

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 299 · function

```
Verse::VMapBase::AddWithoutLocking::__anond83338650502
```

Лямбда AST · строки 299–322

```
299 Захват лямбды — [this, bAddedNewEntry, bGrewCapacity, OldCapacity, OldData, OldSequenceData]
301 Вызывает AutoRTFM::OnAbort([this, bAddedNewEntry, bGrewCapacity, OldCapacity, OldData, OldSequenceData] { // It's safe to do this in a different critical section to reverting the // stores to key/value because the pair table is zero initialized. The // GC is guaranteed to visit valid VValues even if we race with it. It // might see uninitialized, the new value, or the old value -- all which // are valid VValues. FCellUniqueLock Lock(Mutex); if (bAddedNewEntry) { --NumElements; } if (bGrewCapacity) { FRunningContext CurrentContext = FRunningContext(FRunningContextPromise()); Capacity = OldCapacity; Data.Set(CurrentContext, OldData); SequenceData.Set(CurrentContext, OldSequenceData); } })
```

<a id="sym-1249685"></a>

## Verse::VMapBase::AddWithoutLocking::__anond83338650502::__anond83338650602

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 301 · function

```
Verse::VMapBase::AddWithoutLocking::__anond83338650502::__anond83338650602
```

Лямбда AST · строки 301–321

```
301 Захват лямбды — [this, bAddedNewEntry, bGrewCapacity, OldCapacity, OldData, OldSequenceData]
307 Объявляет — FCellUniqueLock Lock(Mutex);
309 Если (bAddedNewEntry)
311   Операция — --NumElements
314 Если (bGrewCapacity)
316   Объявляет — FRunningContext CurrentContext = FRunningContext(FRunningContextPromise());
317   Записывает в Capacity значение OldCapacity
318   Вызывает Data.Set(CurrentContext, OldData)
319   Вызывает SequenceData.Set(CurrentContext, OldSequenceData)
```

<a id="sym-1249686"></a>

## Verse::VMapBase::ForEachImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 332 · function

```
void Verse::VMapBase::ForEachImpl(FunctionType F)
```

AST · строки 332–340

```
334 Объявляет — PairType* PairTable = GetPairTable();
335 Объявляет — SequenceType* SequenceTable = GetSequenceTable();
336 Цикл — for (uint32 I = 0, Last = NumElements; I != Last; ++I)
338   Вызывает F(PairTable[SequenceTable[I]])
```

<a id="sym-1249687"></a>

## Verse::VMapBase::ForEach

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 343 · function

```
void Verse::VMapBase::ForEach(FunctionType F)
```

AST · строки 343–348

```
345 Вызывает ForEachImpl([&](PairType& Pair) { F(Pair.Key.Get(), Pair.Value.Get()); })
```

<a id="sym-1249688"></a>

## Verse::VMapBase::ForEach::__anond83338650702

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 345 · function

```
Verse::VMapBase::ForEach::__anond83338650702(PairType& Pair)
```

Лямбда AST · строки 345–347

```
345 Захват лямбды — [&]
346 Вызывает F(Pair.Key.Get(), Pair.Value.Get())
```

<a id="sym-1249689"></a>

## Verse::VMapBase::TraverseImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 351 · function

```
MapType & Verse::VMapBase::TraverseImpl(FAllocationContext Context,FunctionType F)
```

Границы Ctags · строки 351–359

```
353 Объявляет — MapType& Result = VMapBase::New<MapType>(Context, Num());
354 Вызывает ForEachImpl([&](PairType& Pair) { VValue Key = Pair.Key.Get(); Result.AddWithoutLocking(Context, GetTypeHash(Key), Key, F(Pair)); })
358 Возвращает Result
```

<a id="sym-1249690"></a>

## Verse::VMapBase::TraverseImpl::__anond83338650802

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 354 · function

```
Verse::VMapBase::TraverseImpl::__anond83338650802(PairType& Pair)
```

Лямбда AST · строки 354–357

```
354 Захват лямбды — [&]
355 Объявляет — VValue Key = Pair.Key.Get();
356 Вызывает Result.AddWithoutLocking(Context, GetTypeHash(Key), Key, F(Pair))
```

<a id="sym-1249691"></a>

## Verse::VMapBase::Traverse

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 362 · function

```
MapType & Verse::VMapBase::Traverse(FAllocationContext Context,FunctionType F)
```

Границы Ctags · строки 362–367

```
364 Возвращает TraverseImpl<MapType>(Context, [&](PairType& Pair) { return F(Pair.Key.Get(), Pair.Value.Get()); })
```

<a id="sym-1249692"></a>

## Verse::VMapBase::Traverse::__anond83338650902

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 364 · function

```
Verse::VMapBase::Traverse::__anond83338650902(PairType& Pair)
```

Лямбда AST · строки 364–366

```
364 Захват лямбды — [&]
365 Возвращает F(Pair.Key.Get(), Pair.Value.Get())
```

<a id="sym-1249693"></a>

## Verse::VMapBase::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 369 · function

```
VValue Verse::VMapBase::MeltImpl(FAllocationContext Context)
```

AST · строки 369–374

```
371 Возвращает Traverse<VMutableMap>(Context, [&](VValue Key, VValue Value) { return VValue::Melt(Context, Value.Follow()); })
```

<a id="sym-1249694"></a>

## Verse::VMapBase::MeltImpl::__anond83338650a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 371 · function

```
Verse::VMapBase::MeltImpl::__anond83338650a02(VValue Key, VValue Value)
```

Лямбда AST · строки 371–373

```
371 Захват лямбды — [&]
372 Возвращает VValue::Melt(Context, Value.Follow())
```

<a id="sym-1249695"></a>

## Verse::VMutableMap::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 376 · function

```
FOpResult Verse::VMutableMap::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 376–390

```
378 Объявляет — VValue Result = TraverseImpl<VMap>(Context, [&](PairType& Pair) { VValue Key = Pair.Key.Get(); VValue Value = Pair.Value.Get(); VValue UnwrappedValue = UnwrapTransparentRef(Context, Value, Task, [&](VValue Value) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); Pair.Value.Set(Context, Value); }); FOpResult FrozenValue = VValue::Freeze(Context, UnwrappedValue, Task); V_DIE_UNLESS(FrozenValue.IsReturn()); return FrozenValue.Value; });
389 Вызывает V_RETURN(Result)
```

<a id="sym-1249696"></a>

## Verse::VMutableMap::FreezeImpl::__anond83338650b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 378 · function

```
Verse::VMutableMap::FreezeImpl::__anond83338650b02(PairType& Pair)
```

Лямбда AST · строки 378–388

```
378 Захват лямбды — [&]
379 Объявляет — VValue Key = Pair.Key.Get();
380 Объявляет — VValue Value = Pair.Value.Get();
381 Объявляет — VValue UnwrappedValue = UnwrapTransparentRef(Context, Value, Task, [&](VValue Value) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); Pair.Value.Set(Context, Value); });
385 Объявляет — FOpResult FrozenValue = VValue::Freeze(Context, UnwrappedValue, Task);
386 Вызывает V_DIE_UNLESS(FrozenValue.IsReturn())
387 Возвращает FrozenValue.Value
```

<a id="sym-1249697"></a>

## Verse::VMutableMap::FreezeImpl::__anond83338650b02::__anond83338650c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 381 · function

```
Verse::VMutableMap::FreezeImpl::__anond83338650b02::__anond83338650c02(VValue Value)
```

Лямбда AST · строки 381–384

```
381 Захват лямбды — [&]
382 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
383 Вызывает Pair.Value.Set(Context, Value)
```

<a id="sym-1249698"></a>

## Verse::VPersistentMap::Register

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 392 · function

```
VPersistentMap & Verse::VPersistentMap::Register(FAllocationContext Context,FString Path,FString RelativePath,EPersistenceExternalAccess ExternalAccess,UObject * Outer,VValue ValueType)
```

Границы Ctags · строки 392–399

```
394 Объявляет — std::byte* Buffer = Context.Allocate(FHeap::DestructorSpace, sizeof(VPersistentMap));
395 Объявляет — VPersistentMap& Result = *new (Buffer) VPersistentMap(Context, Path, RelativePath, ExternalAccess, ValueType);
396 Объявляет — FString PackagePath = Outer->GetPackage()->GetName();
397 Вызывает Result.RegisterWithSaveService(FPackageName::GetPackageMountPoint(PackagePath))
398 Возвращает Result
```

<a id="sym-1249699"></a>

## Verse::VPersistentMap::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 401 · function

```
void Verse::VPersistentMap::SerializeLayout(FAllocationContext Context,VPersistentMap * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 401–407

```
403 Если (Visitor.IsLoading())
405   Записывает в This значение new (Context.Allocate(FHeap::DestructorSpace, sizeof(VPersistentMap))) VPersistentMap(Context)
```

<a id="sym-1249700"></a>

## Verse::VPersistentMap::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 409 · function

```
void Verse::VPersistentMap::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 409–437

```
411 Вызывает VMapBase::SerializeImpl(Context, Visitor)
412 Вызывает Visitor.Visit(ValueType, TEXT("ValueType"))
414 Если (Visitor.IsLoading())
416   Объявляет — FUtf8String ScratchPath;
417   Вызывает Visitor.Visit(ScratchPath, TEXT("Path"))
418   Записывает в Path значение FString(::MoveTemp(ScratchPath))
419   Объявляет — FUtf8String ScratchRelativePath;
420   Вызывает Visitor.Visit(ScratchRelativePath, TEXT("RelativePath"))
421   Записывает в RelativePath значение FString(::MoveTemp(ScratchRelativePath))
422   Объявляет — uint8 ScratchExternalAccess;
423   Вызывает Visitor.Visit(ScratchExternalAccess, TEXT("ExternalAccess"))
424   Записывает в ExternalAccess значение static_cast<EPersistenceExternalAccess>(ScratchExternalAccess)
425   Объявляет — FString PackagePath = Visitor.GetArchiveName();
426   Вызывает RegisterWithSaveService(FPackageName::GetPackageMountPoint(PackagePath))
428 Иначе
430   Объявляет — FUtf8String ScratchPath(Path);
431   Вызывает Visitor.Visit(ScratchPath, TEXT("Path"))
432   Объявляет — FUtf8String ScratchRelativePath(RelativePath);
433   Вызывает Visitor.Visit(ScratchRelativePath, TEXT("RelativePath"))
434   Объявляет — std::uint8_t ScratchExternalAccess = static_cast<uint8>(ExternalAccess);
435   Вызывает Visitor.Visit(ScratchExternalAccess, TEXT("ExternalAccess"))
```

<a id="sym-1249701"></a>

## Verse::VPersistentMap::NotifyKeyUpdate

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 439 · function

```
void Verse::VPersistentMap::NotifyKeyUpdate(FAllocationContext Context,VValue Key,VValue Value)
```

AST · строки 439–460

```
441 Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { if (UpdatedPairs.IsEmpty()) { AutoRTFM::OnCommit([this] { TArray<FUpdatedPersistentPairVM> Pairs; Pairs.Reserve(UpdatedPairs.Num()); for (auto It : UpdatedPairs) { Pairs.Add(FUpdatedPersistentPairVM(Path, RelativePath, It.Key, It.Value)); } VerseVM::GetEngineEnvironment()->GetPersistence()->UpdatePersistentPairs( Pairs.GetData(), Pairs.GetData() + Pairs.Num()); // This doesn't need to be in an abort handler because the adds will be automatically rolled back on abort. UpdatedPairs.Empty(); }); } UpdatedPairs.Add(Key, Value); });
459 Вызывает check(AutoRTFM::ETransactionStatus::Executing == Status)
```

<a id="sym-1249702"></a>

## Verse::VPersistentMap::NotifyKeyUpdate::__anond83338650d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 441 · function

```
Verse::VPersistentMap::NotifyKeyUpdate::__anond83338650d02
```

Лямбда AST · строки 441–458

```
441 Захват лямбды — [&]
442 Если (UpdatedPairs.IsEmpty())
444   Вызывает AutoRTFM::OnCommit([this] { TArray<FUpdatedPersistentPairVM> Pairs; Pairs.Reserve(UpdatedPairs.Num()); for (auto It : UpdatedPairs) { Pairs.Add(FUpdatedPersistentPairVM(Path, RelativePath, It.Key, It.Value)); } VerseVM::GetEngineEnvironment()->GetPersistence()->UpdatePersistentPairs( Pairs.GetData(), Pairs.GetData() + Pairs.Num()); // This doesn't need to be in an abort handler because the adds will be automatically rolled back on abort. UpdatedPairs.Empty(); })
457 Вызывает UpdatedPairs.Add(Key, Value)
```

<a id="sym-1249703"></a>

## Verse::VPersistentMap::NotifyKeyUpdate::__anond83338650d02::__anond83338650e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 444 · function

```
Verse::VPersistentMap::NotifyKeyUpdate::__anond83338650d02::__anond83338650e02
```

Лямбда AST · строки 444–455

```
444 Захват лямбды — [this]
445 Объявляет — TArray<FUpdatedPersistentPairVM> Pairs;
446 Вызывает Pairs.Reserve(UpdatedPairs.Num())
447 Перебор — for (auto It : UpdatedPairs)
449   Вызывает Pairs.Add(FUpdatedPersistentPairVM(Path, RelativePath, It.Key, It.Value))
451 Вызывает VerseVM::GetEngineEnvironment()->GetPersistence()->UpdatePersistentPairs( Pairs.GetData(), Pairs.GetData() + Pairs.Num())
454 Вызывает UpdatedPairs.Empty()
```

<a id="sym-1249704"></a>

## Verse::VPersistentMap::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 463 · function

```
void Verse::VPersistentMap::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 463–466

```
465 Вызывает Visitor.Visit(ValueType, TEXT("ValueType"))
```

<a id="sym-1249705"></a>

## Verse::VPersistentMap::RegisterWithSaveService

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 468 · function

```
void Verse::VPersistentMap::RegisterWithSaveService(FName MountPointName)
```

AST · строки 468–471

```
470 Вызывает VerseVM::GetEngineEnvironment()->GetPersistence()->AddPersistentMap(Path, RelativePath, ExternalAccess, MountPointName.ToString(), *this)
```

<a id="sym-1249706"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 473 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VMap)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249707"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 474 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VMap)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249708"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 477 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VMutableMap)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249709"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 478 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VMutableMap)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249710"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMMap.cpp, строка 481 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VPersistentMap)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249711"></a>

## Verse::FMarkStack::~FMarkStack

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 11 · function

```
Verse::FMarkStack::~FMarkStack()
```

AST · строки 11–14

```
13 Вызывает V_DIE_UNLESS(Stack.IsEmpty())
```

<a id="sym-1249712"></a>

## Verse::FMarkStack::MarkSlowImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 17 · function

```
void Verse::FMarkStack::MarkSlowImpl(const VCell * Cell)
```

AST · строки 17–27

```
19 Вызывает AutoRTFM::UnreachableIfClosed()
21 Объявляет — std::atomic<uint32>* Word = FHeap::GetMarkBitWord(Cell);
22 Объявляет — const uint32 Mask = FHeap::GetMarkBitMask(Cell);
23 Если (!(Word->fetch_or(Mask, MemoryOrder) & Mask))
25   Вызывает Stack.Push(const_cast<VCell*>(Cell))
```

<a id="sym-1249713"></a>

## Verse::FMarkStack::MarkSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 29 · function

```
void Verse::FMarkStack::MarkSlow(const VCell * Cell)
```

AST · строки 29–32

```
31 Вызывает MarkSlowImpl<std::memory_order_relaxed>(Cell)
```

<a id="sym-1249714"></a>

## Verse::FMarkStack::FencedMarkSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 34 · function

```
void Verse::FMarkStack::FencedMarkSlow(const VCell * Cell)
```

AST · строки 34–37

```
36 Вызывает MarkSlowImpl<std::memory_order_seq_cst>(Cell)
```

<a id="sym-1249715"></a>

## Verse::FMarkStack::MarkAuxSlowImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 40 · function

```
void Verse::FMarkStack::MarkAuxSlowImpl(const void * Aux)
```

AST · строки 40–47

```
42 Вызывает AutoRTFM::UnreachableIfClosed()
44 Объявляет — std::atomic<uint32>* Word = FHeap::GetMarkBitWord(Aux);
45 Объявляет — const uint32 Mask = FHeap::GetMarkBitMask(Aux);
46 Вызывает Word->fetch_or(Mask, MemoryOrder)
```

<a id="sym-1249716"></a>

## Verse::FMarkStack::MarkAuxSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 49 · function

```
void Verse::FMarkStack::MarkAuxSlow(const void * Aux)
```

AST · строки 49–52

```
51 Вызывает MarkAuxSlowImpl<std::memory_order_relaxed>(Aux)
```

<a id="sym-1249717"></a>

## Verse::FMarkStack::FencedMarkAuxSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMMarkStack.cpp, строка 54 · function

```
void Verse::FMarkStack::FencedMarkAuxSlow(const void * Aux)
```

AST · строки 54–57

```
56 Вызывает MarkAuxSlowImpl<std::memory_order_seq_cst>(Aux)
```

<a id="sym-1249718"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 20 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VMutableArray)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249719"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 21 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VMutableArray)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249720"></a>

## Verse::VMutableArray::Reset

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 24 · function

```
void Verse::VMutableArray::Reset(FAllocationContext Context)
```

AST · строки 24–27

```
26 Вызывает SetBufferWithStoreBarrier(Context, VBuffer())
```

<a id="sym-1249721"></a>

## Verse::VMutableArray::ResetTransactionally

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 29 · function

```
void Verse::VMutableArray::ResetTransactionally(FAllocationContext Context)
```

AST · строки 29–32

```
31 Вызывает SetBufferWithStoreBarrier<EWriteMode::Transactional>(Context, VBuffer())
```

<a id="sym-1249722"></a>

## Verse::VMutableArray::CopyRange

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 34 · function

```
void Verse::VMutableArray::CopyRange(FAccessContext Context,uint32 SrcIndex,uint32 DstIndex,uint32 NumElements)
```

AST · строки 34–70

```
39 Вызывает V_DIE_UNLESS(SrcIndex >= DstIndex || SrcIndex + NumElements <= DstIndex)
41 Объявляет — const EArrayType ArrayType = GetArrayType();
42 Выбор ветви — switch (ArrayType)
44   Ветка EArrayType::VValue
46     Объявляет — TWriteBarrier<VValue>* Data = GetData<TWriteBarrier<VValue>>();
47     Объявляет — TWriteBarrier<VValue>* Dst = Data + DstIndex;
48     Объявляет — TWriteBarrier<VValue>* Src = Data + SrcIndex;
49     Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
51       Вызывает Dst[Index].Set<EWriteMode::NonTransactional>(Context, Src[Index].Get())
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EArrayType::Int32
56   Ветка EArrayType::Char8
57   Ветка EArrayType::Char32
58   Ветка EArrayType::None
59   Ветка default
62     Объявляет — uint8* Data = GetData<uint8>();
63     Объявляет — uint32 ElementSize = ::Verse::ByteLength(ArrayType);
64     Объявляет — uint8* Dst = Data + DstIndex * ElementSize;
65     Объявляет — uint8* Src = Data + SrcIndex * ElementSize;
66     Вызывает FMemory::Memmove(Dst, Src, NumElements * ElementSize)
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1249723"></a>

## Verse::VMutableArray::Truncate

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 72 · function

```
void Verse::VMutableArray::Truncate(uint32 ElementsToRemove)
```

AST · строки 72–78

```
75 Обновляет Buffer.Get().GetHeader()->NumValues операцией -= с ElementsToRemove
```

<a id="sym-1249724"></a>

## Verse::VMutableArray::RemoveRange

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 80 · function

```
void Verse::VMutableArray::RemoveRange(FAccessContext Context,uint32 StartIndex,uint32 RemoveCount)
```

AST · строки 80–93

```
82 Вызывает checkSlow(Num() - StartIndex >= RemoveCount)
84 Объявляет — uint32 Remainder = Num() - StartIndex - RemoveCount;
85 Если (Remainder > 0)
88   Вызывает CopyRange(Context, StartIndex + RemoveCount, StartIndex, Remainder)
92 Вызывает Truncate(RemoveCount)
```

<a id="sym-1249725"></a>

## Verse::VMutableArray::RemoveSwap

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 95 · function

```
void Verse::VMutableArray::RemoveSwap(FAccessContext Context,uint32 RemoveIndex)
```

AST · строки 95–108

```
97 Объявляет — uint32 Length = Num();
98 Вызывает checkSlow(RemoveIndex < Length)
100 Если (RemoveIndex < Length - 1)
103   Вызывает CopyRange(Context, Length - 1, RemoveIndex, 1)
107 Вызывает Truncate(1)
```

<a id="sym-1249726"></a>

## Verse::VMutableArray::Append

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 110 · function

```
void Verse::VMutableArray::Append(FAllocationContext Context,VArrayBase & Array)
```

AST · строки 110–147

```
112 Если (!Buffer && Array.Num())
114   Объявляет — uint32 Num = 0;
115   Объявляет — uint32 Capacity = Array.Num();
116   Объявляет — VBuffer NewBuffer = VBuffer(Context, Num, Capacity, Array.GetArrayType());
119   Вызывает SetBufferWithStoreBarrier(Context, NewBuffer)
121 Иначе
121   Если (GetArrayType() != EArrayType::VValue && GetArrayType() != Array.GetArrayType())
123     Вызывает ConvertDataToVValues(Context, Num() + Array.Num())
126 Выбор ветви — switch (GetArrayType())
128   Ветка EArrayType::None
129     Вызывает V_DIE_UNLESS(Array.GetArrayType() == EArrayType::None)
131     Выходит из ближайшего цикла или switch — break;
132   Ветка EArrayType::VValue
133     Вызывает Append<TWriteBarrier<VValue>>(Context, Array)
134     Выходит из ближайшего цикла или switch — break;
135   Ветка EArrayType::Int32
136     Вызывает Append<int32>(Context, Array)
137     Выходит из ближайшего цикла или switch — break;
138   Ветка EArrayType::Char8
139     Вызывает Append<UTF8CHAR>(Context, Array)
140     Выходит из ближайшего цикла или switch — break;
141   Ветка EArrayType::Char32
142     Вызывает Append<UTF32CHAR>(Context, Array)
143     Выходит из ближайшего цикла или switch — break;
144   Ветка default
145     Вызывает V_DIE("Unhandled EArrayType encountered!")
```

<a id="sym-1249727"></a>

## Verse::VMutableArray::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 149 · function

```
FOpResult Verse::VMutableArray::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 149–178

```
151 Объявляет — EArrayType ArrayType = GetArrayType();
152 Объявляет — VArray* FrozenArray = nullptr;
154 Если ((!Task || !Task->AwaitPC) && ArrayType != EArrayType::VValue)
157   Записывает в FrozenArray значение &VArray::New(Context, Num(), ArrayType)
158   Если (Num())
160     Вызывает FMemory::Memcpy(FrozenArray->GetData(), GetData(), ByteLength())
163 Иначе
166   Записывает в FrozenArray значение &VArray::New(Context, Num(), [&](uint32 Index) -> VValue { VValue Element = UnwrapTransparentRef(Context, GetValue(Index), Task, [&](VValue Element) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); SetValue(Context, Index, Element); }); FOpResult Result = VValue::Freeze(Context, Element, Task); V_DIE_UNLESS(Result.IsReturn()); // Values inside a Verse-native array should always be valid. return Result.Value; })
177 Вызывает V_RETURN(*FrozenArray)
```

<a id="sym-1249728"></a>

## Verse::VMutableArray::FreezeImpl::__anonb06cdc500102

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 166 · function

```
VValue Verse::VMutableArray::FreezeImpl::__anonb06cdc500102(uint32 Index)
```

Лямбда AST · строки 166–174

```
166 Захват лямбды — [&]
167 Объявляет — VValue Element = UnwrapTransparentRef(Context, GetValue(Index), Task, [&](VValue Element) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); SetValue(Context, Index, Element); });
171 Объявляет — FOpResult Result = VValue::Freeze(Context, Element, Task);
172 Вызывает V_DIE_UNLESS(Result.IsReturn())
173 Возвращает Result.Value
```

<a id="sym-1249729"></a>

## Verse::VMutableArray::FreezeImpl::__anonb06cdc500102::__anonb06cdc500202

Source/Runtime/CoreUObject/Private/VerseVM/VVMMutableArray.cpp, строка 167 · function

```
Verse::VMutableArray::FreezeImpl::__anonb06cdc500102::__anonb06cdc500202(VValue Element)
```

Лямбда AST · строки 167–170

```
167 Захват лямбды — [&]
168 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
169 Вызывает SetValue(Context, Index, Element)
```

<a id="sym-1249730"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 15 · function

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VNamedType)
```

Границы Ctags · строки 15–26

```
20 Вызывает Visitor.Visit(Package, TEXT("Package"))
21 Вызывает Visitor.Visit(RelativePath, TEXT("RelativePath"))
22 Вызывает Visitor.Visit(BaseName, TEXT("BaseName"))
23 Вызывает Visitor.Visit(AttributeIndices, TEXT("AttributeIndices"))
24 Вызывает Visitor.Visit(Attributes, TEXT("Attributes"))
25 Вызывает Visitor.Visit(NativeType, TEXT("NativeType"))
```

<a id="sym-1249731"></a>

## Verse::VNamedType::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 28 · function

```
void Verse::VNamedType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 28–37

```
30 Вызывает Visitor.Visit(Package, TEXT("Package"))
31 Вызывает Visitor.Visit(RelativePath, TEXT("RelativePath"))
32 Вызывает Visitor.Visit(BaseName, TEXT("BaseName"))
33 Вызывает Visitor.Visit(AttributeIndices, TEXT("AttributeIndices"))
34 Вызывает Visitor.Visit(Attributes, TEXT("Attributes"))
35 Вызывает Visitor.Visit(NativeType, TEXT("NativeType"))
36 Вызывает Visitor.Visit(bNativeBound, TEXT("bNativeBound"))
```

<a id="sym-1249732"></a>

## Verse::VNamedType::VNamedType

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 39 · function

```
Verse::VNamedType::VNamedType(FAllocationContext Context,VEmergentType * EmergentType,VPackage * InPackage,VArray * InRelativePath,VArray * InBaseName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportType,bool bInNativeBound)
```

AST · строки 39–53

```
40 Инициализирует — : VType(Context, EmergentType) , Package(Context, InPackage) , RelativePath(Context, InRelativePath) , BaseName(Context, InBaseName) , AttributeIndices(Context, InAttributeIndices) , Attributes(Context, InAttributes) , NativeType(Context, InImportType) , bNativeBound(bInNativeBound)
49 Если (!InImportType.IsUninitialized())
51   Вызывает Package->NotifyUsedImport(Context, this)
```

<a id="sym-1249733"></a>

## Verse::VNamedType::VNamedType

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 55 · function

```
Verse::VNamedType::VNamedType(FAllocationContext Context,VEmergentType * EmergentType)
```

AST · строки 55–58

```
56 Инициализирует — : VType(Context, EmergentType)
57 Пустое тело функции.
```

<a id="sym-1249734"></a>

## Verse::VNamedType::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 60 · function

```
void Verse::VNamedType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Передаёт управление AppendQualifiedName с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает AppendQualifiedName(Builder)
```

<a id="sym-1249735"></a>

## Verse::VNamedType::AppendQualifiedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 65 · function

```
void Verse::VNamedType::AppendQualifiedName(FUtf8StringBuilderBase & Builder) const
```

AST · строки 65–76

```
67 Операция — Builder << "("
68 Операция — Builder << Package->GetRootPath().AsStringView()
69 Если (FUtf8StringView Path = RelativePath->AsStringView(); !Path.IsEmpty())
71   Операция — Builder << "/"
72   Операция — Builder << Path
74 Операция — Builder << ":)"
75 Операция — Builder << BaseName->AsStringView()
```

<a id="sym-1249736"></a>

## Verse::VNamedType::GetFullName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 78 · function

```
FUtf8String Verse::VNamedType::GetFullName()
```

AST · строки 78–88

```
80 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> Builder;
82 Объявляет — EVersePackageType PackageType;
83 Вызывает Names::GetUPackagePath(GetPackage().GetName().AsStringView(), &PackageType)
84 Объявляет — UTF8CHAR Separator = PackageType == EVersePackageType::VNI ? UTF8CHAR('_') : UTF8CHAR('-');
86 Вызывает AppendMangledName(Builder, Separator)
87 Возвращает Builder.ToString()
```

<a id="sym-1249737"></a>

## Verse::VNamedType::AppendScopeName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 90 · function

```
void Verse::VNamedType::AppendScopeName(FUtf8StringBuilderBase & Builder) const
```

AST · строки 90–100

```
92 Операция — Builder << Package->GetRootPath().AsStringView()
93 Если (FUtf8StringView Path = RelativePath->AsStringView(); !Path.IsEmpty())
95   Операция — Builder << "/"
96   Операция — Builder << Path
98 Операция — Builder << "/"
99 Операция — Builder << BaseName->AsStringView()
```

<a id="sym-1249738"></a>

## Verse::VNamedType::AppendMangledName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 102 · function

```
void Verse::VNamedType::AppendMangledName(FUtf8StringBuilderBase & Builder,UTF8CHAR Separator) const
```

AST · строки 102–117

```
104 Если (FUtf8StringView Path = RelativePath->AsStringView(); !Path.IsEmpty())
106   Объявляет — int32 Slash;
107   Цикл с условием — while (Path.FindChar(UTF8CHAR('/'), Slash))
109     Операция — Builder << Path.Left(Slash)
110     Операция — Builder << Separator
111     Вызывает Path.RightChopInline(Slash + 1)
113   Операция — Builder << Path
114   Операция — Builder << Separator
116 Операция — Builder << BaseName->AsStringView()
```

<a id="sym-1249739"></a>

## Verse::VNamedType::AddRedirect

Source/Runtime/CoreUObject/Private/VerseVM/VVMNamedType.cpp, строка 119 · function

```
void Verse::VNamedType::AddRedirect(ECoreRedirectFlags Kind)
```

AST · строки 119–173

```
121 Ветка препроцессора — #if WITH_EDITORONLY_DATA
125   Объявляет — FUtf8StringView VersePackageName = Package->GetName().AsStringView();
127   Объявляет — EVersePackageType PackageType;
128   Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> PackageName = Verse::Names::GetUPackagePath(VersePackageName, &PackageType);
129   Если (PackageType != EVersePackageType::VNI)
131     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> MangledName;
132     Вызывает AppendMangledName(MangledName)
134     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> OldMangledName;
135     Вызывает AppendMangledName(OldMangledName, UTF8CHAR('_'))
138     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> OldPackageName(InPlace, PackageName, '/', OldMangledName);
139     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> NewPackageName(InPlace, PackageName);
140     Вызывает Package->AddRedirect(FCoreRedirect(ECoreRedirectFlags::Type_Package, FString(OldPackageName), FString(NewPackageName)))
143     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> OldTypeName(InPlace, OldPackageName, '.', GetBaseName().AsStringView());
144     Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> NewTypeName(InPlace, NewPackageName, '.', MangledName);
145     Вызывает Package->AddRedirect(FCoreRedirect(Kind, FString(OldTypeName), FString(NewTypeName)))
148     Если (OldMangledName.ToView() != MangledName.ToView())
151       Объявляет — TStringBuilder<Names::DefaultNameLength> MidTypeName(InPlace, NewPackageName, '.', OldMangledName);
152       Вызывает Package->AddRedirect(FCoreRedirect(Kind, FString(MidTypeName), FString(NewTypeName)))
155     Если (Kind == ECoreRedirectFlags::Type_Class)
159       Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> OldCDOName(InPlace, OldPackageName, '.', DEFAULT_OBJECT_PREFIX, GetBaseName().AsStringView());
160       Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> NewCDOName(InPlace, NewPackageName, '.', DEFAULT_OBJECT_PREFIX, MangledName);
161       Вызывает Package->AddRedirect(FCoreRedirect(ECoreRedirectFlags::Type_Object, FString(OldCDOName), FString(NewCDOName)))
164       Если (OldMangledName.ToView() != MangledName.ToView())
167         Объявляет — TStringBuilder<Names::DefaultNameLength> MidCDOName(InPlace, NewPackageName, '.', DEFAULT_OBJECT_PREFIX, OldMangledName);
168         Вызывает Package->AddRedirect(FCoreRedirect(Kind, FString(MidCDOName), FString(NewCDOName)))
```

<a id="sym-1249740"></a>

## Verse::Names::Private::ShouldMangleCasedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 35 · function

```
bool Verse::Names::Private::ShouldMangleCasedName(FStringView Name)
```

AST · строки 35–45

```
37 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(InternalNames); ++i)
39   Если (Name.StartsWith(InternalNames[i]))
41     Возвращает false
44 Возвращает true
```

<a id="sym-1249741"></a>

## Verse::Names::Private::MangleCasedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 47 · function

```
FString Verse::Names::Private::MangleCasedName(FStringView Name,FStringView CrcName,bool * bOutNameWasMangled)
```

AST · строки 47–70

```
49 Объявляет — FString Result;
50 Объявляет — const bool bNameWasMangled = Private::ShouldMangleCasedName(Name);
51 Если (bNameWasMangled)
53   Записывает в Result значение TEXT(VERSE_MANGLED_PREFIX)
54   Объявляет — auto AnsiString = StringCast<ANSICHAR>(CrcName.GetData(), CrcName.Len());
55   Объявляет — const uint32 Crc = FCrc::StrCrc32Len(AnsiString.Get(), AnsiString.Length());
56   Вызывает Result.Append(BytesToHex(reinterpret_cast<const uint8*>(&Crc), sizeof(Crc)))
57   Вызывает Result.Append(TEXT("_"))
58   Вызывает Result.Append(Name)
60 Иначе
62   Записывает в Result значение Name
65 Если (bOutNameWasMangled)
67   Записывает в *bOutNameWasMangled значение bNameWasMangled
69 Возвращает Result
```

<a id="sym-1249742"></a>

## Verse::Names::Private::UnmangleCasedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 72 · function

```
FString Verse::Names::Private::UnmangleCasedName(const FName MaybeMangledName,bool * bOutNameWasMangled)
```

AST · строки 72–87

```
74 Объявляет — FString Result = MaybeMangledName.ToString();
75 Объявляет — bool bNameWasMangled = Result.StartsWith(TEXT("__verse_0x"));
76 Если (bNameWasMangled)
79   Записывает в Result значение Result.RightChop(19)
82 Если (bOutNameWasMangled)
84   Записывает в *bOutNameWasMangled значение bNameWasMangled
86 Возвращает Result
```

<a id="sym-1249743"></a>

## Verse::Names::Private::EncodeName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 92 · function

```
FUtf8String Verse::Names::Private::EncodeName(FUtf8StringView Path)
```

AST · строки 92–159

```
94 Объявляет — TStringBuilderWithBuffer<UTF8CHAR, 128> Builder;
96 Объявляет — bool bIsFirstChar = true;
97 Цикл с условием — while (!Path.IsEmpty())
99   Объявляет — const UTF8CHAR Char = Path[0];
100   Вызывает Path.RightChopInline(1)
102   Если ((Char >= 'a' && Char <= 'z') || (Char >= 'A' && Char <= 'Z') || (Char >= '0' && Char <= '9' && !bIsFirstChar))
106     Вызывает Builder.AppendChar(Char)
108   Иначе
108     Если (Char == '[' && !Path.IsEmpty() && Path[0] == ']')
110       Вызывает Path.RightChopInline(1)
111       Вызывает Builder.Append("_K")
113     Иначе
113       Если (Char == '-' && !Path.IsEmpty() && Path[0] == '>')
115         Вызывает Path.RightChopInline(1)
116         Вызывает Builder.Append("_T")
118       Иначе
118         Если (Char == '_')
120           Вызывает Builder.Append("__")
122         Иначе
122           Если (Char == '(')
124             Вызывает Builder.Append("_L")
126           Иначе
126             Если (Char == ',')
128               Вызывает Builder.Append("_M")
130             Иначе
130               Если (Char == ':')
132                 Вызывает Builder.Append("_N")
134               Иначе
134                 Если (Char == '^')
136                   Вызывает Builder.Append("_P")
138                 Иначе
138                   Если (Char == '?')
140                     Вызывает Builder.Append("_Q")
142                   Иначе
142                     Если (Char == ')')
144                       Вызывает Builder.Append("_R")
146                     Иначе
146                       Если (Char == '\'')
148                         Вызывает Builder.Append("_U")
150                       Иначе
152                         Вызывает Builder.Appendf(UTF8TEXT("_%.2x"), uint8_t(Char))
155   Записывает в bIsFirstChar значение false
158 Возвращает FUtf8String(Builder.ToView())
```

<a id="sym-1249744"></a>

## Verse::Names::Private::EncodeName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 161 · function

```
FString Verse::Names::Private::EncodeName(FStringView Path)
```

AST · строки 161–164

```
163 Возвращает FString(EncodeName(StrCast<UTF8CHAR>(Path.GetData(), Path.Len())))
```

<a id="sym-1249745"></a>

## Verse::Names::Private::DecodeName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 167 · function

```
FUtf8String Verse::Names::Private::DecodeName(FUtf8StringView Path)
```

AST · строки 167–246

```
169 Объявляет — TStringBuilderWithBuffer<UTF8CHAR, 128> Builder;
171 Цикл с условием — while (!Path.IsEmpty())
173   Объявляет — const UTF8CHAR Char = Path[0];
174   Если (Char != '_' || Path.Len() < 2)
176     Вызывает Builder.AppendChar(Char)
177     Вызывает Path.RightChopInline(1)
179   Иначе
182     Операция — struct FEscapeCode { char Escaped; const char* Unescaped; }
187     Объявляет — static const FEscapeCode EscapeCodes[] = { {'_', "_"}, {'K', "[]"}, {'L', "("}, {'M', ","}, {'N', ":"}, {'P', "^"}, {'Q', "?"}, {'R', ")"}, {'T', "->"}, {'U', "\'"}, };
200     Объявляет — bool bHandledEscapeCode = false;
201     Объявляет — const UTF8CHAR Escaped = Path[1];
202     Перебор — for (const FEscapeCode& EscapeCode : EscapeCodes)
204       Если (Escaped == (UTF8CHAR)EscapeCode.Escaped)
206         Вызывает Builder.Append(EscapeCode.Unescaped)
207         Вызывает Path.RightChopInline(2)
208         Записывает в bHandledEscapeCode значение true
209         Выходит из ближайшего цикла или switch — break;
212     Если (!bHandledEscapeCode)
215       Если (Path.Len() < 3)
217         Вызывает Builder.Append(Path)
218         Вызывает Path.Reset()
220       Иначе
222         Объявляет — auto ParseHexit = [](const UTF8CHAR Hexit) -> int { return (Hexit >= '0' && Hexit <= '9') ? (Hexit - '0') : (Hexit >= 'a' && Hexit <= 'f') ? (Hexit - 'a' + 10) : (Hexit >= 'A' && Hexit <= 'F') ? (Hexit - 'A' + 10) : -1; };
229         Объявляет — int Hexit1 = ParseHexit(Path[1]);
230         Объявляет — int Hexit2 = ParseHexit(Path[2]);
231         Если (Hexit1 == -1 || Hexit2 == -1)
233           Вызывает Builder.Append(Path.Left(3))
235         Иначе
237           Вызывает Builder.AppendChar(UTF8CHAR(Hexit1 * 16 + Hexit2))
240         Вызывает Path.RightChopInline(3)
245 Возвращает FUtf8String(Builder.ToView())
```

<a id="sym-1249746"></a>

## Verse::Names::Private::DecodeName::__anonc0b9899b0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 222 · function

```
int Verse::Names::Private::DecodeName::__anonc0b9899b0102(const UTF8CHAR Hexit)
```

Лямбда AST · строки 222–227

```
222 Захват лямбды — []
223 Возвращает (Hexit >= '0' && Hexit <= '9') ? (Hexit - '0') : (Hexit >= 'a' && Hexit <= 'f') ? (Hexit - 'a' + 10) : (Hexit >= 'A' && Hexit <= 'F') ? (Hexit - 'A' + 10) : -1
```

<a id="sym-1249747"></a>

## Verse::Names::Private::DecodeName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 248 · function

```
FString Verse::Names::Private::DecodeName(FStringView Path)
```

AST · строки 248–251

```
250 Возвращает FString(DecodeName(StrCast<UTF8CHAR>(Path.GetData(), Path.Len())))
```

<a id="sym-1249748"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 256 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetDecoratedName(TStringView<CharType> Path,TStringView<CharType> Module,TStringView<CharType> Name)
```

AST · строки 256–266

```
258 Если (!Module.IsEmpty())
260   Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '(', Path, '/', Module, ":)", Name)
262 Иначе
264   Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '(', Path, ":)", Name)
```

<a id="sym-1249749"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 268 · prototype

```
TUtf8StringBuilder Verse::Names::GetDecoratedName(FUtf8StringView Path,FUtf8StringView Module,FUtf8StringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249750"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 269 · prototype

```
TStringBuilder Verse::Names::GetDecoratedName(FStringView Path,FStringView Module,FStringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249751"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 272 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetDecoratedName(TStringView<CharType> Path,TStringView<CharType> Name)
```

AST · строки 272–275

```
274 Возвращает GetDecoratedName(Path, TStringView<CharType>(), Name)
```

<a id="sym-1249752"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 277 · prototype

```
TUtf8StringBuilder Verse::Names::GetDecoratedName(FUtf8StringView Path,FUtf8StringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249753"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 278 · prototype

```
TStringBuilder Verse::Names::GetDecoratedName(FStringView Path,FStringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249754"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 281 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForVni(TStringView<CharType> MountPointName,TStringView<CharType> CppModuleName)
```

AST · строки 281–284

```
283 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, MountPointName, '/', CppModuleName)
```

<a id="sym-1249755"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 286 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForVni(FUtf8StringView MountPointName,FUtf8StringView CppModuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249756"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 287 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForVni(FStringView MountPointName,FStringView CppModuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249757"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 290 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForContent(TStringView<CharType> MountPointName)
```

AST · строки 290–293

```
292 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, MountPointName)
```

<a id="sym-1249758"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 295 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249759"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 296 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249760"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 299 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForPublishedContent(TStringView<CharType> MountPointName)
```

AST · строки 299–302

```
301 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, MountPointName, GetPublishedPackageNameSuffix<CharType>())
```

<a id="sym-1249761"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 304 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForPublishedContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249762"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 305 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForPublishedContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249763"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 308 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForAssets(TStringView<CharType> MountPointName)
```

AST · строки 308–311

```
310 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, MountPointName, '/', GetAssetsSubPathForPackageName<CharType>())
```

<a id="sym-1249764"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 313 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249765"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 314 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249766"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 317 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageDirForContent(TStringView<CharType> MountPointName)
```

AST · строки 317–320

```
319 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '/', MountPointName, '/', GetVerseSubPath<CharType>(), '/')
```

<a id="sym-1249767"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 322 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageDirForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249768"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 323 · prototype

```
TStringBuilder Verse::Names::GetVersePackageDirForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249769"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 326 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageDirForAssets(TStringView<CharType> MountPointName)
```

AST · строки 326–329

```
328 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '/', MountPointName, '/', GetVerseSubPath<CharType>(), '/', GetAssetsSubPath<CharType>(), '/')
```

<a id="sym-1249770"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 331 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageDirForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249771"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 332 · prototype

```
TStringBuilder Verse::Names::GetVersePackageDirForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249772"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 335 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForVni(TStringView<CharType> MountPointName,TStringView<CharType> CppModuleName)
```

AST · строки 335–338

```
337 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '/', MountPointName, '/', GetVerseSubPath<CharType>(), '/', GetVniSubPath<CharType>(), '/', CppModuleName)
```

<a id="sym-1249773"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 340 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForVni(FUtf8StringView MountPointName,FUtf8StringView CppModuleName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1250.md#sym-1249781)

<a id="sym-1249774"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 341 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForVni(FStringView MountPointName,FStringView CppModuleName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1250.md#sym-1249781)

<a id="sym-1249775"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 344 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForContent(TStringView<CharType> MountPointName)
```

AST · строки 344–347

```
346 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '/', MountPointName, '/', GetVerseSubPath<CharType>())
```

<a id="sym-1249776"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 349 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-1250.md#sym-1249781)

<a id="sym-1249777"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 350 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-1250.md#sym-1249781)

<a id="sym-1249778"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 353 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForAssets(TStringView<CharType> MountPointName)
```

AST · строки 353–356

```
355 Возвращает TStringBuilderWithBuffer<CharType, DefaultNameLength>(InPlace, '/', MountPointName, '/', GetVerseSubPath<CharType>(), '/', GetAssetsSubPath<CharType>())
```

<a id="sym-1249779"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 358 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 378](symbols-1250.md#sym-1249781)

<a id="sym-1249780"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 359 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 378](symbols-1250.md#sym-1249781)

<a id="sym-1249781"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 362 · function

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePath(TStringView<CharType> VersePackageName,EVersePackageType * OutPackageType)
```

AST · строки 362–397

```
369 Если (const CharType* Slash = TCString<CharType>::Strchr(VersePackageName.GetData(), CharType('/')))
371   Объявляет — TStringView<CharType> MountPointName = VersePackageName.Left(int32(Slash - VersePackageName.GetData()));
372   Если (TCString<CharType>::Strcmp(Slash + 1, GetAssetsSubPathForPackageName<CharType>()) == 0)
374     Если (OutPackageType)
376       Записывает в *OutPackageType значение EVersePackageType::Assets
378     Возвращает GetUPackagePathForAssets(MountPointName)
380   Иначе
382     Если (OutPackageType)
384       Записывает в *OutPackageType значение EVersePackageType::VNI
386     Возвращает GetUPackagePathForVni(MountPointName, TStringView<CharType>(Slash + 1))
389 Иначе
391   Если (OutPackageType)
393     Записывает в *OutPackageType значение EVersePackageType::Content
395   Возвращает GetUPackagePathForContent(VersePackageName)
```

<a id="sym-1249782"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 399 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePath(FUtf8StringView VersePackageName,EVersePackageType * OutPackageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249783"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 400 · prototype

```
TStringBuilder Verse::Names::GetUPackagePath(FStringView VersePackageName,EVersePackageType * OutPackageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249784"></a>

## Verse::Names::VersePropToUEName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 402 · function

```
FString Verse::Names::VersePropToUEName(FStringView VerseName,FStringView CrcVerseName,bool * bWasVerseName)
```

AST · строки 402–426

```
404 Объявляет — FString Result;
405 Объявляет — bool bModified = false;
408 Если (IsFullPath(VerseName))
410   Записывает в bModified значение true
411   Объявляет — FString EncodedName = Private::EncodeName(VerseName);
414   Записывает в Result значение Private::MangleCasedName(EncodedName, EncodedName)
416 Иначе
418   Записывает в Result значение Private::MangleCasedName(VerseName, CrcVerseName, &bModified)
421 Если (bWasVerseName != nullptr)
423   Записывает в *bWasVerseName значение bModified
425 Возвращает Result
```

<a id="sym-1249785"></a>

## Verse::Names::VersePropToUEName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 428 · function

```
FString Verse::Names::VersePropToUEName(FStringView VerseName,bool * bWasVerseName)
```

Возвращает результат VersePropToUEName с аргументами VerseName, VerseName, bWasVerseName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает VersePropToUEName(VerseName, VerseName, bWasVerseName)
```

<a id="sym-1249786"></a>

## Verse::Names::VersePropToUEFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 433 · function

```
FName Verse::Names::VersePropToUEFName(FStringView VerseName,FStringView CrcVerseName,bool * bWasVerseName)
```

AST · строки 433–436

```
435 Возвращает FName(VersePropToUEName(VerseName, CrcVerseName, bWasVerseName))
```

<a id="sym-1249787"></a>

## Verse::Names::VersePropToUEFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 438 · function

```
FName Verse::Names::VersePropToUEFName(FStringView VerseName,bool * bWasVerseName)
```

AST · строки 438–441

```
440 Возвращает FName(VersePropToUEName(VerseName, VerseName, bWasVerseName))
```

<a id="sym-1249788"></a>

## Verse::Names::UEPropToVerseName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 443 · function

```
FString Verse::Names::UEPropToVerseName(FStringView UEName,bool * bIsVerseName)
```

AST · строки 443–459

```
446 Объявляет — bool bModified = false;
447 Если (UEName.StartsWith(TEXT("__verse_0x")))
449   Записывает в bModified значение true
451   Записывает в UEName значение UEName.RightChop(19)
454 Если (bIsVerseName != nullptr)
456   Записывает в *bIsVerseName значение bModified
458 Возвращает FString(UEName)
```

<a id="sym-1249789"></a>

## Verse::Names::UEPropToVerseName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 461 · function

```
FString Verse::Names::UEPropToVerseName(FName UEName,bool * bIsVerseName)
```

AST · строки 461–464

```
463 Возвращает UEPropToVerseName(UEName.ToString(), bIsVerseName)
```

<a id="sym-1249790"></a>

## Verse::Names::UEPropToVerseFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 466 · function

```
FName Verse::Names::UEPropToVerseFName(FName UEName,bool * bIsVerseName)
```

AST · строки 466–475

```
468 Объявляет — bool bScratchIsVerseName;
469 Объявляет — FString VerseName = UEPropToVerseName(UEName, &bScratchIsVerseName);
470 Если (bIsVerseName != nullptr)
472   Записывает в *bIsVerseName значение bScratchIsVerseName
474 Возвращает bScratchIsVerseName ? FName(VerseName) : UEName
```

<a id="sym-1249791"></a>

## Verse::Names::UEPropToVerseFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 477 · function

```
FName Verse::Names::UEPropToVerseFName(FStringView UEName,bool * bIsVerseName)
```

AST · строки 477–480

```
479 Возвращает FName(UEPropToVerseName(UEName, bIsVerseName))
```

<a id="sym-1249792"></a>

## Verse::Names::VerseFuncToUEName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 482 · function

```
FString Verse::Names::VerseFuncToUEName(FStringView VerseName)
```

Возвращает результат Private::EncodeName с аргументами VerseName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает Private::EncodeName(VerseName)
```

<a id="sym-1249793"></a>

## Verse::Names::VerseFuncToUEFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 487 · function

```
FName Verse::Names::VerseFuncToUEFName(FStringView VerseName)
```

AST · строки 487–490

```
489 Возвращает FName(VerseFuncToUEName(VerseName))
```

<a id="sym-1249794"></a>

## Verse::Names::UEFuncToVerseName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 492 · function

```
FString Verse::Names::UEFuncToVerseName(FStringView UEName)
```

Возвращает результат Private::DecodeName с аргументами UEName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Private::DecodeName(UEName)
```

<a id="sym-1249795"></a>

## Verse::Names::UEFuncToVerseName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 497 · function

```
FString Verse::Names::UEFuncToVerseName(FName UEName)
```

AST · строки 497–500

```
499 Возвращает UEFuncToVerseName(UEName.ToString())
```

<a id="sym-1249796"></a>

## Verse::Names::GetVerseDeadPrefix

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 502 · function

```
FStringView Verse::Names::GetVerseDeadPrefix()
```

AST · строки 502–505

```
504 Возвращает Private::DeadPrefix
```

<a id="sym-1249797"></a>

## Verse::Names::HasVerseDeadPrefix

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 507 · function

```
bool Verse::Names::HasVerseDeadPrefix(FStringView Name)
```

Возвращает результат Name.StartsWith с аргументами Private::DeadPrefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает Name.StartsWith(Private::DeadPrefix)
```

<a id="sym-1249798"></a>

## Verse::Names::AddVerseDeadPrefix

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 512 · function

```
FString Verse::Names::AddVerseDeadPrefix(FStringView Name)
```

AST · строки 512–515

```
514 Возвращает HasVerseDeadPrefix(Name) ? FString(Name) : FString::Format(TEXT("{0}{1}"), {Private::DeadPrefix, Name})
```

<a id="sym-1249799"></a>

## Verse::Names::RemoveVerseDeadPrefix

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 517 · function

```
FStringView Verse::Names::RemoveVerseDeadPrefix(FStringView Name)
```

AST · строки 517–520

```
519 Возвращает HasVerseDeadPrefix(Name) ? Name.RightChop(Private::DeadPrefix.Len()) : Name
```

<a id="sym-1249800"></a>

## Verse::Names::MakeTypeDead

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 522 · function

```
void Verse::Names::MakeTypeDead(UObject * Object,UObject * NewOuter)
```

AST · строки 522–528

```
524 Вызывает check(Object != nullptr)
525 Вызывает check(NewOuter != nullptr)
526 Объявляет — const FName NewNameUnique = MakeUniqueObjectName(NewOuter, Object->GetClass(), *AddVerseDeadPrefix(Object->GetName()));
527 Объявляет — const bool bRenameSuccess = Object->Rename(*NewNameUnique.ToString(), NewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional);
```

<a id="sym-1249801"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Private/VerseVM/VVMNames.cpp, строка 530 · function

```
FString Verse::Names::GetDecoratedName(FProperty * Property)
```

AST · строки 530–558

```
532 Объявляет — bool bWasVerseName = false;
533 Объявляет — FString PropertyName = ::Verse::Names::UEPropToVerseName(Property->GetFName(), &bWasVerseName);
534 Если (!bWasVerseName)
536   Возвращает {}
539 Если (UVerseClass* Class = Cast<UVerseClass>(Property->GetOwnerClass()))
541   Если (Class->MangledPackageVersePath.IsNone())
543     Возвращает {}
546   Объявляет — FString PackageVersePath = Verse::Names::Private::UnmangleCasedName(Class->MangledPackageVersePath);
547   Объявляет — FString Path = Class->PackageRelativeVersePath.IsEmpty() ? PackageVersePath : PackageVersePath / Class->PackageRelativeVersePath;
548   Возвращает GetDecoratedName<TCHAR>(Path, FString(), PropertyName).ToString()
550 Если (UVerseStruct* Struct = Cast<UVerseStruct>(Property->GetOwnerStruct()))
552   Объявляет — FString Path = FString(Struct->QualifiedName);
553   Вызывает Path.ReplaceInline(TEXT(":)"), TEXT("/"))
554   Обновляет Path операцией += с TEXT(":)")
555   Возвращает Path + PropertyName
557 Возвращает {}
```

<a id="sym-1249802"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VNativeConstructorWrapper)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249803"></a>

## Verse::VNativeConstructorWrapper::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 18 · function

```
void Verse::VNativeConstructorWrapper::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 18–23

```
20 Вызывает Visitor.Visit(NativeObject, TEXT("NativeObject"))
21 Вызывает Visitor.Visit(SelfPlaceholder, TEXT("SelfPlaceholder"))
22 Вызывает Visitor.Visit(Fields, NumFields, TEXT("Fields"))
```

<a id="sym-1249804"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 25 · function

```
VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,VNativeStruct & NativeStruct)
```

Границы Ctags · строки 25–30

```
27 Объявляет — VShape* Shape = NativeStruct.GetEmergentType()->Shape.Get();
28 Объявляет — int32 NumFields = Shape ? Shape->GetMaxFieldIndex() : 0;
29 Возвращает *new (Context.AllocateFastCell(offsetof(VNativeConstructorWrapper, Fields) + sizeof(VRestValue) * NumFields)) VNativeConstructorWrapper(Context, Class, NativeStruct, Shape, NumFields)
```

<a id="sym-1249805"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 32 · function

```
VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,UObject * NativeObject)
```

Границы Ctags · строки 32–37

```
34 Объявляет — VShape* Shape = UVerseClass::GetShape(Context, NativeObject->GetClass());
35 Вызывает V_DIE_UNLESS(Shape)
36 Возвращает VNativeConstructorWrapper::New(Context, Class, *Shape, NativeObject)
```

<a id="sym-1249806"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 39 · function

```
VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,VShape & Shape,UObject * NativeObject)
```

Границы Ctags · строки 39–43

```
41 Объявляет — int32 NumFields = Shape.GetMaxFieldIndex();
42 Возвращает *new (Context.AllocateFastCell(offsetof(VNativeConstructorWrapper, Fields) + sizeof(VRestValue) * NumFields)) VNativeConstructorWrapper(Context, Class, NativeObject, &Shape, NumFields)
```

<a id="sym-1249807"></a>

## Verse::VNativeConstructorWrapper::VNativeConstructorWrapper

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 45 · function

```
Verse::VNativeConstructorWrapper::VNativeConstructorWrapper(FAllocationContext Context,VClass & Class,VNativeStruct & NativeStruct,VShape * Shape,int32 NumFields)
```

AST · строки 45–68

```
46 Инициализирует — : VCell(Context, &Class.GetOrCreateEmergentTypeForNativeConstructorWrapper(Context)) , SelfPlaceholder(0) , NativeObject(Context, NativeStruct) , NumFields(NumFields)
51 Цикл — for (int32 FieldIndex = 0; FieldIndex < NumFields; ++FieldIndex)
54   Операция — new (&Fields[FieldIndex]) VRestValue(0)
57 Если (Shape)
59   Цикл — for (auto It = Shape->Fields.CreateIterator(); It; ++It)
61     Если (!It->Value.IsProperty())
63       Объявляет — int32 FieldIndex = It.GetId().AsInteger();
64       Вызывает Fields[FieldIndex].SetNonCellNorPlaceholder(VValue())
```

<a id="sym-1249808"></a>

## Verse::VNativeConstructorWrapper::VNativeConstructorWrapper

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeConstructorWrapper.cpp, строка 70 · function

```
Verse::VNativeConstructorWrapper::VNativeConstructorWrapper(FAllocationContext Context,VClass & Class,UObject * NativeObject,VShape * Shape,int32 NumFields)
```

AST · строки 70–90

```
71 Инициализирует — : VCell(Context, &Class.GetOrCreateEmergentTypeForNativeConstructorWrapper(Context)) , SelfPlaceholder(0) , NativeObject(Context, NativeObject) , NumFields(NumFields)
76 Цикл — for (int32 FieldIndex = 0; FieldIndex < NumFields; ++FieldIndex)
79   Операция — new (&Fields[FieldIndex]) VRestValue(0)
82 Цикл — for (auto It = Shape->Fields.CreateIterator(); It; ++It)
84   Если (!It->Value.IsProperty())
86     Объявляет — int32 FieldIndex = It.GetId().AsInteger();
87     Вызывает Fields[FieldIndex].SetNonCellNorPlaceholder(VValue())
```

<a id="sym-1249809"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VNativeProcedure)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249810"></a>

## Verse::VNativeProcedure::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 19 · function

```
void Verse::VNativeProcedure::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 19–22

```
21 Вызывает Visitor.Visit(Name, TEXT("Name"))
```

<a id="sym-1249811"></a>

## Verse::VNativeProcedure::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 24 · function

```
void Verse::VNativeProcedure::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 24–35

```
26 Если (IsCellFormat(Format))
28   Вызывает Builder.Append(TEXT("Name="))
29   Вызывает Name->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
31 Иначе
33   Операция — Builder << Name->AsStringView()
```

<a id="sym-1249812"></a>

## Verse::VNativeProcedure::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 37 · function

```
void Verse::VNativeProcedure::SerializeLayout(FAllocationContext Context,VNativeProcedure * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 37–43

```
39 Если (Visitor.IsLoading())
41   Записывает в This значение new (Context.AllocateFastCell(sizeof(VNativeProcedure))) VNativeProcedure(Context, 0, nullptr, nullptr)
```

<a id="sym-1249813"></a>

## Verse::VNativeProcedure::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 45 · function

```
void Verse::VNativeProcedure::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 45–49

```
47 Вызывает Visitor.Visit(NumPositionalParameters, TEXT("NumPositionalParameters"))
48 Вызывает Visitor.Visit(Name, TEXT("Name"))
```

<a id="sym-1249814"></a>

## Verse::VNativeProcedure::SetThunk

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeProcedure.cpp, строка 51 · function

```
void Verse::VNativeProcedure::SetThunk(Verse::VPackage * Package,FUtf8StringView VerseScopePath,FUtf8StringView DecoratedName,FThunkFn NativeThunkPtr)
```

AST · строки 51–70

```
62 Объявляет — TUtf8StringBuilder<Names::DefaultNameLength> Name = Names::GetDecoratedName<UTF8CHAR>(VerseScopePath, DecoratedName, DecoratorString);
63 Объявляет — Verse::VNativeProcedure* Procedure = Package->LookupDefinition<Verse::VNativeProcedure>(Name.ToView());
64 Если (!ensureMsgf(Procedure, TEXT("Could not find %s"), StringCast<TCHAR>(Name.ToString()).Get()))
66   Завершает вызов без значения
69 Записывает в Procedure->Thunk значение NativeThunkPtr
```

<a id="sym-1249815"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 33 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VNativeRef)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249816"></a>

## Verse::VNativeRef::GetData

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 36 · function

```
TPair<void *,FProperty * > Verse::VNativeRef::GetData(FAllocationContext Context)
```

AST · строки 36–90

```
38 Если (UObject* Object = Base.Get().ExtractUObject())
40   Вызывает V_DIE_UNLESS(Type == EType::FProperty)
41   Возвращает {Object, UProperty}
43 Иначе
43   Если (VNativeStruct* Struct = Base.Get().DynamicCast<VNativeStruct>())
45     Вызывает V_DIE_UNLESS(Type == EType::FProperty)
46     Возвращает {Struct->GetStruct(), UProperty}
48   Иначе
48     Если (VNativeRef* Ref = Base.Get().DynamicCast<VNativeRef>())
50       Объявляет — void* Container;
51       Объявляет — FProperty* Property;
52       Записывает в Tie(Container, Property) значение Ref->GetData(Context)
53       Если (Container == nullptr)
55         Возвращает {nullptr, nullptr}
58       Если (Type == EType::FProperty)
60         Возвращает {Property->ContainerPtrToValuePtr<void>(Container), UProperty}
62       Иначе
62         Если (Type == EType::Index)
64           Если (Epoch != Context.GetWriteEpoch())
66             Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_InvalidRef, FText::FromString("Potentially-invalidated native ref"))
67             Возвращает {nullptr, nullptr}
70           Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
72             Объявляет — FScriptArrayHelper_InContainer NativeValue(ArrayProperty, Container);
73             Возвращает {NativeValue.GetRawPtr(Index), ArrayProperty->Inner}
75           Иначе
75             Если (FVerseStringProperty* StringProperty = CastField<FVerseStringProperty>(Property))
78               Объявляет — const FNativeString* NativeValue = StringProperty->ContainerPtrToValuePtr<FNativeString>(Container);
79               Объявляет — const FNativeString::ElementType& Data = (*NativeValue)[Index];
80               Возвращает {&const_cast<FNativeString::ElementType&>(Data), StringProperty->Inner}
82             Иначе
82               Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
84                 Объявляет — FScriptMapHelper_InContainer NativeValue(MapProperty, Container);
85                 Возвращает {NativeValue.GetPairPtr(Index), MapProperty->ValueProp}
89 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249817"></a>

## Verse::VNativeRef::Call

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 92 · function

```
FOpResult Verse::VNativeRef::Call(FAllocationContext Context,VValue Argument,bool bSet)
```

AST с фрагментами · строки 92–171

```
94 Объявляет — void* Container;
95 Объявляет — FProperty* Property;
96 Записывает в Tie(Container, Property) значение VNativeRef::GetData(Context)
97 Если (Container == nullptr)
99   Возвращает {FOpResult::Error}
102 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
104   Объявляет — FScriptArrayHelper_InContainer NativeValue(ArrayProperty, Container);
105   Если (Argument.IsInt32() && NativeValue.IsValidIndex(Argument.AsInt32()))
107     Вызывает V_RETURN(VNativeRef::New(Context, this, Argument.AsInt32()))
109   Иначе
111     Возвращает {FOpResult::Fail}
114 Иначе
114   Если (FVerseStringProperty* StringProperty = CastField<FVerseStringProperty>(Property))
116     Объявляет — FNativeString* NativeValue = StringProperty->ContainerPtrToValuePtr<FNativeString>(Container);
117     Если (Argument.IsInt32() && NativeValue->IsValidIndex(Argument.AsInt32()))
119       Вызывает V_RETURN(VNativeRef::New(Context, this, Argument.AsInt32()))
121     Иначе
123       Возвращает {FOpResult::Fail}
126   Иначе
126     Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
128       Объявляет — void* Key = MapProperty->KeyProp->AllocateAndInitializeValue();
129       Операция — ON_SCOPE_EXIT { MapProperty->KeyProp->DestroyAndFreeValue(Key); }
134       Объявляет — FOpResult Result = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Key, MapProperty->KeyProp, Argument);
135       Если (!Result.IsReturn())
137         Возвращает Result
140       Объявляет — FScriptMapHelper_InContainer NativeValue(MapProperty, Container);
141       Объявляет — int32 InternalIndex = NativeValue.FindMapPairIndexFromHash(Key);
142       Если (bSet && InternalIndex == INDEX_NONE)
145         Вызывает Context.BumpWriteEpoch()
147         Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&NativeValue, Key] { NativeValue.FindOrAdd(Key); });
148         Если (Status != AutoRTFM::ETransactionStatus::Executing)
150           Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_NativeInternal, FText::FromString("Closed write to native field did not yield AutoRTFM::ETransactionStatus::Executing"))
151           Возвращает {FOpResult::Error}
155         Записывает в InternalIndex значение NativeValue.FindMapPairIndexFromHash(Key)
158       Если (InternalIndex != INDEX_NONE)
160         Вызывает V_RETURN(VNativeRef::New(Context, this, InternalIndex))
162       Иначе
164         Возвращает {FOpResult::Fail}
167     Иначе
169       Вызывает V_DIE("Unknown callee")
```

<a id="sym-1249818"></a>

## Verse::VNativeRef::Call::__anoncdb7586b0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 147 · function

```
Verse::VNativeRef::Call::__anoncdb7586b0102
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [&NativeValue, Key]
147 Вызывает NativeValue.FindOrAdd(Key)
```

<a id="sym-1249819"></a>

## Verse::VNativeRef::LoadField

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 173 · function

```
FOpResult Verse::VNativeRef::LoadField(FAllocationContext Context,VUniqueString & FieldName)
```

AST · строки 173–209

```
175 Объявляет — void* Container;
176 Объявляет — FProperty* Property;
177 Записывает в Tie(Container, Property) значение GetData(Context)
178 Если (Container == nullptr)
180   Возвращает {FOpResult::Error}
183 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
185   Объявляет — VShape* Shape = nullptr;
186   Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(StructProperty->Struct))
188     Записывает в Shape значение &VerseStruct->Shape.Get(Context).StaticCast<VShape>()
190   Иначе
192     Записывает в Shape значение GlobalProgram->LookupShape(Context, StructProperty->Struct)
194   Вызывает V_DIE_UNLESS(Shape)
196   Объявляет — const VShape::VEntry* Field = Shape->GetField(FieldName);
197   Выбор ветви — switch (Field->Type)
199     Ветка EFieldType::FProperty
200       Вызывает V_RETURN(VNativeRef::New(Context, this, Field->UProperty))
201     Ветка EFieldType::FVerseProperty
203       Объявляет — void* Data = Property->ContainerPtrToValuePtr<void>(Container);
204       Вызывает V_RETURN(Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Get(Context))
208 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249820"></a>

## Verse::VNativeRef::Get

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 211 · function

```
FOpResult Verse::VNativeRef::Get(FAllocationContext Context)
```

AST · строки 211–221

```
213 Объявляет — void* Container;
214 Объявляет — FProperty* Property;
215 Записывает в Tie(Container, Property) значение GetData(Context)
216 Если (Container == nullptr)
218   Возвращает {FOpResult::Error}
220 Возвращает VNativeRef::Get(Context, Container, Property)
```

<a id="sym-1249821"></a>

## Verse::VNativeRef::Get

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 223 · function

```
FOpResult Verse::VNativeRef::Get(FAllocationContext Context,const void * Container,FProperty * Property)
```

AST · строки 223–232

```
225 Объявляет — VValue Value = VNativeRef::Peek(Context, Container, Property);
226 Если (UNLIKELY(Value.IsUninitialized()))
228   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_NativeInternal, FText::FromString("Null UObject encountered."))
229   Возвращает {FOpResult::Error}
231 Вызывает V_RETURN(Value)
```

<a id="sym-1249822"></a>

## Verse::VNativeRef::Peek

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 234 · function

```
VValue Verse::VNativeRef::Peek(FAllocationContext Context,const void * Container,FProperty * Property)
```

AST · строки 234–379

```
236 Если (FVRestValueProperty* ValueProperty = CastField<FVRestValueProperty>(Property))
239   Объявляет — VRestValue* NativeValue = ValueProperty->ContainerPtrToValuePtr<VRestValue>(const_cast<void*>(Container));
240   Возвращает NativeValue->Get(Context)
242 Иначе
242   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
244     Объявляет — UEnum* UeEnum = EnumProperty->GetEnum();
245     Если (UeEnum == StaticEnum<EVerseTrue>())
248       Объявляет — const EVerseTrue* NativeValue = EnumProperty->ContainerPtrToValuePtr<EVerseTrue>(Container);
249       Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
253     Объявляет — UVerseEnum* VerseEnum = CastChecked<UVerseEnum>(UeEnum);
254     Объявляет — VEnumeration* Enumeration = VerseEnum->Enumeration.Get();
255     Вызывает V_DIE_UNLESS(EnumProperty->GetUnderlyingProperty()->IsA<FByteProperty>())
256     Объявляет — const uint8* NativeValue = EnumProperty->ContainerPtrToValuePtr<uint8>(Container);
257     Возвращает Enumeration->GetEnumeratorChecked(*NativeValue)
259   Иначе
259     Если (FBoolProperty* LogicProperty = CastField<FBoolProperty>(Property))
261       Объявляет — const bool* NativeValue = LogicProperty->ContainerPtrToValuePtr<bool>(Container);
262       Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
264     Иначе
264       Если (FInt64Property* IntProperty = CastField<FInt64Property>(Property))
266         Объявляет — const int64* NativeValue = IntProperty->ContainerPtrToValuePtr<int64>(Container);
267         Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
269       Иначе
269         Если (FDoubleProperty* FloatProperty = CastField<FDoubleProperty>(Property))
271           Объявляет — const double* NativeValue = FloatProperty->ContainerPtrToValuePtr<double>(Container);
272           Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
274         Иначе
274           Если (FByteProperty* CharProperty = CastField<FByteProperty>(Property))
276             Объявляет — const UTF8CHAR* NativeValue = CharProperty->ContainerPtrToValuePtr<UTF8CHAR>(Container);
277             Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
279           Иначе
279             Если (FIntProperty* Char32Property = CastField<FIntProperty>(Property))
281               Объявляет — const UTF32CHAR* NativeValue = Char32Property->ContainerPtrToValuePtr<UTF32CHAR>(Container);
282               Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
284             Иначе
284               Если (FClassProperty* TypeProperty = CastField<FClassProperty>(Property))
288               Иначе
288                 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
290                   Если (ObjectProperty->PropertyClass == UStruct::StaticClass())
294                   Иначе
296                     Если (UObject* const* NativeValue = ObjectProperty->ContainerPtrToValuePtr<UObject*>(Container); *NativeValue)
298                       Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
300                     Возвращает VValue()
303                 Иначе
303                   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
305                     Если (StructProperty->Struct == FVerseRational::StaticStruct())
307                       Объявляет — const FVerseRational* NativeValue = StructProperty->ContainerPtrToValuePtr<FVerseRational>(Container);
308                       Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
311                     Объявляет — const void* NativeValue = StructProperty->ContainerPtrToValuePtr<void>(Container);
312                     Возвращает VNativeRef::PeekStruct(Context, NativeValue, StructProperty->Struct)
314                   Иначе
314                     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
316                       Объявляет — FScriptArrayHelper_InContainer NativeValue(ArrayProperty, Container);
317                       Объявляет — int NumElements = NativeValue.Num();
318                       Объявляет — VArray& Array = VArray::New(Context, NumElements, [Context, ArrayProperty, &NativeValue](uint32 Index) -> VValue { // If an error occurs, Peek will return an uninitialized VValue, which will immediately halt VArray construction. return VNativeRef::Peek(Context, NativeValue.GetElementPtr(Index), ArrayProperty->Inner); });
322                       Если (NumElements > 0 && Array.GetArrayType() == EArrayType::None)
325                         Возвращает VValue()
327                       Возвращает Array
329                     Иначе
329                       Если (FVerseStringProperty* StringProperty = CastField<FVerseStringProperty>(Property))
331                         Объявляет — const FNativeString* NativeValue = StringProperty->ContainerPtrToValuePtr<FNativeString>(Container);
332                         Возвращает FNativeConverter::ToVValue(Context, *NativeValue)
334                       Иначе
334                         Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
336                           Объявляет — FScriptMapHelper_InContainer NativeValue(MapProperty, Container);
337                           Объявляет — FScriptMapHelper::FIterator Iter = NativeValue.CreateIterator();
338                           Объявляет — int NumElements = NativeValue.Num();
339                           Объявляет — VMapBase& Map = VMapBase::New<VMap>(Context, NumElements, [Context, MapProperty, &NativeValue, &Iter](uint32 I) -> TPair<VValue, VValue> { void* Data = NativeValue.GetPairPtr(Iter); ++Iter; // If an error occurs, Peek will return an uninitialized VValue, which will immediately halt VMap construction. VValue EntryKey = VNativeRef::Peek(Context, Data, MapProperty->KeyProp); VValue EntryValue = VNativeRef::Peek(Context, Data, MapProperty->ValueProp); return {EntryKey, EntryValue}; });
347                           Если (NumElements > 0 && Map.Num() == 0)
350                             Возвращает VValue()
352                           Возвращает Map
354                         Иначе
354                           Если (FOptionalProperty* OptionProperty = CastField<FOptionalProperty>(Property))
356                             Объявляет — const void* NativeValue = OptionProperty->ContainerPtrToValuePtr<void>(Container);
357                             Если (OptionProperty->IsSet(NativeValue))
359                               Объявляет — VValue Inner = VNativeRef::Peek(Context, NativeValue, OptionProperty->GetValueProperty());
360                               Если (Inner.IsUninitialized())
362                                 Возвращает Inner
364                               Возвращает VOption::New(Context, Inner)
366                             Иначе
368                               Возвращает GlobalFalse()
373 Ветка препроцессора — #if WITH_EDITORONLY_DATA
375   Возвращает FVRestValueProperty::ConvertToVValueLegacy(Context, Container, Property)
376   Ветка препроцессора — #else
377     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249823"></a>

## Verse::VNativeRef::Peek::__anoncdb7586b0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 318 · function

```
VValue Verse::VNativeRef::Peek::__anoncdb7586b0202(uint32 Index)
```

Лямбда AST · строки 318–321

```
318 Захват лямбды — [Context, ArrayProperty, &NativeValue]
320 Возвращает VNativeRef::Peek(Context, NativeValue.GetElementPtr(Index), ArrayProperty->Inner)
```

<a id="sym-1249824"></a>

## Verse::VNativeRef::Peek::__anoncdb7586b0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 339 · function

```
TPair<VValue,VValue> Verse::VNativeRef::Peek::__anoncdb7586b0302(uint32 I)
```

Лямбда AST · строки 339–346

```
339 Захват лямбды — [Context, MapProperty, &NativeValue, &Iter]
340 Объявляет — void* Data = NativeValue.GetPairPtr(Iter);
341 Операция — ++Iter
343 Объявляет — VValue EntryKey = VNativeRef::Peek(Context, Data, MapProperty->KeyProp);
344 Объявляет — VValue EntryValue = VNativeRef::Peek(Context, Data, MapProperty->ValueProp);
345 Возвращает {EntryKey, EntryValue}
```

<a id="sym-1249825"></a>

## Verse::VNativeRef::GetStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 381 · function

```
FOpResult Verse::VNativeRef::GetStruct(FAllocationContext Context,const void * Data,UScriptStruct * Struct)
```

AST · строки 381–390

```
383 Объявляет — VValue Value = VNativeRef::PeekStruct(Context, Data, Struct);
384 Если (Value.IsUninitialized())
386   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_NativeInternal, FText::FromString("Null UObject encountered."))
387   Возвращает {FOpResult::Error}
389 Вызывает V_RETURN(Value)
```

<a id="sym-1249826"></a>

## Verse::VNativeRef::PeekStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 392 · function

```
VValue Verse::VNativeRef::PeekStruct(FAllocationContext Context,const void * Data,UScriptStruct * Struct)
```

AST · строки 392–470

```
394 Объявляет — VClass* Class = nullptr;
395 Объявляет — VShape* Shape = nullptr;
396 Если (UVerseStruct* UeStruct = Cast<UVerseStruct>(Struct))
398   Если (UeStruct->IsTuple())
400     Объявляет — uint32 NumElements = 0;
401     Цикл — for (TFieldIterator<FProperty> Counter(UeStruct); Counter; ++Counter)
403       Операция — ++NumElements
405     Объявляет — TFieldIterator<FProperty> Iterator(UeStruct);
407     Объявляет — VArray& Array = VArray::New(Context, NumElements, [Context, Data, &Iterator](uint32 Index) { // If an error occurs, Peek will return an uninitialized VValue, which will immediately halt VArray construction. VValue TupleElem = VNativeRef::Peek(Context, Data, *Iterator); ++Iterator; return TupleElem; });
413     Если (NumElements > 0 && Array.GetArrayType() == EArrayType::None)
416       Возвращает VValue()
418     Возвращает Array
421   Записывает в Class значение UeStruct->Class.Get()
422   Записывает в Shape значение &UeStruct->Shape.Get(Context).StaticCast<VShape>()
424 Иначе
426   Объявляет — VNamedType* ImportedType = GlobalProgram->LookupImport(Context, Struct);
427   Если (ImportedType)
429     Записывает в Class значение &ImportedType->StaticCast<VClass>()
433 Вызывает V_DIE_UNLESS(Class)
435 Если (Class->IsNativeRepresentation())
437   Объявляет — VEmergentType& EmergentType = Class->GetOrCreateEmergentTypeForNativeStruct(Context);
438   Объявляет — VNativeStruct& NativeStruct = VNativeStruct::NewUninitialized(Context, EmergentType);
439   Объявляет — bool const bCopyInClosed = AutoRTFM::IsTransactional() && !CVarUObjectLeniency.GetValueOnAnyThread();
440   Объявляет — FOpResult Result = Context.CloseIf(bCopyInClosed, [&] { Struct->CopyScriptStruct(NativeStruct.GetStruct(), Data); });
443   Вызывает V_DIE_UNLESS(Result.IsReturn())
444   Возвращает NativeStruct
447 Вызывает V_DIE_UNLESS(Shape)
448 Объявляет — TArray<VArchetype::VEntry> ArchetypeEntries;
449 Вызывает ArchetypeEntries.Reserve(Shape->GetNumFields())
450 Цикл — for (VShape::FieldsMap::TIterator ShapeEntry = Shape->CreateFieldsIterator(); ShapeEntry; ++ShapeEntry)
452   Вызывает ArchetypeEntries.Add(VArchetype::VEntry::ObjectField(Context, *ShapeEntry->Key))
454 Объявляет — VArchetype& Archetype = VArchetype::New(Context, VValue(), ArchetypeEntries);
455 Объявляет — VValueObject& ValueStruct = Class->NewVObject(Context, Archetype);
456 Цикл — for (VShape::FieldsMap::TIterator ShapeEntry = Shape->CreateFieldsIterator(); ShapeEntry; ++ShapeEntry)
458   Объявляет — bool bCreated = ValueStruct.CreateField(Context, *ShapeEntry->Key);
459   Вызывает V_DIE_UNLESS(bCreated)
460   Вызывает V_DIE_UNLESS(ShapeEntry->Value.Type == EFieldType::FProperty || ShapeEntry->Value.Type == EFieldType::FVerseProperty)
461   Объявляет — VValue Value = VNativeRef::Peek(Context, Data, ShapeEntry->Value.UProperty);
462   Если (Value.IsUninitialized())
464     Возвращает Value
466   Объявляет — FOpResult Result = ValueStruct.SetField(Context, *ShapeEntry->Key, Value);
467   Вызывает V_DIE_UNLESS(Result.IsReturn())
469 Возвращает ValueStruct
```

<a id="sym-1249827"></a>

## Verse::VNativeRef::PeekStruct::__anoncdb7586b0402

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 407 · function

```
Verse::VNativeRef::PeekStruct::__anoncdb7586b0402(uint32 Index)
```

Лямбда AST · строки 407–412

```
407 Захват лямбды — [Context, Data, &Iterator]
409 Объявляет — VValue TupleElem = VNativeRef::Peek(Context, Data, *Iterator);
410 Операция — ++Iterator
411 Возвращает TupleElem
```

<a id="sym-1249828"></a>

## Verse::VNativeRef::PeekStruct::__anoncdb7586b0502

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 440 · function

```
Verse::VNativeRef::PeekStruct::__anoncdb7586b0502
```

Лямбда AST · строки 440–442

```
440 Захват лямбды — [&]
441 Вызывает Struct->CopyScriptStruct(NativeStruct.GetStruct(), Data)
```

<a id="sym-1249829"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 472 · function

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,VValue Value)
```

AST · строки 472–483

```
474 Объявляет — void* Container;
475 Объявляет — FProperty* Property;
476 Записывает в Tie(Container, Property) значение GetData(Context)
477 Если (Container == nullptr)
479   Возвращает {FOpResult::Error}
482 Возвращает Set<EWriteMode::Transactional>(Context, nullptr, Container, Property, Value)
```

<a id="sym-1249830"></a>

## Verse::VNativeRef::SetNonTransactionally

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 485 · function

```
FOpResult Verse::VNativeRef::SetNonTransactionally(FAllocationContext Context,VValue Value)
```

AST · строки 485–496

```
487 Объявляет — void* Container;
488 Объявляет — FProperty* Property;
489 Записывает в Tie(Container, Property) значение GetData(Context)
490 Если (Container == nullptr)
492   Возвращает {FOpResult::Error}
495 Возвращает Set<EWriteMode::NonTransactional>(Context, nullptr, Container, Property, Value)
```

<a id="sym-1249831"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 498 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,UObject * Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249832"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 499 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,VNativeStruct * Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249833"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 500 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,std::nullptr_t Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1249834"></a>

## Verse::__anoncdb7586b0611::WriteImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 511 · function

```
AUTORTFM_DISABLE FOpResult Verse::__anoncdb7586b0611::WriteImpl(FAllocationContext Context,AUTORTFM_IMPLICIT_ENABLE FunctionType F)
```

AST · строки 511–528

```
513 Если (WriteMode == EWriteMode::Transactional)
515   Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close(F);
516   Если (Status != AutoRTFM::ETransactionStatus::Executing)
518     Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_NativeInternal, FText::FromString("Closed write to native field did not yield AutoRTFM::ETransactionStatus::Executing"))
519     Возвращает {FOpResult::Error}
522 Иначе
524   Вызывает F()
527 Возвращает {FOpResult::Return}
```

<a id="sym-1249835"></a>

## Verse::__anoncdb7586b0611::Assign

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 531 · function

```
AUTORTFM_DISABLE FOpResult Verse::__anoncdb7586b0611::Assign(FAllocationContext Context,ValueType * ValuePtr,ValueType NativeValue)
```

AST · строки 531–542

```
533 Если (WriteMode == EWriteMode::Transactional)
535   Вызывает AutoRTFM::Assign(*ValuePtr, NativeValue)
537 Иначе
539   Записывает в *ValuePtr значение NativeValue
541 Возвращает {FOpResult::Return}
```

<a id="sym-1249836"></a>

## Verse::__anoncdb7586b0611::SetImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 545 · function

```
AUTORTFM_DISABLE FOpResult Verse::__anoncdb7586b0611::SetImpl(FAllocationContext Context,void * Container,FProperty * Property,VValue Value)
```

AST · строки 545–553

```
547 Объявляет — TFromVValue<ValueType> NativeValue;
548 Объявляет — FOpResult Result = FNativeConverter::FromVValue(Context, Value, NativeValue);
549 Вызывает OP_RESULT_HELPER(Result)
551 Объявляет — ValueType* ValuePtr = Property->ContainerPtrToValuePtr<ValueType>(Container);
552 Возвращает Assign<WriteMode>(Context, ValuePtr, NativeValue.GetValue())
```

<a id="sym-1249837"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 557 · function

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,BaseType Base,void * Container,FProperty * Property,VValue Value)
```

AST с фрагментами · строки 557–824

```
559 Если (FVRestValueProperty* ValueProperty = CastField<FVRestValueProperty>(Property))
562   Объявляет — VRestValue* NativeValue = ValueProperty->ContainerPtrToValuePtr<VRestValue>(const_cast<void*>(Container));
563   Вызывает NativeValue->Set<WriteMode>(Context, Value)
564   Возвращает {FOpResult::Return}
566 Иначе
566   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
568     Объявляет — UEnum* UeEnum = EnumProperty->GetEnum();
569     Если (UeEnum == StaticEnum<EVerseTrue>())
571       Возвращает SetImpl<WriteMode, EVerseTrue>(Context, Container, EnumProperty, Value)
574     Вызывает V_REQUIRE_CONCRETE(Value)
575     Вызывает V_DIE_UNLESS(Value.IsCellOfType<VEnumerator>() && EnumProperty->GetUnderlyingProperty()->IsA<FByteProperty>())
577     Объявляет — VEnumerator& Enumerator = Value.StaticCast<VEnumerator>();
578     Объявляет — uint8 NativeValue = static_cast<uint8>(Enumerator.GetIntValue());
579     Если (NativeValue != Enumerator.GetIntValue())
581       Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_NativeInternal, FText::FromString("Native enumerators must be integers between 0 and 255"))
582       Возвращает {FOpResult::Error}
584     Объявляет — uint8* ValuePtr = EnumProperty->ContainerPtrToValuePtr<uint8>(Container);
585     Возвращает Assign<WriteMode>(Context, ValuePtr, NativeValue)
587   Иначе
587     Если (FBoolProperty* LogicProperty = CastField<FBoolProperty>(Property))
589       Возвращает SetImpl<WriteMode, bool>(Context, Container, LogicProperty, Value)
591 Если (FInt64Property* IntProperty = CastField<FInt64Property>(Property))
593   Возвращает SetImpl<WriteMode, int64>(Context, Container, IntProperty, Value)
595 Иначе
595   Если (FDoubleProperty* FloatProperty = CastField<FDoubleProperty>(Property))
597     Возвращает SetImpl<WriteMode, double>(Context, Container, FloatProperty, Value)
599   Иначе
599     Если (FByteProperty* CharProperty = CastField<FByteProperty>(Property))
601       Возвращает SetImpl<WriteMode, UTF8CHAR>(Context, Container, CharProperty, Value)
603     Иначе
603       Если (FIntProperty* Char32Property = CastField<FIntProperty>(Property))
605         Возвращает SetImpl<WriteMode, UTF32CHAR>(Context, Container, Char32Property, Value)
607       Иначе
607         Если (FClassProperty* TypeProperty = CastField<FClassProperty>(Property))
611         Иначе
611           Если (FObjectProperty* ClassProperty = CastField<FObjectProperty>(Property))
613             Если (ClassProperty->PropertyClass == UStruct::StaticClass())
617             Иначе
621               Объявляет — TFromVValue<TNonNullPtr<UObject>> NativeValue;
622               Объявляет — FOpResult Result = FNativeConverter::FromVValue(Context, Value, NativeValue);
623               Вызывает OP_RESULT_HELPER(Result)
625               Возвращает WriteImpl<WriteMode>(Context, [ClassProperty, Container, &NativeValue] { TNonNullPtr<TObjectPtr<UObject>>* ValuePtr = ClassProperty->template ContainerPtrToValuePtr<TNonNullPtr<TObjectPtr<UObject>>>(Container); *ValuePtr = NativeValue.GetValue().Get(); })
631           Иначе
631             Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
633               Вызывает V_REQUIRE_CONCRETE(Value)
635               Если (StructProperty->Struct == FVerseRational::StaticStruct())
637                 Возвращает SetImpl<WriteMode, FVerseRational>(Context, Container, StructProperty, Value)
640               Объявляет — void* ValuePtr = StructProperty->ContainerPtrToValuePtr<void>(Container);
641               Объявляет — auto WriteStruct = [Context, StructProperty, ValuePtr](const auto& F) -> FOpResult { UScriptStruct* ScriptStruct = StructProperty->Struct; // Write the converted struct into temporary storage. TArray<std::byte, TInlineAllocator<64>> TempStorage; TempStorage.AddUninitialized(ScriptStruct->GetStructureSize() + ScriptStruct->GetMinAlignment() - 1); std::byte* AlignedTempStorage = Align(TempStorage.GetData(), ScriptStruct->GetMinAlignment()); StructProperty->InitializeValue(AlignedTempStorage); FOpResult InitResult = F(AlignedTempStorage); ON_SCOPE_EXIT { StructProperty->DestroyValue(AlignedTempStorage); }; OP_RESULT_HELPER(InitResult); // Copy the converted struct to the final destination, transactionally if necessary. return WriteImpl<WriteMode>(Context, [StructProperty, ValuePtr, AlignedTempStorage] { StructProperty->CopyCompleteValue(ValuePtr, AlignedTempStorage); }); };
662               Объявляет — VClass* Class = nullptr;
663               Объявляет — VShape* Shape = nullptr;
664               Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(StructProperty->Struct))
666                 Если (VerseStruct->IsTuple())
668                   Объявляет — VArrayBase& Array = Value.StaticCast<VArrayBase>();
669                   Возвращает WriteStruct([Context, &Array, VerseStruct](void* Dest) -> FOpResult { TFieldIterator<FProperty> Iterator(VerseStruct); for (int32 Index = 0; Index < Array.Num(); ++Index, ++Iterator) { FOpResult ElemResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Dest, *Iterator, Array.GetValue(Index)); OP_RESULT_HELPER(ElemResult); } return {FOpResult::Return}; })
680                 Записывает в Class значение VerseStruct->Class.Get()
681                 Записывает в Shape значение &VerseStruct->Shape.Get(Context).StaticCast<VShape>()
683               Иначе
685                 Объявляет — VNamedType* ImportedType = GlobalProgram->LookupImport(Context, StructProperty->Struct);
686                 Вызывает V_DIE_UNLESS(ImportedType)
687                 Записывает в Class значение &ImportedType->StaticCast<VClass>()
690               Если (Class->IsNativeRepresentation())
693                 Вызывает Context.BumpWriteEpoch()
695                 Объявляет — VNativeStruct& NativeStruct = Value.StaticCast<VNativeStruct>();
696                 Вызывает checkSlow(VNativeStruct::GetUScriptStruct(*NativeStruct.GetEmergentType()) == StructProperty->Struct)
698                 Возвращает WriteImpl<WriteMode>(Context, [StructProperty, ValuePtr, &NativeStruct] { StructProperty->CopyCompleteValue(ValuePtr, NativeStruct.GetStruct()); })
703               Вызывает V_DIE_UNLESS(Shape)
704               Объявляет — VValueObject& ValueStruct = Value.StaticCast<VValueObject>();
705               Возвращает WriteStruct([Context, &ValueStruct, StructProperty, Shape](void* Dest) -> FOpResult { for (auto ShapeEntry = Shape->CreateFieldsIterator(); ShapeEntry; ++ShapeEntry) { FOpResult LoadResult = ValueStruct.LoadField(Context, *ShapeEntry->Key); OP_RESULT_HELPER(LoadResult); V_DIE_UNLESS(ShapeEntry->Value.Type == EFieldType::FProperty || ShapeEntry->Value.Type == EFieldType::FVerseProperty); FOpResult WriteResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Dest, ShapeEntry->Value.UProperty, LoadResult.Value); OP_RESULT_HELPER(WriteResult); } return {FOpResult::Return}; })
717             Иначе
717               Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
719                 Вызывает V_REQUIRE_CONCRETE(Value)
720                 Вызывает V_DIE_UNLESS(Value.IsCellOfType<VArrayBase>())
721                 Объявляет — VArrayBase& Array = Value.StaticCast<VArrayBase>();
723                 Объявляет — FScriptArray NativeValue;
724                 Объявляет — FScriptArrayHelper Helper(ArrayProperty, &NativeValue);
725                 Объявляет — FOpResult Result = WriteImpl<WriteMode>(Context, [&] { Helper.EmptyAndAddValues(Array.Num()); });
726                 Вызывает OP_RESULT_HELPER(Result)
727                 Цикл — for (int32 Index = 0; Index < Array.Num(); Index++)
729                   Объявляет — FOpResult ElemResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Helper.GetElementPtr(Index), ArrayProperty->Inner, Array.GetValue(Index));
730                   Вызывает OP_RESULT_HELPER(ElemResult)
734                 Вызывает Context.BumpWriteEpoch()
736                 Возвращает WriteImpl<WriteMode>(Context, [ArrayProperty, Container, &NativeValue] { FScriptArrayHelper_InContainer ValuePtr(ArrayProperty, Container); ValuePtr.MoveAssign(&NativeValue); })
741               Иначе
741                 Если (FVerseStringProperty* StringProperty = CastField<FVerseStringProperty>(Property))
743                   Объявляет — TFromVValue<FNativeString> NativeString;
744                   Объявляет — FOpResult Result = FNativeConverter::FromVValue(Context, Value, NativeString);
745                   Вызывает OP_RESULT_HELPER(Result)
748                   Вызывает Context.BumpWriteEpoch()
750                   Возвращает WriteImpl<WriteMode>(Context, [StringProperty, Container, &NativeString] { FNativeString* ValuePtr = StringProperty->ContainerPtrToValuePtr<FNativeString>(Container); *ValuePtr = MoveTemp(NativeString.Value); })
755                 Иначе
755                   Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
757                     Вызывает V_REQUIRE_CONCRETE(Value)
758                     Вызывает V_DIE_UNLESS(Value.IsCellOfType<VMapBase>())
759                     Объявляет — VMapBase& Map = Value.StaticCast<VMapBase>();
761                     Объявляет — FScriptMap NativeValue;
762                     Объявляет — FScriptMapHelper Helper(MapProperty, &NativeValue);
763                     Объявляет — FOpResult Result = WriteImpl<WriteMode>(Context, [&] { Helper.EmptyValues(Map.Num()); });
764                     Вызывает OP_RESULT_HELPER(Result)
765                     Перебор — for (TPair<VValue, VValue> Pair : Map)
767                       Объявляет — int32 Index = Helper.AddDefaultValue_Invalid_NeedsRehash();
768                       Объявляет — FOpResult KeyResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Helper.GetPairPtr(Index), Helper.GetKeyProperty(), Pair.Key);
769                       Вызывает OP_RESULT_HELPER(KeyResult)
770                       Объявляет — FOpResult ValueResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Helper.GetPairPtr(Index), Helper.GetValueProperty(), Pair.Value);
771                       Вызывает OP_RESULT_HELPER(ValueResult)
773                     Вызывает Helper.Rehash()
776                     Вызывает Context.BumpWriteEpoch()
778                     Возвращает WriteImpl<WriteMode>(Context, [MapProperty, Container, &NativeValue] { FScriptMapHelper_InContainer ValuePtr(MapProperty, Container); ValuePtr.MoveAssign(&NativeValue); })
783                   Иначе
783                     Если (FOptionalProperty* OptionProperty = CastField<FOptionalProperty>(Property))
785                       Вызывает V_REQUIRE_CONCRETE(Value)
787                       Если (VOption* Option = Value.DynamicCast<VOption>())
789                         Объявляет — void* Data;
790                         Объявляет — FOpResult Result = WriteImpl<WriteMode>(Context, [OptionProperty, Container, Value, &Data] { void* ValuePtr = OptionProperty->ContainerPtrToValuePtr<void>(Container); Data = OptionProperty->MarkSetAndGetInitializedValuePointerToReplace(ValuePtr); });
794                         Вызывает OP_RESULT_HELPER(Result)
796                         Возвращает VNativeRef::Set<WriteMode>(Context, Base, Data, OptionProperty->GetValueProperty(), Option->GetValue())
798                       Иначе
800                         Вызывает V_DIE_UNLESS(Value == GlobalFalse())
803                         Вызывает Context.BumpWriteEpoch()
805                         Возвращает WriteImpl<WriteMode>(Context, [OptionProperty, Container] { void* ValuePtr = OptionProperty->ContainerPtrToValuePtr<void>(Container); OptionProperty->MarkUnset(ValuePtr); })
813 Ветка препроцессора — #if WITH_EDITORONLY_DATA
815   Возвращает WriteImpl<WriteMode>(Context, [Context, Container, Property, Value] { if (!FVRestValueProperty::ConvertFromVValueLegacy(Context, Container, Property, Value)) { V_DIE_UNLESS(false); } })
821   Ветка препроцессора — #else
822     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1249838"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0702

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 625 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0702
```

Лямбда AST · строки 625–628

```
625 Захват лямбды — [ClassProperty, Container, &NativeValue]
626 Объявляет — TNonNullPtr<TObjectPtr<UObject>>* ValuePtr = ClassProperty->template ContainerPtrToValuePtr<TNonNullPtr<TObjectPtr<UObject>>>(Container);
627 Записывает в *ValuePtr значение NativeValue.GetValue().Get()
```

<a id="sym-1249839"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0802

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 641 · function

```
FOpResult Verse::VNativeRef::Set::__anoncdb7586b0802(const auto& F)
```

Лямбда AST с фрагментами · строки 641–660

```
641 Захват лямбды — [Context, StructProperty, ValuePtr]
642 Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
645 Объявляет — TArray<std::byte, TInlineAllocator<64>> TempStorage;
646 Вызывает TempStorage.AddUninitialized(ScriptStruct->GetStructureSize() + ScriptStruct->GetMinAlignment() - 1)
647 Объявляет — std::byte* AlignedTempStorage = Align(TempStorage.GetData(), ScriptStruct->GetMinAlignment());
648 Вызывает StructProperty->InitializeValue(AlignedTempStorage)
649 Объявляет — FOpResult InitResult = F(AlignedTempStorage);
650 Операция — ON_SCOPE_EXIT { StructProperty->DestroyValue(AlignedTempStorage); }
654 Вызывает OP_RESULT_HELPER(InitResult)
657 Возвращает WriteImpl<WriteMode>(Context, [StructProperty, ValuePtr, AlignedTempStorage] { StructProperty->CopyCompleteValue(ValuePtr, AlignedTempStorage); })
```

<a id="sym-1249840"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0802::__anoncdb7586b0902

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 657 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0802::__anoncdb7586b0902
```

Лямбда AST · строки 657–659

```
657 Захват лямбды — [StructProperty, ValuePtr, AlignedTempStorage]
658 Вызывает StructProperty->CopyCompleteValue(ValuePtr, AlignedTempStorage)
```

<a id="sym-1249841"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 669 · function

```
FOpResult Verse::VNativeRef::Set::__anoncdb7586b0a02(void* Dest)
```

Лямбда AST · строки 669–677

```
669 Захват лямбды — [Context, &Array, VerseStruct]
670 Объявляет — TFieldIterator<FProperty> Iterator(VerseStruct);
671 Цикл — for (int32 Index = 0; Index < Array.Num(); ++Index, ++Iterator)
673   Объявляет — FOpResult ElemResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Dest, *Iterator, Array.GetValue(Index));
674   Вызывает OP_RESULT_HELPER(ElemResult)
676 Возвращает {FOpResult::Return}
```

<a id="sym-1249842"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 698 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0b02
```

Лямбда AST · строки 698–700

```
698 Захват лямбды — [StructProperty, ValuePtr, &NativeStruct]
699 Вызывает StructProperty->CopyCompleteValue(ValuePtr, NativeStruct.GetStruct())
```

<a id="sym-1249843"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 705 · function

```
FOpResult Verse::VNativeRef::Set::__anoncdb7586b0c02(void* Dest)
```

Лямбда AST · строки 705–715

```
705 Захват лямбды — [Context, &ValueStruct, StructProperty, Shape]
706 Цикл — for (auto ShapeEntry = Shape->CreateFieldsIterator(); ShapeEntry; ++ShapeEntry)
708   Объявляет — FOpResult LoadResult = ValueStruct.LoadField(Context, *ShapeEntry->Key);
709   Вызывает OP_RESULT_HELPER(LoadResult)
710   Вызывает V_DIE_UNLESS(ShapeEntry->Value.Type == EFieldType::FProperty || ShapeEntry->Value.Type == EFieldType::FVerseProperty)
711   Объявляет — FOpResult WriteResult = VNativeRef::Set<EWriteMode::NonTransactional>(Context, nullptr, Dest, ShapeEntry->Value.UProperty, LoadResult.Value);
712   Вызывает OP_RESULT_HELPER(WriteResult)
714 Возвращает {FOpResult::Return}
```

<a id="sym-1249844"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 725 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0d02
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — [&]
725 Вызывает Helper.EmptyAndAddValues(Array.Num())
```

<a id="sym-1249845"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 736 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0e02
```

Лямбда AST · строки 736–739

```
736 Захват лямбды — [ArrayProperty, Container, &NativeValue]
737 Объявляет — FScriptArrayHelper_InContainer ValuePtr(ArrayProperty, Container);
738 Вызывает ValuePtr.MoveAssign(&NativeValue)
```

<a id="sym-1249846"></a>

## Verse::VNativeRef::Set::__anoncdb7586b0f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 750 · function

```
Verse::VNativeRef::Set::__anoncdb7586b0f02
```

Лямбда AST · строки 750–753

```
750 Захват лямбды — [StringProperty, Container, &NativeString]
751 Объявляет — FNativeString* ValuePtr = StringProperty->ContainerPtrToValuePtr<FNativeString>(Container);
752 Записывает в *ValuePtr значение MoveTemp(NativeString.Value)
```

<a id="sym-1249847"></a>

## Verse::VNativeRef::Set::__anoncdb7586b1002

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 763 · function

```
Verse::VNativeRef::Set::__anoncdb7586b1002
```

Лямбда AST · строки 763–763

```
763 Захват лямбды — [&]
763 Вызывает Helper.EmptyValues(Map.Num())
```

<a id="sym-1249848"></a>

## Verse::VNativeRef::Set::__anoncdb7586b1102

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 778 · function

```
Verse::VNativeRef::Set::__anoncdb7586b1102
```

Лямбда AST · строки 778–781

```
778 Захват лямбды — [MapProperty, Container, &NativeValue]
779 Объявляет — FScriptMapHelper_InContainer ValuePtr(MapProperty, Container);
780 Вызывает ValuePtr.MoveAssign(&NativeValue)
```

<a id="sym-1249849"></a>

## Verse::VNativeRef::Set::__anoncdb7586b1202

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 790 · function

```
Verse::VNativeRef::Set::__anoncdb7586b1202
```

Лямбда AST · строки 790–793

```
790 Захват лямбды — [OptionProperty, Container, Value, &Data]
791 Объявляет — void* ValuePtr = OptionProperty->ContainerPtrToValuePtr<void>(Container);
792 Записывает в Data значение OptionProperty->MarkSetAndGetInitializedValuePointerToReplace(ValuePtr)
```

<a id="sym-1249850"></a>

## Verse::VNativeRef::Set::__anoncdb7586b1302

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 805 · function

```
Verse::VNativeRef::Set::__anoncdb7586b1302
```

Лямбда AST · строки 805–808

```
805 Захват лямбды — [OptionProperty, Container]
806 Объявляет — void* ValuePtr = OptionProperty->ContainerPtrToValuePtr<void>(Container);
807 Вызывает OptionProperty->MarkUnset(ValuePtr)
```

<a id="sym-1249851"></a>

## Verse::VNativeRef::Set::__anoncdb7586b1402

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 815 · function

```
Verse::VNativeRef::Set::__anoncdb7586b1402
```

Лямбда AST · строки 815–820

```
815 Захват лямбды — [Context, Container, Property, Value]
816 Если (!FVRestValueProperty::ConvertFromVValueLegacy(Context, Container, Property, Value))
818   Вызывает V_DIE_UNLESS(false)
```

<a id="sym-1249852"></a>

## Verse::VNativeRef::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 828 · function

```
FOpResult Verse::VNativeRef::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Возвращает результат Get с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает Get(Context)
```

<a id="sym-1249853"></a>

## Verse::VNativeRef::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeRef.cpp, строка 834 · function

```
void Verse::VNativeRef::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 834–837

```
836 Вызывает Visitor.Visit(Base, TEXT("Base"))
```

<a id="sym-1249854"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 21 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VNativeStruct)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249855"></a>

## Verse::VNativeStruct::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 25 · function

```
void Verse::VNativeStruct::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 25–67

```
27 Объявляет — const VEmergentType* EmergentType = GetEmergentType();
30 Если (!EmergentType->Type)
32   Завершает вызов без значения
36 Объявляет — const VClass& Class = EmergentType->Type->StaticCast<VClass>();
37 Если (Class.IsNativeStructWithObjectReferences())
39   Вызывает Visitor.MarkNativeStructAsReachable(this)
43 Если (!EmergentType->Shape)
45   Завершает вызов без значения
49 Объявляет — void* Data = GetData(*EmergentType->CppClassInfo);
50 Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
52   Выбор ветви — switch (It->Value.Type)
54     Ветка EFieldType::FProperty
56       Выходит из ближайшего цикла или switch — break;
57     Ветка EFieldType::FVerseProperty
58       Вызывает Visitor.Visit(*It->Value.UProperty->ContainerPtrToValuePtr<VRestValue>(Data), TEXT(""))
59       Выходит из ближайшего цикла или switch — break;
60     Ветка EFieldType::Offset
61     Ветка EFieldType::FPropertyVar
62     Ветка EFieldType::Constant
63       Вызывает VERSE_UNREACHABLE()
64       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1249856"></a>

## Verse::VNativeStruct::Duplicate

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 69 · function

```
VNativeStruct & Verse::VNativeStruct::Duplicate(FAllocationContext Context)
```

Границы Ctags · строки 69–83

```
71 Объявляет — VEmergentType* EmergentType = GetEmergentType();
72 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(*EmergentType);
73 Объявляет — VNativeStruct& NewObject = VNativeStruct::NewUninitialized(Context, *EmergentType);
74 Объявляет — void* Data = GetData(*EmergentType->CppClassInfo);
75 Объявляет — void* NewData = NewObject.GetData(*EmergentType->CppClassInfo);
77 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::CloseIfTransactional([&] { ScriptStruct->CopyScriptStruct(NewData, Data); });
80 Вызывает V_DIE_IF(Status != AutoRTFM::ETransactionStatus::Executing)
82 Возвращает NewObject
```

<a id="sym-1249857"></a>

## Verse::VNativeStruct::Duplicate::__anon7acaedd30102

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 77 · function

```
Verse::VNativeStruct::Duplicate::__anon7acaedd30102
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — [&]
78 Вызывает ScriptStruct->CopyScriptStruct(NewData, Data)
```

<a id="sym-1249858"></a>

## Verse::VNativeStruct::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 85 · function

```
ECompares Verse::VNativeStruct::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 85–106

```
88 Объявляет — VEmergentType* EmergentType = GetEmergentType();
89 Если (EmergentType != Other->GetEmergentType())
91   Возвращает ECompares::Neq
96 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(*EmergentType);
97 Объявляет — VNativeStruct& OtherStruct = Other->StaticCast<VNativeStruct>();
99 Объявляет — bool bResult = false;
100 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::CloseIfTransactional([&] { bResult = ScriptStruct->CompareScriptStruct(GetData(*EmergentType->CppClassInfo), OtherStruct.GetData(*EmergentType->CppClassInfo), PPF_None); });
103 Вызывает V_DIE_IF(Status != AutoRTFM::ETransactionStatus::Executing)
105 Возвращает bResult ? ECompares::Eq : ECompares::Neq
```

<a id="sym-1249859"></a>

## Verse::VNativeStruct::EqualImpl::__anon7acaedd30202

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 100 · function

```
Verse::VNativeStruct::EqualImpl::__anon7acaedd30202
```

Лямбда AST · строки 100–102

```
100 Захват лямбды — [&]
101 Записывает в bResult значение ScriptStruct->CompareScriptStruct(GetData(*EmergentType->CppClassInfo), OtherStruct.GetData(*EmergentType->CppClassInfo), PPF_None)
```

<a id="sym-1249860"></a>

## Verse::VNativeStruct::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 109 · function

```
uint32 Verse::VNativeStruct::GetTypeHashImpl()
```

AST · строки 109–146

```
111 Объявляет — VEmergentType* EmergentType = GetEmergentType();
112 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(*EmergentType);
114 Если (UScriptStruct::ICppStructOps* CppStructOps = ScriptStruct->GetCppStructOps())
116   Объявляет — uint32 Hash = 0;
118   Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::CloseIfTransactional([&] { Hash = CppStructOps->GetStructTypeHash(GetData(*EmergentType->CppClassInfo)); });
121   Вызывает V_DIE_IF(Status != AutoRTFM::ETransactionStatus::Executing)
123   Возвращает Hash
125 Иначе
127   Объявляет — void* Data = GetData(*EmergentType->CppClassInfo);
128   Объявляет — uint32 Result = 0;
129   Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
131     Выбор ветви — switch (It->Value.Type)
133       Ветка EFieldType::FProperty
134       Ветка EFieldType::FVerseProperty
135         Записывает в Result значение ::HashCombineFast(It->Value.UProperty->GetValueTypeHash(It->Value.UProperty->ContainerPtrToValuePtr<void>(Data)))
136         Выходит из ближайшего цикла или switch — break;
137       Ветка EFieldType::Offset
138       Ветка EFieldType::FPropertyVar
139       Ветка EFieldType::Constant
140         Вызывает VERSE_UNREACHABLE()
141         Выходит из ближайшего цикла или switch — break;
144   Возвращает Result
```

<a id="sym-1249861"></a>

## Verse::VNativeStruct::GetTypeHashImpl::__anon7acaedd30302

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 118 · function

```
Verse::VNativeStruct::GetTypeHashImpl::__anon7acaedd30302
```

Лямбда AST · строки 118–120

```
118 Захват лямбды — [&]
119 Записывает в Hash значение CppStructOps->GetStructTypeHash(GetData(*EmergentType->CppClassInfo))
```

<a id="sym-1249862"></a>

## Verse::VNativeStruct::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 148 · function

```
VValue Verse::VNativeStruct::MeltImpl(FAllocationContext Context)
```

AST · строки 148–187

```
151 Объявляет — VNativeStruct& NewObject = Duplicate(Context);
152 Вызывает NewObject.SetIsMeltedNativeStruct()
156 Объявляет — VEmergentType* EmergentType = GetEmergentType();
157 Объявляет — void* Data = GetData(*EmergentType->CppClassInfo);
158 Объявляет — void* NewData = NewObject.GetData(*EmergentType->CppClassInfo);
159 Если (EmergentType->Shape)
161   Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
163     Объявляет — VValue MeltResult;
164     Выбор ветви — switch (It->Value.Type)
166       Ветка EFieldType::FProperty
168         Выходит из ближайшего цикла или switch — break;
169       Ветка EFieldType::FVerseProperty
170         Записывает в MeltResult значение VValue::Melt(Context, It->Value.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Get(Context))
171         Если (MeltResult.IsPlaceholder())
173           Возвращает MeltResult
175         Вызывает It->Value.UProperty->ContainerPtrToValuePtr<VRestValue>(NewData)->Set(Context, MeltResult)
176         Выходит из ближайшего цикла или switch — break;
177       Ветка EFieldType::Offset
178       Ветка EFieldType::FPropertyVar
179       Ветка EFieldType::Constant
180         Вызывает VERSE_UNREACHABLE()
181         Выходит из ближайшего цикла или switch — break;
186 Возвращает VValue(NewObject)
```

<a id="sym-1249863"></a>

## Verse::VNativeStruct::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 189 · function

```
FOpResult Verse::VNativeStruct::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 189–234

```
192 Объявляет — VNativeStruct& NewObject = Duplicate(Context);
196 Объявляет — VEmergentType* EmergentType = GetEmergentType();
197 Объявляет — void* Data = GetData(*EmergentType->CppClassInfo);
198 Объявляет — void* NewData = NewObject.GetData(*EmergentType->CppClassInfo);
199 Если (EmergentType->Shape)
201   Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
203     Выбор ветви — switch (It->Value.Type)
205       Ветка EFieldType::FProperty
207         Выходит из ближайшего цикла или switch — break;
208       Ветка EFieldType::FVerseProperty
210         Объявляет — VRestValue* FieldRestValue = It->Value.UProperty->ContainerPtrToValuePtr<VRestValue>(Data);
211         Объявляет — VValue FieldValue = UnwrapTransparentRef( Context, FieldRestValue->Get(Context), Task, [&](VValue FieldValue) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); FieldRestValue->Set(Context, FieldValue); });
219         Объявляет — FOpResult FrozenValue = VValue::Freeze(Context, FieldValue, Task);
220         Вызывает V_DIE_UNLESS(FrozenValue.IsReturn())
221         Вызывает It->Value.UProperty->ContainerPtrToValuePtr<VRestValue>(NewData)->Set(Context, FrozenValue.Value)
222         Выходит из ближайшего цикла или switch — break;
224       Ветка EFieldType::Offset
225       Ветка EFieldType::FPropertyVar
226       Ветка EFieldType::Constant
227         Вызывает VERSE_UNREACHABLE()
228         Выходит из ближайшего цикла или switch — break;
233 Вызывает V_RETURN(NewObject)
```

<a id="sym-1249864"></a>

## Verse::VNativeStruct::FreezeImpl::__anon7acaedd30402

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 215 · function

```
Verse::VNativeStruct::FreezeImpl::__anon7acaedd30402(VValue FieldValue)
```

Лямбда AST · строки 215–218

```
215 Захват лямбды — [&]
216 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
217 Вызывает FieldRestValue->Set(Context, FieldValue)
```

<a id="sym-1249865"></a>

## Verse::VNativeStruct::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 236 · function

```
void Verse::VNativeStruct::SerializeLayout(FAllocationContext Context,VNativeStruct * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 236–254

```
238 Объявляет — uint32 Size = 0;
239 Объявляет — bool bHasDestructor = false;
240 Если (!Visitor.IsLoading())
242   Объявляет — VEmergentType* EmergentType = This->GetEmergentType();
243   Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(*EmergentType);
244   Записывает в Size значение ScriptStruct->GetStructureSize()
245   Записывает в bHasDestructor значение (ScriptStruct->StructFlags & STRUCT_NoDestructor) == 0
248 Вызывает Visitor.Visit(Size, TEXT("Size"))
249 Вызывает Visitor.Visit(bHasDestructor, TEXT("HasDestructor"))
250 Если (Visitor.IsLoading())
252   Записывает в This значение new (AllocateCell(Context, Size, bHasDestructor)) VNativeStruct(Context)
```

<a id="sym-1249866"></a>

## Verse::VNativeStruct::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMNativeStruct.cpp, строка 256 · function

```
void Verse::VNativeStruct::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 256–272

```
258 Объявляет — VClass* Class = nullptr;
259 Если (!Visitor.IsLoading())
261   Объявляет — VEmergentType* EmergentType = GetEmergentType();
262   Записывает в Class значение &EmergentType->Type->StaticCast<VClass>()
265 Вызывает Visitor.Visit(reinterpret_cast<VCell*&>(Class), TEXT("Class"))
266 Вызывает Class->GetUETypeChecked<UScriptStruct>()->SerializeItem(Visitor.Slot(TEXT("Fields")), GetStruct(), nullptr)
267 Если (Visitor.IsLoading())
269   Объявляет — VEmergentType& EmergentType = Class->GetOrCreateEmergentTypeForNativeStruct(Context);
270   Вызывает SetEmergentType(Context, &EmergentType)
```

<a id="sym-1249867"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMObject.cpp, строка 12 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VObject)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249868"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMObject.cpp, строка 13 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VObject)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1249869"></a>

## Verse::VObject::LoadField

Source/Runtime/CoreUObject/Private/VerseVM/VVMObject.cpp, строка 15 · function

```
FOpResult Verse::VObject::LoadField(FAllocationContext Context,VEmergentType & EmergentType,const VShape::VEntry * Field,VValue Self,FLoadFieldCacheCase * OutCacheCase)
```

AST · строки 15–88

```
17 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
18 Вызывает V_DIE_IF(Field == nullptr)
20 Объявляет — const VCppClassInfo& CppClassInfo = *EmergentType.CppClassInfo;
22 Выбор ветви — switch (Field->Type)
24   Ветка EFieldType::Offset
26     Объявляет — VRestValue* Value = &GetFieldData(CppClassInfo)[Field->Index];
27     Если (OutCacheCase)
29       Объявляет — uint64 Offset = BitCast<char*>(Value) - BitCast<char*>(this);
30       Записывает в *OutCacheCase значение FLoadFieldCacheCase::Offset(&EmergentType, Offset)
32     Вызывает V_RETURN(Value->Get(Context))
34   Ветка EFieldType::FProperty
35     Если (IsMeltedNativeStruct())
38       Вызывает V_RETURN(VNativeRef::New(Context, this->DynamicCast<VNativeStruct>(), Field->UProperty))
40     Возвращает VNativeRef::Get(Context, GetData(CppClassInfo), Field->UProperty)
41   Ветка EFieldType::FPropertyVar
42     Вызывает V_RETURN(VNativeRef::New(Context, this->DynamicCast<VNativeStruct>(), Field->UProperty))
43   Ветка EFieldType::FVerseProperty
44     Вызывает V_RETURN(Field->UProperty->ContainerPtrToValuePtr<VRestValue>(GetData(CppClassInfo))->Get(Context))
45   Ветка EFieldType::Constant
47     Объявляет — VValue FieldValue = Field->Value.Follow();
51     Если (Self.IsUninitialized())
53       Записывает в Self значение *this
55     Иначе
57       Записывает в OutCacheCase значение nullptr
62     Если (VFunction* Function = FieldValue.DynamicCast<VFunction>(); Function && !Function->HasSelf())
64       Если (OutCacheCase)
66         Записывает в *OutCacheCase значение FLoadFieldCacheCase::Function(&EmergentType, Function)
68       Вызывает V_RETURN(Function->Bind(Context, Self))
70     Если (VAccessor* Accessor = FieldValue.DynamicCast<VAccessor>())
72       Если (OutCacheCase)
74         Записывает в *OutCacheCase значение FLoadFieldCacheCase::Accessor(&EmergentType, Accessor)
76       Вызывает V_RETURN(VAccessorRef::New(Context, Self, *Accessor))
78     Если (OutCacheCase)
80       Записывает в *OutCacheCase значение FLoadFieldCacheCase::Constant(&EmergentType, FieldValue)
82     Вызывает V_RETURN(FieldValue)
84   Ветка default
85     Вызывает VERSE_UNREACHABLE()
86     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1249870"></a>

## Verse::VObject::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMObject.cpp, строка 90 · function

```
void Verse::VObject::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 90–99

```
92 Вызывает Visitor.VisitObject([this, Context, &Visitor] { VEmergentType* EmergentType = GetEmergentType(); for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It) { Visitor.Visit(LoadField(Context, *EmergentType, &It->Value), It->Key->AsStringView()); } })
```

<a id="sym-1249871"></a>

## Verse::VObject::VisitMembersImpl::__anon6b2f22be0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMObject.cpp, строка 92 · function

```
Verse::VObject::VisitMembersImpl::__anon6b2f22be0102
```

Лямбда AST · строки 92–98

```
92 Захват лямбды — [this, Context, &Visitor]
93 Объявляет — VEmergentType* EmergentType = GetEmergentType();
94 Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
96   Вызывает Visitor.Visit(LoadField(Context, *EmergentType, &It->Value), It->Key->AsStringView())
```

<a id="sym-1249872"></a>

## __anon197ccc290111::FObjectPrintHandlerRegistry::Get

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 30 · function

```
FObjectPrintHandlerRegistry & __anon197ccc290111::FObjectPrintHandlerRegistry::Get()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FObjectPrintHandlerRegistry Registry;
33 Возвращает Registry
```

<a id="sym-1249873"></a>

## Verse::ObjectPrinting::RegisterHandler

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 42 · function

```
void Verse::ObjectPrinting::RegisterHandler(FHandler * Handler)
```

AST · строки 42–47

```
44 Объявляет — FObjectPrintHandlerRegistry& Registry = FObjectPrintHandlerRegistry::Get();
45 Объявляет — UE::TWriteScopeLock Lock(Registry.RWLock);
46 Вызывает Registry.Handlers.Add(Handler)
```

<a id="sym-1249874"></a>

## Verse::ObjectPrinting::UnregisterHandler

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 48 · function

```
void Verse::ObjectPrinting::UnregisterHandler(FHandler * Handler)
```

AST · строки 48–53

```
50 Объявляет — FObjectPrintHandlerRegistry& Registry = FObjectPrintHandlerRegistry::Get();
51 Объявляет — UE::TWriteScopeLock Lock(Registry.RWLock);
52 Вызывает Registry.Handlers.Remove(Handler)
```

<a id="sym-1249875"></a>

## Verse::AppendToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 56 · function

```
void Verse::AppendToString(FUtf8StringBuilderBase & Builder,UObject * Object,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 56–101

```
58 Если (IsCellFormat(Format))
60   Операция — Builder << UTF8TEXT("UObject")
61   Если (Format == EValueStringFormat::CellsWithAddresses)
63     Вызывает Builder.Appendf(UTF8TEXT("@0x%p"), Object)
65   Операция — Builder << UTF8TEXT('(')
67   Если (Format == EValueStringFormat::CellsWithAddresses && VisitedObjects.Contains(Object))
69     Операция — Builder << UTF8TEXT(')')
70     Завершает вызов без значения
74 Объявляет — bool bHandled = false;
75 Если (Object)
78   Объявляет — FObjectPrintHandlerRegistry& Registry = FObjectPrintHandlerRegistry::Get();
79   Объявляет — UE::TReadScopeLock Lock(Registry.RWLock);
80   Перебор — for (ObjectPrinting::FHandler* Handler : Registry.Handlers)
82     Если (Handler->TryStringHandle(Object, Builder, Format, VisitedObjects, RecursionDepth))
84       Записывает в bHandled значение true
85       Выходит из ближайшего цикла или switch — break;
90 Если (!bHandled)
93   Вызывает VisitedObjects.Add(Object)
94   Операция — Builder << GetFullNameSafe(Object)
97 Если (IsCellFormat(Format))
99   Операция — Builder << UTF8TEXT(')')
```

<a id="sym-1249876"></a>

## Verse::AppendFieldToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 104 · function

```
AUTORTFM_DISABLE void Verse::AppendFieldToString(FAllocationContext Context,void * Data,VShape::VEntry * Field,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 104–139

```
106 Выбор ветви — switch (Field->Type)
108   Ветка EFieldType::Offset
110     Объявляет — VRestValue& Value = static_cast<VRestValue*>(Data)[Field->Index];
111     Вызывает Value.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EFieldType::FProperty
116     Если (VValue FieldResult = VNativeRef::Peek(Context, Data, Field->UProperty))
118       Вызывает FieldResult.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
120     Иначе
122       Операция — Builder << "\"(error)\""
124     Выходит из ближайшего цикла или switch — break;
126   Ветка EFieldType::FVerseProperty
128     Объявляет — VRestValue* Value = Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Data);
129     Вызывает Value->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EFieldType::Constant
134     Объявляет — VValue Value = Field->Value.Get();
135     Вызывает Value.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
136     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1249877"></a>

## Verse::VObject::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 141 · function

```
void Verse::VObject::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 141–176

```
143 Если (Format == EValueStringFormat::CellsWithAddresses && VisitedObjects.Contains(this))
146   Завершает вызов без значения
148 Вызывает VisitedObjects.Add(this)
150 Объявляет — VEmergentType* EmergentType = GetEmergentType();
152 Вызывает EmergentType->Type->StaticCast<VClass>().AppendQualifiedName(Builder)
153 Операция — Builder << UTF8TEXT("{")
156 Если (EmergentType->Shape)
158   Объявляет — const VCppClassInfo& CppClassInfo = *EmergentType->CppClassInfo;
161   Объявляет — FUtf8StringView Separator = UTF8TEXT("");
162   Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
164     Операция — Builder << Separator
165     Записывает в Separator значение UTF8TEXT(", ")
167     Объявляет — VUniqueString* FieldName = It->Key.Get();
168     Операция — Builder << Verse::Names::RemoveQualifier(FieldName->AsStringView())
169     Операция — Builder << UTF8TEXT(" := ")
171     Вызывает AppendFieldToString(Context, GetData(CppClassInfo), &It->Value, Builder, Format, VisitedObjects, RecursionDepth)
175 Операция — Builder << UTF8TEXT('}')
```

<a id="sym-1249878"></a>

## Verse::VObject::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 178 · function

```
TSharedPtr<FJsonValue> Verse::VObject::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST с фрагментами · строки 178–222

```
180 Вызывает VisitedObjects.Add(this, Verse::EVisitState::Visiting)
181 Операция — ON_SCOPE_EXIT { VisitedObjects.Add(this, EVisitState::Visited); }
186 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
187 Если (Format == EValueJSONFormat::Persistence && !IsStruct())
189   Объявляет — VEmergentType* EmergentType = GetEmergentType();
190   Объявляет — VNamedType& NamedType = EmergentType->Type->StaticCast<VNamedType>();
191   Объявляет — VPackage& Package = NamedType.GetPackage();
192   Объявляет — FUtf8String PackageName{Verse::Names::GetUPackagePath<UTF8CHAR>(Package.GetName().AsStringView())};
193   Объявляет — FUtf8String ClassName{NamedType.GetFullName()};
194   Вызывает JsonObject->SetField(Persistence::PackageNameKey, MakeShared<TJsonValueString<UTF8CHAR>>(::MoveTemp(PackageName)))
195   Вызывает JsonObject->SetField(Persistence::ClassNameKey, MakeShared<TJsonValueString<UTF8CHAR>>(::MoveTemp(ClassName)))
198 Объявляет — VEmergentType* EmergentType = GetEmergentType();
199 Цикл — for (auto I = EmergentType->Shape->CreateFieldsIterator(); I; ++I)
201   Если (I->Value.IsMethod())
203     Переходит к следующей итерации — continue;
206   Объявляет — FOpResult FieldValue = {FOpResult::Error};
207   Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { FieldValue = LoadField(Context, *EmergentType, &I->Value); })
209   Если (!FieldValue.IsReturn())
211     Возвращает nullptr
213   Объявляет — TSharedPtr<FJsonValue> FieldJsonValue = FieldValue.Value.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
214   Если (!FieldJsonValue)
216     Возвращает nullptr
218   Объявляет — FUtf8StringView UnqualifiedName = Verse::Names::RemoveQualifier(I->Key->AsStringView());
219   Вызывает JsonObject->SetField(Format == EValueJSONFormat::Persistence ? ShortNameToFieldName(UnqualifiedName) : FString(UnqualifiedName), ::MoveTemp(FieldJsonValue))
221 Возвращает MakeShared<FJsonValueObject>(::MoveTemp(JsonObject))
```

<a id="sym-1249879"></a>

## Verse::VNativeConstructorWrapper::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMObjectPrinting.cpp, строка 224 · function

```
void Verse::VNativeConstructorWrapper::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 224–275

```
226 Если (Format == EValueStringFormat::CellsWithAddresses && VisitedObjects.Contains(this))
229   Завершает вызов без значения
231 Вызывает VisitedObjects.Add(this)
233 Объявляет — VShape* Shape = nullptr;
234 Объявляет — void* Data = nullptr;
235 Если (VObject* Struct = NativeObject.Get().DynamicCast<VObject>())
237   Объявляет — const VEmergentType* EmergentType = Struct->GetEmergentType();
238   Вызывает EmergentType->Type->StaticCast<VClass>().AppendQualifiedName(Builder)
239   Записывает в Shape значение EmergentType->Shape.Get()
240   Записывает в Data значение Struct->GetData(*EmergentType->CppClassInfo)
242 Иначе
242   Если (UObject* Object = NativeObject.Get().ExtractUObject())
244     Операция — Builder << GetFullNameSafe(Object)
245     Записывает в Shape значение &UVerseClass::GetShapeForLoadField(Context, Object->GetClass())
246     Записывает в Data значение Object
248 Операция — Builder << UTF8TEXT("{")
250 Если (Shape)
252   Объявляет — FUtf8StringView Separator = UTF8TEXT("");
253   Цикл — for (auto It = Shape->Fields.CreateIterator(); It; ++It)
255     Операция — Builder << Separator
256     Записывает в Separator значение UTF8TEXT(", ")
258     Объявляет — VUniqueString* FieldName = It->Key.Get();
259     Операция — Builder << Verse::Names::RemoveQualifier(FieldName->AsStringView())
260     Операция — Builder << UTF8TEXT(" := ")
262     Объявляет — int32 FieldIndex = It.GetId().AsInteger();
263     Если (Fields[FieldIndex].IsUninitialized())
265       Вызывает AppendFieldToString(Context, Data, &It->Value, Builder, Format, VisitedObjects, RecursionDepth)
267     Иначе
269       Вызывает Fields[FieldIndex].AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
274 Операция — Builder << UTF8TEXT("}")
```

<a id="sym-1249880"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 18 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VOption)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249881"></a>

## Verse::VOption::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 22 · function

```
void Verse::VOption::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 22–25

```
24 Вызывает Visitor.Visit(Value, TEXT("Value"))
```

<a id="sym-1249882"></a>

## Verse::VOption::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 27 · function

```
uint32 Verse::VOption::GetTypeHashImpl()
```

AST · строки 27–31

```
29 Объявляет — static constexpr uint32 MagicNumber = 0x9e3779b9;
30 Возвращает ::HashCombineFast(static_cast<uint32>(MagicNumber), GetTypeHash(GetValue()))
```

<a id="sym-1249883"></a>

## Verse::VOption::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 33 · function

```
VValue Verse::VOption::MeltImpl(FAllocationContext Context)
```

AST · строки 33–44

```
38 Если (this == &GlobalTrue())
40   Возвращает *this
43 Возвращает VOption::New(Context, VValue::Melt(Context, GetValue()))
```

<a id="sym-1249884"></a>

## Verse::VOption::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 46 · function

```
FOpResult Verse::VOption::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 46–63

```
48 Если (this == &GlobalTrue())
50   Вызывает V_RETURN(*this)
53 Объявляет — VValue Inner = UnwrapTransparentRef(Context, GetValue(), Task, [this, Context](VValue Ref) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); Value.Set(Context, Ref); });
57 Объявляет — FOpResult Result = VValue::Freeze(Context, Inner, Task);
58 Если (!Result.IsReturn())
60   Возвращает Result
62 Вызывает V_RETURN(VOption::New(Context, Result.Value))
```

<a id="sym-1249885"></a>

## Verse::VOption::FreezeImpl::__anon5409e9200102

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 53 · function

```
Verse::VOption::FreezeImpl::__anon5409e9200102(VValue Ref)
```

Лямбда AST · строки 53–56

```
53 Захват лямбды — [this, Context]
54 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
55 Вызывает Value.Set(Context, Ref)
```

<a id="sym-1249886"></a>

## Verse::VOption::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 65 · function

```
void Verse::VOption::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 65–75

```
67 Если (this == &GlobalTrue())
69   Завершает вызов без значения
72 Вызывает Visitor.VisitOption([this, &Visitor] { Visitor.Visit(GetValue(), ""); })
```

<a id="sym-1249887"></a>

## Verse::VOption::VisitMembersImpl::__anon5409e9200202

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 72 · function

```
Verse::VOption::VisitMembersImpl::__anon5409e9200202
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — [this, &Visitor]
73 Вызывает Visitor.Visit(GetValue(), "")
```

<a id="sym-1249888"></a>

## Verse::VOption::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 77 · function

```
void Verse::VOption::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 77–97

```
79 Если (this == &GlobalTrue())
81   Вызывает Builder.Append(UTF8TEXT("true"))
83 Иначе
85   Если (!IsCellFormat(Format))
87     Операция — Builder << UTF8TEXT("option{")
90   Вызывает GetValue().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
92   Если (!IsCellFormat(Format))
94     Операция — Builder << UTF8TEXT('}')
```

<a id="sym-1249889"></a>

## Verse::VOption::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 99 · function

```
TSharedPtr<FJsonValue> Verse::VOption::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 99–106

```
101 Если (this == &GlobalTrue())
103   Возвращает MakeShared<FJsonValueBoolean>(true)
105 Возвращает Wrap(GetValue().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs), Format)
```

<a id="sym-1249890"></a>

## Verse::VOption::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 108 · function

```
void Verse::VOption::SerializeLayout(FAllocationContext Context,VOption * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 108–121

```
110 Объявляет — bool bTrue = false;
111 Если (!Visitor.IsLoading())
113   Записывает в bTrue значение This == &GlobalTrue()
116 Вызывает Visitor.Visit(bTrue, TEXT("True"))
117 Если (Visitor.IsLoading())
119   Записывает в This значение bTrue ? &GlobalTrue() : &VOption::New(Context, VValue())
```

<a id="sym-1249891"></a>

## Verse::VOption::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMOption.cpp, строка 123 · function

```
void Verse::VOption::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 123–131

```
125 Если (this == &GlobalTrue())
127   Завершает вызов без значения
130 Вызывает Visitor.Visit(Value, TEXT("Value"))
```

<a id="sym-1249892"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 25 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VPackage)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249893"></a>

## Verse::VPackage::VPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 28 · function

```
Verse::VPackage::VPackage(FAllocationContext Context,VUniqueString * InName,VUniqueString * InRootPath,uint32 Capacity)
```

AST · строки 28–34

```
29 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Name(Context, InName) , RootPath(Context, InRootPath) , Definitions(Context, Capacity)
33 Пустое тело функции.
```

<a id="sym-1249894"></a>

## Verse::VPackage::~VPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 36 · function

```
Verse::VPackage::~VPackage()
```

Передаёт управление ResetRedirects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает ResetRedirects()
```

<a id="sym-1249895"></a>

## Verse::VPackage::RecordCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 41 · function

```
void Verse::VPackage::RecordCells(FAllocationContext Context)
```

AST · строки 41–45

```
43 Вызывает Context.RecordCell(this)
44 Вызывает Context.RecordCell(Definitions.NameAndValues.Get())
```

<a id="sym-1249896"></a>

## Verse::VPackage::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 48 · function

```
void Verse::VPackage::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 48–64

```
50 Если (FVersionedDigest* DigestVariant = DigestVariants[(int)EDigestVariant::PublicAndEpicInternal].GetPtrOrNull())
52   Вызывает Visitor.Visit(DigestVariant->Code, TEXT("PublicAndEpicInternalDigest.Code"))
54 Если (FVersionedDigest* DigestVariant = DigestVariants[(int)EDigestVariant::PublicOnly].GetPtrOrNull())
56   Вызывает Visitor.Visit(DigestVariant->Code, TEXT("PublicOnlyDigest.Code"))
58 Вызывает Visitor.Visit(Name, TEXT("Name"))
59 Вызывает Visitor.Visit(RootPath, TEXT("RootPath"))
60 Вызывает Visitor.Visit(Definitions, TEXT("Definitions"))
61 Вызывает Visitor.Visit(UsedTupleTypes, TEXT("UsedTupleTypes"))
62 Вызывает Visitor.Visit(UsedImports, TEXT("UsedImports"))
63 Вызывает Visitor.Visit(AssociatedUPackage, TEXT("AssociatedUPackage"))
```

<a id="sym-1249897"></a>

## Verse::VPackage::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 66 · function

```
void Verse::VPackage::SerializeLayout(FAllocationContext Context,VPackage * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 66–72

```
68 Если (Visitor.IsLoading())
70   Записывает в This значение new (Context.Allocate(FHeap::DestructorAndCensusSpace, sizeof(VPackage))) VPackage(Context, nullptr, nullptr, 0)
```

<a id="sym-1249898"></a>

## Verse::VPackage::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 74 · function

```
void Verse::VPackage::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 74–108

```
76 Вызывает Visitor.Visit(Name, TEXT("Name"))
77 Вызывает Visitor.Visit(RootPath, TEXT("RootPath"))
79 Объявляет — int32 ScratchNumDefinitions = Definitions.Num();
80 Вызывает Visitor.Visit(ScratchNumDefinitions, TEXT("NumDefinitions"))
81 Вызывает Visitor.VisitArray(TEXT("Definitions"), [this, Context, &Visitor, ScratchNumDefinitions] { for (int32 I = 0; I < ScratchNumDefinitions; ++I) { TPair<FUtf8String, VValue> Pair; if (!Visitor.IsLoading()) { Pair.Key = Definitions.GetName(I).AsStringView(); Pair.Value = Definitions.GetValue(I); } Visitor.Visit(Pair, TEXT("")); if (Visitor.IsLoading()) { Definitions.AddValue(Context, VUniqueString::New(Context, Pair.Key), Pair.Value); } } })
101 Вызывает Visitor.Visit(UsedImports, TEXT("UsedImports"))
103 Если (Visitor.IsLoading())
105   Вызывает GetOrCreateUPackage(Context)
106   Вызывает GlobalProgram->AddPackage(Context, *Name, *this)
```

<a id="sym-1249899"></a>

## Verse::VPackage::SerializeImpl::__anonf807f7f30102

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 81 · function

```
Verse::VPackage::SerializeImpl::__anonf807f7f30102
```

Лямбда AST · строки 81–97

```
81 Захват лямбды — [this, Context, &Visitor, ScratchNumDefinitions]
82 Цикл — for (int32 I = 0; I < ScratchNumDefinitions; ++I)
84   Объявляет — TPair<FUtf8String, VValue> Pair;
85   Если (!Visitor.IsLoading())
87     Записывает в Pair.Key значение Definitions.GetName(I).AsStringView()
88     Записывает в Pair.Value значение Definitions.GetValue(I)
91   Вызывает Visitor.Visit(Pair, TEXT(""))
92   Если (Visitor.IsLoading())
94     Вызывает Definitions.AddValue(Context, VUniqueString::New(Context, Pair.Key), Pair.Value)
```

<a id="sym-1249900"></a>

## Verse::VPackage::GetUPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 110 · function

```
UPackage * Verse::VPackage::GetUPackage() const
```

AST · строки 110–113

```
112 Возвращает Cast<UPackage>(AssociatedUPackage.Get().ExtractUObject())
```

<a id="sym-1249901"></a>

## Verse::VPackage::GetOrCreateUPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 115 · function

```
UPackage * Verse::VPackage::GetOrCreateUPackage(FAllocationContext Context)
```

AST · строки 115–129

```
117 Объявляет — UPackage* Package = GetUPackage();
118 Если (Package != nullptr)
120   Возвращает Package
123 Объявляет — IEngineEnvironment* Environment = VerseVM::GetEngineEnvironment();
124 Вызывает ensure(Environment)
125 Объявляет — FString UEPackageName = FString(Verse::Names::GetUPackagePath<UTF8CHAR>(GetName().AsStringView()));
126 Записывает в Package значение Environment->CreateUPackage(Context, *UEPackageName)
127 Вызывает AssociatedUPackage.Set(Context, VValue(Package))
128 Возвращает Package
```

<a id="sym-1249902"></a>

## Verse::VPackage::AddRedirect

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 131 · function

```
void Verse::VPackage::AddRedirect(FCoreRedirect && Redirect)
```

AST · строки 131–134

```
133 Вызывает Redirects.Add(MoveTemp(Redirect))
```

<a id="sym-1249903"></a>

## Verse::VPackage::ApplyRedirects

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 136 · function

```
void Verse::VPackage::ApplyRedirects()
```

AST · строки 136–139

```
138 Вызывает FCoreRedirects::AddRedirectList(Redirects, Name->AsString())
```

<a id="sym-1249904"></a>

## Verse::VPackage::ResetRedirects

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 141 · function

```
void Verse::VPackage::ResetRedirects()
```

AST · строки 141–145

```
143 Вызывает FCoreRedirects::RemoveRedirectList(Redirects, Name->AsString())
144 Вызывает Redirects.Empty()
```

<a id="sym-1249905"></a>

## Verse::VPackage::NotifyUsedTupleType

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 147 · function

```
void Verse::VPackage::NotifyUsedTupleType(FAllocationContext Context,VTupleType * TupleType)
```

AST · строки 147–154

```
149 Если (!UsedTupleTypes)
151   Вызывает UsedTupleTypes.Set(Context, VWeakCellMap::New(Context))
153 Вызывает UsedTupleTypes->Add(Context, TupleType, TupleType)
```

<a id="sym-1249906"></a>

## Verse::VPackage::NotifyUsedImport

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackage.cpp, строка 156 · function

```
void Verse::VPackage::NotifyUsedImport(FAllocationContext Context,VNamedType * TypeWithImport)
```

AST · строки 156–163

```
158 Если (!UsedImports)
160   Вызывает UsedImports.Set(Context, &VMutableArray::New(Context, 0, 8, EArrayType::VValue))
162 Вызывает UsedImports->AddValue(Context, *TypeWithImport)
```

<a id="sym-1249907"></a>

## Verse::FPackageName::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 10 · function

```
FString Verse::FPackageName::GetVersePackageNameForVni(const TCHAR * MountPointName,const TCHAR * CppModuleName)
```

AST · строки 10–13

```
12 Возвращает *Verse::Names::GetVersePackageNameForVni(FStringView(MountPointName), FStringView(CppModuleName))
```

<a id="sym-1249908"></a>

## Verse::FPackageName::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 15 · function

```
FString Verse::FPackageName::GetVersePackageNameForContent(const TCHAR * MountPointName)
```

AST · строки 15–18

```
17 Возвращает *Verse::Names::GetVersePackageNameForContent(FStringView(MountPointName))
```

<a id="sym-1249909"></a>

## Verse::FPackageName::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 20 · function

```
FString Verse::FPackageName::GetVersePackageNameForPublishedContent(const TCHAR * MountPointName)
```

AST · строки 20–23

```
22 Возвращает *Verse::Names::GetVersePackageNameForPublishedContent(FStringView(MountPointName))
```

<a id="sym-1249910"></a>

## Verse::FPackageName::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 25 · function

```
FString Verse::FPackageName::GetVersePackageNameForAssets(const TCHAR * MountPointName)
```

AST · строки 25–28

```
27 Возвращает *Verse::Names::GetVersePackageNameForAssets(FStringView(MountPointName))
```

<a id="sym-1249911"></a>

## Verse::FPackageName::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 30 · function

```
FString Verse::FPackageName::GetVersePackageDirForContent(const TCHAR * MountPointName)
```

AST · строки 30–33

```
32 Возвращает *Verse::Names::GetVersePackageDirForContent(FStringView(MountPointName))
```

<a id="sym-1249912"></a>

## Verse::FPackageName::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 35 · function

```
FString Verse::FPackageName::GetVersePackageDirForAssets(const TCHAR * MountPointName)
```

AST · строки 35–38

```
37 Возвращает *Verse::Names::GetVersePackageDirForAssets(FStringView(MountPointName))
```

<a id="sym-1249913"></a>

## Verse::FPackageName::GetVersePackageNameFromUPackagePath

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 40 · function

```
FName Verse::FPackageName::GetVersePackageNameFromUPackagePath(FName UPackagePath,EVersePackageType * OutPackageType)
```

AST · строки 40–100

```
42 Объявляет — FNameBuilder Builder(UPackagePath);
43 Объявляет — const TCHAR* Ch = Builder.GetData();
44 Объявляет — const TCHAR* ChEnd = Ch + Builder.Len();
46 Объявляет — auto ParsePart = [&Ch, ChEnd]() { if (Ch == ChEnd || *Ch != '/') { return FStringView(); } const TCHAR* Begin = ++Ch; while (Ch != ChEnd && *Ch != '/') { ++Ch; } return FStringView(Begin, int32(Ch - Begin)); };
59 Объявляет — FStringView ParsedMountPointName = ParsePart();
60 Объявляет — FStringView ParsedVerseSubPath = ParsePart();
61 Объявляет — FStringView ParsedVniSubPath = ParsePart();
62 Объявляет — FStringView ParsedCppModuleName = ParsePart();
64 Если (ParsedMountPointName.Len() == 0 || ParsedVerseSubPath != Verse::Names::GetVerseSubPath<TCHAR>())
66   Возвращает NAME_None
70 Если (ParsedVniSubPath == Verse::Names::GetVniSubPath<TCHAR>() && ParsedCppModuleName.Len() > 0)
72   Если (OutPackageType)
74     Записывает в *OutPackageType значение EVersePackageType::VNI
76   Возвращает FName(FNameBuilder().Append(ParsedMountPointName).AppendChar('/').Append(ParsedCppModuleName))
80 Если (ParsedVniSubPath == Verse::Names::GetAssetsSubPath<TCHAR>() && ParsedCppModuleName.Len() == 0)
82   Если (OutPackageType)
84     Записывает в *OutPackageType значение EVersePackageType::Assets
86   Возвращает FName(FNameBuilder().Append(ParsedMountPointName).AppendChar('/').Append(Verse::Names::GetAssetsSubPathForPackageName<TCHAR>()))
90 Если (ParsedVniSubPath.Len() == 0 && ParsedCppModuleName.Len() == 0)
92   Если (OutPackageType)
94     Записывает в *OutPackageType значение EVersePackageType::Content
96   Возвращает FName(ParsedMountPointName)
99 Возвращает NAME_None
```

<a id="sym-1249914"></a>

## Verse::FPackageName::GetVersePackageNameFromUPackagePath::__anon10f342140102

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 46 · function

```
Verse::FPackageName::GetVersePackageNameFromUPackagePath::__anon10f342140102()
```

Лямбда AST · строки 46–57

```
46 Захват лямбды — [&Ch, ChEnd]
47 Если (Ch == ChEnd || *Ch != '/')
49   Возвращает FStringView()
51 Объявляет — const TCHAR* Begin = ++Ch;
52 Цикл с условием — while (Ch != ChEnd && *Ch != '/')
54   Операция — ++Ch
56 Возвращает FStringView(Begin, int32(Ch - Begin))
```

<a id="sym-1249915"></a>

## Verse::FPackageName::GetMountPointName

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 102 · function

```
FString Verse::FPackageName::GetMountPointName(const TCHAR * VersePackageName)
```

AST · строки 102–106

```
104 Объявляет — const TCHAR* Slash = FCString::Strchr(VersePackageName, '/');
105 Возвращает Slash ? FString::ConstructFromPtrSize(VersePackageName, int32(Slash - VersePackageName)) : FString(VersePackageName)
```

<a id="sym-1249916"></a>

## Verse::FPackageName::GetCppModuleName

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 108 · function

```
FName Verse::FPackageName::GetCppModuleName(const TCHAR * VersePackageName)
```

AST · строки 108–112

```
110 Объявляет — const TCHAR* Slash = FCString::Strchr(VersePackageName, '/');
111 Возвращает Slash ? FName(Slash + 1) : FName()
```

<a id="sym-1249917"></a>

## Verse::Private::GetPackageType

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 117 · function

```
EVersePackageType Verse::Private::GetPackageType(const CharType * VersePackageName)
```

AST · строки 117–141

```
119 Если (const CharType* Slash = TCString<CharType>::Strchr(VersePackageName, (CharType)'/'))
121   Если (TCString<CharType>::Strcmp(Slash + 1, Verse::Names::GetAssetsSubPathForPackageName<CharType>()) == 0)
123     Возвращает EVersePackageType::Assets
125   Иначе
127     Возвращает EVersePackageType::VNI
130 Иначе
132   Если (TStringView<CharType>(VersePackageName).EndsWith(Verse::Names::GetPublishedPackageNameSuffix<CharType>()))
134     Возвращает EVersePackageType::PublishedContent
136   Иначе
138     Возвращает EVersePackageType::Content
```

<a id="sym-1249918"></a>

## Verse::FPackageName::GetPackageType

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 144 · function

```
EVersePackageType Verse::FPackageName::GetPackageType(const TCHAR * VersePackageName)
```

Возвращает результат Private::GetPackageType с аргументами VersePackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Private::GetPackageType(VersePackageName)
```

<a id="sym-1249919"></a>

## Verse::FPackageName::GetPackageType

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 149 · function

```
EVersePackageType Verse::FPackageName::GetPackageType(const UTF8CHAR * VersePackageName)
```

Возвращает результат Private::GetPackageType с аргументами VersePackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Private::GetPackageType(VersePackageName)
```

<a id="sym-1249920"></a>

## Verse::FPackageName::GetTaskUClassName

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 154 · function

```
FString Verse::FPackageName::GetTaskUClassName(const TCHAR * OwnerScopeName,const TCHAR * DecoratedAndMangledFunctionName)
```

AST · строки 154–158

```
157 Возвращает FString::Printf(TEXT("%s%s$%s"), TaskUClassPrefix, OwnerScopeName, DecoratedAndMangledFunctionName)
```

<a id="sym-1249921"></a>

## Verse::FPackageName::GetTaskUClassName

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 160 · function

```
FString Verse::FPackageName::GetTaskUClassName(const UObject & OwnerScope,const TCHAR * DecoratedAndMangledFunctionName)
```

AST · строки 160–163

```
162 Возвращает GetTaskUClassName(*OwnerScope.GetName(), DecoratedAndMangledFunctionName)
```

<a id="sym-1249922"></a>

## Verse::FPackageName::PackageRequiresInternalAPI

Source/Runtime/CoreUObject/Private/VerseVM/VVMPackageName.cpp, строка 165 · function

```
bool Verse::FPackageName::PackageRequiresInternalAPI(const char * Name,const EVersePackageScope VerseScope)
```

AST · строки 165–168

```
167 Возвращает VerseScope == EVersePackageScope::InternalUser && GetPackageType(reinterpret_cast<const UTF8CHAR*>(Name)) != EVersePackageType::Assets
```

<a id="sym-1249923"></a>

## Verse::MapFromPersistentJson

Source/Runtime/CoreUObject/Private/VerseVM/VVMPersistence.cpp, строка 9 · function

```
TOptional<TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>>> Verse::MapFromPersistentJson(const FJsonObject & JsonObject)
```

AST · строки 9–29

```
11 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> JsonValues;
12 Перебор — for (auto&& [FieldKey, FieldJsonValue] : JsonObject.Values)
15   Объявляет — int32 Index;
16   Объявляет — const FStringView FieldKeyView(FieldKey);
17   Если (FieldKeyView.FindChar('$', Index))
19     Переходит к следующей итерации — continue;
21   Объявляет — TOptional<FStringView> ShortName = NameToShortName(FieldKeyView);
22   Если (!ShortName)
24     Возвращает {}
26   Вызывает JsonValues.Emplace(FString(*ShortName), FieldJsonValue)
28 Возвращает JsonValues
```

<a id="sym-1249924"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMPlaceholder.cpp, строка 12 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VPlaceholder)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249925"></a>

## Verse::VPlaceholder::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMPlaceholder.cpp, строка 16 · function

```
void Verse::VPlaceholder::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 16–19

```
18 Вызывает Visitor.Visit(Value, TEXT("Value"))
```

<a id="sym-1249926"></a>

## Verse::VPlaceholder::Follow

Source/Runtime/CoreUObject/Private/VerseVM/VVMPlaceholder.cpp, строка 21 · function

```
VValue Verse::VPlaceholder::Follow()
```

AST · строки 21–38

```
23 Объявляет — const VPlaceholder* Current = this;
24 Цикл с условием — while (true)
28   Если (Current->HasValue())
30     Возвращает Current->GetValue()
32   Если (Current->HasSuspension())
34     Возвращает VValue::Placeholder(*Current)
36   Записывает в Current значение Current->GetParent()
```

<a id="sym-1249927"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VProcedure)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249928"></a>

## Verse::VProcedure::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 23 · function

```
void Verse::VProcedure::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 23–35

```
25 Вызывает Visitor.Visit(FilePath, TEXT("FilePath"))
26 Вызывает Visitor.Visit(Name, TEXT("Name"))
27 Вызывает Visitor.Visit(GetNamedParamsBegin(), GetNamedParamsEnd(), TEXT("NamedParams"))
28 Вызывает Visitor.Visit(GetConstantsBegin(), GetConstantsEnd(), TEXT("Constants"))
29 Вызывает ForEachOpCode([&Visitor](auto& Op) { Op.ForEachOperand([&Visitor](EOperandRole Role, auto& Operand, const TCHAR* Name) { Visitor.Visit(Operand, Name); }); })
34 Вызывает Visitor.Visit(GetRegisterNamesBegin(), GetRegisterNamesEnd(), TEXT("RegisterNames"))
```

<a id="sym-1249929"></a>

## Verse::VProcedure::VisitReferencesImpl::__anonf5819df00102

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 29 · function

```
Verse::VProcedure::VisitReferencesImpl::__anonf5819df00102(auto& Op)
```

Лямбда AST · строки 29–33

```
29 Захват лямбды — [&Visitor]
30 Вызывает Op.ForEachOperand([&Visitor](EOperandRole Role, auto& Operand, const TCHAR* Name) { Visitor.Visit(Operand, Name); })
```

<a id="sym-1249930"></a>

## Verse::VProcedure::VisitReferencesImpl::__anonf5819df00102::__anonf5819df00202

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 30 · function

```
Verse::VProcedure::VisitReferencesImpl::__anonf5819df00102::__anonf5819df00202(EOperandRole Role, auto& Operand, const TCHAR* Name)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — [&Visitor]
31 Вызывает Visitor.Visit(Operand, Name)
```

<a id="sym-1249931"></a>

## Verse::VProcedure::ConductCensusImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 37 · function

```
void Verse::VProcedure::ConductCensusImpl()
```

AST · строки 37–85

```
39 Вызывает ForEachOpCode([](auto& Op) { using OpType = std::decay_t<decltype(Op)>; if constexpr (std::is_same_v<OpType, FOpLoadFieldICOffset> || std::is_same_v<OpType, FOpLoadFieldICConstant> || std::is_same_v<OpType, FOpLoadFieldICFunction> || std::is_same_v<OpType, FOpLoadFieldICNativeFunction> || std::is_same_v<OpType, FOpLoadFieldICAccessor>) { LoadLoadFence(); VEmergentType* EmergentType = FHeap::EmergentTypeOffsetToPtr(Op.EmergentTypeOffset); // If we find ourselves here, the mutator cannot possibly get an IC hit. So we don't
			// need to worry about racing. The only thing that's important is the below opcode // store happens before we reuse the emergent type with a new allocation. Given that // we handshake after we run census and before we run destructors, this is guaranteed. if (!FHeap::IsMarked(EmergentType)) { Op.Opcode = EOpcode::LoadField; } } else if constexpr (std::is_same_v<OpType, FOpNewObjectICClass>) { LoadLoadFence(); VClass* CachedClass = Op.CachedClass; // If the VClass is not alive, the IC can never be hit. // We need to clear it before some other archetype happens to be allocated with the same pointer. if (!FHeap::IsMarked(CachedClass)) { Op.Opcode = EOpcode::NewObject; } } else if constexpr (std::is_same_v<OpType, FOpCreateFieldICUObject> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>) { LoadLoadFence(); VEmergentType* SourceEmergentType = FHeap::EmergentTypeOffsetToPtr(Op.SourceEmergentTypeOffset); VEmergentType* NextEmergentType = FHeap::EmergentTypeOffsetToPtr(Op.NextEmergentTypeOffset); // If any one of the emergent types is dead, there's no way to do this field transition, // so we need to clear the IC before another emergent type is allocated with the same pointer. if (!(FHeap::IsMarked(SourceEmergentType) && FHeap::IsMarked(NextEmergentType))) { Op.Opcode = EOpcode::CreateField; } } })
```

<a id="sym-1249932"></a>

## Verse::VProcedure::ConductCensusImpl::__anonf5819df00302

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 39 · function

```
Verse::VProcedure::ConductCensusImpl::__anonf5819df00302(auto& Op)
```

Лямбда AST · строки 39–84

```
39 Захват лямбды — []
40 Операция — using OpType = std::decay_t<decltype(Op)>;
41 Если (std::is_same_v<OpType, FOpLoadFieldICOffset> || std::is_same_v<OpType, FOpLoadFieldICConstant> || std::is_same_v<OpType, FOpLoadFieldICFunction> || std::is_same_v<OpType, FOpLoadFieldICNativeFunction> || std::is_same_v<OpType, FOpLoadFieldICAccessor>)
47   Вызывает LoadLoadFence()
48   Объявляет — VEmergentType* EmergentType = FHeap::EmergentTypeOffsetToPtr(Op.EmergentTypeOffset);
53   Если (!FHeap::IsMarked(EmergentType))
55     Записывает в Op.Opcode значение EOpcode::LoadField
58 Иначе
58   Если (std::is_same_v<OpType, FOpNewObjectICClass>)
60     Вызывает LoadLoadFence()
61     Объявляет — VClass* CachedClass = Op.CachedClass;
64     Если (!FHeap::IsMarked(CachedClass))
66       Записывает в Op.Opcode значение EOpcode::NewObject
69   Иначе
69     Если (std::is_same_v<OpType, FOpCreateFieldICUObject> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>)
74       Вызывает LoadLoadFence()
75       Объявляет — VEmergentType* SourceEmergentType = FHeap::EmergentTypeOffsetToPtr(Op.SourceEmergentTypeOffset);
76       Объявляет — VEmergentType* NextEmergentType = FHeap::EmergentTypeOffsetToPtr(Op.NextEmergentTypeOffset);
79       Если (!(FHeap::IsMarked(SourceEmergentType) && FHeap::IsMarked(NextEmergentType)))
81         Записывает в Op.Opcode значение EOpcode::CreateField
```

<a id="sym-1249933"></a>

## Verse::VProcedure::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 122 · function

```
void Verse::VProcedure::SerializeLayout(FAllocationContext Context,VProcedure * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 122–178

```
124 Объявляет — uint32 NumNamedParameters = 0;
125 Объявляет — uint32 NumConstants = 0;
126 Объявляет — uint32 NumOpBytes = 0;
127 Объявляет — uint32 NumOperands = 0;
128 Объявляет — uint32 NumLabels = 0;
129 Объявляет — uint32 NumUnwindEdges = 0;
130 Объявляет — uint32 NumOpLocations = 0;
131 Объявляет — uint32 NumRegisterNames = 0;
132 Если (!Visitor.IsLoading())
134   Записывает в NumNamedParameters значение This->NumNamedParameters
135   Записывает в NumConstants значение This->NumConstants
136   Записывает в NumOpBytes значение This->NumOpBytes
137   Записывает в NumOperands значение This->NumOperands
138   Записывает в NumLabels значение This->NumLabels
139   Записывает в NumUnwindEdges значение This->NumUnwindEdges
140   Записывает в NumOpLocations значение This->NumOpLocations
141   Записывает в NumRegisterNames значение This->NumRegisterNames
144 Вызывает Visitor.Visit(NumNamedParameters, TEXT("NumNamedParameters"))
145 Вызывает Visitor.Visit(NumConstants, TEXT("NumConstants"))
146 Вызывает Visitor.Visit(NumOpBytes, TEXT("NumOpBytes"))
147 Вызывает Visitor.Visit(NumOperands, TEXT("NumOperands"))
148 Вызывает Visitor.Visit(NumLabels, TEXT("NumLabels"))
149 Вызывает Visitor.Visit(NumUnwindEdges, TEXT("NumUnwindEdges"))
150 Вызывает Visitor.Visit(NumOpLocations, TEXT("NumOpLocations"))
151 Вызывает Visitor.Visit(NumRegisterNames, TEXT("NumRegisterNames"))
152 Если (Visitor.IsLoading())
154   Записывает в This значение &VProcedure::NewUninitialized( Context, NumNamedParameters, NumConstants, NumOpBytes, NumOperands, NumLabels, NumUnwindEdges, NumOpLocations, NumRegisterNames)
166 Объявляет — void* OpBytes = nullptr;
167 Объявляет — TArray<uint8> SanitizedOpCodes;
168 Если (Visitor.IsLoading())
170   Записывает в OpBytes значение This->GetOpsBegin()
172 Иначе
174   Записывает в SanitizedOpCodes значение This->SanitizeOpCodes()
175   Записывает в OpBytes значение SanitizedOpCodes.GetData()
177 Вызывает Visitor.VisitBulkData(OpBytes, NumOpBytes, TEXT("OpBytes"))
```

<a id="sym-1249934"></a>

## Verse::VProcedure::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 180 · function

```
void Verse::VProcedure::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 180–206

```
182 Вызывает Visitor.Visit(FilePath, TEXT("FilePath"))
183 Вызывает Visitor.Visit(Name, TEXT("Name"))
184 Вызывает Visitor.Visit(NumRegisters, TEXT("NumRegisters"))
185 Вызывает Visitor.Visit(NumPositionalParameters, TEXT("NumPositionalParameters"))
186 Вызывает Visitor.Visit(GetNamedParamsBegin(), GetNamedParamsEnd(), TEXT("NamedParameters"))
187 Вызывает Visitor.Visit(GetConstantsBegin(), GetConstantsEnd(), TEXT("Constants"))
189 Вызывает Visitor.VisitArray(TEXT("OperandValues"), [this, &Visitor] { ForEachOpCode([this, &Visitor](auto& Op) { Op.ForEachOperand([this, &Visitor](EOperandRole, auto& Operand, const TCHAR* OperandName) { using DecayedType = std::decay_t<decltype(Operand)>; if constexpr (Private::OperandNeedsSerialization<DecayedType>::value) { Visitor.Visit(Operand, OperandName); } }); }); })
201 Вызывает Visitor.Visit(GetOperandsBegin(), GetOperandsEnd(), TEXT("Operands"))
202 Вызывает Visitor.Visit(GetLabelsBegin(), GetLabelsEnd(), TEXT("Labels"))
203 Вызывает Visitor.Visit(GetUnwindEdgesBegin(), GetUnwindEdgesEnd(), TEXT("UnwindEdges"))
204 Вызывает Visitor.Visit(GetOpLocationsBegin(), GetOpLocationsEnd(), TEXT("OpLocations"))
205 Вызывает Visitor.Visit(GetRegisterNamesBegin(), GetRegisterNamesEnd(), TEXT("RegisterNames"))
```

<a id="sym-1249935"></a>

## Verse::VProcedure::SerializeImpl::__anonf5819df00402

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 189 · function

```
Verse::VProcedure::SerializeImpl::__anonf5819df00402
```

Лямбда AST · строки 189–199

```
189 Захват лямбды — [this, &Visitor]
190 Вызывает ForEachOpCode([this, &Visitor](auto& Op) { Op.ForEachOperand([this, &Visitor](EOperandRole, auto& Operand, const TCHAR* OperandName) { using DecayedType = std::decay_t<decltype(Operand)>; if constexpr (Private::OperandNeedsSerialization<DecayedType>::value) { Visitor.Visit(Operand, OperandName); } }); })
```

<a id="sym-1249936"></a>

## Verse::VProcedure::SerializeImpl::__anonf5819df00402::__anonf5819df00502

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 190 · function

```
Verse::VProcedure::SerializeImpl::__anonf5819df00402::__anonf5819df00502(auto& Op)
```

Лямбда AST · строки 190–198

```
190 Захват лямбды — [this, &Visitor]
191 Вызывает Op.ForEachOperand([this, &Visitor](EOperandRole, auto& Operand, const TCHAR* OperandName) { using DecayedType = std::decay_t<decltype(Operand)>; if constexpr (Private::OperandNeedsSerialization<DecayedType>::value) { Visitor.Visit(Operand, OperandName); } })
```

<a id="sym-1249937"></a>

## Verse::VProcedure::SerializeImpl::__anonf5819df00402::__anonf5819df00502::__anonf5819df00602

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 191 · function

```
Verse::VProcedure::SerializeImpl::__anonf5819df00402::__anonf5819df00502::__anonf5819df00602(EOperandRole, auto& Operand, const TCHAR* OperandName)
```

Лямбда AST · строки 191–197

```
191 Захват лямбды — [this, &Visitor]
192 Операция — using DecayedType = std::decay_t<decltype(Operand)>;
193 Если (Private::OperandNeedsSerialization<DecayedType>::value)
195   Вызывает Visitor.Visit(Operand, OperandName)
```

<a id="sym-1249938"></a>

## Verse::VProcedure::SanitizeOpCodes

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 208 · function

```
TArray<uint8> Verse::VProcedure::SanitizeOpCodes()
```

AST · строки 208–261

```
210 Объявляет — TArray<uint8> SanitizedOpCodes(BitCast<uint8*>(GetOpsBegin()), NumOpBytes);
214 Объявляет — int32 NumValues = 0;
215 Вызывает ForEachOpCode([this, &SanitizedOpCodes, &NumValues](auto& Op) { Op.ForEachOperand([this, &SanitizedOpCodes, &NumValues](EOperandRole, auto& Operand, const TCHAR*) { using DecayedType = std::decay_t<decltype(Operand)>; if constexpr (Private::OperandNeedsSerialization<DecayedType>::value) { NumValues++; uint32 ByteOffset = BytecodeOffset(&Operand); check(ByteOffset >= 0 && ByteOffset + sizeof(Operand) <= NumOpBytes); FMemory::Memset(&SanitizedOpCodes[ByteOffset], 0, sizeof(Operand)); } }); using OpType = std::decay_t<decltype(Op)>; OpType* SavedOp = BitCast<OpType*>(&SanitizedOpCodes[BytecodeOffset(&Op)]); if constexpr (std::is_same_v<OpType, FOpLoadFieldICOffset> || std::is_same_v<OpType, FOpLoadFieldICConstant> || std::is_same_v<OpType, FOpLoadFieldICFunction> || std::is_same_v<OpType, FOpLoadFieldICNativeFunction> || std::is_same_v<OpType, FOpLoadFieldICAccessor>) { SavedOp->Opcode = EOpcode::LoadField; // This isn't strictly needed, but it adds an extra bit of sanity.
			SavedOp->EmergentTypeOffset = 0;
			SavedOp->ICPayload = 0;
		}
		else if constexpr (std::is_same_v<OpType, FOpNewObjectICClass>)
		{
			SavedOp->Opcode = EOpcode::NewObject;
			// This isn't strictly needed, but it adds an extra bit of sanity. SavedOp->CachedClass = nullptr; SavedOp->EmergentTypeOffset = 0; } else if constexpr (std::is_same_v<OpType, FOpCreateFieldICUObject> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>) { SavedOp->Opcode = EOpcode::CreateField; // This isn't strictly needed, but it adds an extra bit of sanity. SavedOp->SourceEmergentTypeOffset = 0; SavedOp->FieldIndex = 0; SavedOp->NextEmergentTypeOffset = 0; } })
260 Возвращает SanitizedOpCodes
```

<a id="sym-1249939"></a>

## Verse::VProcedure::SanitizeOpCodes::__anonf5819df00702

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 215 · function

```
Verse::VProcedure::SanitizeOpCodes::__anonf5819df00702(auto& Op)
```

Лямбда AST · строки 215–258

```
215 Захват лямбды — [this, &SanitizedOpCodes, &NumValues]
216 Вызывает Op.ForEachOperand([this, &SanitizedOpCodes, &NumValues](EOperandRole, auto& Operand, const TCHAR*) { using DecayedType = std::decay_t<decltype(Operand)>; if constexpr (Private::OperandNeedsSerialization<DecayedType>::value) { NumValues++; uint32 ByteOffset = BytecodeOffset(&Operand); check(ByteOffset >= 0 && ByteOffset + sizeof(Operand) <= NumOpBytes); FMemory::Memset(&SanitizedOpCodes[ByteOffset], 0, sizeof(Operand)); } })
227 Операция — using OpType = std::decay_t<decltype(Op)>;
228 Объявляет — OpType* SavedOp = BitCast<OpType*>(&SanitizedOpCodes[BytecodeOffset(&Op)]);
229 Если (std::is_same_v<OpType, FOpLoadFieldICOffset> || std::is_same_v<OpType, FOpLoadFieldICConstant> || std::is_same_v<OpType, FOpLoadFieldICFunction> || std::is_same_v<OpType, FOpLoadFieldICNativeFunction> || std::is_same_v<OpType, FOpLoadFieldICAccessor>)
235   Записывает в SavedOp->Opcode значение EOpcode::LoadField
237   Записывает в SavedOp->EmergentTypeOffset значение 0
238   Записывает в SavedOp->ICPayload значение 0
240 Иначе
240   Если (std::is_same_v<OpType, FOpNewObjectICClass>)
242     Записывает в SavedOp->Opcode значение EOpcode::NewObject
244     Записывает в SavedOp->CachedClass значение nullptr
245     Записывает в SavedOp->EmergentTypeOffset значение 0
247   Иначе
247     Если (std::is_same_v<OpType, FOpCreateFieldICUObject> || std::is_same_v<OpType, FOpCreateFieldICNativeStruct> || std::is_same_v<OpType, FOpCreateFieldICValueObjectConstant> || std::is_same_v<OpType, FOpCreateFieldICValueObjectField>)
252       Записывает в SavedOp->Opcode значение EOpcode::CreateField
254       Записывает в SavedOp->SourceEmergentTypeOffset значение 0
255       Записывает в SavedOp->FieldIndex значение 0
256       Записывает в SavedOp->NextEmergentTypeOffset значение 0
```

<a id="sym-1249940"></a>

## Verse::VProcedure::SanitizeOpCodes::__anonf5819df00702::__anonf5819df00802

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 216 · function

```
Verse::VProcedure::SanitizeOpCodes::__anonf5819df00702::__anonf5819df00802(EOperandRole, auto& Operand, const TCHAR*)
```

Лямбда AST · строки 216–225

```
216 Захват лямбды — [this, &SanitizedOpCodes, &NumValues]
217 Операция — using DecayedType = std::decay_t<decltype(Operand)>;
218 Если (Private::OperandNeedsSerialization<DecayedType>::value)
220   Операция — NumValues++
221   Объявляет — uint32 ByteOffset = BytecodeOffset(&Operand);
222   Вызывает check(ByteOffset >= 0 && ByteOffset + sizeof(Operand) <= NumOpBytes)
223   Вызывает FMemory::Memset(&SanitizedOpCodes[ByteOffset], 0, sizeof(Operand))
```

<a id="sym-1249941"></a>

## Verse::VProcedure::ForEachOpCode

Source/Runtime/CoreUObject/Private/VerseVM/VVMProcedure.cpp, строка 264 · function

```
void Verse::VProcedure::ForEachOpCode(FuncType && Func)
```

AST · строки 264–267

```
266 Вызывает DispatchOps(*this, Forward<FuncType>(Func))
```

<a id="sym-1249942"></a>

## FVerseProfilingDelegates::RaiseBeginProfilingEvent

Source/Runtime/CoreUObject/Private/VerseVM/VVMProfilingLibrary.cpp, строка 11 · function

```
void FVerseProfilingDelegates::RaiseBeginProfilingEvent()
```

Передаёт управление OnBeginProfilingEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает OnBeginProfilingEvent.Broadcast()
```

<a id="sym-1249943"></a>

## FVerseProfilingDelegates::RaiseEndProfilingEvent

Source/Runtime/CoreUObject/Private/VerseVM/VVMProfilingLibrary.cpp, строка 16 · function

```
void FVerseProfilingDelegates::RaiseEndProfilingEvent(const char * UserTag,double TimeInMs,const FProfileLocus & Locus)
```

Передаёт управление OnEndProfilingEvent.Broadcast с аргументами UserTag, TimeInMs, Locus. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает OnEndProfilingEvent.Broadcast(UserTag, TimeInMs, Locus)
```

<a id="sym-1249944"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VProgram)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249945"></a>

## Verse::VProgram::AddPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 18 · function

```
void Verse::VProgram::AddPackage(FAllocationContext Context,VUniqueString & Name,VPackage & Package)
```

AST · строки 18–31

```
20 Вызывает PackageMap.AddValue(Context, Name, VValue(Package))
23 Вызывает Package.ForEachUsedTupleType([Context, this](VTupleType* UsedTupleType) { AddTupleType(Context, UsedTupleType->GetMangledName(), *UsedTupleType); })
28 Вызывает Package.ForEachUsedImport([Context, this](VNamedType* TypeWithImport) { AddImport(Context, *TypeWithImport); // Will overwrite existing entry if exists })
```

<a id="sym-1249946"></a>

## Verse::VProgram::AddPackage::__anon10b96cbf0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 23 · function

```
Verse::VProgram::AddPackage::__anon10b96cbf0102(VTupleType* UsedTupleType)
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — [Context, this]
24 Вызывает AddTupleType(Context, UsedTupleType->GetMangledName(), *UsedTupleType)
```

<a id="sym-1249947"></a>

## Verse::VProgram::AddPackage::__anon10b96cbf0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 28 · function

```
Verse::VProgram::AddPackage::__anon10b96cbf0202(VNamedType* TypeWithImport)
```

Лямбда AST · строки 28–30

```
28 Захват лямбды — [Context, this]
29 Вызывает AddImport(Context, *TypeWithImport)
```

<a id="sym-1249948"></a>

## Verse::VProgram::RemovePackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 33 · function

```
void Verse::VProgram::RemovePackage(FAccessContext Context,FUtf8StringView VersePackageName)
```

AST · строки 33–49

```
35 Объявляет — TOptional<VValue> RemovedValue = PackageMap.RemoveValue(Context, VersePackageName);
36 Если (RemovedValue)
38   Объявляет — VPackage& RemovedPackage = RemovedValue->StaticCast<VPackage>();
39   Вызывает RemovedPackage.ResetRedirects()
43   Вызывает RemovedPackage.ForEachUsedImport([this](VNamedType* TypeWithImport) { UField* ImportedType = TypeWithImport->GetUETypeChecked<UField>(); ImportMap.Remove(ImportedType); ShapeMap.Remove(ImportedType); })
```

<a id="sym-1249949"></a>

## Verse::VProgram::RemovePackage::__anon10b96cbf0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 43 · function

```
Verse::VProgram::RemovePackage::__anon10b96cbf0302(VNamedType* TypeWithImport)
```

Лямбда AST · строки 43–47

```
43 Захват лямбды — [this]
44 Объявляет — UField* ImportedType = TypeWithImport->GetUETypeChecked<UField>();
45 Вызывает ImportMap.Remove(ImportedType)
46 Вызывает ShapeMap.Remove(ImportedType)
```

<a id="sym-1249950"></a>

## Verse::VProgram::AddTupleType

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 51 · function

```
void Verse::VProgram::AddTupleType(FAllocationContext Context,VUniqueString & MangledName,VTupleType & TupleType)
```

AST · строки 51–58

```
53 Если (!TupleTypeMap)
55   Вызывает TupleTypeMap.Set(Context, VWeakCellMap::New(Context))
57 Вызывает TupleTypeMap->Add(Context, &MangledName, &TupleType)
```

<a id="sym-1249951"></a>

## Verse::VProgram::LookupTupleType

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 60 · function

```
VTupleType * Verse::VProgram::LookupTupleType(FAccessContext Context,VUniqueString & MangledName) const
```

AST · строки 60–68

```
62 Если (!TupleTypeMap)
64   Возвращает nullptr
67 Возвращает static_cast<VTupleType*>(TupleTypeMap->Find(Context, &MangledName))
```

<a id="sym-1249952"></a>

## Verse::VProgram::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 71 · function

```
void Verse::VProgram::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 71–79

```
73 Вызывает Visitor.Visit(PackageMap, TEXT("PackageMap"))
74 Вызывает Visitor.Visit(TupleTypeMap, TEXT("TupleTypeMap"))
75 Вызывает Visitor.Visit(ImportMap.begin(), ImportMap.end(), TEXT("ImportMap"))
76 Вызывает Visitor.Visit(ShapeMap.begin(), ShapeMap.end(), TEXT("ShapeMap"))
77 Вызывает Visitor.Visit(Intrinsics, TEXT("Intrinsics"))
78 Вызывает Visitor.Visit(UpdatePersistentWeakMapPlayer, TEXT("UpdatePersistentWeakMapPlayer"))
```

<a id="sym-1249953"></a>

## Verse::VProgram::Reset

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 81 · function

```
void Verse::VProgram::Reset(FAllocationContext Context)
```

AST · строки 81–87

```
83 Вызывает PackageMap.Reset(Context)
84 Вызывает TupleTypeMap.Reset()
85 Вызывает ImportMap.Empty()
86 Вызывает ShapeMap.Empty()
```

<a id="sym-1249954"></a>

## Verse::VProgram::AddImport

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 89 · function

```
void Verse::VProgram::AddImport(FAllocationContext Context,VNamedType & TypeWithImport)
```

AST · строки 89–100

```
91 Объявляет — UField* ImportedType = TypeWithImport.GetUETypeChecked<UField>();
92 Если (UStruct* Struct = Cast<UStruct>(ImportedType); Struct && !Cast<UVerseClass>(ImportedType))
94   Объявляет — VClass& Class = TypeWithImport.StaticCast<VClass>();
95   Объявляет — VShape* StructShape = Class.CreateShapeForExistingUStruct(Context);
96   Вызывает ShapeMap.Add(ImportedType, VValue(*StructShape))
99 Вызывает ImportMap.Add(ImportedType, VValue(TypeWithImport))
```

<a id="sym-1249955"></a>

## Verse::VProgram::LookupImport

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 102 · function

```
VNamedType * Verse::VProgram::LookupImport(FAllocationContext Context,UField * ImportedType) const
```

AST · строки 102–111

```
104 Объявляет — const VValue* FoundImport = ImportMap.Find(ImportedType);
105 Если (!FoundImport)
107   Возвращает nullptr
110 Возвращает &FoundImport->StaticCast<VNamedType>()
```

<a id="sym-1249956"></a>

## Verse::VProgram::LookupShape

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 113 · function

```
VShape * Verse::VProgram::LookupShape(FAllocationContext Context,UField * ImportedType) const
```

AST · строки 113–122

```
115 Объявляет — const VValue* FoundShape = ShapeMap.Find(ImportedType);
116 Если (!FoundShape)
118   Возвращает nullptr
121 Возвращает &FoundShape->StaticCast<VShape>()
```

<a id="sym-1249957"></a>

## Verse::VProgram::LookupPackage

Source/Runtime/CoreUObject/Private/VerseVM/VVMProgram.cpp, строка 124 · function

```
VPackage * Verse::VProgram::LookupPackage(FAllocationContext Context,UPackage * Package)
```

AST · строки 124–135

```
126 Цикл — for (int32 Index = 0; Index < PackageMap.Num(); ++Index)
128   Объявляет — VPackage& VersePackage = GetPackage(Index);
129   Если (VersePackage.GetUPackage() == Package)
131     Возвращает &VersePackage
134 Возвращает nullptr
```

<a id="sym-1249958"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 18 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VRational)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249959"></a>

## Verse::VRational::VRational

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 21 · function

```
Verse::VRational::VRational(FAllocationContext Context,VInt InNumerator,VInt InDenominator)
```

AST · строки 21–54

```
22 Инициализирует — : VHeapValue(Context, &GlobalTrivialEmergentType.Get(Context))
24 Вызывает checkSlow(!InDenominator.IsZero())
26 Объявляет — VInt NewNumerator = InNumerator;
27 Объявляет — VInt NewDenominator = InDenominator;
31 Объявляет — VInt A = InNumerator;
32 Объявляет — VInt B = InDenominator;
34 Цикл с условием — while (!B.IsZero())
36   Объявляет — VInt Remainder = VInt::Mod(Context, A, B);
37   Записывает в A значение B
38   Записывает в B значение Remainder
41 Записывает в NewNumerator значение VInt::Div(Context, InNumerator, A)
42 Записывает в NewDenominator значение VInt::Div(Context, InDenominator, A)
46 Если (NewDenominator.IsNegative())
48   Записывает в NewNumerator значение VInt::Neg(Context, NewNumerator)
49   Записывает в NewDenominator значение VInt::Neg(Context, NewDenominator)
52 Вызывает Numerator.Set(Context, NewNumerator)
53 Вызывает Denominator.Set(Context, NewDenominator)
```

<a id="sym-1249960"></a>

## Verse::VRational::Add

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 56 · function

```
VRational & Verse::VRational::Add(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Границы Ctags · строки 56–71

```
58 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
60   Возвращает VRational::New(Context, VInt::Add(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get()), Lhs.Denominator.Get())
65 Возвращает VRational::New( Context, VInt::Add(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get())), VInt::Mul(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
```

<a id="sym-1249961"></a>

## Verse::VRational::Sub

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 73 · function

```
VRational & Verse::VRational::Sub(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Границы Ctags · строки 73–88

```
75 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
77   Возвращает VRational::New(Context, VInt::Sub(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get()), Lhs.Denominator.Get())
82 Возвращает VRational::New( Context, VInt::Sub(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get())), VInt::Mul(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
```

<a id="sym-1249962"></a>

## Verse::VRational::Mul

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 90 · function

```
VRational & Verse::VRational::Mul(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Границы Ctags · строки 90–95

```
92 Возвращает VRational::New(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get()), VInt::Mul(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
```

<a id="sym-1249963"></a>

## Verse::VRational::Div

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 97 · function

```
VRational & Verse::VRational::Div(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Границы Ctags · строки 97–102

```
99 Возвращает VRational::New(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Lhs.Denominator.Get(), Rhs.Numerator.Get()))
```

<a id="sym-1249964"></a>

## Verse::VRational::Neg

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 104 · function

```
VRational & Verse::VRational::Neg(FAllocationContext Context,VRational & N)
```

Границы Ctags · строки 104–107

```
106 Возвращает VRational::New(Context, VInt::Neg(Context, N.Numerator.Get()), N.Denominator.Get())
```

<a id="sym-1249965"></a>

## Verse::VRational::Eq

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 109 · function

```
bool Verse::VRational::Eq(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

AST · строки 109–113

```
111 Возвращает VInt::Eq(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get()) && VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get())
```

<a id="sym-1249966"></a>

## Verse::VRational::Eq

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 115 · function

```
bool Verse::VRational::Eq(FAllocationContext Context,VRational & Lhs,VInt Rhs)
```

AST · строки 115–119

```
117 Возвращает Lhs.Denominator.Get() == VInt(1) && VInt::Eq(Context, Lhs.Numerator.Get(), Rhs)
```

<a id="sym-1249967"></a>

## Verse::VRational::Gt

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 121 · function

```
bool Verse::VRational::Gt(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

AST · строки 121–131

```
123 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
125   Возвращает VInt::Gt(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get())
128 Возвращает VInt::Gt(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get()))
```

<a id="sym-1249968"></a>

## Verse::VRational::Lt

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 133 · function

```
bool Verse::VRational::Lt(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

AST · строки 133–143

```
135 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
137   Возвращает VInt::Lt(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get())
140 Возвращает VInt::Lt(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get()))
```

<a id="sym-1249969"></a>

## Verse::VRational::Gte

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 145 · function

```
bool Verse::VRational::Gte(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

AST · строки 145–155

```
147 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
149   Возвращает VInt::Gte(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get())
152 Возвращает VInt::Gte(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get()))
```

<a id="sym-1249970"></a>

## Verse::VRational::Lte

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 157 · function

```
bool Verse::VRational::Lte(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

AST · строки 157–167

```
159 Если (VInt::Eq(Context, Lhs.Denominator.Get(), Rhs.Denominator.Get()))
161   Возвращает VInt::Lte(Context, Lhs.Numerator.Get(), Rhs.Numerator.Get())
164 Возвращает VInt::Lte(Context, VInt::Mul(Context, Lhs.Numerator.Get(), Rhs.Denominator.Get()), VInt::Mul(Context, Rhs.Numerator.Get(), Lhs.Denominator.Get()))
```

<a id="sym-1249971"></a>

## Verse::VRational::Floor

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 169 · function

```
VInt Verse::VRational::Floor(FAllocationContext Context) const
```

AST · строки 169–180

```
171 Объявляет — VInt IntNumerator(Numerator.Get());
172 Объявляет — VInt IntDenominator(Denominator.Get());
173 Объявляет — bool bHasNonZeroRemainder = false;
174 Объявляет — VInt IntQuotient = VInt::Div(Context, IntNumerator, IntDenominator, &bHasNonZeroRemainder);
175 Если (bHasNonZeroRemainder && (IntNumerator.IsNegative() != IntDenominator.IsNegative()))
177   Записывает в IntQuotient значение VInt::Sub(Context, IntQuotient, VInt(1))
179 Возвращает IntQuotient
```

<a id="sym-1249972"></a>

## Verse::VRational::Ceil

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 182 · function

```
VInt Verse::VRational::Ceil(FAllocationContext Context) const
```

AST · строки 182–193

```
184 Объявляет — VInt IntNumerator(Numerator.Get());
185 Объявляет — VInt IntDenominator(Denominator.Get());
186 Объявляет — bool bHasNonZeroRemainder = false;
187 Объявляет — VInt IntQuotient = VInt::Div(Context, IntNumerator, IntDenominator, &bHasNonZeroRemainder);
188 Если (bHasNonZeroRemainder && (IntNumerator.IsNegative() == IntDenominator.IsNegative()))
190   Записывает в IntQuotient значение VInt::Add(Context, IntQuotient, VInt(1))
192 Возвращает IntQuotient
```

<a id="sym-1249973"></a>

## Verse::VRational::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 196 · function

```
void Verse::VRational::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 196–200

```
198 Вызывает Visitor.Visit(Numerator, TEXT("Numerator"))
199 Вызывает Visitor.Visit(Denominator, TEXT("Denominator"))
```

<a id="sym-1249974"></a>

## Verse::VRational::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 202 · function

```
void Verse::VRational::SerializeLayout(FAllocationContext Context,VRational * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 202–208

```
204 Если (Visitor.IsLoading())
206   Записывает в This значение &VRational::New(Context, VInt(0), VInt(1))
```

<a id="sym-1249975"></a>

## Verse::VRational::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 210 · function

```
void Verse::VRational::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 210–214

```
212 Вызывает Visitor.Visit(Numerator, TEXT("Numerator"))
213 Вызывает Visitor.Visit(Denominator, TEXT("Denominator"))
```

<a id="sym-1249976"></a>

## Verse::VRational::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 216 · function

```
ECompares Verse::VRational::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 216–223

```
218 Если (!Other->IsA<VRational>())
220   Возвращает ECompares::Neq
222 Возвращает Eq(Context, *this, Other->StaticCast<VRational>()) ? ECompares::Eq : ECompares::Neq
```

<a id="sym-1249977"></a>

## Verse::VRational::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 225 · function

```
uint32 Verse::VRational::GetTypeHashImpl()
```

AST · строки 225–231

```
227 Объявляет — const uint32 NumeratorHash = GetTypeHash(Numerator.Get());
228 Возвращает Denominator.Get() == VInt(1) ? NumeratorHash : ::HashCombineFast(NumeratorHash, GetTypeHash(Denominator.Get()))
```

<a id="sym-1249978"></a>

## Verse::VRational::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRational.cpp, строка 233 · function

```
void Verse::VRational::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 233–241

```
235 Вызывает Numerator.Get().AppendDecimalToString(Builder, Context)
236 Если (!Numerator.Get().IsZero() && Denominator.Get() != VInt(1))
238   Операция — Builder << UTF8TEXT('/')
239   Вызывает Denominator.Get().AppendDecimalToString(Builder, Context)
```

<a id="sym-1249979"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 21 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VRefRareData)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249980"></a>

## Verse::VRefRareData::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 27 · function

```
void Verse::VRefRareData::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 27–55

```
29 Вызывает Visitor.Visit(Domain, TEXT("Domain"))
30 Если (LiveTask)
32   Если (LiveTask->ResumePC == &StopInterpreterSentry)
34     Вызывает LiveTask.Reset()
36   Иначе
38     Вызывает Visitor.Visit(LiveTask, TEXT("LiveTask"))
41 Объявляет — FCellUniqueLock Lock(Mutex);
42 Цикл — for (auto I = AwaiterBuffer.CreateIterator(); I; ++I)
44   Если (ContainsAwaitTask(*I->Task, *I->AwaitPC))
46     Вызывает Visitor.Visit(I->Task, TEXT("Tasks"))
48   Иначе
50     Вызывает I->Detach(AwaiterBuffer, AwaiterHeader)
51     Вызывает I.RemoveCurrent()
54 Вызывает Visitor.ReportNativeBytes(GetAllocatedSize())
```

<a id="sym-1249981"></a>

## Verse::VRefRareData::SetLiveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 57 · function

```
void Verse::VRefRareData::SetLiveTask(FAllocationContext Context,VTask * Task)
```

Передаёт управление LiveTask.SetTransactionally с аргументами Context, Task. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает LiveTask.SetTransactionally(Context, Task)
```

<a id="sym-1249982"></a>

## Verse::VRefRareData::GetLiveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 62 · function

```
VTask * Verse::VRefRareData::GetLiveTask() const
```

Возвращает результат LiveTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает LiveTask.Get()
```

<a id="sym-1249983"></a>

## Verse::VRefRareData::AddAwaitTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 67 · function

```
void Verse::VRefRareData::AddAwaitTask(FAccessContext Context,VTask & Task)
```

AST · строки 67–85

```
69 Объявляет — FCellUniqueLock Lock(Mutex);
70 Объявляет — TNativeAllocationGuard NativeAllocationGuard{this};
71 Объявляет — FRefAwaiter Key{Context, Task, *Task.AwaitPC};
72 Объявляет — FSetElementId ElementId;
73 Объявляет — FRefAwaiter* Awaiter;
74 Если (ElementId = AwaiterBuffer.FindId(Key); ElementId.IsValidId())
76   Записывает в Awaiter значение &AwaiterBuffer[ElementId]
77   Вызывает Awaiter->Detach(AwaiterBuffer, AwaiterHeader)
79 Иначе
81   Записывает в ElementId значение AwaiterBuffer.Emplace(::MoveTemp(Key))
82   Записывает в Awaiter значение &AwaiterBuffer[ElementId]
84 Вызывает Awaiter->Attach(AwaiterBuffer, AwaiterHeader, ElementId)
```

<a id="sym-1249984"></a>

## Verse::VRefRareData::ContainsAwaitTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 87 · function

```
bool Verse::VRefRareData::ContainsAwaitTask(const VTask & Task,const FOp & AwaitPC)
```

AST · строки 87–101

```
89 Если (Task.bRunning)
91   Возвращает false
96 Если (Task.ResumePC != &AwaitPC)
98   Возвращает false
100 Возвращает true
```

<a id="sym-1249985"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 103 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VRef)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249986"></a>

## Verse::VRef::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 107 · function

```
void Verse::VRef::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 107–111

```
109 Вызывает Visitor.Visit(Value, TEXT("Value"))
110 Вызывает Visitor.Visit(RareData, TEXT("RareData"))
```

<a id="sym-1249987"></a>

## Verse::VRef::AddAwaitTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 113 · function

```
void Verse::VRef::AddAwaitTask(FAllocationContext Context,VTask & AwaitTask)
```

AST · строки 113–120

```
115 Если (!RareData)
117   Вызывает RareData.Set(Context, VRefRareData::New(Context, {}))
119 Вызывает RareData->AddAwaitTask(Context, AwaitTask)
```

<a id="sym-1249988"></a>

## Verse::VRef::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 122 · function

```
void Verse::VRef::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 122–125

```
124 Вызывает Get(Context).AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
```

<a id="sym-1249989"></a>

## Verse::VRef::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 127 · function

```
TSharedPtr<FJsonValue> Verse::VRef::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 127–130

```
129 Возвращает Get(Context).ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
```

<a id="sym-1249990"></a>

## Verse::VRef::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 132 · function

```
void Verse::VRef::SerializeLayout(FAllocationContext Context,VRef * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 132–138

```
134 Если (Visitor.IsLoading())
136   Записывает в This значение &VRef::New(Context, {})
```

<a id="sym-1249991"></a>

## Verse::VRef::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 140 · function

```
void Verse::VRef::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 140–152

```
142 Если (Value.IsRoot())
144   Завершает вызов без значения
146 Объявляет — VCell* Cell = Value.Get(Context).ExtractCell();
147 Если (!Cell)
149   Завершает вызов без значения
151 Вызывает Cell->VisitMembers(Context, Visitor)
```

<a id="sym-1249992"></a>

## Verse::VRef::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 154 · function

```
void Verse::VRef::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 154–158

```
156 Вызывает Visitor.Visit(Value, TEXT("Value"))
157 Вызывает Visitor.Visit(RareData, TEXT("RareData"))
```

<a id="sym-1249993"></a>

## Verse::VRef::GetLiveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 160 · function

```
VTask * Verse::VRef::GetLiveTask() const
```

AST · строки 160–163

```
162 Возвращает RareData ? RareData->GetLiveTask() : nullptr
```

<a id="sym-1249994"></a>

## Verse::VRef::SetLiveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 165 · function

```
void Verse::VRef::SetLiveTask(FAllocationContext Context,VTask * Task)
```

AST · строки 165–172

```
167 Если (!RareData)
169   Вызывает RareData.Set(Context, VRefRareData::New(Context, {}))
171 Вызывает RareData->SetLiveTask(Context, Task)
```

<a id="sym-1249995"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 174 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VBatchedRefs)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1249996"></a>

## Verse::VBatchedRefs::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMRef.cpp, строка 178 · function

```
void Verse::VBatchedRefs::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 178–181

```
180 Вызывает Visitor.Visit(BatchedRefs, TEXT("BatchedRefs"))
```

<a id="sym-1249997"></a>

## Verse::VRestValue::GetSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMRestValue.cpp, строка 12 · function

```
VValue Verse::VRestValue::GetSlow(FAllocationContext Context)
```

AST · строки 12–17

```
14 Вызывает checkSlow(Value.Get().IsRoot())
15 Вызывает Value.Set(Context, VValue::Placeholder(VPlaceholder::New(Context, Value.Get().GetSplitDepth())))
16 Возвращает Value.Get()
```

<a id="sym-1249998"></a>

## Verse::VRestValue::GetSlowTransactionally

Source/Runtime/CoreUObject/Private/VerseVM/VVMRestValue.cpp, строка 19 · function

```
VValue Verse::VRestValue::GetSlowTransactionally(FAllocationContext Context)
```

AST · строки 19–24

```
21 Вызывает checkSlow(Value.Get().IsRoot())
22 Вызывает Value.SetTransactionally(Context, VValue::Placeholder(VPlaceholder::New(Context, Value.Get().GetSplitDepth())))
23 Возвращает Value.Get()
```

<a id="sym-1249999"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogVerseRuntimeError)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1250000"></a>

## Verse::GetRuntimeDiagnosticInfo

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 25 · function

```
const SRuntimeDiagnosticInfo & Verse::GetRuntimeDiagnosticInfo(const ERuntimeDiagnostic Diagnostic)
```

Границы Ctags · строки 25–33

```
27 Если (ensureMsgf(size_t(Diagnostic) < UE_ARRAY_COUNT(DiagnosticInfos), TEXT("Invalid runtime diagnostic enum: %zu"), static_cast<size_t>(Diagnostic)))
29   Возвращает DiagnosticInfos[size_t(Diagnostic)]
32 Возвращает DiagnosticInfos[size_t(ERuntimeDiagnostic::ErrRuntime_Internal)]
```

