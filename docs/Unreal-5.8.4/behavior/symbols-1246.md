# Записи 1245001–1246000

[По модулям](README.md) · [Предыдущий том](symbols-1245.md) · [Следующий том](symbols-1247.md)

<a id="sym-1245001"></a>

## FOverridableSerializationLogic::SetOverriddenPortTextPropertyPath

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 249 · function

```
void FOverridableSerializationLogic::SetOverriddenPortTextPropertyPath(FPropertyVisitorPath & Path)
```

AST · строки 249–253

```
251 Вызывает checkf(OverriddenPortTextPropertyPath == nullptr, TEXT("Should not set a path on top of an existing one"))
252 Записывает в OverriddenPortTextPropertyPath значение &Path
```

<a id="sym-1245002"></a>

## FOverridableSerializationLogic::ResetOverriddenPortTextPropertyPath

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 255 · function

```
void FOverridableSerializationLogic::ResetOverriddenPortTextPropertyPath()
```

Выполняет присваивание OverriddenPortTextPropertyPath из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в OverriddenPortTextPropertyPath значение nullptr
```

<a id="sym-1245003"></a>

## FEnableOverridableSerializationScope::FEnableOverridableSerializationScope

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 263 · function

```
FEnableOverridableSerializationScope::FEnableOverridableSerializationScope(bool bEnableOverridableSerialization,FOverriddenPropertySet * OverriddenProperties)
```

AST · строки 263–276

```
265 Если (bEnableOverridableSerialization)
267   Если (FOverridableSerializationLogic::IsEnabled())
269     Записывает в bWasOverridableSerializationEnabled значение true
270     Записывает в SavedOverriddenProperties значение FOverridableSerializationLogic::GetOverriddenProperties()
271     Вызывает FOverridableSerializationLogic::Disable()
273   Вызывает FOverridableSerializationLogic::Enable(OverriddenProperties)
274   Записывает в bOverridableSerializationEnabled значение true
```

<a id="sym-1245004"></a>

## FEnableOverridableSerializationScope::~FEnableOverridableSerializationScope

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 278 · function

```
FEnableOverridableSerializationScope::~FEnableOverridableSerializationScope()
```

AST · строки 278–288

```
280 Если (bOverridableSerializationEnabled)
282   Вызывает FOverridableSerializationLogic::Disable()
283   Если (bWasOverridableSerializationEnabled)
285     Вызывает FOverridableSerializationLogic::Enable(SavedOverriddenProperties)
```

<a id="sym-1245005"></a>

## FOverridableTextPortPropertyPathScope::FOverridableTextPortPropertyPathScope

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 293 · function

```
FOverridableTextPortPropertyPathScope::FOverridableTextPortPropertyPathScope(const FProperty * InProperty,int32 InIndex,EPropertyVisitorInfoType InPropertyInfo)
```

AST · строки 293–313

```
295 Если (!FOverridableSerializationLogic::IsEnabled())
297   Завершает вызов без значения
300 Вызывает checkf(InProperty, TEXT("Expecting a valid property ptr"))
303 Записывает в Property значение InProperty
305 Объявляет — FPropertyVisitorPath* Path = FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath();
306 Если (!Path)
308   Вызывает FOverridableSerializationLogic::SetOverriddenPortTextPropertyPath(DefaultPath)
309   Записывает в Path значение &DefaultPath
312 Вызывает Path->Push(FPropertyVisitorInfo(InProperty, InIndex, InPropertyInfo))
```

<a id="sym-1245006"></a>

## FOverridableTextPortPropertyPathScope::~FOverridableTextPortPropertyPathScope

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 315 · function

```
FOverridableTextPortPropertyPathScope::~FOverridableTextPortPropertyPathScope()
```

AST · строки 315–328

```
317 Если (Property)
319   Объявляет — FPropertyVisitorPath* Path = FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath();
320   Вызывает checkf(Path, TEXT("Expecting a valid path "))
321   Вызывает checkf(Path->Num(), TEXT("Expecting at least one property in the path"))
322   Вызывает verifyf(Path->Pop().Property == Property, TEXT("Expecting at the top property to match the one we pushed in the constructor"))
323   Если (!Path->Num())
325     Вызывает FOverridableSerializationLogic::ResetOverriddenPortTextPropertyPath()
```

<a id="sym-1245007"></a>

## FOverriddenPropertyPath::FOverriddenPropertyPath

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 333 · function

```
FOverriddenPropertyPath::FOverriddenPropertyPath(const FName Name)
```

AST · строки 333–336

```
334 Инициализирует — : Path{Name} , CachedHash(GetTypeHash(Name))
336 Пустое тело функции.
```

<a id="sym-1245008"></a>

## FOverriddenPropertyPath::operator =

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 338 · function

```
FOverriddenPropertyPath & FOverriddenPropertyPath::operator =(const FName Name)
```

Границы Ctags · строки 338–343

```
340 Записывает в Path значение {Name}
341 Записывает в CachedHash значение GetTypeHash(Name)
342 Возвращает *this
```

<a id="sym-1245009"></a>

## FOverriddenPropertyPath::operator +

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 345 · function

```
FOverriddenPropertyPath FOverriddenPropertyPath::operator +(const FName Name) const
```

AST · строки 345–350

```
347 Объявляет — FOverriddenPropertyPath NewPath(*this);
348 Обновляет NewPath операцией += с Name
349 Возвращает NewPath
```

<a id="sym-1245010"></a>

## FOverriddenPropertyPath::operator +

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 352 · function

```
FOverriddenPropertyPath FOverriddenPropertyPath::operator +(const FOverriddenPropertyPath & Other) const
```

AST · строки 352–357

```
354 Объявляет — FOverriddenPropertyPath NewPath(*this);
355 Обновляет NewPath операцией += с Other
356 Возвращает NewPath
```

<a id="sym-1245011"></a>

## FOverriddenPropertyPath::operator +=

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 359 · function

```
void FOverriddenPropertyPath::operator +=(const FName Name)
```

AST · строки 359–363

```
361 Вызывает Path.Emplace(Name)
362 Записывает в CachedHash значение HashCombine(CachedHash, GetTypeHash(Name))
```

<a id="sym-1245012"></a>

## FOverriddenPropertyPath::operator +=

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 365 · function

```
void FOverriddenPropertyPath::operator +=(const TArray<FName> & Names)
```

AST с фрагментами · строки 365–372

```
367 Вызывает Path.Reserve(Path.Num() + Names.Num())
368 Перебор — for (const FName& Name : Names)
370   Вызывает this->operator+=(Name)
```

<a id="sym-1245013"></a>

## FOverriddenPropertyPath::ToString

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 374 · function

```
FString FOverriddenPropertyPath::ToString() const
```

AST · строки 374–377

```
376 Возвращает FString::JoinBy(Path, TEXT("."), [](FName Name) { return Name.ToString(); })
```

<a id="sym-1245014"></a>

## FOverriddenPropertyPath::ToString::__anon9a6d80750302

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 376 · function

```
FOverriddenPropertyPath::ToString::__anon9a6d80750302(FName Name)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — []
376 Возвращает Name.ToString()
```

<a id="sym-1245015"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 382 · function

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(TNotNull<const FProperty * > Property)
```

AST · строки 382–393

```
384 Записывает в Path значение Property->GetFName()
387 Объявляет — UE::FPropertyTypeNameBuilder TypeNameBuilder;
388 Вызывает Property->SaveTypeName(TypeNameBuilder)
389 Перебор — for (const UE::FPropertyTypeNameNode& Node : TypeNameBuilder)
391   Обновляет Path операцией += с Node.Name
```

<a id="sym-1245016"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 395 · function

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(const FOverriddenPropertyNodeID & ParentNodeID,const FOverriddenPropertyNodeID & NodeID)
```

AST · строки 395–399

```
396 Инициализирует — : Path(ParentNodeID.Path + NodeID.Path) // Combine the 2 node ids , Object(NodeID.Object)
398 Пустое тело функции.
```

<a id="sym-1245017"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 401 · function

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(TNotNull<const UObject * > InObject)
```

AST · строки 401–417

```
402 Инициализирует — : Object(NotNullGet(InObject))
404 Объявляет — const UObject* KeyObject = InObject;
405 Ветка препроцессора — #if WITH_EDITORONLY_DATA
407   Если (const UObject* Instance = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(InObject))
409     Записывает в KeyObject значение Instance
415 Объявляет — const int32 ObjectIndex = GUObjectArray.ObjectToIndex(KeyObject);
416 Записывает в Path значение FName(FString::Printf(TEXT("ID_%d"), ObjectIndex), GUObjectArray.AllocateSerialNumber(ObjectIndex))
```

<a id="sym-1245018"></a>

## FOverriddenPropertyNodeID::RootNodeId

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 419 · function

```
FOverriddenPropertyNodeID FOverriddenPropertyNodeID::RootNodeId()
```

AST · строки 419–424

```
421 Объявляет — FOverriddenPropertyNodeID Result;
422 Записывает в Result.Path значение FName("root")
423 Возвращает Result
```

<a id="sym-1245019"></a>

## FOverriddenPropertyNodeID::FromMapKey

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 426 · function

```
FOverriddenPropertyNodeID FOverriddenPropertyNodeID::FromMapKey(const FProperty * KeyProperty,const void * KeyData)
```

AST с фрагментами · строки 426–446

```
428 Если (const FObjectPropertyBase* KeyObjectProperty = CastField<FObjectPropertyBase>(KeyProperty))
430   Если (const UObject* Object = KeyObjectProperty->GetObjectPropertyValue(KeyData))
432     Возвращает FOverriddenPropertyNodeID(Object)
435 Иначе
437   Объявляет — FString KeyString;
438   Вызывает KeyProperty->ExportTextItem_Direct(KeyString, KeyData, /*DefaultValue*/nullptr, /*Parent*/nullptr, PPF_None)
439   Объявляет — FOverriddenPropertyNodeID Result;
440   Записывает в Result.Path значение FName(KeyString)
441   Возвращает Result
444 Вызывает checkf(false, TEXT("This case is not handled"))
445 Возвращает FOverriddenPropertyNodeID()
```

<a id="sym-1245020"></a>

## FOverriddenPropertyNodeID::ToMapInternalIndex

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 448 · function

```
int32 FOverriddenPropertyNodeID::ToMapInternalIndex(FScriptMapHelper & MapHelper) const
```

AST · строки 448–480

```
451 Если (const FObjectPropertyBase* KeyObjectProperty = CastField<FObjectPropertyBase>(MapHelper.KeyProp))
453   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
455     Если (UObject* CurrentObject = KeyObjectProperty->GetObjectPropertyValue(MapHelper.GetKeyPtr(It)))
457       Если ((*this) == FOverriddenPropertyNodeID(CurrentObject))
459         Возвращает It.GetInternalIndex()
464 Иначе
467   Объявляет — void* TempKeyValueStorage = FMemory_Alloca(MapHelper.MapLayout.SetLayout.Size);
468   Вызывает MapHelper.KeyProp->InitializeValue(TempKeyValueStorage)
470   Объявляет — FString KeyToFind(ToString());
471   Вызывает MapHelper.KeyProp->ImportText_Direct(*KeyToFind, TempKeyValueStorage, nullptr, PPF_None)
473   Объявляет — const int32 InternalIndex = MapHelper.FindMapPairIndexFromHash(TempKeyValueStorage);
475   Вызывает MapHelper.KeyProp->DestroyValue(TempKeyValueStorage)
477   Возвращает InternalIndex
479 Возвращает INDEX_NONE
```

<a id="sym-1245021"></a>

## FOverriddenPropertyNodeID::ToMapKey

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 482 · function

```
FScopedPropertyValue FOverriddenPropertyNodeID::ToMapKey(FScriptMapHelper & MapHelper) const
```

AST · строки 482–510

```
485 Если (const FObjectPropertyBase* KeyObjectProperty = CastField<FObjectPropertyBase>(MapHelper.KeyProp))
487   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
489     Объявляет — void* KeyPtr = MapHelper.GetKeyPtr(It);
490     Если (UObject* CurrentObject = KeyObjectProperty->GetObjectPropertyValue(KeyPtr))
492       Если ((*this) == FOverriddenPropertyNodeID(CurrentObject))
494         Объявляет — FScopedPropertyValue Result(MapHelper.KeyProp);
495         Вызывает MapHelper.KeyProp->CopyCompleteValue(Result.GetData(), KeyPtr)
496         Возвращает MoveTemp(Result)
501 Иначе
504   Объявляет — FString KeyToFind(ToString());
505   Объявляет — FScopedPropertyValue Result(MapHelper.KeyProp);
506   Вызывает MapHelper.KeyProp->ImportText_Direct(*KeyToFind, Result.GetData(), nullptr, PPF_None)
507   Возвращает MoveTemp(Result)
509 Возвращает FScopedPropertyValue()
```

<a id="sym-1245022"></a>

## FOverriddenPropertyNodeID::operator ==

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 512 · function

```
bool FOverriddenPropertyNodeID::operator ==(const FOverriddenPropertyNodeID & Other) const
```

AST · строки 512–531

```
514 Если (Path == Other.Path)
516   Возвращает true
522 Объявляет — constexpr bool bEvenIfPendingKill = true;
523 Если (Object.IsValid(bEvenIfPendingKill) && Other.Object.IsValid(bEvenIfPendingKill) && Object.Get(bEvenIfPendingKill) == Other.Object.Get(bEvenIfPendingKill))
527   Возвращает true
530 Возвращает false
```

<a id="sym-1245023"></a>

## FOverriddenPropertyNodeID::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 533 · function

```
void FOverriddenPropertyNodeID::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

AST · строки 533–542

```
535 Если (const UObject* ObjectPtr = Object.Get(/*bEvenIfGarbage*/true))
537   Если (UObject*const* ReplacedObject = Map.Find(ObjectPtr))
539     Записывает в Object значение *ReplacedObject
```

<a id="sym-1245024"></a>

## FOverriddenPropertyNodeID::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 544 · function

```
void FOverriddenPropertyNodeID::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

AST · строки 544–553

```
546 Если (const UObject* ObjectPtr = Object.Get(/*bEvenIfGarbage*/true))
548   Если (ActiveInstances.Find(ObjectPtr) || TemplateInstances.Find(ObjectPtr) )
550     Вызывает Object.Reset()
```

<a id="sym-1245025"></a>

## FOverriddenPropertyNode::Serialize

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 558 · function

```
bool FOverriddenPropertyNode::Serialize(FArchive & Ar)
```

AST · строки 558–564

```
560 Вызывает FOverriddenPropertyNodeID::StaticStruct()->SerializeItem(Ar, &NodeID, nullptr)
561 Операция — Ar << Operation
562 Операция — Ar << SubPropertyNodes
563 Возвращает true
```

<a id="sym-1245026"></a>

## FOverriddenPropertyNode::SetOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 566 · function

```
void FOverriddenPropertyNode::SetOperation(EOverriddenPropertyOperation InOperation)
```

AST · строки 566–572

```
568 Если (Operation != InOperation)
570   Записывает в Operation значение InOperation
```

<a id="sym-1245027"></a>

## FOverriddenPropertyNode::FindOrAddNode

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 574 · function

```
FOverriddenPropertyNode & FOverriddenPropertyNode::FindOrAddNode(const FOverriddenPropertyNodeID & InNodeID)
```

Границы Ctags · строки 574–589

```
576 Если (FOverriddenPropertyNode* SubNode = SubPropertyNodes.FindByKey(InNodeID))
578   Возвращает *SubNode
582 Если (Operation == EOverriddenPropertyOperation::None)
584   Записывает в Operation значение EOverriddenPropertyOperation::Modified
588 Возвращает SubPropertyNodes.Emplace_GetRef(InNodeID)
```

<a id="sym-1245028"></a>

## FOverriddenPropertyNode::RemoveSubPropertyNode

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 591 · function

```
bool FOverriddenPropertyNode::RemoveSubPropertyNode(const FOverriddenPropertyNodeID & InNodeID)
```

AST · строки 591–598

```
593 Если (SubPropertyNodes.Remove(InNodeID))
595   Возвращает true
597 Возвращает false
```

<a id="sym-1245029"></a>

## FOverriddenPropertyNode::Reset

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 600 · function

```
void FOverriddenPropertyNode::Reset()
```

AST · строки 600–608

```
602 Вызывает SetOperation(EOverriddenPropertyOperation::None)
604 Если (!SubPropertyNodes.IsEmpty())
606   Вызывает SubPropertyNodes.Empty()
```

<a id="sym-1245030"></a>

## FOverriddenPropertyNode::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 610 · function

```
void FOverriddenPropertyNode::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

AST · строки 610–617

```
612 Вызывает NodeID.HandleObjectsReInstantiated(Map)
613 Перебор — for (FOverriddenPropertyNode& SubNode : SubPropertyNodes)
615   Вызывает SubNode.HandleObjectsReInstantiated(Map)
```

<a id="sym-1245031"></a>

## FOverriddenPropertyNode::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 619 · function

```
void FOverriddenPropertyNode::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

AST · строки 619–626

```
621 Вызывает NodeID.HandleDeadObjectReferences(ActiveInstances, TemplateInstances)
622 Перебор — for (FOverriddenPropertyNode& SubNode : SubPropertyNodes)
624   Вызывает SubNode.HandleDeadObjectReferences(ActiveInstances, TemplateInstances)
```

<a id="sym-1245032"></a>

## FOverriddenPropertySet::RestoreOverriddenState

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 632 · function

```
void FOverriddenPropertySet::RestoreOverriddenState(const FOverriddenPropertySet & FromOverriddenProperties)
```

Выполняет присваивание bWasAdded из FromOverriddenProperties.bWasAdded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 632–635

```
634 Записывает в bWasAdded значение FromOverriddenProperties.bWasAdded
```

<a id="sym-1245033"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 637 · function

```
EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FOverriddenPropertyNode * ParentPropertyNode,FPropertyVisitorPath::Iterator PropertyIterator,bool * bOutInheritedOperation,const void * Data) const
```

AST · строки 637–793

```
639 Объявляет — FOverridableManager& OverridableManager = FOverridableManager::Get();
641 Объявляет — const void* SubValuePtr = Data;
642 Объявляет — const FOverriddenPropertyNode* OverriddenPropertyNode = ParentPropertyNode;
643 Объявляет — int32 ArrayIndex = INDEX_NONE;
644 Цикл с условием — while (PropertyIterator && (!OverriddenPropertyNode || OverriddenPropertyNode->GetOperation() != EOverriddenPropertyOperation::Replace))
646   Записывает в ArrayIndex значение INDEX_NONE
648   Объявляет — const FProperty* CurrentProperty = PropertyIterator->Property;
649   Записывает в SubValuePtr значение CurrentProperty->ContainerPtrToValuePtr<void>(SubValuePtr, 0)
651   Объявляет — const FOverriddenPropertyNode* CurrentOverriddenPropertyNode = nullptr;
652   Если (OverriddenPropertyNode)
654     Объявляет — FOverriddenPropertyNodeID NodeID(CurrentProperty);
655     Если (const FOverriddenPropertyNode* FoundNode = OverriddenPropertyNode->GetSubPropertyNodes().FindByKey(NodeID))
657       Записывает в CurrentOverriddenPropertyNode значение FoundNode
661   Объявляет — FPropertyVisitorPath::Iterator NextPropertyIterator = PropertyIterator+1;
663   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(CurrentProperty))
665     Если (NextPropertyIterator)
668       Объявляет — UObject* SubObject = TryGetInstancedSubObjectValue(ObjectProperty, SubValuePtr);
670       Возвращает SubObject ? OverridableManager.GetOverriddenPropertyOperation(SubObject, NextPropertyIterator, bOutInheritedOperation) : EOverriddenPropertyOperation::None
674   Иначе
674     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentProperty))
678       Если (NextPropertyIterator && NextPropertyIterator->Property == ArrayProperty->Inner)
680         Операция — ++PropertyIterator
681         Операция — ++NextPropertyIterator
683       Записывает в ArrayIndex значение PropertyIterator->Index
684       Вызывает checkf(ArrayIndex == INDEX_NONE || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::ContainerIndex, TEXT("Expecting a container index"))
687       Вызывает checkf(ArrayProperty->Inner, TEXT("Expecting an inner type for Arrays"))
688       Если (const FObjectPropertyBase* InnerObjectProperty = CastField<FObjectPropertyBase>(ArrayProperty->Inner))
690         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, SubValuePtr);
691         Если (ArrayHelper.IsValidIndex(ArrayIndex))
693           Объявляет — UObject* SubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, ArrayHelper.GetElementPtr(ArrayIndex));
694           Если (NextPropertyIterator)
697             Возвращает SubObject ? OverridableManager.GetOverriddenPropertyOperation(SubObject, NextPropertyIterator, bOutInheritedOperation) : EOverriddenPropertyOperation::None
700           Если (CurrentOverriddenPropertyNode && SubObject)
703             Объявляет — const FOverriddenPropertyNodeID SubObjectID(SubObject);
704             Если (const FOverriddenPropertyNode* SubObjectOverriddenPropertyNode = CurrentOverriddenPropertyNode->GetSubPropertyNodes().FindByKey(SubObjectID))
706               Если (bOutInheritedOperation)
708                 Записывает в *bOutInheritedOperation значение false
710               Возвращает SubObjectOverriddenPropertyNode->GetOperation()
717     Иначе
717       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(CurrentProperty))
721         Если (NextPropertyIterator && (NextPropertyIterator->Property == MapProperty->KeyProp || NextPropertyIterator->Property == MapProperty->ValueProp) )
725           Операция — ++PropertyIterator
726           Операция — ++NextPropertyIterator
729         Записывает в ArrayIndex значение PropertyIterator->Index
730         Вызывает checkf(ArrayIndex == INDEX_NONE || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::ContainerIndex || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::MapKey || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::MapValue, TEXT("Expecting a container type"))
735         Вызывает checkf(MapProperty->ValueProp, TEXT("Expecting a value type for Maps"))
736         Объявляет — FScriptMapHelper MapHelper(MapProperty, SubValuePtr);
738         Объявляет — const int32 InternalMapIndex = ArrayIndex != INDEX_NONE ? MapHelper.FindInternalIndex(ArrayIndex) : INDEX_NONE;
739         Если (MapHelper.IsValidIndex(InternalMapIndex))
741           Если (NextPropertyIterator)
744             Если (const FObjectPropertyBase* ValueObjectProperty = CastField<FObjectPropertyBase>(MapProperty->ValueProp))
746               Если (UObject* ValueSubObject = TryGetInstancedSubObjectValue(ValueObjectProperty, MapHelper.GetValuePtr(InternalMapIndex)))
748                 Возвращает OverridableManager.GetOverriddenPropertyOperation(ValueSubObject, NextPropertyIterator, bOutInheritedOperation)
752             Возвращает EOverriddenPropertyOperation::None
755           Если (CurrentOverriddenPropertyNode)
758             Вызывает checkf(MapProperty->KeyProp, TEXT("Expecting a key type for Maps"))
759             Объявляет — FOverriddenPropertyNodeID OverriddenKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, MapHelper.GetKeyPtr(InternalMapIndex));
761             Если (const FOverriddenPropertyNode* SubObjectOverriddenPropertyNode = CurrentOverriddenPropertyNode->GetSubPropertyNodes().FindByKey(OverriddenKeyID))
763               Если (bOutInheritedOperation)
765                 Записывает в *bOutInheritedOperation значение false
767               Возвращает SubObjectOverriddenPropertyNode->GetOperation()
773   Записывает в OverriddenPropertyNode значение CurrentOverriddenPropertyNode
776   Если (CurrentProperty->HasAnyPropertyFlags(CPF_ExperimentalAlwaysOverriden))
778     Если (bOutInheritedOperation)
780       Записывает в *bOutInheritedOperation значение NextPropertyIterator ? true : false
782     Возвращает EOverriddenPropertyOperation::Replace
785   Операция — ++PropertyIterator
788 Если (bOutInheritedOperation)
790   Записывает в *bOutInheritedOperation значение PropertyIterator || ArrayIndex != INDEX_NONE
792 Возвращает OverriddenPropertyNode ? OverriddenPropertyNode->GetOperation() : EOverriddenPropertyOperation::None
```

<a id="sym-1245034"></a>

## FOverriddenPropertySet::ClearOverriddenProperty

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 795 · function

```
bool FOverriddenPropertySet::ClearOverriddenProperty(FOverriddenPropertyNode & ParentPropertyNode,FPropertyVisitorPath::Iterator PropertyIterator,const void * Data)
```

AST · строки 795–1013

```
797 Объявляет — FOverridableManager& OverridableManager = FOverridableManager::Get();
798 Если (!PropertyIterator)
801   Вызывает OverridableManager.ClearOverrides(Owner)
802   Возвращает true
805 Объявляет — bool bClearedOverrides = false;
806 Объявляет — const void* SubValuePtr = Data;
807 Объявляет — FOverriddenPropertyNode* OverriddenPropertyNode = &ParentPropertyNode;
808 Объявляет — int32 ArrayIndex = INDEX_NONE;
809 Объявляет — TArray<FOverriddenPropertyNode*> TraversedNodes;
810 Вызывает TraversedNodes.Push(OverriddenPropertyNode)
811 Цикл с условием — while (PropertyIterator && (!OverriddenPropertyNode || OverriddenPropertyNode->GetOperation() != EOverriddenPropertyOperation::Replace))
813   Записывает в ArrayIndex значение INDEX_NONE
815   Объявляет — const FProperty* CurrentProperty = PropertyIterator->Property;
816   Записывает в SubValuePtr значение CurrentProperty->ContainerPtrToValuePtr<void>(SubValuePtr, 0)
818   Объявляет — FOverriddenPropertyNode* CurrentOverriddenPropertyNode = nullptr;
819   Если (OverriddenPropertyNode)
821     Объявляет — FOverriddenPropertyNodeID NodeID(CurrentProperty);
822     Если (FOverriddenPropertyNode* FoundPropertyNode = OverriddenPropertyNode->GetSubPropertyNodes().FindByKey(NodeID))
824       Записывает в CurrentOverriddenPropertyNode значение FoundPropertyNode
825       Вызывает TraversedNodes.Push(CurrentOverriddenPropertyNode)
830   Объявляет — FPropertyVisitorPath::Iterator NextPropertyIterator = PropertyIterator+1;
831   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(CurrentProperty))
833     Объявляет — UObject* SubObject = TryGetInstancedSubObjectValue(ObjectProperty, SubValuePtr);
834     Если (NextPropertyIterator)
836       Возвращает SubObject ? OverridableManager.ClearOverriddenProperty(SubObject, NextPropertyIterator) : false
838     Если (SubObject)
840       Вызывает OverridableManager.ClearOverrides(SubObject)
842     Записывает в bClearedOverrides значение CurrentOverriddenPropertyNode != nullptr
845   Иначе
845     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentProperty))
849       Если (NextPropertyIterator && NextPropertyIterator->Property == ArrayProperty->Inner)
851         Операция — ++PropertyIterator
852         Операция — ++NextPropertyIterator
854       Записывает в ArrayIndex значение PropertyIterator->Index
855       Вызывает checkf(ArrayIndex == INDEX_NONE || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::ContainerIndex, TEXT("Expecting a container index"))
858       Если (FObjectPropertyBase* InnerObjectProperty = CastField<FObjectPropertyBase>(ArrayProperty->Inner))
860         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, SubValuePtr);
862         Если (ArrayIndex == INDEX_NONE)
866           Цикл — for (int i = 0; i < ArrayHelper.Num(); ++i)
868             Если (UObject* SubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, ArrayHelper.GetElementPtr(i)))
870               Вызывает OverridableManager.ClearInstancedSubObjectOverrides(Owner, SubObject)
873           Записывает в bClearedOverrides значение true
875         Иначе
875           Если (ArrayHelper.IsValidIndex(ArrayIndex))
877             Объявляет — UObject* SubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, ArrayHelper.GetElementPtr(ArrayIndex));
878             Если (NextPropertyIterator)
880               Возвращает SubObject ? OverridableManager.ClearOverriddenProperty(SubObject, NextPropertyIterator) : false
882             Если (CurrentOverriddenPropertyNode && SubObject)
884               Объявляет — const FOverriddenPropertyNodeID SubObjectID(SubObject);
885               Если (CurrentOverriddenPropertyNode->RemoveSubPropertyNode(SubObjectID))
887                 Вызывает OverridableManager.ClearInstancedSubObjectOverrides(Owner, SubObject)
888                 Возвращает true
895     Иначе
895       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(CurrentProperty))
899         Если (NextPropertyIterator && (NextPropertyIterator->Property == MapProperty->KeyProp || NextPropertyIterator->Property == MapProperty->ValueProp) )
903           Операция — ++PropertyIterator
904           Операция — ++NextPropertyIterator
907         Записывает в ArrayIndex значение PropertyIterator->Index
908         Вызывает checkf(ArrayIndex == INDEX_NONE || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::ContainerIndex || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::MapKey || PropertyIterator->PropertyInfo == EPropertyVisitorInfoType::MapValue, TEXT("Expecting a container type"))
913         Объявляет — FScriptMapHelper MapHelper(MapProperty, SubValuePtr);
915         Объявляет — const int32 InternalMapIndex = ArrayIndex != INDEX_NONE ? MapHelper.FindInternalIndex(ArrayIndex) : INDEX_NONE;
916         Объявляет — const FObjectPropertyBase* ValueObjectProperty = CastField<FObjectPropertyBase>(MapProperty->ValueProp);
920         Если (NextPropertyIterator)
922           Если (MapHelper.IsValidIndex(InternalMapIndex))
924             Вызывает checkf(MapProperty->ValueProp, TEXT("Expecting a value type for Maps"))
925             Объявляет — UObject* ValueSubObject = TryGetInstancedSubObjectValue(ValueObjectProperty, MapHelper.GetValuePtr(InternalMapIndex));
926             Возвращает ValueSubObject ? OverridableManager.ClearOverriddenProperty(ValueSubObject, NextPropertyIterator) : false
930           Возвращает false
933         Если (InternalMapIndex == INDEX_NONE)
936           Если (ValueObjectProperty)
940             Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
942               Если (UObject* ValueSubObject = TryGetInstancedSubObjectValue(ValueObjectProperty, MapHelper.GetValuePtr(It.GetInternalIndex())))
944                 Вызывает OverridableManager.ClearInstancedSubObjectOverrides(Owner, ValueSubObject)
948           Записывает в bClearedOverrides значение true
950         Иначе
950           Если (MapHelper.IsValidIndex(InternalMapIndex) && CurrentOverriddenPropertyNode)
952             Вызывает checkf(MapProperty->KeyProp, TEXT("Expecting a key type for Maps"))
953             Объявляет — FOverriddenPropertyNodeID OverriddenKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, MapHelper.GetKeyPtr(InternalMapIndex));
955             Объявляет — FOverriddenPropertyNodeID CurrentPropKey;
956             Если (CurrentOverriddenPropertyNode->RemoveSubPropertyNode(OverriddenKeyID))
958               Если (UObject* ValueSubObject = TryGetInstancedSubObjectValue(ValueObjectProperty, MapHelper.GetValuePtr(InternalMapIndex)))
961                 Вызывает OverridableManager.ClearInstancedSubObjectOverrides(Owner, ValueSubObject)
964               Возвращает true
969   Записывает в OverriddenPropertyNode значение CurrentOverriddenPropertyNode
970   Операция — ++PropertyIterator
973 Объявляет — auto CleanupClearedNodes = [this, &TraversedNodes]() { // Go through each traversed property in reversed order to do cleanup // We need to continue the cleanup until there is more overrides than just the one we are removing FOverriddenPropertyNode* LastCleanedNode = nullptr; while (FOverriddenPropertyNode* CurrentNode = !TraversedNodes.IsEmpty() ? TraversedNodes.Pop() : nullptr) { if (LastCleanedNode) { // In the case there are other overrides, just cleanup that node and stop. if (CurrentNode->GetSubPropertyNodes().Num() > 1) { verifyf(CurrentNode->RemoveSubPropertyNode(LastCleanedNode->GetNodeID()), TEXT("Expecting the node to always be removed")); LastCleanedNode = nullptr; break; } } CurrentNode->Reset(); LastCleanedNode = CurrentNode; } };
996 Если (PropertyIterator || OverriddenPropertyNode == nullptr)
998   Если (bClearedOverrides)
1000     Вызывает CleanupClearedNodes()
1003   Возвращает bClearedOverrides
1006 Если (ArrayIndex != INDEX_NONE)
1008   Возвращает false
1011 Вызывает CleanupClearedNodes()
1012 Возвращает true
```

<a id="sym-1245035"></a>

## FOverriddenPropertySet::ClearOverriddenProperty::__anon9a6d80750402

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 974 · function

```
FOverriddenPropertySet::ClearOverriddenProperty::__anon9a6d80750402()
```

Лямбда AST · строки 974–994

```
973 Захват лямбды — [this, &TraversedNodes]
977 Объявляет — FOverriddenPropertyNode* LastCleanedNode = nullptr;
978 Цикл с условием — while (FOverriddenPropertyNode* CurrentNode = !TraversedNodes.IsEmpty() ? TraversedNodes.Pop() : nullptr)
980   Если (LastCleanedNode)
983     Если (CurrentNode->GetSubPropertyNodes().Num() > 1)
985       Вызывает verifyf(CurrentNode->RemoveSubPropertyNode(LastCleanedNode->GetNodeID()), TEXT("Expecting the node to always be removed"))
986       Записывает в LastCleanedNode значение nullptr
987       Выходит из ближайшего цикла или switch — break;
991   Вызывает CurrentNode->Reset()
992   Записывает в LastCleanedNode значение CurrentNode
```

<a id="sym-1245036"></a>

## FOverriddenPropertySet::NotifyPropertyChange

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1015 · function

```
void FOverriddenPropertySet::NotifyPropertyChange(FOverriddenPropertyNode * ParentPropertyNode,const EPropertyNotificationType Notification,FPropertyVisitorPath::Iterator PropertyIterator,const EPropertyChangeType::Type ChangeType,const void * Data,bool & bNeedsCleanup)
```

AST с фрагментами · строки 1015–1777

```
1019 Операция — struct FContainerInfo { const UObject* Owner = nullptr; const FProperty* Property = nullptr; }
1024 Объявляет — static struct { // There's not many elements so we're using an array of TPairs for cache friendliness. A TMap would work fine here as well. uint8* Find(TNotNull<const UObject*> ContainerOwner, TNotNull<const FProperty*> ContainerProperty) const { for (const TPair<FContainerInfo, uint8*>& Element : Data) { if (Element.Key.Owner == ContainerOwner && Element.Key.Property == ContainerProperty) { return Element.Value; } } return nullptr; } void Free(TNotNull<const UObject*> ContainerOwner, TNotNull<const FProperty*> ContainerProperty) { for (int32 I = 0; I < Data.Num(); ++I) { if (Data[I].Key.Owner == ContainerOwner && Data[I].Key.Property == ContainerProperty) { ContainerProperty->DestroyValue(Data[I].Value); FMemory::Free(Data[I].Value); Data.RemoveAtSwap(I); return; } } } uint8* FindOrAdd(TNotNull<const UObject*> ContainerOwner, TNotNull<const FProperty*> ContainerProperty, bool& bAlreadySaved) { if (uint8* Found = Find(ContainerOwner, ContainerProperty)) { bAlreadySaved = true; return Found; } bAlreadySaved = false; FContainerInfo Key = {ContainerOwner, ContainerProperty}; int32 I = Data.Add({ Key, (uint8*)FMemory::Malloc(ContainerProperty->GetSize(), ContainerProperty->GetMinAlignment()) }); ContainerProperty->InitializeValue(Data[I].Value); return Data[I].Value; } TArray<TPair<FContainerInfo, uint8*>> Data; } SavedPreEditContainers;
1072 Вызывает checkf(IsValid(Owner), TEXT("Expecting a valid overridable owner"))
1074 Если (ChangeType & EPropertyChangeType::ResetToDefault)
1076   Если (ParentPropertyNode && Notification == EPropertyNotificationType::PostEdit)
1078     Вызывает ClearOverriddenProperty(*ParentPropertyNode, PropertyIterator, Data)
1079     Объявляет — const FProperty* Property = PropertyIterator ? PropertyIterator->Property : nullptr;
1080     Если (Property)
1083       Вызывает SavedPreEditContainers.Free(Owner, Property)
1086   Завершает вызов без значения
1089 Объявляет — FOverridableManager& OverridableManager = FOverridableManager::Get();
1090 Если (!PropertyIterator)
1092   Вызывает checkf(ParentPropertyNode == &RootNode, TEXT("Only expecting the root node in this code path"))
1094   Вызывает NotifyAllPropertyChange(ParentPropertyNode, Notification, ChangeType, Owner->GetClass(), Owner)
1095   Завершает вызов без значения
1098 Объявляет — const FProperty* Property = PropertyIterator->Property;
1099 Вызывает checkf(Property, TEXT("Expecting a valid property"))
1101 Объявляет — const void* SubValuePtr = Property->ContainerPtrToValuePtr<void>(Data, 0);
1103 Объявляет — FOverriddenPropertyNode* SubPropertyNode = nullptr;
1104 Если (ParentPropertyNode)
1106   Объявляет — FOverriddenPropertyNode& SubPropertyNodeRef = ParentPropertyNode->FindOrAddNode(FOverriddenPropertyNodeID(Property));
1107   Записывает в SubPropertyNode значение SubPropertyNodeRef.GetOperation() != EOverriddenPropertyOperation::Replace ? &SubPropertyNodeRef : nullptr
1110 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { if (!ParentPropertyNode || Notification != EPropertyNotificationType::PostEdit) {
1114 Завершает вызов без значения
```

<a id="sym-1245037"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::Find

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1027 · function

```
uint8 * FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::Find(TNotNull<const UObject * > ContainerOwner,TNotNull<const FProperty * > ContainerProperty) const
```

AST · строки 1027–1038

```
1029 Перебор — for (const TPair<FContainerInfo, uint8*>& Element : Data)
1031   Если (Element.Key.Owner == ContainerOwner && Element.Key.Property == ContainerProperty)
1034     Возвращает Element.Value
1037 Возвращает nullptr
```

<a id="sym-1245038"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::Free

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1040 · function

```
void FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::Free(TNotNull<const UObject * > ContainerOwner,TNotNull<const FProperty * > ContainerProperty)
```

AST · строки 1040–1053

```
1042 Цикл — for (int32 I = 0; I < Data.Num(); ++I)
1044   Если (Data[I].Key.Owner == ContainerOwner && Data[I].Key.Property == ContainerProperty)
1047     Вызывает ContainerProperty->DestroyValue(Data[I].Value)
1048     Вызывает FMemory::Free(Data[I].Value)
1049     Вызывает Data.RemoveAtSwap(I)
1050     Завершает вызов без значения
```

<a id="sym-1245039"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::FindOrAdd

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1055 · function

```
uint8 * FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750508::FindOrAdd(TNotNull<const UObject * > ContainerOwner,TNotNull<const FProperty * > ContainerProperty,bool & bAlreadySaved)
```

AST · строки 1055–1067

```
1057 Если (uint8* Found = Find(ContainerOwner, ContainerProperty))
1059   Записывает в bAlreadySaved значение true
1060   Возвращает Found
1062 Записывает в bAlreadySaved значение false
1063 Объявляет — FContainerInfo Key = {ContainerOwner, ContainerProperty};
1064 Объявляет — int32 I = Data.Add({ Key, (uint8*)FMemory::Malloc(ContainerProperty->GetSize(), ContainerProperty->GetMinAlignment()) });
1065 Вызывает ContainerProperty->InitializeValue(Data[I].Value)
1066 Возвращает Data[I].Value
```

<a id="sym-1245040"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750602

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1154 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750602
```

Лямбда AST · строки 1154–1170

```
1153 Захват лямбды — [&]
1155 Если (SubPropertyNode)
1158   Вызывает SubPropertyNode->SetOperation(EOverriddenPropertyOperation::Replace)
1163 Цикл — for (int i = 0; i < ArrayHelper.Num(); ++i)
1165   Если (UObject* SubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, ArrayHelper.GetElementPtr(i)))
1167     Вызывает OverridableManager.OverrideAllObjectProperties(SubObject)
```

<a id="sym-1245041"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750702

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1236 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750702()
```

Лямбда AST · строки 1236–1261

```
1235 Захват лямбды — [&]
1237 Если (!ensureMsgf(ArrayHelper.IsValidIndex(ArrayIndex), TEXT("ArrayAdd(%s) operation is expecting a valid index(%i), data might be lost"), *ArrayProperty->GetName(), ArrayIndex))
1239   Вызывает UE_LOGF(LogOverridableObject, Error, "ArrayAdd(%ls) operation is expecting a valid index(%i), data might be lost", *ArrayProperty->GetName(), ArrayIndex)
1240   Завершает вызов без значения
1243 Если (UObject* AddedSubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, ArrayHelper.GetElementPtr(ArrayIndex)))
1245   Если (SubPropertyNode)
1247     Объявляет — const FOverriddenPropertyNodeID AddedSubObjectID(AddedSubObject);
1248     Объявляет — FOverriddenPropertyNode& AddedSubObjectNode = SubPropertyNode->FindOrAddNode(AddedSubObjectID);
1249     Вызывает AddedSubObjectNode.SetOperation(EOverriddenPropertyOperation::Add)
1252     Если (FOverriddenPropertySet* AddedSubObjectOverriddenProperties = OverridableManager.GetOverriddenProperties(AddedSubObject))
1254       Записывает в AddedSubObjectOverriddenProperties->bWasAdded значение true
1256     Ветка препроцессора — #if WITH_EDITOR
1257       Вызывает FPropertyArrayExternalObjectHandler::Get().NotifyAdd(Owner, Property, AddedSubObject)
```

<a id="sym-1245042"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750802

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1264 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750802()
```

Лямбда AST · строки 1264–1326

```
1263 Захват лямбды — [&]
1265 Если (!ensureMsgf(PreEditArrayHelper.IsValidIndex(ArrayIndex), TEXT("ArrayRemove(%s) operation is expecting a valid index(%i), data might be lost"), *ArrayProperty->GetName(), ArrayIndex))
1267   Вызывает UE_LOGF(LogOverridableObject, Error, "ArrayRemove(%ls) operation is expecting a valid index(%i), data might be lost", *ArrayProperty->GetName(), ArrayIndex)
1268   Завершает вызов без значения
1271 Если (UObject* RemovedSubObject = TryGetInstancedSubObjectValue(InnerObjectProperty, PreEditArrayHelper.GetElementPtr(ArrayIndex)))
1273   Если (SubPropertyNode)
1276     Объявляет — UObject* RemovedSubObjectArchetype = RemovedSubObject->GetArchetype();
1277     Если (RemovedSubObjectArchetype && !RemovedSubObjectArchetype->HasAnyFlags(RF_ClassDefaultObject))
1279       Объявляет — const FOverriddenPropertyNodeID RemovedSubObjectID (RemovedSubObjectArchetype);
1280       Объявляет — FOverriddenPropertyNode& RemovedSubObjectNode = SubPropertyNode->FindOrAddNode(RemovedSubObjectID);
1281       Если (RemovedSubObjectNode.GetOperation() == EOverriddenPropertyOperation::Add)
1284         Если (SubPropertyNode->RemoveSubPropertyNode(RemovedSubObjectID))
1286           Записывает в bNeedsCleanup значение true
1289       Иначе
1291         Вызывает RemovedSubObjectNode.SetOperation(EOverriddenPropertyOperation::Remove)
1294       Ветка препроцессора — #if WITH_EDITOR
1295         Вызывает FPropertyArrayExternalObjectHandler::Get().NotifyRemove(Owner, Property, RemovedSubObject, RemovedSubObjectArchetype)
1298     Иначе
1301       Объявляет — const FOverriddenPropertyNodeID RemovedSubObjectID (RemovedSubObject);
1302       Если (const FOverriddenPropertyNode* AddedSubObjectNode = SubPropertyNode->GetSubPropertyNodes().FindByKey(RemovedSubObjectID))
1304         Если (AddedSubObjectNode->GetOperation() != EOverriddenPropertyOperation::Add)
1306           Вызывает UE_LOGF(LogOverridableObject, Warning, "This removed object:%ls(0x%p) was not tracked as an add in the overridden properties", *GetNameSafe(RemovedSubObject), RemovedSubObject)
1310         Если (SubPropertyNode->RemoveSubPropertyNode(RemovedSubObjectID))
1312           Записывает в bNeedsCleanup значение true
1315         Ветка препроцессора — #if WITH_EDITOR
1316           Вызывает FPropertyArrayExternalObjectHandler::Get().NotifyRemove(Owner, Property, RemovedSubObject, nullptr)
1319       Иначе
1321         Вызывает UE_LOGF(LogOverridableObject, Log, "This removed object:%ls(0x%p) was not tracked in the overridden properties", *GetNameSafe(RemovedSubObject), RemovedSubObject)
```

<a id="sym-1245043"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750902

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1484 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750902()
```

Лямбда AST · строки 1484–1513

```
1483 Захват лямбды — [&]
1486 Если (SubPropertyNode)
1488   Вызывает SubPropertyNode->SetOperation(EOverriddenPropertyOperation::Replace)
1493 Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
1495   Если (SubPropertyNode)
1497     Объявляет — FOverriddenPropertyNodeID OverriddenKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, MapHelper.GetKeyPtr(It.GetInternalIndex()));
1498     Объявляет — FOverriddenPropertyNode& OverriddenKeyNode = SubPropertyNode->FindOrAddNode(OverriddenKeyID);
1499     Вызывает OverriddenKeyNode.SetOperation(EOverriddenPropertyOperation::Replace)
1508   Если (UObject* ValueSubObject = TryGetInstancedSubObjectValue(ValueObjectProperty, MapHelper.GetValuePtr(It.GetInternalIndex())))
1510     Вызывает OverridableManager.OverrideAllObjectProperties(ValueSubObject)
```

<a id="sym-1245044"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750a02

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1516 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750a02()
```

Лямбда AST · строки 1516–1529

```
1515 Захват лямбды — [&]
1517 Если (!ensureMsgf(MapHelper.IsValidIndex(InternalMapIndex), TEXT("MapAdd(%s) operation is expecting a valid index(%i), data might be lost"), *MapProperty->GetName(), InternalMapIndex))
1519   Вызывает UE_LOGF(LogOverridableObject, Error, "MapAdd(%ls) operation is expecting a valid index(%i), data might be lost", *MapProperty->GetName(), InternalMapIndex)
1520   Завершает вызов без значения
1523 Если (SubPropertyNode)
1525   Объявляет — FOverriddenPropertyNodeID AddedKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, MapHelper.GetKeyPtr(InternalMapIndex));
1526   Объявляет — FOverriddenPropertyNode& AddedKeyNode = SubPropertyNode->FindOrAddNode(AddedKeyID);
1527   Вызывает AddedKeyNode.SetOperation(EOverriddenPropertyOperation::Add)
```

<a id="sym-1245045"></a>

## FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750b02

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1532 · function

```
FOverriddenPropertySet::NotifyPropertyChange::__anon9a6d80750b02()
```

Лямбда AST · строки 1532–1556

```
1531 Захват лямбды — [&]
1533 Если (!ensureMsgf(PreEditMapHelper.IsValidIndex(InternalPreEditMapIndex), TEXT("MapRemove(%s) operation is expecting a valid index(%i), data might be lost"), *MapProperty->GetName(), InternalPreEditMapIndex))
1535   Вызывает UE_LOGF(LogOverridableObject, Error, "MapRemove(%ls) operation is expecting a valid index(%i), data might be lost", *MapProperty->GetName(), InternalPreEditMapIndex)
1536   Завершает вызов без значения
1539 Если (SubPropertyNode)
1541   Объявляет — FOverriddenPropertyNodeID RemovedKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, PreEditMapHelper.GetKeyPtr(InternalPreEditMapIndex));
1542   Объявляет — FOverriddenPropertyNode& RemovedKeyNode = SubPropertyNode->FindOrAddNode(RemovedKeyID);
1543   Если (RemovedKeyNode.GetOperation() == EOverriddenPropertyOperation::Add)
1546     Если (SubPropertyNode->RemoveSubPropertyNode(RemovedKeyID))
1548       Записывает в bNeedsCleanup значение true
1551   Иначе
1553     Вызывает RemovedKeyNode.SetOperation(EOverriddenPropertyOperation::Remove)
```

<a id="sym-1245046"></a>

## FOverriddenPropertySet::NotifyAllPropertyChange

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1779 · function

```
void FOverriddenPropertySet::NotifyAllPropertyChange(FOverriddenPropertyNode * ParentPropertyNode,const EPropertyNotificationType Notification,const EPropertyChangeType::Type ChangeType,TNotNull<const UStruct * > Struct,const void * Data)
```

AST с фрагментами · строки 1779–1793

```
1781 Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIteratorFlags::IncludeSuper); It; ++It)
1784   Если (It->HasAnyPropertyFlags(CPF_ExperimentalAlwaysOverriden))
1786     Переходит к следующей итерации — continue;
1789   Объявляет — bool bNeedsCleanup = false;
1790   Объявляет — FPropertyVisitorPath Path(FPropertyVisitorInfo(It.operator*()));
1791   Вызывает NotifyPropertyChange(ParentPropertyNode, Notification, Path.GetRootIterator(), ChangeType, Data, bNeedsCleanup)
```

<a id="sym-1245047"></a>

## FOverriddenPropertySet::TryGetInstancedSubObjectValue

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1795 · function

```
UObject * FOverriddenPropertySet::TryGetInstancedSubObjectValue(const FObjectPropertyBase * FromProperty,const void * ValuePtr) const
```

AST · строки 1795–1822

```
1798 Если (!FromProperty)
1800   Возвращает nullptr
1804 Объявляет — UObject* SubObject = FromProperty->GetObjectPropertyValue(ValuePtr);
1805 Объявляет — const UObject* ExpectedOuter = Owner;
1806 Объявляет — TFunction<UObject* (UObject*)> RedirectMethod = [](UObject* Obj) {return Obj; };
1807 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1808   Если (const UObject* Instance = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(Owner))
1810     Записывает в RedirectMethod значение UE::ResolveInstanceDataObject
1811     Записывает в ExpectedOuter значение Instance
1815 Если (FromProperty->HasAnyPropertyFlags(CPF_PersistentInstance) || (FromProperty->IsA<FObjectProperty>() && SubObject && SubObject->IsIn(ExpectedOuter)))
1818   Возвращает RedirectMethod(SubObject)
1821 Возвращает nullptr
```

<a id="sym-1245048"></a>

## FOverriddenPropertySet::TryGetInstancedSubObjectValue::__anon9a6d80750c02

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1806 · function

```
FOverriddenPropertySet::TryGetInstancedSubObjectValue::__anon9a6d80750c02(UObject* Obj)
```

Лямбда AST · строки 1806–1806

```
1806 Захват лямбды — []
1806 Возвращает Obj
```

<a id="sym-1245049"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1824 · function

```
EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(FPropertyVisitorPath::Iterator PropertyIterator,bool * bOutInheritedOperation) const
```

Возвращает результат GetOverriddenPropertyOperation с аргументами &RootNode, PropertyIterator, bOutInheritedOperation, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1827

```
1826 Возвращает GetOverriddenPropertyOperation(&RootNode, PropertyIterator, bOutInheritedOperation, Owner)
```

<a id="sym-1245050"></a>

## FOverriddenPropertySet::ClearOverriddenProperty

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1829 · function

```
bool FOverriddenPropertySet::ClearOverriddenProperty(FPropertyVisitorPath::Iterator PropertyIterator)
```

Возвращает результат ClearOverriddenProperty с аргументами RootNode, PropertyIterator, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1829–1832

```
1831 Возвращает ClearOverriddenProperty(RootNode, PropertyIterator, Owner)
```

<a id="sym-1245051"></a>

## FOverriddenPropertySet::OverrideProperty

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1834 · function

```
void FOverriddenPropertySet::OverrideProperty(FPropertyVisitorPath::Iterator PropertyIterator,const void * Data)
```

AST · строки 1834–1839

```
1836 Объявляет — bool bNeedsCleanup = false;
1837 Вызывает NotifyPropertyChange(&RootNode, EPropertyNotificationType::PreEdit, PropertyIterator, EPropertyChangeType::Unspecified, Data, bNeedsCleanup)
1838 Вызывает NotifyPropertyChange(&RootNode, EPropertyNotificationType::PostEdit, PropertyIterator, EPropertyChangeType::Unspecified, Data, bNeedsCleanup)
```

<a id="sym-1245052"></a>

## FOverriddenPropertySet::SetExternalizedOverriddenProperty

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1841 · function

```
void FOverriddenPropertySet::SetExternalizedOverriddenProperty(const FOverriddenPropertyNodeID & NodeID,bool bExternal)
```

AST · строки 1841–1859

```
1843 Объявляет — FOverriddenPropertyNode& Node = RootNode.FindOrAddNode(NodeID);
1844 Объявляет — FOverriddenPropertyNodeID ExternalizedID;
1846 Если (bExternal)
1848   Объявляет — FOverriddenPropertyNode& ExternalizeNode = Node.FindOrAddNode(ExternalizedID);
1849   Вызывает ExternalizeNode.SetOperation(EOverriddenPropertyOperation::Externalized)
1851 Иначе
1853   Вызывает Node.RemoveSubPropertyNode(ExternalizedID)
1854   Если (Node.GetSubPropertyNodes().Num() == 0)
1856     Вызывает Node.SetOperation(EOverriddenPropertyOperation::None)
```

<a id="sym-1245053"></a>

## FOverriddenPropertySet::NotifyPropertyChange

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1861 · function

```
void FOverriddenPropertySet::NotifyPropertyChange(const EPropertyNotificationType Notification,FPropertyVisitorPath::Iterator PropertyIterator,const EPropertyChangeType::Type ChangeType,const void * Data)
```

AST · строки 1861–1865

```
1863 Объявляет — bool bNeedsCleanup = false;
1864 Вызывает NotifyPropertyChange(&RootNode, Notification, PropertyIterator, ChangeType, Data, bNeedsCleanup)
```

<a id="sym-1245054"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1867 · function

```
EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property) const
```

Возвращает результат GetOverriddenPropertyOperation с аргументами &RootNode, CurrentPropertyChain, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1867–1870

```
1869 Возвращает GetOverriddenPropertyOperation(&RootNode, CurrentPropertyChain, Property)
```

<a id="sym-1245055"></a>

## FOverriddenPropertySet::RestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1872 · function

```
FOverriddenPropertyNode * FOverriddenPropertySet::RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

Возвращает результат RestoreOverriddenPropertyOperation с аргументами Operation, RootNode, CurrentPropertyChain, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1872–1875

```
1874 Возвращает RestoreOverriddenPropertyOperation(Operation, RootNode, CurrentPropertyChain, Property)
```

<a id="sym-1245056"></a>

## FOverriddenPropertySet::ConditionallyRestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1877 · function

```
FOverriddenPropertyNode * FOverriddenPropertySet::ConditionallyRestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

AST · строки 1877–1894

```
1882 Если (Operation != EOverriddenPropertyOperation::None && Operation != EOverriddenPropertyOperation::Modified && Operation != EOverriddenPropertyOperation::SubObjectsShadowing)
1887   Если (!Property || Operation != EOverriddenPropertyOperation::Replace || !Property->HasAnyPropertyFlags(CPF_ExperimentalAlwaysOverriden))
1889     Возвращает RestoreOverriddenPropertyOperation(Operation, CurrentPropertyChain, Property)
1893 Возвращает nullptr
```

<a id="sym-1245057"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1896 · function

```
const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FArchiveSerializedPropertyChain * CurrentPropertyChain) const
```

Возвращает результат GetOverriddenPropertyNode с аргументами RootNode, CurrentPropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1896–1899

```
1898 Возвращает GetOverriddenPropertyNode(RootNode, CurrentPropertyChain)
```

<a id="sym-1245058"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1901 · function

```
const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FOverriddenPropertyNodeID & NodeID) const
```

AST · строки 1901–1908

```
1903 Если (const FOverriddenPropertyNode* FoundNode = RootNode.GetSubPropertyNodes().FindByKey(NodeID))
1905   Возвращает FoundNode
1907 Возвращает nullptr
```

<a id="sym-1245059"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1910 · function

```
EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FOverriddenPropertyNode * ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property) const
```

AST · строки 1910–1955

```
1915 Если (ParentPropertyNode && ParentPropertyNode->GetOperation() == EOverriddenPropertyOperation::Replace)
1917   Возвращает EOverriddenPropertyOperation::Replace
1921 Объявляет — FArchiveSerializedPropertyChain PropertyChain(CurrentPropertyChain ? *CurrentPropertyChain : FArchiveSerializedPropertyChain());
1922 Если (Property)
1924   Вызывает PropertyChain.PushProperty(Property, Property->IsEditorOnlyProperty())
1927 Объявляет — TArray<class FProperty*, TInlineAllocator<8>>::TConstIterator PropertyIterator = PropertyChain.GetRootIterator();
1928 Объявляет — const FOverriddenPropertyNode* OverriddenPropertyNode = ParentPropertyNode;
1929 Цикл с условием — while (PropertyIterator && (!OverriddenPropertyNode || (OverriddenPropertyNode->GetOperation() != EOverriddenPropertyOperation::Replace)))
1931   Объявляет — const FProperty* CurrentProperty = (*PropertyIterator);
1932   Если (OverriddenPropertyNode)
1934     Объявляет — FOverriddenPropertyNodeID NodeID(CurrentProperty);
1935     Если (const FOverriddenPropertyNode* FoundNode = OverriddenPropertyNode->GetSubPropertyNodes().FindByKey(NodeID))
1937       Записывает в OverriddenPropertyNode значение FoundNode
1938       Вызывает checkf(OverriddenPropertyNode, TEXT("Expecting a node"))
1940     Иначе
1942       Записывает в OverriddenPropertyNode значение nullptr
1947   Если (CurrentProperty->HasAnyPropertyFlags(CPF_ExperimentalAlwaysOverriden))
1949     Возвращает EOverriddenPropertyOperation::Replace
1951   Операция — ++PropertyIterator
1954 Возвращает OverriddenPropertyNode ? OverriddenPropertyNode->GetOperation() : EOverriddenPropertyOperation::None
```

<a id="sym-1245060"></a>

## FOverriddenPropertySet::RestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 1957 · function

```
FOverriddenPropertyNode * FOverriddenPropertySet::RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

AST · строки 1957–2001

```
1962 Если (ParentPropertyNode.GetOperation() == EOverriddenPropertyOperation::Replace && Property)
1964   Возвращает nullptr
1968 Объявляет — FArchiveSerializedPropertyChain PropertyChain(CurrentPropertyChain ? *CurrentPropertyChain : FArchiveSerializedPropertyChain());
1969 Если (Property)
1971   Вызывает PropertyChain.PushProperty(Property, Property->IsEditorOnlyProperty())
1974 Объявляет — TArray<class FProperty*, TInlineAllocator<8>>::TConstIterator PropertyIterator = PropertyChain.GetRootIterator();
1975 Объявляет — FOverriddenPropertyNode* OverriddenPropertyNode = &ParentPropertyNode;
1976 Цикл с условием — while (PropertyIterator && OverriddenPropertyNode->GetOperation() != EOverriddenPropertyOperation::Replace)
1978   Объявляет — const FProperty* CurrentProperty = (*PropertyIterator);
1980   Если (CurrentProperty->HasAnyPropertyFlags(CPF_ExperimentalAlwaysOverriden))
1982     Возвращает nullptr
1984   Записывает в OverriddenPropertyNode значение &OverriddenPropertyNode->FindOrAddNode(FOverriddenPropertyNodeID(CurrentProperty))
1985   Операция — ++PropertyIterator
1989 Если (!PropertyIterator)
1992   Если (Operation == EOverriddenPropertyOperation::Replace)
1994     Вызывает OverriddenPropertyNode->Reset()
1996   Вызывает OverriddenPropertyNode->SetOperation(Operation)
1997   Возвращает OverriddenPropertyNode
2000 Возвращает nullptr
```

<a id="sym-1245061"></a>

## FOverriddenPropertySet::GetSubPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2003 · function

```
EOverriddenPropertyOperation FOverriddenPropertySet::GetSubPropertyOperation(const FOverriddenPropertyNodeID & NodeID) const
```

AST · строки 2003–2010

```
2005 Если (const FOverriddenPropertyNode* SubPropertyNode = GetOverriddenPropertyNode(NodeID))
2007   Возвращает SubPropertyNode->GetOperation()
2009 Возвращает EOverriddenPropertyOperation::None
```

<a id="sym-1245062"></a>

## FOverriddenPropertySet::RestoreSubPropertyOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2012 · function

```
FOverriddenPropertyNode * FOverriddenPropertySet::RestoreSubPropertyOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & Node,const FOverriddenPropertyNodeID & NodeID)
```

AST · строки 2012–2017

```
2014 Объявляет — FOverriddenPropertyNode& OverriddenPropertyNode = Node.FindOrAddNode(NodeID);
2015 Вызывает OverriddenPropertyNode.SetOperation(Operation)
2016 Возвращает &OverriddenPropertyNode
```

<a id="sym-1245063"></a>

## FOverriddenPropertySet::RestoreSubObjectOperation

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2019 · function

```
FOverriddenPropertyNode * FOverriddenPropertySet::RestoreSubObjectOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & Node,TNotNull<UObject * > SubObject)
```

AST · строки 2019–2034

```
2021 Объявляет — const FOverriddenPropertyNodeID SubObjectID(SubObject);
2022 Объявляет — FOverriddenPropertyNode* SubObjectNode = RestoreSubPropertyOperation(Operation, Node, SubObjectID);
2024 Если (Operation == EOverriddenPropertyOperation::Add)
2027   Если (FOverriddenPropertySet* AddedSubObjectOverriddenProperties = FOverridableManager::Get().GetOverriddenProperties(SubObject))
2029     Записывает в AddedSubObjectOverriddenProperties->bWasAdded значение true
2033 Возвращает SubObjectNode
```

<a id="sym-1245064"></a>

## FOverriddenPropertySet::IsCDOOwningProperty

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2036 · function

```
bool FOverriddenPropertySet::IsCDOOwningProperty(const FProperty & Property) const
```

AST · строки 2036–2048

```
2038 Вызывает checkf(Owner, TEXT("Expecting a valid overridable owner"))
2039 Если (!Owner->HasAnyFlags(RF_ClassDefaultObject))
2041   Возвращает false
2047 Возвращает Property.GetOwnerClass() == Owner->GetClass()
```

<a id="sym-1245065"></a>

## FOverriddenPropertySet::Reset

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2050 · function

```
void FOverriddenPropertySet::Reset(bool bShouldDirtyObject)
```

Передаёт управление RootNode.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2050–2053

```
2052 Вызывает RootNode.Reset()
```

<a id="sym-1245066"></a>

## FOverriddenPropertySet::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2055 · function

```
void FOverriddenPropertySet::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

AST · строки 2055–2067

```
2057 Ветка препроцессора — #if WITH_EDITOR
2060   Если (FEditorCacheArchetypeManager::Get().GetCachedArchetype(Owner))
2062     Завершает вызов без значения
2066 Вызывает RootNode.HandleObjectsReInstantiated(Map)
```

<a id="sym-1245067"></a>

## FOverriddenPropertySet::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2069 · function

```
void FOverriddenPropertySet::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

Передаёт управление RootNode.HandleDeadObjectReferences с аргументами ActiveInstances, TemplateInstances. Сам вызов записан как отдельная инструкция.

AST · строки 2069–2072

```
2071 Вызывает RootNode.HandleDeadObjectReferences(ActiveInstances, TemplateInstances)
```

<a id="sym-1245068"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2074 · function

```
const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FOverriddenPropertyNode & ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain) const
```

AST · строки 2074–2100

```
2076 Если (!CurrentPropertyChain)
2078   Возвращает &ParentPropertyNode
2081 Объявляет — TArray<class FProperty*, TInlineAllocator<8>>::TConstIterator PropertyIterator = CurrentPropertyChain->GetRootIterator();
2082 Объявляет — const FOverriddenPropertyNode* OverriddenPropertyNode = &ParentPropertyNode;
2083 Цикл с условием — while (PropertyIterator && OverriddenPropertyNode)
2085   Объявляет — const FProperty* CurrentProperty = (*PropertyIterator);
2086   Объявляет — FOverriddenPropertyNodeID NodeID(CurrentProperty);
2087   Если (const FOverriddenPropertyNode* FoundNode = OverriddenPropertyNode->GetSubPropertyNodes().FindByKey(NodeID))
2089     Записывает в OverriddenPropertyNode значение FoundNode
2091   Иначе
2093     Записывает в OverriddenPropertyNode значение nullptr
2094     Выходит из ближайшего цикла или switch — break;
2096   Операция — ++PropertyIterator
2099 Возвращает OverriddenPropertyNode
```

<a id="sym-1245069"></a>

## FOverridableObjectArrayOverrides::FOverridableObjectArrayOverrides

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2102 · function

```
FOverridableObjectArrayOverrides::FOverridableObjectArrayOverrides()
```

AST · строки 2102–2105

```
2102 Инициализирует — : ObjectsOperation(EOverriddenPropertyOperation::None)
2104 Пустое тело функции.
```

<a id="sym-1245070"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2107 · function

```
FScopedPropertyValue::FScopedPropertyValue(FProperty * InProperty)
```

AST · строки 2107–2112

```
2108 Инициализирует — : Property(InProperty) , Data(FMemory::Malloc(InProperty->GetSize(), InProperty->GetMinAlignment()))
2111 Вызывает Property->InitializeValue(Data)
```

<a id="sym-1245071"></a>

## FScopedPropertyValue::~FScopedPropertyValue

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2114 · function

```
FScopedPropertyValue::~FScopedPropertyValue()
```

AST · строки 2114–2120

```
2116 Если (Data)
2118   Вызывает Property->DestroyAndFreeValue(Data)
```

<a id="sym-1245072"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2122 · function

```
FScopedPropertyValue::FScopedPropertyValue(FScopedPropertyValue && Other)
```

AST · строки 2122–2131

```
2123 Инициализирует — : Property(Other.Property) , Data(Other.Data)
2126 Если (this != &Other)
2128   Записывает в Other.Data значение nullptr
2129   Записывает в Other.Property значение nullptr
```

<a id="sym-1245073"></a>

## FScopedPropertyValue::operator =

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2133 · function

```
FScopedPropertyValue & FScopedPropertyValue::operator =(FScopedPropertyValue && Other)
```

Границы Ctags · строки 2133–2149

```
2135 Если (this != &Other)
2137   Если (Data)
2139     Вызывает Property->DestroyAndFreeValue(Data)
2142   Записывает в Data значение Other.Data
2143   Записывает в Property значение Other.Property
2145   Записывает в Other.Data значение nullptr
2146   Записывает в Other.Property значение nullptr
2148 Возвращает *this
```

<a id="sym-1245074"></a>

## FScopedPropertyValue::operator bool

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2151 · function

```
FScopedPropertyValue::operator bool() const
```

Границы Ctags · строки 2151–2154

```
2153 Возвращает !!Data
```

<a id="sym-1245075"></a>

## FScopedPropertyValue::GetData

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2156 · function

```
void * FScopedPropertyValue::GetData() const
```

AST · строки 2156–2159

```
2158 Возвращает Data
```

<a id="sym-1245076"></a>

## ToDebugString_Internal

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2161 · function

```
void ToDebugString_Internal(const FOverriddenPropertyNode & Node,FStringBuilderBase & StrBuilder,int StackDepth=0)
```

AST · строки 2161–2177

```
2163 Цикл — for (int D = 0; D < StackDepth; ++D)
2165   Вызывает StrBuilder.Append(TEXT("  "))
2168 Вызывает StrBuilder.Append(GetOverriddenOperationString(Node.GetOperation()))
2169 Вызывает StrBuilder.Append(TEXT(" "))
2170 Вызывает StrBuilder.Append(Node.GetNodeID().ToDebugString())
2171 Вызывает StrBuilder.Append(TEXT("\n"))
2173 Перебор — for (const FOverriddenPropertyNode& SubNode : Node.GetSubPropertyNodes())
2175   Вызывает ToDebugString_Internal(SubNode, StrBuilder, StackDepth + 1)
```

<a id="sym-1245077"></a>

## FOverriddenPropertySet::ToDebugString

Source/Runtime/CoreUObject/Private/UObject/OverriddenPropertySet.cpp, строка 2179 · function

```
FString FOverriddenPropertySet::ToDebugString() const
```

AST · строки 2179–2184

```
2181 Объявляет — TStringBuilder<32> Builder;
2182 Вызывает ToDebugString_Internal(RootNode, Builder)
2183 Возвращает Builder.ToString()
```

<a id="sym-1245078"></a>

## UE::ProxyChangeEvent::ProxyChangeEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 13 · function

```
UE::ProxyChangeEvent::ProxyChangeEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,EPropertyChangeType::Type ChangeType)
```

AST · строки 13–23

```
14 Инициализирует — : FPropertyChangedChainEvent(*this, CreateChangeEvent(Object, PropertyPath, ChangeType))
16 Вызывает ArrayIndicesPerObject.AddDefaulted(ObjectIteratorIndex + 1)
17 Перебор — for (const FPropertyVisitorInfo& Info : PropertyPath.GetPath())
19   Вызывает FEditPropertyChain::AddTail(const_cast<FProperty*>(Info.Property))
20   Вызывает ArrayIndicesPerObject[ObjectIteratorIndex].Add(Info.Property->GetName(), Info.Index)
22 Вызывает FPropertyChangedChainEvent::SetArrayIndexPerObject(ProxyChangeEvent::ArrayIndicesPerObject)
```

<a id="sym-1245079"></a>

## UE::ProxyChangeEvent::ProxyChangeEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 25 · function

```
UE::ProxyChangeEvent::ProxyChangeEvent(TNotNull<UObject * > Object,EPropertyChangeType::Type ChangeType)
```

AST · строки 25–27

```
26 Инициализирует — : FPropertyChangedChainEvent(*this, CreateChangeEvent(Object, {}, ChangeType))
27 Пустое тело функции.
```

<a id="sym-1245080"></a>

## UE::ProxyChangeEvent::ProxyChangeEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 29 · function

```
UE::ProxyChangeEvent::ProxyChangeEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain,EPropertyChangeType::Type ChangeType)
```

AST · строки 29–46

```
30 Инициализирует — : FPropertyChangedChainEvent(*this, const_cast<FPropertyChangedEvent&>(PropertyEvent))
32 Записывает в FPropertyChangedChainEvent::ChangeType значение ChangeType
34 Цикл — for (FEditPropertyChain::TDoubleLinkedListNode* Itr = PropertyChain.GetHead(); Itr && Itr->GetValue(); Itr = Itr->GetNextNode())
36   Вызывает FEditPropertyChain::AddTail(Itr->GetValue())
37   Если (PropertyChain.GetActiveMemberNode() == Itr)
39     Записывает в FEditPropertyChain::ActiveMemberPropertyNode значение FEditPropertyChain::GetTail()
41   Если (PropertyChain.GetActiveNode() == Itr)
43     Записывает в FEditPropertyChain::ActivePropertyNode значение FEditPropertyChain::GetTail()
```

<a id="sym-1245081"></a>

## UE::ProxyChangeEvent::CreateChangeEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 49 · function

```
FPropertyChangedEvent UE::ProxyChangeEvent::CreateChangeEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,EPropertyChangeType::Type ChangeType)
```

AST · строки 49–55

```
51 Объявляет — FProperty* ChangedProperty = PropertyPath.Num() > 0 ? const_cast<FProperty*>(PropertyPath.Top().Property) : nullptr;
52 Объявляет — FPropertyChangedEvent Result(ChangedProperty, ChangeType, { Object });
53 Записывает в Result.ObjectIteratorIndex значение 0
54 Возвращает Result
```

<a id="sym-1245082"></a>

## UE::SendOverrideAllObjectPropertiesEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 60 · function

```
void UE::SendOverrideAllObjectPropertiesEvent(TNotNull<UObject * > Object)
```

AST · строки 60–69

```
62 Ветка препроцессора — #if UE_EDITOR
64   Объявляет — ProxyChangeEvent ChangeEvent(Object, EPropertyChangeType::Unspecified);
65   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
66   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
67   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245083"></a>

## UE::SendClearOverridesEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 71 · function

```
void UE::SendClearOverridesEvent(TNotNull<UObject * > Object)
```

AST · строки 71–80

```
73 Ветка препроцессора — #if UE_EDITOR
75   Объявляет — ProxyChangeEvent ChangeEvent(Object, EPropertyChangeType::ResetToDefault);
76   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
77   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
78   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245084"></a>

## UE::SendOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 82 · function

```
void UE::SendOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,EPropertyChangeType::Type ChangeType)
```

AST · строки 82–90

```
84 Ветка препроцессора — #if UE_EDITOR
85   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyPath, ChangeType);
86   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
87   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
88   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245085"></a>

## UE::SendOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 92 · function

```
void UE::SendOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 92–100

```
94 Ветка препроцессора — #if UE_EDITOR
95   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyEvent, PropertyChain, PropertyEvent.ChangeType);
96   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
97   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
98   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245086"></a>

## UE::SendClearOverriddenPropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 102 · function

```
void UE::SendClearOverriddenPropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

AST · строки 102–110

```
104 Ветка препроцессора — #if UE_EDITOR
105   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyPath, EPropertyChangeType::ResetToDefault);
106   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
107   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
108   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245087"></a>

## UE::SendClearOverriddenPropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 112 · function

```
void UE::SendClearOverriddenPropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 112–120

```
114 Ветка препроцессора — #if UE_EDITOR
115   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyEvent, PropertyChain, EPropertyChangeType::ResetToDefault);
116   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
117   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
118   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245088"></a>

## UE::SendPreOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 122 · function

```
void UE::SendPreOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

AST · строки 122–128

```
124 Ветка препроцессора — #if UE_EDITOR
125   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyPath, EPropertyChangeType::Unspecified);
126   Вызывает FOverridableManager::Get().PreOverrideProperty(Object, ChangeEvent)
```

<a id="sym-1245089"></a>

## UE::SendPreOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 130 · function

```
void UE::SendPreOverridePropertyEvent(TNotNull<UObject * > Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 130–135

```
132 Ветка препроцессора — #if UE_EDITOR
133   Вызывает FOverridableManager::Get().PreOverridePropertyChain(Object, PropertyChain)
```

<a id="sym-1245090"></a>

## UE::SendPostOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 137 · function

```
void UE::SendPostOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,const EPropertyChangeType::Type ChangeType)
```

AST · строки 137–144

```
139 Ветка препроцессора — #if UE_EDITOR
140   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyPath, ChangeType);
141   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
142   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245091"></a>

## UE::SendPostOverridePropertyEvent

Source/Runtime/CoreUObject/Private/UObject/OverrideEventHelper.cpp, строка 146 · function

```
void UE::SendPostOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 146–153

```
148 Ветка препроцессора — #if UE_EDITOR
149   Объявляет — ProxyChangeEvent ChangeEvent(Object, PropertyEvent, PropertyChain, PropertyEvent.ChangeType);
150   Вызывает FOverridableManager::Get().PostOverrideProperty(Object, ChangeEvent)
151   Вызывает FPropertyBagRepository::Get().PostEditChangeChainProperty(Object, ChangeEvent)
```

<a id="sym-1245092"></a>

## AssetAccessSpecifierAsText

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 24 · function

```
FText AssetAccessSpecifierAsText(EAssetAccessSpecifier InAccess)
```

AST · строки 24–48

```
26 Операция — #define LOCTEXT_NAMESPACE "AssetAccessSpecifier"
27 Выбор ветви — switch (InAccess)
29   Ветка EAssetAccessSpecifier::Public
31     Возвращает LOCTEXT("Public", "Public")
34   Ветка EAssetAccessSpecifier::EpicInternal
36     Возвращает LOCTEXT("EpicInternal", "Epic Internal")
39   Ветка EAssetAccessSpecifier::Private
41     Возвращает LOCTEXT("Private", "Private")
43   Ветка default
44     Вызывает ensureMsgf(false, TEXT("Unknwon EAssetAccessSpecifier value %d"), EnumToUnderlyingType(InAccess))
45     Возвращает FText::GetEmpty()
47 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-1245093"></a>

## __anone3920f3e0102

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 60 · function

```
__anone3920f3e0102(IConsoleVariable* Variable)
```

Лямбда AST · строки 60–95

```
59 Захват лямбды — []
61 Если (!IsInGameThread())
63   Завершает вызов без значения
66 Объявляет — static FDelegateHandle PackageDirtyStateChangedEventHandle;
67 Объявляет — int32 MaxRunCount = Variable->GetInt();
68 Объявляет — static int32 RunsSoFar = 0;
70 Если (PackageDirtyStateChangedEventHandle.IsValid())
72   Вызывает UPackage::PackageDirtyStateChangedEvent.Remove(PackageDirtyStateChangedEventHandle)
73   Вызывает PackageDirtyStateChangedEventHandle.Reset()
74   Записывает в RunsSoFar значение 0
77 Если (MaxRunCount != 0)
79   Записывает в PackageDirtyStateChangedEventHandle значение UPackage::PackageDirtyStateChangedEvent.AddLambda([MaxRunCount](const UPackage* InPackage) { if(MaxRunCount != -1 && RunsSoFar >= MaxRunCount) { return; } if (InPackage && InPackage->IsDirty()) { const SIZE_T StackTraceSize = 65536; ANSICHAR StackTrace[StackTraceSize] = { 0 }; FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 1); UE_LOGF(LogObj, Warning, "***** Package %ls Marked Dirty ******\n%ls", *InPackage->GetPathName(), ANSI_TO_TCHAR(StackTrace)); RunsSoFar++; } })
```

<a id="sym-1245094"></a>

## __anone3920f3e0102::__anone3920f3e0202

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 80 · function

```
__anone3920f3e0102::__anone3920f3e0202(const UPackage* InPackage)
```

Лямбда AST · строки 80–93

```
79 Захват лямбды — [MaxRunCount]
81 Если (MaxRunCount != -1 && RunsSoFar >= MaxRunCount)
83   Завершает вызов без значения
85 Если (InPackage && InPackage->IsDirty())
87   Объявляет — const SIZE_T StackTraceSize = 65536;
88   Объявляет — ANSICHAR StackTrace[StackTraceSize] = { 0 };
89   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 1)
90   Вызывает UE_LOGF(LogObj, Warning, "***** Package %ls Marked Dirty ******\n%ls", *InPackage->GetPathName(), ANSI_TO_TCHAR(StackTrace))
91   Операция — RunsSoFar++
```

<a id="sym-1245095"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 117 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSavePackageResultStruct::FSavePackageResultStruct()
```

AST · строки 117–120

```
118 Инициализирует — : Result(ESavePackageResult::Error), TotalFileSize(0), SerializedPackageFlags(0)
119 Пустое тело функции.
```

<a id="sym-1245096"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 121 · function

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult)
```

AST · строки 121–124

```
122 Инициализирует — : Result(InResult), TotalFileSize(0), SerializedPackageFlags(0)
123 Пустое тело функции.
```

<a id="sym-1245097"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 125 · function

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize)
```

AST · строки 125–128

```
126 Инициализирует — : Result(InResult), TotalFileSize(InTotalFileSize), SerializedPackageFlags(0)
127 Пустое тело функции.
```

<a id="sym-1245098"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 129 · function

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize,uint32 InSerializedPackageFlags)
```

AST · строки 129–133

```
131 Инициализирует — : Result(InResult), TotalFileSize(InTotalFileSize), SerializedPackageFlags(InSerializedPackageFlags)
132 Пустое тело функции.
```

<a id="sym-1245099"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 134 · function

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize,uint32 InSerializedPackageFlags,TPimplPtr<FLinkerSave> Linker)
```

AST · строки 134–139

```
136 Инициализирует — : Result(InResult), TotalFileSize(InTotalFileSize), SerializedPackageFlags(InSerializedPackageFlags)
138 Вызывает Linker.Reset()
```

<a id="sym-1245100"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 140 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(FSavePackageResultStruct && Other)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1245101"></a>

## FSavePackageResultStruct::operator =

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 141 · prototype

```
FSavePackageResultStruct & FSavePackageResultStruct::operator =(FSavePackageResultStruct && Other)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1245102"></a>

## FSavePackageResultStruct::~FSavePackageResultStruct

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 142 · prototype

```
FSavePackageResultStruct::~FSavePackageResultStruct()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1245103"></a>

## UPackage::PostInitProperties

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 145 · function

```
void UPackage::PostInitProperties()
```

AST · строки 145–166

```
147 Вызывает Super::PostInitProperties()
148 Если ( !HasAnyFlags(RF_ClassDefaultObject) )
150   Записывает в bDirty значение false
153 Вызывает SetLinkerPackageVersion(GPackageFileUEVersion)
154 Вызывает SetLinkerLicenseeVersion(GPackageFileLicenseeUEVersion)
156 Ветка препроцессора — #if WITH_EDITORONLY_DATA
160   Записывает в PersistentGuid значение FGuid::NewGuid()
162   Вызывает SetPIEInstanceID(INDEX_NONE)
163   Записывает в bIsCookedForEditor значение false
164   Записывает в bIsDynamicPIEPackagePending значение false
```

<a id="sym-1245104"></a>

## UPackage::SetDirtyFlag

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 172 · function

```
void UPackage::SetDirtyFlag(bool bInIsDirty)
```

AST · строки 172–203

```
175 Если (bDirty != bInIsDirty)
177   Если ( GetOutermost() != GetTransientPackage() )
179     Если ( GUndo != nullptr // PIE and script/class packages should never end up in the transaction buffer as we cannot undo during gameplay. && !GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor|PKG_ContainsScript|PKG_CompiledIn) )
184       Вызывает SetFlags(RF_Transactional)
187       Вызывает GUndo->SaveObject( this )
191     Записывает в bDirty значение bInIsDirty
193     Если (GIsEditor // Only fire the callback in editor mode && !HasAnyPackageFlags(PKG_ContainsScript) // Skip script packages && !HasAnyPackageFlags(PKG_PlayInEditor) // Skip packages for PIE && GetTransientPackage() != this )
199       Вызывает PackageDirtyStateChangedEvent.Broadcast(this)
```

<a id="sym-1245105"></a>

## UPackage::Serialize

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 209 · function

```
void UPackage::Serialize(FArchive & Ar)
```

AST · строки 209–220

```
211 Вызывает Super::Serialize(Ar)
213 Если (Ar.IsCountingMemory())
215   Если (FLinker* Loader = GetLinker())
217     Вызывает Loader->Serialize(Ar)
```

<a id="sym-1245106"></a>

## UPackage::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 225 · function

```
void UPackage::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 225–240

```
227 Если (bSupportCookerSoftGC)
229   Объявляет — UPackage* ThisPackage = static_cast<UPackage*>(InThis);
230   Объявляет — auto* ObjectList = SoftGCPackageToObjectList.Find(ThisPackage);
231   Если (ObjectList)
233     Перебор — for (auto& Object : *ObjectList)
235       Вызывает Collector.AddReferencedObject(Object)
239 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1245107"></a>

## UPackage::FindAssetInPackage

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 243 · function

```
UObject * UPackage::FindAssetInPackage(EObjectFlags RequiredTopLevelFlags) const
```

AST · строки 243–278

```
245 Объявляет — UObject* Asset = nullptr;
246 Объявляет — bool bAssetValid = false;
248 Вызывает ForEachObjectWithPackage(this, [&Asset, &bAssetValid, RequiredTopLevelFlags](UObject* Object) { if (Object->IsAsset() && !UE::AssetRegistry::FFiltering::ShouldSkipAsset(Object) && (RequiredTopLevelFlags == RF_NoFlags || Object->HasAnyFlags(RequiredTopLevelFlags))) { const bool bIsValid = IsValid(Object); const bool bIsUAsset = FAssetData::IsUAsset(Object); if (!Asset) { Asset = Object; bAssetValid = bIsValid; // stop iterating if Asset is valid and also a UAsset return !(bIsValid && bIsUAsset); } else if(bIsValid) { // Overwrite found asset if previous was invalid or new one is a UAsset if (!bAssetValid || bIsUAsset) { Asset = Object; bAssetValid = true; } // stop iterating if found asset is a UAsset return !bIsUAsset; } } return true; }, EGetObjectsFlags::None)
277 Возвращает Asset
```

<a id="sym-1245108"></a>

## UPackage::FindAssetInPackage::__anone3920f3e0302

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 249 · function

```
UPackage::FindAssetInPackage::__anone3920f3e0302(UObject* Object)
```

Лямбда AST · строки 249–276

```
248 Захват лямбды — [&Asset, &bAssetValid, RequiredTopLevelFlags]
250 Если (Object->IsAsset() && !UE::AssetRegistry::FFiltering::ShouldSkipAsset(Object) && (RequiredTopLevelFlags == RF_NoFlags || Object->HasAnyFlags(RequiredTopLevelFlags)))
253   Объявляет — const bool bIsValid = IsValid(Object);
254   Объявляет — const bool bIsUAsset = FAssetData::IsUAsset(Object);
256   Если (!Asset)
258     Записывает в Asset значение Object
259     Записывает в bAssetValid значение bIsValid
261     Возвращает !(bIsValid && bIsUAsset)
263   Иначе
263     Если (bIsValid)
266       Если (!bAssetValid || bIsUAsset)
268         Записывает в Asset значение Object
269         Записывает в bAssetValid значение true
272       Возвращает !bIsUAsset
275 Возвращает true
```

<a id="sym-1245109"></a>

## UPackage::GetExternalPackages

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 280 · function

```
TArray<UPackage * > UPackage::GetExternalPackages() const
```

AST · строки 280–298

```
282 Объявляет — TSet<UPackage*> Result;
283 Вызывает ForEachObjectWithPackage(const_cast<UPackage*>(this), [this, &Result](UObject* Object) { ForEachObjectWithOuter(Object, [this, &Result](UObject* InObject) { UPackage* ObjectPackage = InObject->GetExternalPackage(); if (ObjectPackage && ObjectPackage != this) { Result.Add(ObjectPackage); } }); return true; }, EGetObjectsFlags::None)
297 Возвращает Result.Array()
```

<a id="sym-1245110"></a>

## UPackage::GetExternalPackages::__anone3920f3e0402

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 285 · function

```
UPackage::GetExternalPackages::__anone3920f3e0402(UObject* Object)
```

Лямбда AST · строки 285–296

```
284 Захват лямбды — [this, &Result]
286 Вызывает ForEachObjectWithOuter(Object, [this, &Result](UObject* InObject) { UPackage* ObjectPackage = InObject->GetExternalPackage(); if (ObjectPackage && ObjectPackage != this) { Result.Add(ObjectPackage); } })
295 Возвращает true
```

<a id="sym-1245111"></a>

## UPackage::GetExternalPackages::__anone3920f3e0402::__anone3920f3e0502

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 288 · function

```
UPackage::GetExternalPackages::__anone3920f3e0402::__anone3920f3e0502(UObject* InObject)
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [this, &Result]
289 Объявляет — UPackage* ObjectPackage = InObject->GetExternalPackage();
290 Если (ObjectPackage && ObjectPackage != this)
292   Вызывает Result.Add(ObjectPackage)
```

<a id="sym-1245112"></a>

## UPackage::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 306 · function

```
FMetaData & UPackage::GetMetaData()
```

Границы Ctags с фрагментами · строки 306–316

```
308 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
313 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MetaData;
```

<a id="sym-1245113"></a>

## UPackage::FullyLoad

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 322 · function

```
void UPackage::FullyLoad()
```

AST · строки 322–333

```
325 Вызывает checkf(GetOuter()==nullptr, TEXT("Package is not topmost. Name:%s Path: %s"), *GetName(), *GetPathName())
328 Если (!IsFullyLoaded())
331   Вызывает LoadPackage(nullptr, *GetName(), LOAD_None)
```

<a id="sym-1245114"></a>

## UPackage::GetLoadedPath

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 335 · function

```
const FPackagePath & UPackage::GetLoadedPath() const
```

Границы Ctags · строки 335–338

```
337 Возвращает LoadedPath
```

<a id="sym-1245115"></a>

## UPackage::SetLoadedPath

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 340 · function

```
void UPackage::SetLoadedPath(const FPackagePath & InPackagePath)
```

Выполняет присваивание LoadedPath из InPackagePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в LoadedPath значение InPackagePath
```

<a id="sym-1245116"></a>

## UPackage::IsFullyLoaded

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 350 · function

```
bool UPackage::IsFullyLoaded() const
```

AST · строки 350–394

```
352 Если (bHasBeenFullyLoaded)
354   Возвращает true
359 Если (GetFileSize() != 0)
362   Возвращает false
365 Если (HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
368   Возвращает false
371 Если (HasAnyPackageFlags(PKG_CompiledIn))
374   Записывает в bHasBeenFullyLoaded значение true
375   Возвращает true
382 Объявляет — FString DummyFilename;
383 Объявляет — FPackagePath SourcePackagePath = !LoadedPath.IsEmpty() ? LoadedPath : FPackagePath::FromPackageNameChecked(GetName());
384 Если (!FPackageName::DoesPackageExist(SourcePackagePath, &SourcePackagePath) || (GIsEditor && IPackageResourceManager::Get().FileSize(SourcePackagePath) < 0))
388   Записывает в bHasBeenFullyLoaded значение true
389   Возвращает true
393 Возвращает false
```

<a id="sym-1245117"></a>

## UPackage::FinishDestroy

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 396 · function

```
void UPackage::FinishDestroy()
```

AST · строки 396–411

```
402 Если (FLinkerLoad* Linker = GetLinker())
405   Вызывает Linker->Detach()
406   Вызывает FLinkerManager::Get().RemoveLinker(Linker)
407   Вызывает SetLinker(nullptr)
410 Вызывает Super::FinishDestroy()
```

<a id="sym-1245118"></a>

## UPackage::IsPostLoadThreadSafe

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 413 · function

```
bool UPackage::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 413–416

```
415 Возвращает true
```

<a id="sym-1245119"></a>

## UPackage::Rename

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 418 · function

```
bool UPackage::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 418–443

```
420 Ветка препроцессора — #if WITH_METADATA
421   Объявляет — const FName OldPackageName = GetFName();
424 Если (!Super::Rename(InName, NewOuter, Flags))
426   Возвращает false
429 Если (Flags & REN_Test)
431   Возвращает true
434 Ветка препроцессора — #if WITH_METADATA
435   Объявляет — const FName NewPackageName = GetFName();
436   Если (OldPackageName != NewPackageName)
438     Вызывает MetaData.RemapObjectKeys(OldPackageName, NewPackageName)
442 Возвращает true
```

<a id="sym-1245120"></a>

## UPackage::GetSavedHash

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 447 · function

```
FIoHash UPackage::GetSavedHash() const
```

AST · строки 447–450

```
449 Возвращает SavedHash
```

<a id="sym-1245121"></a>

## UPackage::SetSavedHash

Source/Runtime/CoreUObject/Private/UObject/Package.cpp, строка 452 · function

```
void UPackage::SetSavedHash(const FIoHash & InSavedHash)
```

Выполняет присваивание SavedHash из InSavedHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в SavedHash значение InSavedHash
```

<a id="sym-1245122"></a>

## FPackageFileSummary::FPackageFileSummary

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 13 · function

```
FPackageFileSummary::FPackageFileSummary()
```

AST · строки 13–16

```
15 Вызывает FMemory::Memzero( this, sizeof(*this) )
```

<a id="sym-1245123"></a>

## GetCustomVersionFormatForArchive

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 19 · function

```
ECustomVersionSerializationFormat GetCustomVersionFormatForArchive(int32 LegacyFileVersion)
```

AST · строки 19–36

```
21 Объявляет — ECustomVersionSerializationFormat CustomVersionFormat = ECustomVersionSerializationFormat::Unknown;
22 Если (LegacyFileVersion == -2)
24   Записывает в CustomVersionFormat значение ECustomVersionSerializationFormat::Enums
26 Иначе
26   Если (LegacyFileVersion < -2 && LegacyFileVersion >= -5)
28     Записывает в CustomVersionFormat значение ECustomVersionSerializationFormat::Guids
30   Иначе
30     Если (LegacyFileVersion < -5)
32       Записывает в CustomVersionFormat значение ECustomVersionSerializationFormat::Optimized
34 Вызывает check(CustomVersionFormat != ECustomVersionSerializationFormat::Unknown)
35 Возвращает CustomVersionFormat
```

<a id="sym-1245124"></a>

## FixCorruptEngineVersion

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 38 · function

```
void FixCorruptEngineVersion(const FPackageFileVersion & ObjectVersion,FEngineVersion & Version)
```

AST · строки 38–51

```
42 Если (ObjectVersion < VER_UE4_CORRECT_LICENSEE_FLAG && Version.GetMajor() == 4 && Version.GetMinor() == 26 && Version.GetPatch() == 0 && Version.GetChangelist() >= 12740027 && Version.IsLicenseeVersion())
49   Вызывает Version.Set(4, 26, 0, Version.GetChangelist(), Version.GetBranch())
```

<a id="sym-1245125"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 53 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FPackageFileSummary & Sum)
```

AST с фрагментами · строки 53–540

```
55 Объявляет — FArchive& BaseArchive = Slot.GetUnderlyingArchive();
56 Объявляет — bool bCanStartSerializing = true;
57 Объявляет — int64 ArchiveSize = 0;
58 Если (BaseArchive.IsLoading())
61   Записывает в ArchiveSize значение BaseArchive.TotalSize()
62   Объявляет — const int64 MinimumPackageSize = 32;
63   Записывает в bCanStartSerializing значение ArchiveSize >= MinimumPackageSize
64   Вызывает UE_CLOGF(!bCanStartSerializing, LogLinker, Warning, "Failed to read package file summary, the file \"%ls\" is too small (%lld bytes, expected at least %lld bytes)", *BaseArchive.GetArchiveName(), ArchiveSize, MinimumPackageSize)
69 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
70 Объявляет — int64 StartOffset = BaseArchive.Tell();
72 Если (bCanStartSerializing)
74   Операция — Record << SA_VALUE(TEXT("Tag"), Sum.Tag)
77 Если (Sum.Tag == PACKAGE_FILE_TAG || Sum.Tag == PACKAGE_FILE_TAG_SWAPPED)
81   Если (Sum.Tag == PACKAGE_FILE_TAG_SWAPPED)
84     Записывает в Sum.Tag значение PACKAGE_FILE_TAG
86     Если (BaseArchive.ForceByteSwapping())
88       Вызывает BaseArchive.SetByteSwapping(false)
90     Иначе
92       Вызывает BaseArchive.SetByteSwapping(true)
115   Объявляет — const int32 CurrentLegacyFileVersion = -9;
116   Объявляет — int32 LegacyFileVersion = CurrentLegacyFileVersion;
117   Операция — Record << SA_VALUE(TEXT("LegacyFileVersion"), LegacyFileVersion)
119   Если (BaseArchive.IsLoading())
121     Если (LegacyFileVersion < 0)
123       Если (LegacyFileVersion < CurrentLegacyFileVersion)
127         Вызывает Sum.FileVersionUE.Reset()
128         Записывает в Sum.FileVersionLicenseeUE значение 0
129         Завершает вызов без значения
132       Если (LegacyFileVersion != -4)
134         Объявляет — int32 LegacyUE3Version = 0;
135         Операция — Record << SA_VALUE(TEXT("LegacyUE3Version"), LegacyUE3Version)
138       Операция — Record << SA_VALUE(TEXT("FileVersionUE4"), Sum.FileVersionUE.FileVersionUE4)
140       Если (LegacyFileVersion <= -8)
142         Операция — Record << SA_VALUE(TEXT("FileVersionUE5"), Sum.FileVersionUE.FileVersionUE5)
145       Операция — Record << SA_VALUE(TEXT("FileVersionLicenseeUE4"), Sum.FileVersionLicenseeUE)
148       Записывает в Sum.bUnversioned значение !Sum.FileVersionUE.FileVersionUE4 && !Sum.FileVersionUE.FileVersionUE5 && !Sum.FileVersionLicenseeUE
149       Если (Sum.bUnversioned)
151         Ветка препроцессора — #if WITH_EDITOR
152           Если (!GAllowUnversionedContentInEditor)
156             Вызывает UE_LOGF(LogLinker, Warning, "Failed to read package file summary, the file \"%ls\" is unversioned and we cannot safely load unversioned files in the editor.", *BaseArchive.GetArchiveName())
157             Завершает вызов без значения
162         Записывает в Sum.FileVersionUE значение GPackageFileUEVersion
163         Записывает в Sum.FileVersionLicenseeUE значение GPackageFileLicenseeUEVersion
166       Если (Sum.FileVersionUE < VER_UE4_OLDEST_LOADABLE_PACKAGE || (IsEnforcePackageCompatibleVersionCheck() && Sum.IsFileVersionTooNew()))
173         Завершает вызов без значения
176       Если (Sum.GetFileVersionUE() >= EUnrealEngineObjectUE5Version::PACKAGE_SAVED_HASH)
178         Операция — Record << SA_VALUE(TEXT("SavedHash"), Sum.SavedHash)
179         Операция — Record << SA_VALUE(TEXT("TotalHeaderSize"), Sum.TotalHeaderSize)
182       Если (LegacyFileVersion <= -2)
184         Вызывает Sum.CustomVersionContainer.Serialize(Record.EnterField(TEXT("CustomVersions")), GetCustomVersionFormatForArchive(LegacyFileVersion))
187       Если (Sum.bUnversioned)
191         Записывает в Sum.CustomVersionContainer значение FCurrentCustomVersions::GetAll()
194     Иначе
197       Вызывает Sum.FileVersionUE.Reset()
198       Записывает в Sum.FileVersionLicenseeUE значение 0
199       Завершает вызов без значения
202   Иначе
204     Если (Sum.bUnversioned)
206       Объявляет — int32 Zero = 0;
207       Операция — Record << SA_VALUE(TEXT("LegacyUE3version"), Zero)
208       Операция — Record << SA_VALUE(TEXT("FileVersionUE4"), Zero)
209       Операция — Record << SA_VALUE(TEXT("FileVersionUE5"), Zero)
210       Операция — Record << SA_VALUE(TEXT("FileVersionLicenseeUE4"), Zero)
212     Иначе
215       Объявляет — int32 LegacyUE3Version = 864;
216       Операция — Record << SA_VALUE(TEXT("LegacyUE3Version"), LegacyUE3Version)
217       Операция — Record << SA_VALUE(TEXT("FileVersionUE4"), Sum.FileVersionUE.FileVersionUE4)
218       Операция — Record << SA_VALUE(TEXT("FileVersionUE5"), Sum.FileVersionUE.FileVersionUE5)
219       Операция — Record << SA_VALUE(TEXT("FileVersionLicenseeUE4"), Sum.FileVersionLicenseeUE)
222     Ветка препроцессора — #if WITH_EDITORONLY_DATA
223       Если (BaseArchive.IsSaving() && !BaseArchive.IsTextFormat())
228         Объявляет — int64 CurrentRelativeOffset = BaseArchive.Tell() - StartOffset;
229         Объявляет — int64 ExpectedRelativeOffset = Sum.GetSavedHashRelativeOffset();
230         Вызывает checkf(CurrentRelativeOffset == ExpectedRelativeOffset, TEXT("Expected (CurrentRelativeOffset) %" INT64_FMT " == %" INT64_FMT " (ExpectedRelativeOffset)"), CurrentRelativeOffset, ExpectedRelativeOffset)
236     Если (Sum.GetFileVersionUE() >= EUnrealEngineObjectUE5Version::PACKAGE_SAVED_HASH)
238       Операция — Record << SA_VALUE(TEXT("SavedHash"), Sum.SavedHash)
239       Операция — Record << SA_VALUE(TEXT("TotalHeaderSize"), Sum.TotalHeaderSize)
243     Если (Sum.bUnversioned)
245       Объявляет — FCustomVersionContainer NoCustomVersions;
246       Вызывает NoCustomVersions.Serialize(Record.EnterField(TEXT("CustomVersions")))
248     Иначе
250       Вызывает Sum.CustomVersionContainer.Serialize(Record.EnterField(TEXT("CustomVersions")))
254   Если (Sum.GetFileVersionUE() < EUnrealEngineObjectUE5Version::PACKAGE_SAVED_HASH)
256     Операция — Record << SA_VALUE(TEXT("TotalHeaderSize"), Sum.TotalHeaderSize)
258   Операция — Record << SA_VALUE(TEXT("PackageName"), Sum.PackageName)
260   Если (BaseArchive.IsCooking())
262     Обновляет Sum.PackageFlags операцией |= с PKG_Cooked
265   Операция — Record << SA_VALUE(TEXT("PackageFlags"), Sum.PackageFlags)
267   Если (BaseArchive.IsLoading())
270     Обновляет Sum.PackageFlags операцией &= с ~PKG_TransientFlags
273   Если (Sum.PackageFlags & PKG_FilterEditorOnly)
275     Вызывает BaseArchive.SetFilterEditorOnly(true)
278   Операция — Record << SA_VALUE(TEXT("NameCount"), Sum.NameCount) << SA_VALUE(TEXT("NameOffset"), Sum.NameOffset)
282   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::ADD_SOFTOBJECTPATH_LIST)
284     Операция — Record << SA_VALUE(TEXT("SoftObjectPathsCount"), Sum.SoftObjectPathsCount) << SA_VALUE(TEXT("SoftObjectPathsOffset"), Sum.SoftObjectPathsOffset)
287   Если (!BaseArchive.IsFilterEditorOnly())
289     Если (Sum.FileVersionUE >= VER_UE4_ADDED_PACKAGE_SUMMARY_LOCALIZATION_ID)
291       Операция — Record << SA_VALUE(TEXT("LocalizationId"), Sum.LocalizationId)
295   Если (Sum.FileVersionUE >= VER_UE4_SERIALIZE_TEXT_IN_PACKAGES)
297     Операция — Record << SA_VALUE(TEXT("GatherableTextDataCount"), Sum.GatherableTextDataCount) << SA_VALUE(TEXT("GatherableTextDataOffset"), Sum.GatherableTextDataOffset)
299   Операция — Record << SA_VALUE(TEXT("ExportCount"), Sum.ExportCount) << SA_VALUE(TEXT("ExportOffset"), Sum.ExportOffset)
300   Операция — Record << SA_VALUE(TEXT("ImportCount"), Sum.ImportCount) << SA_VALUE(TEXT("ImportOffset"), Sum.ImportOffset)
302   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::VERSE_CELLS)
304     Операция — Record << SA_VALUE(TEXT("CellExportCount"), Sum.CellExportCount) << SA_VALUE(TEXT("CellExportOffset"), Sum.CellExportOffset)
305     Операция — Record << SA_VALUE(TEXT("CellImportCount"), Sum.CellImportCount) << SA_VALUE(TEXT("CellImportOffset"), Sum.CellImportOffset)
308   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::METADATA_SERIALIZATION_OFFSET)
310     Операция — Record << SA_VALUE(TEXT("MetaDataOffset"), Sum.MetaDataOffset)
313   Операция — Record << SA_VALUE(TEXT("DependsOffset"), Sum.DependsOffset)
315   Если (Sum.FileVersionUE >= VER_UE4_ADD_STRING_ASSET_REFERENCES_MAP)
317     Операция — Record << SA_VALUE(TEXT("SoftPackageReferencesCount"), Sum.SoftPackageReferencesCount) << SA_VALUE(TEXT("SoftPackageReferencesOffset"), Sum.SoftPackageReferencesOffset)
320   Если (Sum.FileVersionUE >= VER_UE4_ADDED_SEARCHABLE_NAMES)
322     Операция — Record << SA_VALUE(TEXT("SearchableNamesOffset"), Sum.SearchableNamesOffset)
325   Операция — Record << SA_VALUE(TEXT("ThumbnailTableOffset"), Sum.ThumbnailTableOffset)
327   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::IMPORT_TYPE_HIERARCHIES)
329     Операция — Record << SA_VALUE(TEXT("ImportTypeHierarchiesCount"), Sum.ImportTypeHierarchiesCount) << SA_VALUE(TEXT("ImportTypeHierarchiesOffset"), Sum.ImportTypeHierarchiesOffset)
331   Иначе
333     Записывает в Sum.ImportTypeHierarchiesCount значение 0
334     Записывает в Sum.ImportTypeHierarchiesOffset значение 0
337   Если (Sum.GetFileVersionUE() < EUnrealEngineObjectUE5Version::PACKAGE_SAVED_HASH)
339     Объявляет — FGuid LegacyGuid;
340     Если (!BaseArchive.IsLoading())
342       Вызывает FMemory::Memcpy(&LegacyGuid, &Sum.SavedHash.GetBytes(), FMath::Min(sizeof(decltype(Sum.SavedHash.GetBytes())), sizeof(LegacyGuid)))
345     Операция — Record << SA_VALUE(TEXT("Guid"), LegacyGuid)
346     Если (BaseArchive.IsLoading())
348       Записывает в Sum.SavedHash значение FIoHash::Zero
349       Вызывает FMemory::Memcpy(&Sum.SavedHash.GetBytes(), &LegacyGuid, FMath::Min(sizeof(decltype(Sum.SavedHash.GetBytes())), sizeof(LegacyGuid)))
354   Ветка препроцессора — #if WITH_EDITORONLY_DATA
355     Если (!BaseArchive.IsFilterEditorOnly())
357       Если (Sum.FileVersionUE >= VER_UE4_ADDED_PACKAGE_OWNER)
359         Операция — Record << SA_VALUE(TEXT("PersistentGuid"), Sum.PersistentGuid)
361       Иначе
364         Объявляет — FIoHash SavedHash = Sum.GetSavedHash();
365         Записывает в Sum.PersistentGuid значение FGuid()
366         Вызывает FMemory::Memcpy(&Sum.PersistentGuid, &SavedHash.GetBytes(), FMath::Min(sizeof(Sum.PersistentGuid), sizeof(decltype(SavedHash.GetBytes()))))
371       Если (Sum.FileVersionUE >= VER_UE4_ADDED_PACKAGE_OWNER && Sum.FileVersionUE < VER_UE4_NON_OUTER_PACKAGE_IMPORT)
373         Объявляет — FGuid OwnerPersistentGuid;
374         Операция — Record << SA_VALUE(TEXT("OwnerPersistentGuid"), OwnerPersistentGuid)
379   Объявляет — int32 GenerationCount = Sum.Generations.Num();
380   Операция — Record << SA_VALUE(TEXT("GenerationCount"), GenerationCount)
381   Если (BaseArchive.IsLoading() && GenerationCount > 0)
383     Вызывает Sum.Generations.Reset(GenerationCount)
384     Вызывает Sum.Generations.AddZeroed(GenerationCount)
387   Объявляет — FStructuredArchive::FStream GenerationsStream = Record.EnterStream(TEXT("Generations"));
388   Цикл — for (int32 i = 0; i<GenerationCount; i++)
390     Вызывает Sum.Generations[i].Serialize(GenerationsStream.EnterElement(), Sum)
391     Если (BaseArchive.IsLoading() && BaseArchive.IsError())
393       Завершает вызов без значения
397   Если (Sum.GetFileVersionUE() >= VER_UE4_ENGINE_VERSION_OBJECT)
399     Если (BaseArchive.IsCooking() || (BaseArchive.IsSaving() && !FEngineVersion::Current().HasChangelist()))
401       Объявляет — FEngineVersion EmptyEngineVersion;
402       Операция — Record << SA_VALUE(TEXT("SavedByEngineVersion"), EmptyEngineVersion)
404     Иначе
406       Операция — Record << SA_VALUE(TEXT("SavedByEngineVersion"), Sum.SavedByEngineVersion)
407       Вызывает FixCorruptEngineVersion(Sum.GetFileVersionUE(), Sum.SavedByEngineVersion)
410   Иначе
412     Объявляет — int32 EngineChangelist = 0;
413     Операция — Record << SA_VALUE(TEXT("EngineChangelist"), EngineChangelist)
415     Если (BaseArchive.IsLoading() && EngineChangelist != 0)
417       Вызывает Sum.SavedByEngineVersion.Set(4, 0, 0, EngineChangelist, TEXT(""))
421   Если (Sum.GetFileVersionUE() >= VER_UE4_PACKAGE_SUMMARY_HAS_COMPATIBLE_ENGINE_VERSION)
423     Если (BaseArchive.IsCooking() || (BaseArchive.IsSaving() && !FEngineVersion::Current().HasChangelist()))
425       Объявляет — FEngineVersion EmptyEngineVersion;
426       Операция — Record << SA_VALUE(TEXT("CompatibleWithEngineVersion"), EmptyEngineVersion)
428     Иначе
430       Операция — Record << SA_VALUE(TEXT("CompatibleWithEngineVersion"), Sum.CompatibleWithEngineVersion)
431       Вызывает FixCorruptEngineVersion(Sum.GetFileVersionUE(), Sum.CompatibleWithEngineVersion)
434   Иначе
436     Если (BaseArchive.IsLoading())
438       Записывает в Sum.CompatibleWithEngineVersion значение Sum.SavedByEngineVersion
442   Операция — Record << SA_VALUE(TEXT("CompressionFlags"), Sum.CompressionFlags)
443   Если (!FCompression::VerifyCompressionFlagsValid(Sum.CompressionFlags))
445     Вызывает UE_LOGF(LogLinker, Warning, "Failed to read package file summary, the file \"%ls\" has invalid compression flags (%d).", *BaseArchive.GetArchiveName(), Sum.CompressionFlags)
446     Вызывает Sum.InvalidateFileVersion()
447     Завершает вызов без значения
450   Объявляет — TArray<FCompressedChunk> CompressedChunks;
451   Операция — Record << SA_VALUE(TEXT("CompressedChunks"), CompressedChunks)
453   Если (CompressedChunks.Num())
456     Вызывает UE_LOGF(LogLinker, Warning, "Failed to read package file summary, the file \"%ls\" is has package level compression (and is probably cooked). These old files cannot be loaded in the editor.", *BaseArchive.GetArchiveName())
457     Вызывает Sum.InvalidateFileVersion()
458     Завершает вызов без значения
461   Операция — Record << SA_VALUE(TEXT("PackageSource"), Sum.PackageSource)
465   Объявляет — TArray<FString> AdditionalPackagesToCook;
466   Операция — Record << SA_VALUE(TEXT("AdditionalPackagesToCook"), AdditionalPackagesToCook)
468   Если (LegacyFileVersion > -7)
470     Объявляет — int32 NumTextureAllocations = 0;
471     Операция — Record << SA_VALUE(TEXT("NumTextureAllocations"), NumTextureAllocations)
473     Вызывает check(NumTextureAllocations == 0)
476   Операция — Record << SA_VALUE(TEXT("AssetRegistryDataOffset"), Sum.AssetRegistryDataOffset)
477   Операция — Record << SA_VALUE(TEXT("BulkDataStartOffset"), Sum.BulkDataStartOffset)
479   Если (Sum.GetFileVersionUE() >= VER_UE4_WORLD_LEVEL_INFO)
481     Операция — Record << SA_VALUE(TEXT("WorldTileInfoDataOffset"), Sum.WorldTileInfoDataOffset)
484   Если (Sum.GetFileVersionUE() >= VER_UE4_CHANGED_CHUNKID_TO_BE_AN_ARRAY_OF_CHUNKIDS)
486     Операция — Record << SA_VALUE(TEXT("ChunkIDs"), Sum.ChunkIDs)
488   Иначе
488     Если (Sum.GetFileVersionUE() >= VER_UE4_ADDED_CHUNKID_TO_ASSETDATA_AND_UPACKAGE)
491       Если (BaseArchive.IsLoading())
493         Объявляет — int ChunkID = -1;
494         Операция — Record << SA_VALUE(TEXT("ChunkID"), ChunkID)
497         Если (ChunkID >= 0)
499           Вызывает Sum.ChunkIDs.Add(ChunkID)
503   Если (Sum.FileVersionUE >= VER_UE4_PRELOAD_DEPENDENCIES_IN_COOKED_EXPORTS)
505     Операция — Record << SA_VALUE(TEXT("PreloadDependencyCount"), Sum.PreloadDependencyCount) << SA_VALUE(TEXT("PreloadDependencyOffset"), Sum.PreloadDependencyOffset)
507   Иначе
509     Записывает в Sum.PreloadDependencyCount значение -1
510     Записывает в Sum.PreloadDependencyOffset значение 0
513   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::NAMES_REFERENCED_FROM_EXPORT_DATA)
515     Операция — Record << SA_VALUE(TEXT("NamesReferencedFromExportDataCount"), Sum.NamesReferencedFromExportDataCount)
517   Иначе
519     Записывает в Sum.NamesReferencedFromExportDataCount значение Sum.NameCount
522   Если (Sum.FileVersionUE >= EUnrealEngineObjectUE5Version::PAYLOAD_TOC)
524     Операция — Record << SA_VALUE(TEXT("PayloadTocOffset"), Sum.PayloadTocOffset)
526   Иначе
528     Записывает в Sum.PayloadTocOffset значение INDEX_NONE
531   Если (Sum.GetFileVersionUE() >= EUnrealEngineObjectUE5Version::DATA_RESOURCES)
533     Операция — Record << SA_VALUE(TEXT("DataResourceOffset"), Sum.DataResourceOffset)
535   Иначе
537     Записывает в Sum.DataResourceOffset значение -1
```

<a id="sym-1245126"></a>

## FPackageFileSummary::GetSavedHash

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 543 · function

```
FIoHash FPackageFileSummary::GetSavedHash() const
```

AST · строки 543–546

```
545 Возвращает SavedHash
```

<a id="sym-1245127"></a>

## FPackageFileSummary::SetSavedHash

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 548 · function

```
void FPackageFileSummary::SetSavedHash(const FIoHash & InSavedHash)
```

Выполняет присваивание SavedHash из InSavedHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–551

```
550 Записывает в SavedHash значение InSavedHash
```

<a id="sym-1245128"></a>

## FPackageFileSummary::GetSavedHashRelativeOffset

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 553 · function

```
int64 FPackageFileSummary::GetSavedHashRelativeOffset() const
```

AST · строки 553–564

```
557 Возвращает sizeof(Tag) + sizeof(int32) // LegacyFileVersion + sizeof(int32) // LegacyUE3Version + sizeof(FileVersionUE.FileVersionUE4) + sizeof(FileVersionUE.FileVersionUE5) + sizeof(FileVersionLicenseeUE)
```

<a id="sym-1245129"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 567 · function

```
FArchive & operator <<(FArchive & Ar,FPackageFileSummary & Sum)
```

Границы Ctags · строки 567–571

```
569 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Sum
570 Возвращает Ar
```

<a id="sym-1245130"></a>

## FPackageFileSummary::SetCustomVersionContainer

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 573 · function

```
void FPackageFileSummary::SetCustomVersionContainer(const FCustomVersionContainer & InContainer)
```

AST · строки 573–577

```
575 Записывает в CustomVersionContainer значение InContainer
576 Вызывает CustomVersionContainer.SortByKey()
```

<a id="sym-1245131"></a>

## FPackageFileSummary::SetFileVersions

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 579 · function

```
void FPackageFileSummary::SetFileVersions(const int32 EpicUE4,const int32 EpicUE5,const int32 LicenseeUE,const bool bInSaveUnversioned)
```

AST · строки 579–591

```
583 Вызывает check(EpicUE4 <= EUnrealEngineObjectUE4Version::VER_UE4_AUTOMATIC_VERSION)
584 Вызывает check(EpicUE5 <= (int32)EUnrealEngineObjectUE5Version::AUTOMATIC_VERSION)
586 Записывает в FileVersionUE.FileVersionUE4 значение EpicUE4
587 Записывает в FileVersionUE.FileVersionUE5 значение EpicUE5
588 Записывает в FileVersionLicenseeUE значение LicenseeUE
590 Записывает в bUnversioned значение bInSaveUnversioned
```

<a id="sym-1245132"></a>

## FPackageFileSummary::IsFileVersionValid

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 593 · function

```
bool FPackageFileSummary::IsFileVersionValid() const
```

AST · строки 593–603

```
595 Ветка препроцессора — #if WITH_EDITOR
596   Если (!GAllowUnversionedContentInEditor)
598     Возвращает !bUnversioned
602 Возвращает true
```

<a id="sym-1245133"></a>

## FPackageFileSummary::SetPackageFlags

Source/Runtime/CoreUObject/Private/UObject/PackageFileSummary.cpp, строка 605 · function

```
void FPackageFileSummary::SetPackageFlags(uint32 InPackageFlags)
```

AST · строки 605–609

```
608 Записывает в PackageFlags значение InPackageFlags & ~(PKG_TransientFlags | PKG_InMemoryOnly)
```

<a id="sym-1245134"></a>

## FPackageReferencersHelper::OnObjectsReplaced

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 43 · function

```
void FPackageReferencersHelper::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 43–58

```
45 Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
47   Если (Pair.Key && Pair.Value)
49     Объявляет — TWeakObjectPtr<UObject> OldObject = MakeWeakObjectPtr<UObject>(Pair.Key);
50     Объявляет — TWeakObjectPtr<UObject> NewObject = MakeWeakObjectPtr<UObject>(Pair.Value);
51     Если (PotentialReferencerObjects.Contains(OldObject))
53       Вызывает PotentialReferencerObjects.Add(NewObject)
54       Вызывает PotentialReferencerObjects.Remove(OldObject)
```

<a id="sym-1245135"></a>

## FPackageReferencersHelper::OnObjectConstructed

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 63 · function

```
void FPackageReferencersHelper::OnObjectConstructed(UObject * InObject)
```

AST · строки 63–67

```
65 Объявляет — TWeakObjectPtr<UObject> Object = MakeWeakObjectPtr<UObject>(InObject);
66 Вызывает PotentialReferencerObjects.Add(Object)
```

<a id="sym-1245136"></a>

## FPackageReferencersHelper::RecursiveRetrieveReferencers

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 72 · function

```
void FPackageReferencersHelper::RecursiveRetrieveReferencers(const TArray<UObject * > & InReferencedObjects,TSet<TWeakObjectPtr<UObject>> & OutReferencingObjects)
```

AST · строки 72–82

```
74 Объявляет — TArray<UObject*> FoundReferencerObjects = FReferencerFinder::GetAllReferencers(InReferencedObjects, nullptr, EReferencerFinderFlags::None);
77 Вызывает OutReferencingObjects.Reserve(OutReferencingObjects.Num() + FoundReferencerObjects.Num())
78 Перебор — for (UObject* ReferencerObject : FoundReferencerObjects)
80   Вызывает OutReferencingObjects.Emplace(MakeWeakObjectPtr(ReferencerObject))
```

<a id="sym-1245137"></a>

## FPackageReferencersHelper::FPackageReferencersHelper

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 86 · function

```
FPackageReferencersHelper::FPackageReferencersHelper(const TArrayView<FReloadPackageData> & InPackagesToReload)
```

AST · строки 86–110

```
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (CVarPackageReloadEnableFastPath.GetValueOnAnyThread())
91     Записывает в OnObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FPackageReferencersHelper::OnObjectsReplaced)
92     Записывает в OnObjectConstructedHandle значение FCoreUObjectDelegates::OnObjectConstructed.AddRaw(this, &FPackageReferencersHelper::OnObjectConstructed)
95     Объявляет — TArray<UObject*> ObjectsToReload;
96     Вызывает ObjectsToReload.Reserve(InPackagesToReload.Num())
98     Перебор — for (const FReloadPackageData& PackageToReloadData : InPackagesToReload)
100       Вызывает ObjectsToReload.Add(PackageToReloadData.PackageToReload)
101       Объявляет — TArray<UObject*> Inners;
102       Вызывает GetObjectsWithOuter(PackageToReloadData.PackageToReload, Inners)
103       Вызывает ObjectsToReload.Append(Inners)
107     Вызывает RecursiveRetrieveReferencers(ObjectsToReload, PotentialReferencerObjects)
```

<a id="sym-1245138"></a>

## FPackageReferencersHelper::~FPackageReferencersHelper

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 112 · function

```
FPackageReferencersHelper::~FPackageReferencersHelper()
```

AST · строки 112–126

```
114 Ветка препроцессора — #if WITH_EDITOR
115   Если (OnObjectConstructedHandle.IsValid())
117     Вызывает FCoreUObjectDelegates::OnObjectConstructed.Remove(OnObjectConstructedHandle)
118     Вызывает OnObjectConstructedHandle.Reset()
120   Если (OnObjectsReplacedHandle.IsValid())
122     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle)
123     Вызывает OnObjectsReplacedHandle.Reset()
```

<a id="sym-1245139"></a>

## FPackageReferencersHelper::ForEachObject

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 129 · function

```
void FPackageReferencersHelper::ForEachObject(TFunctionRef<void (UObject *)> Operation)
```

AST с фрагментами · строки 129–152

```
131 Ветка препроцессора — #if WITH_EDITOR
132   Если (CVarPackageReloadEnableFastPath.GetValueOnAnyThread())
134     Перебор — for (TWeakObjectPtr<UObject> Object : PotentialReferencerObjects)
136       Объявляет — UObject* PotentialReferencer = Object.Get();
137       Если (PotentialReferencer != nullptr)
139         Вызывает Operation(PotentialReferencer)
143   Фрагмент с неоднозначным синтаксисом — else
146 Цикл — for (FThreadSafeObjectIterator ObjIter(UObject::StaticClass(), false, RF_NoFlags, EInternalObjectFlags::Garbage); ObjIter; ++ObjIter)
148   Объявляет — UObject* PotentialReferencer = *ObjIter;
149   Вызывает Operation(PotentialReferencer)
```

<a id="sym-1245140"></a>

## PackageReloadInternal::FExistingPackageReference::FExistingPackageReference

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 164 · function

```
PackageReloadInternal::FExistingPackageReference::FExistingPackageReference(UPackage * InPackage)
```

AST · строки 164–169

```
165 Инициализирует — : RawRef(InPackage) , StrongRef(InPackage) , WeakRef(InPackage)
168 Пустое тело функции.
```

<a id="sym-1245141"></a>

## PackageReloadInternal::FExistingPackageReferences::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 181 · function

```
void PackageReloadInternal::FExistingPackageReferences::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 181–188

```
183 Перебор — for (FExistingPackageReference& Ref : Refs)
186   Вызывает Collector.AddReferencedObject(Ref.StrongRef)
```

<a id="sym-1245142"></a>

## PackageReloadInternal::FExistingPackageReferences::GetReferencerName

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 190 · function

```
FString PackageReloadInternal::FExistingPackageReferences::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FExistingPackageReferences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает TEXT("FExistingPackageReferences")
```

<a id="sym-1245143"></a>

## PackageReloadInternal::FNewPackageReference::FNewPackageReference

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 204 · function

```
PackageReloadInternal::FNewPackageReference::FNewPackageReference(UPackage * InPackage)
```

AST · строки 204–208

```
205 Инициализирует — : Package(InPackage) , EventData()
207 Пустое тело функции.
```

<a id="sym-1245144"></a>

## PackageReloadInternal::FNewPackageReferences::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 219 · function

```
void PackageReloadInternal::FNewPackageReferences::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 219–229

```
221 Перебор — for (FNewPackageReference& Ref : Refs)
223   Вызывает Collector.AddReferencedObject(Ref.Package)
224   Если (Ref.EventData)
226     Вызывает Ref.EventData->AddReferencedObjects(Collector)
```

<a id="sym-1245145"></a>

## PackageReloadInternal::FNewPackageReferences::GetReferencerName

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 231 · function

```
FString PackageReloadInternal::FNewPackageReferences::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNewPackageReferences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает TEXT("FNewPackageReferences")
```

<a id="sym-1245146"></a>

## PackageReloadInternal::FObjectAndPackageIndex::FObjectAndPackageIndex

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 244 · function

```
PackageReloadInternal::FObjectAndPackageIndex::FObjectAndPackageIndex(UObject * InObject,const int32 InPackageIndex)
```

AST · строки 244–248

```
245 Инициализирует — : Object(InObject) , PackageIndex(InPackageIndex)
247 Пустое тело функции.
```

<a id="sym-1245147"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::FReplaceObjectReferencesArchive

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 260 · function

```
PackageReloadInternal::FReplaceObjectReferencesArchive::FReplaceObjectReferencesArchive(UObject * InPotentialReferencer,const TMap<UObject *,FObjectAndPackageIndex> & InOldObjectToNewData,const TArray<FExistingPackageReference> & InExistingPackages,const TArray<FNewPackageReference> & InNewPackages)
```

AST · строки 260–270

```
261 Инициализирует — : PotentialReferencer(InPotentialReferencer) , OldObjectToNewData(InOldObjectToNewData) , ExistingPackages(InExistingPackages) , NewPackages(InNewPackages)
266 Записывает в ArIsObjectReferenceCollector значение true
267 Записывает в ArIsModifyingWeakAndStrongReferences значение true
268 Записывает в ArIgnoreOuterRef значение true
269 Записывает в ArNoDelta значение true
```

<a id="sym-1245148"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::~FReplaceObjectReferencesArchive

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 272 · function

```
PackageReloadInternal::FReplaceObjectReferencesArchive::~FReplaceObjectReferencesArchive()
```

AST · строки 272–274

```
273 Пустое тело функции.
```

<a id="sym-1245149"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::GetArchiveName

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 276 · function

```
FString PackageReloadInternal::FReplaceObjectReferencesArchive::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FReplaceObjectReferencesArchive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает TEXT("FReplaceObjectReferencesArchive")
```

<a id="sym-1245150"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 281 · function

```
void PackageReloadInternal::FReplaceObjectReferencesArchive::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 281–284

```
283 Операция — (*this) << Object
```

<a id="sym-1245151"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 286 · function

```
void PackageReloadInternal::FReplaceObjectReferencesArchive::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 286–293

```
288 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
290   Объявляет — UObject*& Object = InObjects[ObjectIndex];
291   Операция — (*this) << Object
```

<a id="sym-1245152"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 295 · function

```
bool PackageReloadInternal::FReplaceObjectReferencesArchive::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–298

```
297 Возвращает false
```

<a id="sym-1245153"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 300 · function

```
bool PackageReloadInternal::FReplaceObjectReferencesArchive::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 300–303

```
302 Возвращает false
```

<a id="sym-1245154"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 305 · function

```
FArchive & PackageReloadInternal::FReplaceObjectReferencesArchive::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 305–319

```
307 Если (ObjRef && ObjRef != PotentialReferencer)
309   Объявляет — UObject* NewObject = nullptr;
310   Объявляет — TSharedPtr<FPackageReloadedEvent> PackageEventData;
311   Если (GetNewObjectAndEventData(ObjRef, NewObject, PackageEventData))
313     Записывает в ObjRef значение NewObject
314     Вызывает PackageEventData->AddObjectReferencer(PotentialReferencer)
318 Возвращает *this
```

<a id="sym-1245155"></a>

## PackageReloadInternal::FReplaceObjectReferencesArchive::GetNewObjectAndEventData

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 321 · function

```
bool PackageReloadInternal::FReplaceObjectReferencesArchive::GetNewObjectAndEventData(UObject * InOldObject,UObject * & OutNewObject,TSharedPtr<FPackageReloadedEvent> & OutEventData) const
```

AST · строки 321–334

```
323 Объявляет — const FObjectAndPackageIndex* ObjectAndPackageIndexPtr = OldObjectToNewData.Find(InOldObject);
326 Если (ObjectAndPackageIndexPtr && PotentialReferencer->GetOutermost() != ExistingPackages[ObjectAndPackageIndexPtr->PackageIndex].RawRef)
328   Записывает в OutNewObject значение ObjectAndPackageIndexPtr->Object
329   Записывает в OutEventData значение NewPackages[ObjectAndPackageIndexPtr->PackageIndex].EventData
330   Возвращает true
333 Возвращает false
```

<a id="sym-1245156"></a>

## PackageReloadInternal::MarkPackageReplaced

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 345 · function

```
void PackageReloadInternal::MarkPackageReplaced(UPackage * InPackage)
```

AST · строки 345–353

```
347 Вызывает InPackage->SetFlags(RF_NewerVersionExists)
348 Вызывает ForEachObjectWithPackage(InPackage, [](UObject* InSubObject) { InSubObject->SetFlags(RF_NewerVersionExists); return true; // continue })
```

<a id="sym-1245157"></a>

## PackageReloadInternal::MarkPackageReplaced::__anon7d20a4f50102

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 349 · function

```
PackageReloadInternal::MarkPackageReplaced::__anon7d20a4f50102(UObject* InSubObject)
```

Лямбда AST · строки 349–352

```
348 Захват лямбды — []
350 Вызывает InSubObject->SetFlags(RF_NewerVersionExists)
351 Возвращает true
```

<a id="sym-1245158"></a>

## PackageReloadInternal::ClearPackageReplaced

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 358 · function

```
void PackageReloadInternal::ClearPackageReplaced(UPackage * InPackage)
```

AST · строки 358–366

```
360 Вызывает InPackage->ClearFlags(RF_NewerVersionExists)
361 Вызывает ForEachObjectWithPackage(InPackage, [](UObject* InSubObject) { InSubObject->ClearFlags(RF_NewerVersionExists); return true; // continue })
```

<a id="sym-1245159"></a>

## PackageReloadInternal::ClearPackageReplaced::__anon7d20a4f50202

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 362 · function

```
PackageReloadInternal::ClearPackageReplaced::__anon7d20a4f50202(UObject* InSubObject)
```

Лямбда AST · строки 362–365

```
361 Захват лямбды — []
363 Вызывает InSubObject->ClearFlags(RF_NewerVersionExists)
364 Возвращает true
```

<a id="sym-1245160"></a>

## PackageReloadInternal::MakeObjectPurgeable

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 371 · function

```
void PackageReloadInternal::MakeObjectPurgeable(UObject * InObject)
```

AST · строки 371–378

```
373 Если (InObject->IsRooted())
375   Вызывает InObject->RemoveFromRoot()
377 Вызывает InObject->ClearFlags(RF_Public | RF_Standalone)
```

<a id="sym-1245161"></a>

## PackageReloadInternal::MakePackagePurgeable

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 383 · function

```
void PackageReloadInternal::MakePackagePurgeable(UPackage * InPackage)
```

AST · строки 383–391

```
385 Вызывает MakeObjectPurgeable(InPackage)
386 Вызывает ForEachObjectWithPackage(InPackage, [](UObject* InObject) { MakeObjectPurgeable(InObject); return true; // continue })
```

<a id="sym-1245162"></a>

## PackageReloadInternal::MakePackagePurgeable::__anon7d20a4f50302

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 387 · function

```
PackageReloadInternal::MakePackagePurgeable::__anon7d20a4f50302(UObject* InObject)
```

Лямбда AST · строки 387–390

```
386 Захват лямбды — []
388 Вызывает MakeObjectPurgeable(InObject)
389 Возвращает true
```

<a id="sym-1245163"></a>

## PackageReloadInternal::DumpExternalReferences

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 396 · function

```
void PackageReloadInternal::DumpExternalReferences(UObject * InObject,UPackage * InPackage)
```

AST · строки 396–426

```
398 Объявляет — TArray<FString> ExternalRefDumps;
401 Объявляет — FReferenceChainSearch ObjectRefChains(InObject, EReferenceChainSearchMode::Default);
402 Перебор — for (const FReferenceChainSearch::FReferenceChain* ObjectRefChain : ObjectRefChains.GetReferenceChains())
404   Цикл — for (int32 NodeIndex = 0; NodeIndex < ObjectRefChain->Num(); ++NodeIndex)
406     Объявляет — const FReferenceChainSearch::FGraphNode* ObjectRefChainLink = ObjectRefChain->GetNode(NodeIndex);
407     Объявляет — UObject* LinkObject = ObjectRefChainLink->ObjectInfo->TryResolveObject();
408     Вызывает checkf(LinkObject, TEXT("Unable to resolve object: %s when dumping external references"), *ObjectRefChainLink->ObjectInfo->GetPathName())
409     Объявляет — const bool bIsExternalRef = LinkObject->GetOutermost() != InPackage;
410     Если (bIsExternalRef)
412       Вызывает ExternalRefDumps.Emplace(ObjectRefChainLink->ObjectInfo->GetFullName())
418 Если (ExternalRefDumps.Num() > 0)
420   Вызывает UE_LOGF(LogUObjectGlobals, Display, "ReloadPackage external references for '%ls'.", *InObject->GetPathName())
421   Перебор — for (const FString& ExternalRefDump : ExternalRefDumps)
423     Вызывает UE_LOGF(LogUObjectGlobals, Display, "    %ls", *ExternalRefDump)
```

<a id="sym-1245164"></a>

## PackageReloadInternal::ValidateAndPreparePackageForReload

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 432 · function

```
UPackage * PackageReloadInternal::ValidateAndPreparePackageForReload(UPackage * InExistingPackage)
```

AST · строки 432–450

```
435 Если (InExistingPackage->HasAnyPackageFlags(PKG_InMemoryOnly))
437   Вызывает UE_LOGF(LogUObjectGlobals, Warning, "ReloadPackage cannot reload '%ls' as it is marked PKG_InMemoryOnly.", *InExistingPackage->GetName())
438   Возвращает nullptr
442 Если (!InExistingPackage->IsFullyLoaded())
444   Вызывает FlushAsyncLoading()
445   Вызывает InExistingPackage->FullyLoad()
447 Вызывает ResetLoaders(InExistingPackage)
449 Возвращает InExistingPackage
```

<a id="sym-1245165"></a>

## PackageReloadInternal::LoadReplacementPackage

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 456 · function

```
UPackage * PackageReloadInternal::LoadReplacementPackage(UPackage * InExistingPackage,const uint32 InLoadFlags)
```

AST · строки 456–495

```
458 Если (!InExistingPackage)
460   Возвращает nullptr
463 Объявляет — const FString ExistingPackageName = InExistingPackage->GetName();
466 Объявляет — const ERenameFlags PkgRenameFlags = REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_SkipGeneratedClasses | REN_AllowPackageLinkerMismatch;
467 Вызывает InExistingPackage->Rename(*MakeUniqueObjectName(Cast<UPackage>(InExistingPackage->GetOuter()), UPackage::StaticClass(), *FString::Printf(TEXT("%s_DEADPACKAGE"), *InExistingPackage->GetName())).ToString(), nullptr, PkgRenameFlags)
468 Вызывает MarkPackageReplaced(InExistingPackage)
469 Объявляет — UPackage* NewPackage = LoadPackage(Cast<UPackage>(InExistingPackage->GetOuter()), *ExistingPackageName, InLoadFlags);
470 Если (!NewPackage)
472   Вызывает UE_LOGF(LogUObjectGlobals, Warning, "ReloadPackage cannot reload '%ls' as the new package failed to load. The old package will be restored.", *ExistingPackageName)
475   Если (UPackage* FailedPackage = FindObject<UPackage>(Cast<UPackage>(InExistingPackage->GetOuter()), *ExistingPackageName))
477     Вызывает FailedPackage->Rename(*MakeUniqueObjectName(Cast<UPackage>(FailedPackage->GetOuter()), UPackage::StaticClass(), *FString::Printf(TEXT("%s_DEADPACKAGE"), *FailedPackage->GetName())).ToString(), nullptr, PkgRenameFlags)
478     Вызывает MakePackagePurgeable(FailedPackage)
482   Вызывает InExistingPackage->Rename(*ExistingPackageName, nullptr, PkgRenameFlags)
483   Вызывает ClearPackageReplaced(InExistingPackage)
484   Возвращает nullptr
488 Если (!NewPackage->IsFullyLoaded())
490   Вызывает FlushAsyncLoading()
491   Вызывает NewPackage->FullyLoad()
494 Возвращает NewPackage
```

<a id="sym-1245166"></a>

## PackageReloadInternal::GeneratePackageReloadEvent

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 501 · function

```
TSharedPtr<FPackageReloadedEvent> PackageReloadInternal::GeneratePackageReloadEvent(UPackage * InExistingPackage,UPackage * InNewPackage)
```

AST · строки 501–544

```
503 Объявляет — TSharedPtr<FPackageReloadedEvent> PackageReloadedEvent;
505 Если (InExistingPackage && InNewPackage)
507   Объявляет — TMap<UObject*, UObject*> RedirectedObjectsMap;
508   Вызывает RedirectedObjectsMap.Emplace(InExistingPackage, InNewPackage)
509   Вызывает InExistingPackage->BuildSubobjectMapping(InNewPackage, RedirectedObjectsMap)
511   Перебор — for (const auto& ObjectMappingPair : RedirectedObjectsMap)
513     Объявляет — UObject* ExistingObject = ObjectMappingPair.Key;
514     Объявляет — UObject* NewObject = ObjectMappingPair.Value;
516     Если (NewObject)
519       Если (ExistingObject->IsRooted())
521         Вызывает NewObject->AddToRoot()
526       Объявляет — const EObjectFlags FlagsToPassToNewObject = ExistingObject->GetMaskedFlags(RF_Public | RF_Standalone | RF_Transactional);
527       Вызывает NewObject->SetFlags(FlagsToPassToNewObject)
530     Иначе
530       Если (ExistingObject->HasAnyFlags(RF_Transient))
532         Вызывает UE_LOGF(LogUObjectGlobals, Display, "ReloadPackage failed to find a replacement object for '%ls' (transient) in the new package '%ls'. Any existing references to this object will be nulled out.", *ExistingObject->GetPathName(InExistingPackage), *InNewPackage->GetName())
534       Иначе
536         Вызывает UE_LOGF(LogUObjectGlobals, Warning, "ReloadPackage failed to find a replacement object for '%ls' in the new package '%ls'. Any existing references to this object will be nulled out.", *ExistingObject->GetPathName(InExistingPackage), *InNewPackage->GetName())
540   Записывает в PackageReloadedEvent значение MakeShared<FPackageReloadedEvent>(InExistingPackage, InNewPackage, MoveTemp(RedirectedObjectsMap))
543 Возвращает PackageReloadedEvent
```

<a id="sym-1245167"></a>

## PackageReloadInternal::SortPackagesForReload

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 546 · function

```
void PackageReloadInternal::SortPackagesForReload(const FName PackageName,TSet<FName> & ProcessedPackages,TArray<UPackage * > & SortedPackagesToReload,const TMap<FName,UPackage * > & AllPackagesToReload,IAssetRegistryInterface & InAssetRegistry)
```

AST · строки 546–567

```
548 Вызывает ProcessedPackages.Add(PackageName)
550 Объявляет — TArray<FName> PackageDependencies;
551 Вызывает InAssetRegistry.GetDependencies(PackageName, PackageDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
554 Перебор — for (const FName& Dependency : PackageDependencies)
556   Если (!ProcessedPackages.Contains(Dependency))
558     Вызывает SortPackagesForReload(Dependency, ProcessedPackages, SortedPackagesToReload, AllPackagesToReload, InAssetRegistry)
563 Если (AllPackagesToReload.Contains(PackageName))
565   Вызывает SortedPackagesToReload.Emplace(AllPackagesToReload[PackageName])
```

<a id="sym-1245168"></a>

## SortPackagesForReload

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 571 · function

```
void SortPackagesForReload(TArray<UPackage * > & PackagesToReload)
```

AST · строки 571–602

```
574 Если (PackagesToReload.Num() > 1)
576   Объявляет — IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr();
577   Вызывает checkf(AssetRegistry, TEXT("SortPackagesForReload requires the asset registry to perform dependency analysis, but no asset registry is available."))
579   Объявляет — TSet<FName> ProcessedPackages;
580   Вызывает ProcessedPackages.Reserve(PackagesToReload.Num())
582   Объявляет — TArray<UPackage*> SortedPackagesToReload;
583   Вызывает SortedPackagesToReload.Reserve(PackagesToReload.Num())
585   Объявляет — TMap<FName, UPackage*> AllPackagesToReload;
586   Вызывает AllPackagesToReload.Reserve(PackagesToReload.Num())
587   Перебор — for (UPackage* PackageToReload : PackagesToReload)
589     Вызывает AllPackagesToReload.Emplace(PackageToReload->GetFName(), PackageToReload)
592   Перебор — for (UPackage* PackageToReload : PackagesToReload)
594     Если (!ProcessedPackages.Contains(PackageToReload->GetFName()))
596       Вызывает PackageReloadInternal::SortPackagesForReload(PackageToReload->GetFName(), ProcessedPackages, SortedPackagesToReload, AllPackagesToReload, *AssetRegistry)
600   Записывает в PackagesToReload значение MoveTemp(SortedPackagesToReload)
```

<a id="sym-1245169"></a>

## ReloadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 604 · function

```
UPackage * ReloadPackage(UPackage * InPackageToReload,const uint32 InLoadFlags)
```

AST · строки 604–612

```
606 Объявляет — TArray<UPackage*> ReloadedPackages;
608 Объявляет — FReloadPackageData ReloadPackageData(InPackageToReload, InLoadFlags);
609 Вызывает ReloadPackages(TArrayView<FReloadPackageData>(&ReloadPackageData, 1), ReloadedPackages, 1)
611 Возвращает ReloadedPackages[0]
```

<a id="sym-1245170"></a>

## ReloadPackages

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 614 · function

```
void ReloadPackages(const TArrayView<FReloadPackageData> & InPackagesToReload,TArray<UPackage * > & OutReloadedPackages,int32 InNumPackagesPerBatch)
```

AST · строки 614–867

```
616 Объявляет — FPackageReferencersHelper PackageReferencersHelper(InPackagesToReload);
618 Объявляет — FString Msg;
619 Вызывает Msg.Append(FString::Printf(TEXT("Reloading %d Package(s):"), InPackagesToReload.Num()))
620 Объявляет — const int32 MAX_PACKAGES_TO_LOG = 10;
621 Цикл — for(int32 I = 0; I < InPackagesToReload.Num() && I < MAX_PACKAGES_TO_LOG; ++I)
623   Объявляет — const FReloadPackageData& ReloadPackageData = InPackagesToReload[I];
624   Вызывает Msg.Append(TEXT("\n"))
625   Вызывает Msg.Append(FString::Printf(TEXT("\tAsset Name: %s"), *ReloadPackageData.PackageToReload->GetName()))
627 Вызывает UE_LOGF(LogUObjectGlobals, Log, "%ls", *Msg)
629 Объявляет — FScopedSlowTask ReloadingPackagesSlowTask((float)InPackagesToReload.Num(), NSLOCTEXT("CoreUObject", "ReloadingPackages", "Reloading Packages"));
630 Вызывает ReloadingPackagesSlowTask.MakeDialogDelayed(3.0f)
633 Объявляет — TSet<FName> DirtyPackages;
634 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&DirtyPackages](UObject* InPackageObj) { UPackage* Package = CastChecked<UPackage>(InPackageObj); if (Package->IsDirty()) { DirtyPackages.Add(Package->GetFName()); } }, false)
644 Объявляет — PackageReloadInternal::FExistingPackageReferences ExistingPackages;
645 Вызывает ExistingPackages.Refs.Reserve(InPackagesToReload.Num())
647 Объявляет — FScopedSlowTask PreparingPackagesForReloadSlowTask((float)InPackagesToReload.Num(), NSLOCTEXT("CoreUObject", "PreparingPackagesForReload", "Preparing Packages for Reload"));
649 Перебор — for (const FReloadPackageData& PackageToReloadData : InPackagesToReload)
651   Вызывает PreparingPackagesForReloadSlowTask.EnterProgressFrame(1.0f)
652   Вызывает ExistingPackages.Refs.Emplace(PackageReloadInternal::ValidateAndPreparePackageForReload(PackageToReloadData.PackageToReload))
655 Если (ExistingPackages.Refs.Num() > 0)
658   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
663 Объявляет — PackageReloadInternal::FNewPackageReferences NewPackages;
664 Вызывает NewPackages.Refs.Reserve(ExistingPackages.Refs.Num())
667 Объявляет — int32 PackageIndex = 0;
668 Цикл с условием — while (PackageIndex < ExistingPackages.Refs.Num())
670   Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PreBatch, nullptr)
672   Объявляет — const int32 BatchStartIndex = PackageIndex;
673   Цикл — for (; PackageIndex < ExistingPackages.Refs.Num(); ++PackageIndex)
675     Объявляет — UPackage* ExistingPackage = ExistingPackages.Refs[PackageIndex].RawRef;
677     Объявляет — const FText ProgressText = ExistingPackage ? FText::Format(NSLOCTEXT("CoreUObject", "ReloadingPackagef", "Reloading {0}..."), FText::FromName(ExistingPackage->GetFName())) : NSLOCTEXT("CoreUObject", "ReloadingPackages", "Reloading Packages");
680     Вызывает ReloadingPackagesSlowTask.EnterProgressFrame(1, ProgressText)
683     Объявляет — FPackageReloadedEvent TempReloadEvent(ExistingPackage, nullptr, TMap<UObject*, UObject*>());
684     Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PrePackageLoad, &TempReloadEvent)
687     Вызывает check(NewPackages.Refs.Num() == PackageIndex)
688     Вызывает NewPackages.Refs.Emplace(PackageReloadInternal::LoadReplacementPackage(ExistingPackage, InPackagesToReload[PackageIndex].LoadFlags))
690     Объявляет — UPackage* NewPackage = NewPackages.Refs[PackageIndex].Package;
691     Записывает в NewPackages.Refs[PackageIndex].EventData значение PackageReloadInternal::GeneratePackageReloadEvent(ExistingPackage, NewPackage)
698     Объявляет — const bool bEndBatch = true;
699     Если (bEndBatch)
701       Операция — ++PackageIndex
702       Выходит из ближайшего цикла или switch — break;
706   Объявляет — const int32 NumPackagesInBatch = PackageIndex - BatchStartIndex;
708   Объявляет — FScopedSlowTask FixingUpReferencesSlowTask((float)((NumPackagesInBatch * 4) + GUObjectArray.GetObjectArrayNum()), NSLOCTEXT("CoreUObject", "FixingUpReferences", "Fixing-Up References"));
711   Объявляет — TArray<UObject*> PotentialReferencers;
712   Объявляет — TMap<UObject*, PackageReloadInternal::FObjectAndPackageIndex> OldObjectToNewData;
713   Цикл — for (int32 BatchPackageIndex = BatchStartIndex; BatchPackageIndex < PackageIndex; ++BatchPackageIndex)
715     Вызывает FixingUpReferencesSlowTask.EnterProgressFrame(1.0f)
717     Объявляет — PackageReloadInternal::FNewPackageReference& NewPackageData = NewPackages.Refs[BatchPackageIndex];
718     Если (NewPackageData.EventData.IsValid())
720       Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PrePackageFixup, NewPackageData.EventData.Get())
721       Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::OnPackageFixup, NewPackageData.EventData.Get())
724       Вызывает OldObjectToNewData.Reserve(OldObjectToNewData.Num() + NewPackageData.EventData->GetRepointedObjects().Num())
725       Перебор — for (const auto& ObjectMappingPair : NewPackageData.EventData->GetRepointedObjects())
727         Вызывает OldObjectToNewData.Add(ObjectMappingPair.Key, PackageReloadInternal::FObjectAndPackageIndex(ObjectMappingPair.Value, BatchPackageIndex))
731         Если (ObjectMappingPair.Value)
733           Вызывает PotentialReferencers.Add(ObjectMappingPair.Value)
744   Вызывает PackageReferencersHelper.ForEachObject( [&PotentialReferencers] (UObject* PotentialReferencer) { // Mutating the old versions of classes can result in us replacing the SuperStruct pointer, which results // in class layout change and subsequently crashes because instances will not match this new class layout: UClass* AsClass = Cast<UClass>(PotentialReferencer); if (!AsClass) { AsClass = PotentialReferencer->GetTypedOuter<UClass>(); } if (AsClass) { if (AsClass->HasAnyClassFlags(CLASS_NewerVersionExists) || AsClass->HasAnyFlags(RF_NewerVersionExists)) { return; } } PotentialReferencers.Add(PotentialReferencer); } )
770   Перебор — for (UObject* PotentialReferencer : PotentialReferencers)
772     Вызывает FixingUpReferencesSlowTask.EnterProgressFrame(1.0f)
774     Объявляет — PackageReloadInternal::FReplaceObjectReferencesArchive ReplaceRefsArchive(PotentialReferencer, OldObjectToNewData, ExistingPackages.Refs, NewPackages.Refs);
775     Вызывает PotentialReferencer->Serialize(ReplaceRefsArchive)
776     Вызывает PotentialReferencer->GetClass()->CallAddReferencedObjects(PotentialReferencer, ReplaceRefsArchive)
780   Цикл — for (int32 BatchPackageIndex = BatchStartIndex; BatchPackageIndex < PackageIndex; ++BatchPackageIndex)
782     Вызывает FixingUpReferencesSlowTask.EnterProgressFrame(1.0f)
784     Записывает в ExistingPackages.Refs[BatchPackageIndex].StrongRef значение ExistingPackages.Refs[BatchPackageIndex].RawRef
789   Цикл — for (int32 BatchPackageIndex = BatchStartIndex; BatchPackageIndex < PackageIndex; ++BatchPackageIndex)
791     Вызывает FixingUpReferencesSlowTask.EnterProgressFrame(1.0f)
793     Объявляет — PackageReloadInternal::FNewPackageReference& NewPackageData = NewPackages.Refs[BatchPackageIndex];
794     Если (NewPackageData.EventData.IsValid())
796       Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PostPackageFixup, NewPackageData.EventData.Get())
800   Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PostBatchPreGC, nullptr)
803   Цикл — for (int32 BatchPackageIndex = BatchStartIndex; BatchPackageIndex < PackageIndex; ++BatchPackageIndex)
805     Вызывает FixingUpReferencesSlowTask.EnterProgressFrame(1.0f)
807     Объявляет — UPackage* ExistingPackage = ExistingPackages.Refs[BatchPackageIndex].RawRef;
808     Объявляет — UPackage* NewPackage = NewPackages.Refs[BatchPackageIndex].Package;
810     Если (ExistingPackage && NewPackage)
813       Вызывает PackageReloadInternal::MakePackagePurgeable(ExistingPackage)
814       Записывает в ExistingPackages.Refs[BatchPackageIndex].StrongRef значение nullptr
815       Вызывает NewPackages.Refs[BatchPackageIndex].EventData.Reset()
819   Если (PackageIndex > 0 && (PackageIndex % InNumPackagesPerBatch) == 0)
821     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
824   Вызывает FCoreUObjectDelegates::OnPackageReloaded.Broadcast(EPackageReloadPhase::PostBatchPostGC, nullptr)
829 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&DirtyPackages](UObject* InPackageObj) { UPackage* Package = CastChecked<UPackage>(InPackageObj); if (Package->IsDirty() && !DirtyPackages.Contains(Package->GetFName())) { Package->SetDirtyFlag(false); } }, false)
838 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
841 Вызывает OutReloadedPackages.Reserve(ExistingPackages.Refs.Num())
842 Цикл — for (int32 PackageIndex = 0; PackageIndex < ExistingPackages.Refs.Num(); ++PackageIndex)
844   Объявляет — UPackage* ExistingPackage = ExistingPackages.Refs[PackageIndex].WeakRef.Get();
845   Объявляет — UPackage* NewPackage = NewPackages.Refs[PackageIndex].Package;
847   Вызывает check(OutReloadedPackages.Num() == PackageIndex)
848   Вызывает OutReloadedPackages.Emplace(NewPackage)
851   Если (ExistingPackage && NewPackage)
853     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "ReloadPackage failed to purge the old package '%ls'. This is unexpected, and likely means that it was still externally referenced.", *ExistingPackage->GetName())
855     Объявляет — const bool bDumpExternalReferences = DO_GUARD_SLOW || (WITH_EDITOR && GIsEditor);
856     Если (bDumpExternalReferences)
858       Вызывает PackageReloadInternal::DumpExternalReferences(ExistingPackage, ExistingPackage)
```

<a id="sym-1245171"></a>

## ReloadPackages::__anon7d20a4f50402

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 635 · function

```
ReloadPackages::__anon7d20a4f50402(UObject* InPackageObj)
```

Лямбда AST · строки 635–641

```
634 Захват лямбды — [&DirtyPackages]
636 Объявляет — UPackage* Package = CastChecked<UPackage>(InPackageObj);
637 Если (Package->IsDirty())
639   Вызывает DirtyPackages.Add(Package->GetFName())
```

<a id="sym-1245172"></a>

## ReloadPackages::__anon7d20a4f50502

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 746 · function

```
ReloadPackages::__anon7d20a4f50502(UObject* PotentialReferencer)
```

Лямбда AST · строки 746–764

```
745 Захват лямбды — [&PotentialReferencers]
749 Объявляет — UClass* AsClass = Cast<UClass>(PotentialReferencer);
750 Если (!AsClass)
752   Записывает в AsClass значение PotentialReferencer->GetTypedOuter<UClass>()
755 Если (AsClass)
757   Если (AsClass->HasAnyClassFlags(CLASS_NewerVersionExists) || AsClass->HasAnyFlags(RF_NewerVersionExists))
760     Завершает вызов без значения
763 Вызывает PotentialReferencers.Add(PotentialReferencer)
```

<a id="sym-1245173"></a>

## ReloadPackages::__anon7d20a4f50602

Source/Runtime/CoreUObject/Private/UObject/PackageReload.cpp, строка 830 · function

```
ReloadPackages::__anon7d20a4f50602(UObject* InPackageObj)
```

Лямбда AST · строки 830–836

```
829 Захват лямбды — [&DirtyPackages]
831 Объявляет — UPackage* Package = CastChecked<UPackage>(InPackageObj);
832 Если (Package->IsDirty() && !DirtyPackages.Contains(Package->GetFName()))
834   Вызывает Package->SetDirtyFlag(false)
```

<a id="sym-1245174"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogPackageRelocation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1245175"></a>

## UE::Package::Relocation::Private::ShouldApplyRelocation

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 25 · function

```
bool UE::Package::Relocation::Private::ShouldApplyRelocation(const FPackageFileSummary & PackageSummary,FStringView LoadedPackageName,FPackageRelocationContext & OutPackageRelocationContext)
```

AST · строки 25–63

```
27 Записывает в OutPackageRelocationContext.CurrentPackagePath значение FPathViews::GetPath(LoadedPackageName)
28 Записывает в OutPackageRelocationContext.OriginalPackagePath значение FPathViews::GetPath(PackageSummary.PackageName)
30 Если (OutPackageRelocationContext.CurrentPackagePath == OutPackageRelocationContext.OriginalPackagePath)
33   Возвращает false
36 Выбор ветви — switch (CVarRelocationMode.GetValueOnAnyThread())
38   Ветка 1
39     Если (PackageSummary.GetFileVersionUE() < EUnrealEngineObjectUE5Version::ADD_SOFTOBJECTPATH_LIST)
41       Возвращает false
43     Выходит из ближайшего цикла или switch — break;
45   Ветка default
46     Возвращает false
49 Объявляет — bool bHasClassesPrefix = false;
50 Объявляет — FStringView MountPointName = FPathViews::GetMountPointNameFromPath(OutPackageRelocationContext.OriginalPackagePath, &bHasClassesPrefix);
51 Если (MountPointName.IsEmpty() || bHasClassesPrefix)
53   Возвращает false
60 Записывает в OutPackageRelocationContext.OriginalPackageMount значение FStringView(OutPackageRelocationContext.OriginalPackagePath.GetData(), MountPointName.Len() + 2)
62 Возвращает true
```

<a id="sym-1245176"></a>

## UE::Package::Relocation::Private::TryRelocateReference

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 65 · function

```
bool UE::Package::Relocation::Private::TryRelocateReference(const FPackageRelocationContext & InPackageRelocationContext,FStringView InPackageNameToRelocate,FStringBuilderBase & OutNewLocation)
```

AST · строки 65–128

```
68 Если (!InPackageNameToRelocate.StartsWith(InPackageRelocationContext.OriginalPackageMount))
70   Возвращает false
74 Объявляет — const UE::String::EParseTokensOptions ParseOptions = UE::String::EParseTokensOptions::SkipEmpty;
76 Объявляет — int32 FolderUpCount = 0;
77 Объявляет — TArray<FStringView, TInlineAllocator<16>> ToAppend;
79 Объявляет — const FStringView PackagePathToRelocateWithoutMountPoint = InPackageNameToRelocate.RightChop(InPackageRelocationContext.OriginalPackageMount.Len());
80 Объявляет — TArray<FStringView, TInlineAllocator<16>> PackageNameArrayBuffer;
81 Вызывает UE::String::ParseTokens(PackagePathToRelocateWithoutMountPoint, TEXTVIEW("/"), PackageNameArrayBuffer, ParseOptions)
83 Объявляет — const FStringView OriginalPackagePathWithoutMountPoint = InPackageRelocationContext.OriginalPackagePath.RightChop(InPackageRelocationContext.OriginalPackageMount.Len());
84 Объявляет — TArray<FStringView, TInlineAllocator<16>> OriginalPackagePathArrayBuffer;
85 Вызывает UE::String::ParseTokens(OriginalPackagePathWithoutMountPoint, TEXTVIEW("/"), OriginalPackagePathArrayBuffer, ParseOptions)
88 Объявляет — int32 IdenticalDepth = 0;
89 Цикл с условием — while (IdenticalDepth < PackageNameArrayBuffer.Num() && IdenticalDepth < OriginalPackagePathArrayBuffer.Num() && PackageNameArrayBuffer[IdenticalDepth] == OriginalPackagePathArrayBuffer[IdenticalDepth])
91   Операция — ++IdenticalDepth
94 Записывает в FolderUpCount значение OriginalPackagePathArrayBuffer.Num() - IdenticalDepth
96 Вызывает ToAppend.Reserve(PackageNameArrayBuffer.Num() - IdenticalDepth)
97 Цикл — for (int32 Index = IdenticalDepth; Index < PackageNameArrayBuffer.Num(); ++Index)
99   Вызывает ToAppend.Add(MoveTemp(PackageNameArrayBuffer[Index]))
103 Объявляет — TArray<FStringView, TInlineAllocator<16>> CurrentPackageNameArrayBuffer;
104 Вызывает UE::String::ParseTokens(InPackageRelocationContext.CurrentPackagePath, TEXTVIEW("/"), CurrentPackageNameArrayBuffer, ParseOptions)
106 Вызывает OutNewLocation.Reset()
108 Если (CurrentPackageNameArrayBuffer.Num() <= FolderUpCount)
111   Возвращает true
115 Цикл — for (int32 Index = 0; Index < CurrentPackageNameArrayBuffer.Num() - FolderUpCount; ++Index)
117   Вызывает OutNewLocation.AppendChar(TEXT('/'))
118   Вызывает OutNewLocation.Append(CurrentPackageNameArrayBuffer[Index])
121 Цикл — for (int32 Index = 0; Index < ToAppend.Num(); ++Index)
123   Вызывает OutNewLocation.AppendChar(TEXT('/'))
124   Вызывает OutNewLocation.Append(ToAppend[Index])
127 Возвращает true
```

<a id="sym-1245177"></a>

## UE::Package::Relocation::Private::ApplyRelocationToObjectImportMap

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 130 · function

```
void UE::Package::Relocation::Private::ApplyRelocationToObjectImportMap(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FObjectImport> ImportMapView)
```

AST · строки 130–147

```
132 Перебор — for (FObjectImport& Import : ImportMapView)
134   Если (!Import.OuterIndex.IsNull())
136     Переходит к следующей итерации — continue;
140   Объявляет — FNameBuilder ImportPackageName(Import.ObjectName);
141   Объявляет — FNameBuilder RelocatedPackageName;
142   Если (TryRelocateReference(InPackageRelocationContext, ImportPackageName.ToView(), RelocatedPackageName))
144     Записывает в Import.ObjectName значение *RelocatedPackageName
```

<a id="sym-1245178"></a>

## UE::Package::Relocation::Private::ApplyRelocationToSoftObjectArray

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 149 · function

```
void UE::Package::Relocation::Private::ApplyRelocationToSoftObjectArray(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FSoftObjectPath> SoftObjectPaths)
```

AST · строки 149–168

```
151 Перебор — for (FSoftObjectPath& SoftObjectPath : SoftObjectPaths)
153   Объявляет — FNameBuilder PackageName(SoftObjectPath.GetAssetPath().GetPackageName());
154   Объявляет — FNameBuilder RelocatedPackageName;
155   Если (TryRelocateReference(InPackageRelocationContext, PackageName.ToView(), RelocatedPackageName))
157     Если (RelocatedPackageName.Len() != 0)
159       Объявляет — FTopLevelAssetPath AssetPath = SoftObjectPath.GetAssetPath();
160       Вызывает SoftObjectPath.SetPath(FTopLevelAssetPath(FName(*RelocatedPackageName), AssetPath.GetAssetName()))
162     Иначе
164       Вызывает SoftObjectPath.Reset()
```

<a id="sym-1245179"></a>

## UE::Package::Relocation::Private::ApplyRelocationToNameArray

Source/Runtime/CoreUObject/Private/UObject/PackageRelocation.cpp, строка 170 · function

```
void UE::Package::Relocation::Private::ApplyRelocationToNameArray(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FName> PackageNames)
```

AST · строки 170–181

```
172 Перебор — for (FName& PackageName : PackageNames)
174   Объявляет — FNameBuilder Package(PackageName);
175   Объявляет — FNameBuilder RelocatedPackageName;
176   Если (TryRelocateReference(InPackageRelocationContext, Package.ToView(), RelocatedPackageName))
178     Записывает в PackageName значение *RelocatedPackageName
```

<a id="sym-1245180"></a>

## UE::CreatePackageResourceChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 19 · function

```
FIoChunkId UE::CreatePackageResourceChunkId(const FName & PackageName,EPackageSegment Segment,const FBulkDataCookedIndex & CookedIndex,bool bExternalResource)
```

AST · строки 19–36

```
21 Объявляет — const int32 Index = PackageName.GetComparisonIndex().ToUnstableInt();
22 Объявляет — const int32 Number = PackageName.GetNumber();
24 Объявляет — uint8 Id[12] = {0};
25 Вызывает FMemory::Memcpy(Id, &Index, sizeof(int32))
26 Вызывает FMemory::Memcpy(Id + sizeof(int32), &Number, sizeof(int32))
27 Записывает в Id[CookedIndexByteIdx] значение CookedIndex.GetValue()
28 Записывает в Id[9] значение uint8(Segment)
29 Записывает в Id[10] значение uint8(bExternalResource)
30 Записывает в Id[11] значение uint8(EIoChunkType::PackageResource)
32 Объявляет — FIoChunkId ChunkId;
33 Вызывает ChunkId.Set(Id, sizeof(Id))
35 Возвращает ChunkId
```

<a id="sym-1245181"></a>

## UE::TryGetPackageNameFromChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 38 · function

```
bool UE::TryGetPackageNameFromChunkId(const FIoChunkId & ChunkId,FName & OutPackageName,EPackageSegment & OutSegment,bool & bOutExternal)
```

AST · строки 38–54

```
40 Если (ChunkId.GetChunkType() != EIoChunkType::PackageResource)
42   Возвращает false
45 Объявляет — const uint8* Id = ChunkId.GetData();
46 Объявляет — const int32 NameIndex = *reinterpret_cast<const int32*>(Id);
47 Объявляет — const int32 NameNumber = *reinterpret_cast<const int32*>(Id + sizeof(int32));
49 Записывает в OutPackageName значение FName::CreateFromDisplayId(FNameEntryId::FromUnstableInt(NameIndex), NameNumber)
50 Записывает в OutSegment значение static_cast<EPackageSegment>(Id[9])
51 Записывает в bOutExternal значение static_cast<bool>(Id[10])
53 Возвращает true
```

<a id="sym-1245182"></a>

## UE::TryGetPackagePathFromChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 56 · function

```
bool UE::TryGetPackagePathFromChunkId(const FIoChunkId & ChunkId,FPackagePath & OutPath,EPackageSegment & OutSegment,bool & bExternal)
```

AST · строки 56–65

```
58 Объявляет — FName PackageName;
59 Если (TryGetPackageNameFromChunkId(ChunkId, PackageName, OutSegment, bExternal))
61   Возвращает FPackagePath::TryFromPackageName(PackageName, OutPath)
64 Возвращает false
```

<a id="sym-1245183"></a>

## UE::TryGetPackagePathFromChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 67 · function

```
bool UE::TryGetPackagePathFromChunkId(const FIoChunkId & ChunkId,FPackagePath & OutPath,EPackageSegment & OutSegment,bool & bExternal,FBulkDataCookedIndex & OutCookedIndex)
```

AST · строки 67–77

```
69 Объявляет — FName PackageName;
70 Если (TryGetPackageNameFromChunkId(ChunkId, PackageName, OutSegment, bExternal))
72   Записывает в OutCookedIndex значение FBulkDataCookedIndex(ChunkId.GetData()[CookedIndexByteIdx])
73   Возвращает FPackagePath::TryFromPackageName(PackageName, OutPath)
76 Возвращает false
```

<a id="sym-1245184"></a>

## UE::ConvertToAsyncIoPriority

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 79 · function

```
EAsyncIOPriorityAndFlags UE::ConvertToAsyncIoPriority(const int32 IoDispatcherProperty)
```

AST · строки 79–107

```
81 Если (IoDispatcherProperty < IoDispatcherPriority_Low)
83   Возвращает AIOP_MIN
86 Если (IoDispatcherProperty < (IoDispatcherPriority_Medium - 1))
88   Возвращает AIOP_Low
91 Если (IoDispatcherProperty < IoDispatcherPriority_Medium)
93   Возвращает AIOP_BelowNormal
96 Если (IoDispatcherProperty < IoDispatcherPriority_High)
98   Возвращает AIOP_Normal
101 Если (IoDispatcherProperty < IoDispatcherPriority_Max)
103   Возвращает AIOP_High
106 Возвращает AIOP_CriticalPath
```

<a id="sym-1245185"></a>

## UE::FPackageResourceIoBackend::FPendingRequests::Add

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 121 · function

```
void UE::FPackageResourceIoBackend::FPendingRequests::Add(FIoRequestImpl * Request,TUniquePtr<IAsyncReadFileHandle> && FileHandle,TFunction<IAsyncReadRequest * (IAsyncReadFileHandle &)> && MakeReadRequest)
```

AST · строки 121–127

```
123 Объявляет — FScopeLock _(&CriticalSection);
124 Объявляет — FHandles& Handles = Lookup.Add(Request);
125 Записывает в Handles.FileHandle значение MoveTemp(FileHandle)
126 Вызывает Handles.RequestHandle.Reset(MakeReadRequest(*Handles.FileHandle))
```

<a id="sym-1245186"></a>

## UE::FPackageResourceIoBackend::FPendingRequests::Remove

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 129 · function

```
void UE::FPackageResourceIoBackend::FPendingRequests::Remove(FIoRequestImpl * Request)
```

AST · строки 129–140

```
131 Объявляет — FScopeLock _(&CriticalSection);
133 Если (FHandles* Handles = Lookup.Find(Request))
135   Вызывает Handles->RequestHandle->WaitCompletion()
136   Вызывает Handles->RequestHandle.Reset()
138   Вызывает Lookup.Remove(Request)
```

<a id="sym-1245187"></a>

## UE::FPackageResourceIoBackend::FPendingRequests::Cancel

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 142 · function

```
void UE::FPackageResourceIoBackend::FPendingRequests::Cancel(FIoRequestImpl * Request)
```

AST · строки 142–149

```
144 Объявляет — FScopeLock _(&CriticalSection);
145 Если (FHandles* Handles = Lookup.Find(Request))
147   Вызывает Handles->RequestHandle->Cancel()
```

<a id="sym-1245188"></a>

## UE::FPackageResourceIoBackend::FCompletedRequests::Enqueue

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 159 · function

```
void UE::FPackageResourceIoBackend::FCompletedRequests::Enqueue(FIoRequestImpl * Request)
```

AST · строки 159–172

```
161 Объявляет — FScopeLock _(&CriticalSection);
163 Если (Tail)
165   Записывает в Tail->NextRequest значение Request
167 Иначе
169   Записывает в Head значение Request
171 Записывает в Tail значение Request
```

<a id="sym-1245189"></a>

## UE::FPackageResourceIoBackend::FCompletedRequests::Dequeue

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 174 · function

```
FIoRequestImpl * UE::FPackageResourceIoBackend::FCompletedRequests::Dequeue()
```

AST · строки 174–182

```
176 Объявляет — FScopeLock _(&CriticalSection);
178 Объявляет — FIoRequestImpl* Completed = Head;
179 Записывает в Head значение Tail = nullptr
181 Возвращает Completed
```

<a id="sym-1245190"></a>

## UE::FPackageResourceIoBackend::FPackageResourceIoBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 191 · prototype

```
UE::FPackageResourceIoBackend::FPackageResourceIoBackend(IPackageResourceManager & Mgr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245202)

<a id="sym-1245191"></a>

## UE::FPackageResourceIoBackend::~FPackageResourceIoBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 192 · prototype

```
UE::FPackageResourceIoBackend::~FPackageResourceIoBackend()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245203)

<a id="sym-1245192"></a>

## UE::FPackageResourceIoBackend::Initialize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 194 · prototype

```
void UE::FPackageResourceIoBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245204)

<a id="sym-1245193"></a>

## UE::FPackageResourceIoBackend::ResolveIoRequests

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 195 · prototype

```
void UE::FPackageResourceIoBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245208)

<a id="sym-1245194"></a>

## UE::FPackageResourceIoBackend::CancelIoRequest

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 196 · prototype

```
void UE::FPackageResourceIoBackend::CancelIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245209)

<a id="sym-1245195"></a>

## UE::FPackageResourceIoBackend::UpdatePriorityForIoRequest

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 197 · function

```
void UE::FPackageResourceIoBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1245196"></a>

## UE::FPackageResourceIoBackend::DoesChunkExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 198 · prototype

```
bool UE::FPackageResourceIoBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245210)

<a id="sym-1245197"></a>

## UE::FPackageResourceIoBackend::GetSizeForChunk

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 199 · prototype

```
TIoStatusOr<uint64> UE::FPackageResourceIoBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245211)

<a id="sym-1245198"></a>

## UE::FPackageResourceIoBackend::GetCompletedIoRequests

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 200 · prototype

```
FIoRequestImpl * UE::FPackageResourceIoBackend::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245212)

<a id="sym-1245199"></a>

## UE::FPackageResourceIoBackend::OpenMapped

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 201 · prototype

```
TIoStatusOr<FIoMappedRegion> UE::FPackageResourceIoBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245213)

<a id="sym-1245200"></a>

## UE::FPackageResourceIoBackend::GetName

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 202 · prototype

```
const TCHAR * UE::FPackageResourceIoBackend::GetName() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245214)

<a id="sym-1245201"></a>

## UE::FPackageResourceIoBackend::Resolve

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 204 · prototype

```
bool UE::FPackageResourceIoBackend::Resolve(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245205)

<a id="sym-1245202"></a>

## UE::FPackageResourceIoBackend::FPackageResourceIoBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 212 · function

```
UE::FPackageResourceIoBackend::FPackageResourceIoBackend(IPackageResourceManager & Mgr)
```

AST · строки 212–215

```
213 Инициализирует — : ResourceMgr(Mgr)
214 Пустое тело функции.
```

<a id="sym-1245203"></a>

## UE::FPackageResourceIoBackend::~FPackageResourceIoBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 217 · function

```
UE::FPackageResourceIoBackend::~FPackageResourceIoBackend()
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-1245204"></a>

## UE::FPackageResourceIoBackend::Initialize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 221 · function

```
void UE::FPackageResourceIoBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

Выполняет присваивание BackendContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в BackendContext значение Context
```

<a id="sym-1245205"></a>

## UE::FPackageResourceIoBackend::Resolve

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 226 · function

```
bool UE::FPackageResourceIoBackend::Resolve(FIoRequestImpl * Request)
```

AST · строки 226–304

```
228 Объявляет — const FIoChunkId& ChunkId = Request->ChunkId;
230 Объявляет — FPackagePath Path;
231 Объявляет — EPackageSegment Segment;
232 Объявляет — bool bExternalResource = false;
233 Объявляет — FBulkDataCookedIndex CookedIndex;
235 Если (TryGetPackagePathFromChunkId(ChunkId, Path, Segment, bExternalResource, CookedIndex) == false)
237   Возвращает false
240 Вызывает checkf(!bExternalResource || CookedIndex.IsDefault(), TEXT("Cannot use 'CookedIndices' with packages in the workspace domain"))
242 Объявляет — TUniquePtr<IAsyncReadFileHandle> FileHandle = bExternalResource ? ResourceMgr.OpenAsyncReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, Path.GetPackageName()).Handle : ResourceMgr.OpenAsyncReadPackage(Path, CookedIndex, Segment).Handle;
246 Если (FileHandle.IsValid() == false)
248   Возвращает false
251 Если (Request->Options.GetSize() == 0)
253   Объявляет — void* UserSuppliedMemory = Request->Options.GetTargetVa();
255   Объявляет — FIoBuffer Buffer = UserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, UserSuppliedMemory, 0) : FIoBuffer(0);
258   Вызывает Request->SetResult(Buffer)
260   Вызывает CompletedRequests.Enqueue(Request)
261   Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
263   Возвращает true
266 Вызывает PendingRequests.Add(Request, MoveTemp(FileHandle), [this, Request](IAsyncReadFileHandle& FileHandle) { FAsyncFileCallBack Callback = [this, Request](bool bWasCancelled, IAsyncReadRequest* FileReadRequest) { if (uint8* Data = FileReadRequest->GetReadResults()) { const bool bUserSuppliedMemory = Request->Options.GetTargetVa() != nullptr; FIoBuffer Buffer = bUserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, Data, Request->Options.GetSize()) : FIoBuffer(FIoBuffer::AssumeOwnership, Data, Request->Options.GetSize()); Request->SetResult(Buffer); TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Request->Options.GetSize()); } else { Request->SetFailed(); TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request); } CompletedRequests.Enqueue(Request); BackendContext->WakeUpDispatcherThreadDelegate.Execute(); }; const FIoReadOptions& Options = Request->Options; const EAsyncIOPriorityAndFlags AsyncIoPriority = ConvertToAsyncIoPriority(Request->Priority); TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, this); return FileHandle.ReadRequest( Options.GetOffset(), Options.GetSize(), AsyncIoPriority, &Callback, (uint8*)Options.GetTargetVa()); })
303 Возвращает true
```

<a id="sym-1245206"></a>

## UE::FPackageResourceIoBackend::Resolve::__anoncb87fd6d0102

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 267 · function

```
UE::FPackageResourceIoBackend::Resolve::__anoncb87fd6d0102(IAsyncReadFileHandle& FileHandle)
```

Лямбда AST · строки 267–301

```
266 Захват лямбды — [this, Request]
268 Объявляет — FAsyncFileCallBack Callback = [this, Request](bool bWasCancelled, IAsyncReadRequest* FileReadRequest) { if (uint8* Data = FileReadRequest->GetReadResults()) { const bool bUserSuppliedMemory = Request->Options.GetTargetVa() != nullptr; FIoBuffer Buffer = bUserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, Data, Request->Options.GetSize()) : FIoBuffer(FIoBuffer::AssumeOwnership, Data, Request->Options.GetSize()); Request->SetResult(Buffer); TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Request->Options.GetSize()); } else { Request->SetFailed(); TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request); } CompletedRequests.Enqueue(Request); BackendContext->WakeUpDispatcherThreadDelegate.Execute(); };
291 Объявляет — const FIoReadOptions& Options = Request->Options;
292 Объявляет — const EAsyncIOPriorityAndFlags AsyncIoPriority = ConvertToAsyncIoPriority(Request->Priority);
294 Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, this)
295 Возвращает FileHandle.ReadRequest( Options.GetOffset(), Options.GetSize(), AsyncIoPriority, &Callback, (uint8*)Options.GetTargetVa())
```

<a id="sym-1245207"></a>

## UE::FPackageResourceIoBackend::Resolve::__anoncb87fd6d0102::__anoncb87fd6d0202

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 269 · function

```
UE::FPackageResourceIoBackend::Resolve::__anoncb87fd6d0102::__anoncb87fd6d0202(bool bWasCancelled, IAsyncReadRequest* FileReadRequest)
```

Лямбда AST · строки 269–289

```
268 Захват лямбды — [this, Request]
270 Если (uint8* Data = FileReadRequest->GetReadResults())
272   Объявляет — const bool bUserSuppliedMemory = Request->Options.GetTargetVa() != nullptr;
274   Объявляет — FIoBuffer Buffer = bUserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, Data, Request->Options.GetSize()) : FIoBuffer(FIoBuffer::AssumeOwnership, Data, Request->Options.GetSize());
278   Вызывает Request->SetResult(Buffer)
279   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Request->Options.GetSize())
281 Иначе
283   Вызывает Request->SetFailed()
284   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request)
287 Вызывает CompletedRequests.Enqueue(Request)
288 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1245208"></a>

## UE::FPackageResourceIoBackend::ResolveIoRequests

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 306 · function

```
void UE::FPackageResourceIoBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 306–315

```
308 Цикл с условием — while (FIoRequestImpl* Request = Requests.PopHead())
310   Если (Resolve(Request) == false)
312     Вызывает OutUnresolved.AddTail(Request)
```

<a id="sym-1245209"></a>

## UE::FPackageResourceIoBackend::CancelIoRequest

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 317 · function

```
void UE::FPackageResourceIoBackend::CancelIoRequest(FIoRequestImpl * Request)
```

Передаёт управление PendingRequests.Cancel с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает PendingRequests.Cancel(Request)
```

<a id="sym-1245210"></a>

## UE::FPackageResourceIoBackend::DoesChunkExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 322 · function

```
bool UE::FPackageResourceIoBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 322–336

```
324 Объявляет — FPackagePath Path;
325 Объявляет — EPackageSegment Segment;
326 Объявляет — bool bExternalResource = false;
327 Объявляет — FBulkDataCookedIndex CookedIndex;
329 Если (TryGetPackagePathFromChunkId(ChunkId, Path, Segment, bExternalResource, CookedIndex) == false)
331   Возвращает false
335 Возвращает ResourceMgr.DoesPackageExist(Path, CookedIndex, Segment)
```

<a id="sym-1245211"></a>

## UE::FPackageResourceIoBackend::GetSizeForChunk

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 338 · function

```
TIoStatusOr<uint64> UE::FPackageResourceIoBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 338–357

```
340 Объявляет — FPackagePath Path;
341 Объявляет — EPackageSegment Segment;
342 Объявляет — bool bExternalResource = false;
343 Объявляет — FBulkDataCookedIndex CookedIndex;
345 Если (TryGetPackagePathFromChunkId(ChunkId, Path, Segment, bExternalResource, CookedIndex) == false)
347   Возвращает FIoStatus(EIoErrorCode::NotFound)
351 Если (int64 FileSize = ResourceMgr.FileSize(Path, CookedIndex, Segment); FileSize > 0)
353   Возвращает static_cast<uint64>(FileSize)
356 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1245212"></a>

## UE::FPackageResourceIoBackend::GetCompletedIoRequests

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 359 · function

```
FIoRequestImpl * UE::FPackageResourceIoBackend::GetCompletedIoRequests()
```

AST · строки 359–369

```
361 Объявляет — FIoRequestImpl* Requests = CompletedRequests.Dequeue();
363 Цикл — for (FIoRequestImpl* It = Requests; It != nullptr; It = It->NextRequest)
365   Вызывает PendingRequests.Remove(It)
368 Возвращает Requests
```

<a id="sym-1245213"></a>

## UE::FPackageResourceIoBackend::OpenMapped

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 371 · function

```
TIoStatusOr<FIoMappedRegion> UE::FPackageResourceIoBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

AST · строки 371–397

```
373 Объявляет — FPackagePath Path;
374 Объявляет — EPackageSegment Segment;
375 Объявляет — bool bExternalResource = false;
376 Объявляет — FBulkDataCookedIndex ChunkGroup;
378 Если (TryGetPackagePathFromChunkId(ChunkId, Path, Segment, bExternalResource, ChunkGroup) == false)
380   Возвращает FIoStatus(EIoErrorCode::NotFound)
383 Объявляет — TUniquePtr<IMappedFileHandle> FileHandle(ResourceMgr.OpenMappedHandleToPackage(Path));
385 Если (FileHandle.IsValid())
387   Объявляет — TUniquePtr<IMappedFileRegion> MappedRegion( FileHandle->MapRegion(static_cast<int64>(Options.GetOffset()), static_cast<int64>(Options.GetSize())));
390   Если (MappedRegion.IsValid())
392     Возвращает FIoMappedRegion { FileHandle.Release(), MappedRegion.Release() }
396 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1245214"></a>

## UE::FPackageResourceIoBackend::GetName

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 399 · function

```
const TCHAR * UE::FPackageResourceIoBackend::GetName() const
```

Возвращает результат TEXT с аргументами "PackageResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает TEXT("PackageResource")
```

<a id="sym-1245215"></a>

## UE::MakePackageResourceIoDispatcherBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.cpp, строка 404 · function

```
TSharedRef<IIoDispatcherBackend> UE::MakePackageResourceIoDispatcherBackend(IPackageResourceManager & Mgr)
```

AST · строки 404–407

```
406 Возвращает MakeShared<FPackageResourceIoBackend>(Mgr)
```

<a id="sym-1245216"></a>

## UE::MakePackageResourceIoDispatcherBackend

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.h, строка 16 · prototype

```
TSharedRef<IIoDispatcherBackend> UE::MakePackageResourceIoDispatcherBackend(IPackageResourceManager & Mgr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245215)

<a id="sym-1245217"></a>

## UE::CreatePackageResourceChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.h, строка 18 · prototype

```
FIoChunkId UE::CreatePackageResourceChunkId(const FName & PackageName,EPackageSegment Segment,const FBulkDataCookedIndex & CookedIndex,bool bExternalResource)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245180)

<a id="sym-1245218"></a>

## UE::TryGetPackageNameFromChunkId

Source/Runtime/CoreUObject/Private/UObject/PackageResourceIoDispatcherBackend.h, строка 20 · prototype

```
bool UE::TryGetPackageNameFromChunkId(const FIoChunkId & ChunkId,FName & OutPackageName,EPackageSegment & OutSegment,bool & bOutExternal)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245181)

<a id="sym-1245219"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogPackageResourceManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1245220"></a>

## IPackageResourceManager::Get

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 24 · function

```
IPackageResourceManager & IPackageResourceManager::Get()
```

Границы Ctags · строки 24–28

```
26 Вызывает check(GPackageResourceManager)
27 Возвращает *GPackageResourceManager
```

<a id="sym-1245221"></a>

## IPackageResourceManager::GetSetPackageResourceManagerDelegate

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 30 · function

```
FSetPackageResourceManager & IPackageResourceManager::GetSetPackageResourceManagerDelegate()
```

Границы Ctags · строки 30–33

```
32 Возвращает GSetPackageResourceManagerDelegate
```

<a id="sym-1245222"></a>

## IPackageResourceManager::GetOnClearPackageResourceManagerDelegate

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 35 · function

```
FOnClearPackageResourceManager & IPackageResourceManager::GetOnClearPackageResourceManagerDelegate()
```

Границы Ctags · строки 35–38

```
37 Возвращает GOnClearPackageResourceManagerDelegate
```

<a id="sym-1245223"></a>

## IPackageResourceManager::Initialize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 40 · function

```
void IPackageResourceManager::Initialize()
```

AST · строки 40–60

```
42 Объявляет — FSetPackageResourceManager& SetManagerDelegate = GetSetPackageResourceManagerDelegate();
43 Если (SetManagerDelegate.IsBound())
46   Записывает в GPackageResourceManager значение SetManagerDelegate.Execute()
50 Если (!GPackageResourceManager)
52   Записывает в GPackageResourceManager значение MakePackageResourceManagerFile()
55 Если (FIoDispatcher::IsInitialized())
57   Объявляет — TSharedRef<IIoDispatcherBackend> Backend = UE::MakePackageResourceIoDispatcherBackend(*GPackageResourceManager);
58   Вызывает FIoDispatcher::Get().Mount(Backend)
```

<a id="sym-1245224"></a>

## IPackageResourceManager::Shutdown

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 62 · function

```
void IPackageResourceManager::Shutdown()
```

AST · строки 62–68

```
64 Операция — delete GPackageResourceManager
65 Записывает в GPackageResourceManager значение nullptr
66 Объявляет — FOnClearPackageResourceManager& OnClearManagerDelegate = GetOnClearPackageResourceManagerDelegate();
67 Вызывает OnClearManagerDelegate.Broadcast()
```

<a id="sym-1245225"></a>

## IPackageResourceManager::DoesPackageExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 70 · function

```
bool IPackageResourceManager::DoesPackageExist(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath)
```

Возвращает результат DoesPackageExist с аргументами PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает DoesPackageExist(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath)
```

<a id="sym-1245226"></a>

## IPackageResourceManager::FileSize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 75 · function

```
int64 IPackageResourceManager::FileSize(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath)
```

Возвращает результат FileSize с аргументами PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FileSize(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath)
```

<a id="sym-1245227"></a>

## IPackageResourceManager::OpenReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 80 · function

```
FOpenPackageResult IPackageResourceManager::OpenReadPackage(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath)
```

Возвращает результат OpenReadPackage с аргументами PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает OpenReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, OutUpdatedPath)
```

<a id="sym-1245228"></a>

## IPackageResourceManager::OpenAsyncReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 85 · function

```
FOpenAsyncPackageResult IPackageResourceManager::OpenAsyncReadPackage(const FPackagePath & PackagePath)
```

Возвращает результат OpenAsyncReadPackage с аргументами PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает OpenAsyncReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header)
```

<a id="sym-1245229"></a>

## IPackageResourceManager::OpenMappedHandleToPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 90 · function

```
IMappedFileHandle * IPackageResourceManager::OpenMappedHandleToPackage(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath)
```

Возвращает результат OpenMappedHandleToPackage с аргументами PackagePath, EPackageSegment::Header, OutUpdatedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает OpenMappedHandleToPackage(PackagePath, EPackageSegment::Header, OutUpdatedPath)
```

<a id="sym-1245230"></a>

## IPackageResourceManager::FindPackagesRecursive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 95 · function

```
void IPackageResourceManager::FindPackagesRecursive(TArray<FPackagePath> & OutPackages,FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FStringView BasenameWildcard)
```

AST · строки 95–108

```
98 Объявляет — TArray<TPair<FPackagePath, EPackageSegment>> PackageSegments;
99 Вызывает FindPackagesRecursive(PackageSegments, PackageMount, FileMount, RootRelPath, BasenameWildcard)
100 Вызывает OutPackages.Reserve(PackageSegments.Num())
101 Перебор — for (const TPair<FPackagePath, EPackageSegment>& PackageSegment : PackageSegments)
103   Если (PackageSegment.Get<1>() == EPackageSegment::Header)
105     Вызывает OutPackages.Add(PackageSegment.Get<0>())
```

<a id="sym-1245231"></a>

## IPackageResourceManager::IteratePackagesInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 110 · function

```
void IPackageResourceManager::IteratePackagesInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackagePathVisitor Callback)
```

AST · строки 110–122

```
113 Вызывает IteratePackagesInPath(PackageMount, FileMount, RootRelPath, [&Callback](const FPackagePath& PackagePath, EPackageSegment Segment) -> bool { if (Segment != EPackageSegment::Header) { return true; } return Callback(PackagePath); })
```

<a id="sym-1245232"></a>

## IPackageResourceManager::IteratePackagesInPath::__anonbe66e1e10202

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 115 · function

```
bool IPackageResourceManager::IteratePackagesInPath::__anonbe66e1e10202(const FPackagePath& PackagePath, EPackageSegment Segment)
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [&Callback]
116 Если (Segment != EPackageSegment::Header)
118   Возвращает true
120 Возвращает Callback(PackagePath)
```

<a id="sym-1245233"></a>

## IPackageResourceManager::IteratePackagesInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 124 · function

```
void IPackageResourceManager::IteratePackagesInLocalOnlyDirectory(FStringView RootDir,FPackagePathVisitor Callback)
```

AST · строки 124–135

```
126 Вызывает IteratePackagesInLocalOnlyDirectory(RootDir, [&Callback](const FPackagePath& PackagePath, EPackageSegment Segment) -> bool { if (Segment != EPackageSegment::Header) { return true; } return Callback(PackagePath); })
```

<a id="sym-1245234"></a>

## IPackageResourceManager::IteratePackagesInLocalOnlyDirectory::__anonbe66e1e10302

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 128 · function

```
bool IPackageResourceManager::IteratePackagesInLocalOnlyDirectory::__anonbe66e1e10302(const FPackagePath& PackagePath, EPackageSegment Segment)
```

Лямбда AST · строки 128–134

```
127 Захват лямбды — [&Callback]
129 Если (Segment != EPackageSegment::Header)
131   Возвращает true
133 Возвращает Callback(PackagePath)
```

<a id="sym-1245235"></a>

## IPackageResourceManager::IteratePackagesStatInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 137 · function

```
void IPackageResourceManager::IteratePackagesStatInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackagePathStatVisitor Callback)
```

AST · строки 137–149

```
140 Вызывает IteratePackagesStatInPath(PackageMount, FileMount, RootRelPath, [&Callback](const FPackagePath& PackagePath, EPackageSegment Segment, const FFileStatData& StatData) -> bool { if (Segment != EPackageSegment::Header) { return true; } return Callback(PackagePath, StatData); })
```

<a id="sym-1245236"></a>

## IPackageResourceManager::IteratePackagesStatInPath::__anonbe66e1e10402

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 142 · function

```
bool IPackageResourceManager::IteratePackagesStatInPath::__anonbe66e1e10402(const FPackagePath& PackagePath, EPackageSegment Segment, const FFileStatData& StatData)
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [&Callback]
143 Если (Segment != EPackageSegment::Header)
145   Возвращает true
147 Возвращает Callback(PackagePath, StatData)
```

<a id="sym-1245237"></a>

## IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 161 · function

```
void IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory(FStringView RootDir,FPackagePathStatVisitor Callback)
```

AST · строки 161–172

```
163 Вызывает IteratePackagesStatInLocalOnlyDirectory(RootDir, [&Callback](const FPackagePath& PackagePath, EPackageSegment Segment, const FFileStatData& StatData) -> bool { if (Segment != EPackageSegment::Header) { return true; } return Callback(PackagePath, StatData); })
```

<a id="sym-1245238"></a>

## IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory::__anonbe66e1e10502

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 165 · function

```
bool IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory::__anonbe66e1e10502(const FPackagePath& PackagePath, EPackageSegment Segment, const FFileStatData& StatData)
```

Лямбда AST · строки 165–171

```
164 Захват лямбды — [&Callback]
166 Если (Segment != EPackageSegment::Header)
168   Возвращает true
170 Возвращает Callback(PackagePath, StatData)
```

<a id="sym-1245239"></a>

## IPackageResourceManager::TryRegisterPreloadableArchive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 178 · function

```
bool IPackageResourceManager::TryRegisterPreloadableArchive(const FPackagePath & PackagePath,const TSharedPtr<FPreloadableArchive> & PreloadableArchive,const FOpenPackageResult & OpenResult)
```

AST · строки 178–209

```
181 Объявляет — const FName PackageName = PackagePath.GetPackageFName();
182 Если (PackageName.IsNone())
184   Возвращает false
186 Вызывает check(PreloadableArchive.IsValid())
187 Объявляет — FScopeLock ScopeLock(&PreloadedPathsLock);
188 Объявляет — TPair<TSharedPtr<FPreloadableArchive>, FOpenPackageResult>& ExistingData = PreloadedPaths.FindOrAdd(PackageName);
189 Объявляет — TSharedPtr<FPreloadableArchive>& ExistingArchive = ExistingData.Get<0>();
190 Объявляет — FOpenPackageResult& ExistingResult = ExistingData.Get<1>();
191 Если (ExistingArchive)
193   Если (ExistingArchive.Get() == PreloadableArchive.Get())
195     Вызывает check(ExistingResult.Format == OpenResult.Format && ExistingResult.bNeedsEngineVersionChecks == OpenResult.bNeedsEngineVersionChecks)
196     Возвращает true
198   Иначе
200     Возвращает false
203 Иначе
205   Записывает в ExistingArchive значение PreloadableArchive
206   Вызывает ExistingResult.CopyMetaData(OpenResult)
207   Возвращает true
```

<a id="sym-1245240"></a>

## IPackageResourceManager::TryTakePreloadableArchive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 211 · function

```
bool IPackageResourceManager::TryTakePreloadableArchive(const FPackagePath & PackagePath,FOpenPackageResult & OutResult)
```

AST с фрагментами · строки 211–264

```
213 Записывает в OutResult.Format значение EPackageFormat::Binary
214 Записывает в OutResult.bNeedsEngineVersionChecks значение true
215 Записывает в OutResult.Archive значение nullptr
216 Объявляет — const FName PackageName = PackagePath.GetPackageFName();
217 Если (PackageName.IsNone())
219   Возвращает false
221 Объявляет — FScopeLock ScopeLock(&PreloadedPathsLock);
222 Если (PreloadedPaths.Num() == 0)
224   Возвращает false
227 Объявляет — TPair<TSharedPtr<FPreloadableArchive>, FOpenPackageResult> ExistingData;
228 Если (!PreloadedPaths.RemoveAndCopyValue(PackageName, ExistingData))
230   Возвращает false
232 Объявляет — TSharedPtr<FPreloadableArchive>& PreloadableArchive = ExistingData.Get<0>();
233 Объявляет — FOpenPackageResult& OpenResult = ExistingData.Get<1>();
234 Если (!PreloadableArchive || !PreloadableArchive->IsInitialized())
237   Возвращает false
240 Вызывает OutResult.CopyMetaData(OpenResult)
241 Записывает в OutResult.Archive значение TUniquePtr<FArchive>(PreloadableArchive->DetachLowerLevel())
244 Если (!OutResult.Archive)
246   Если (!PreloadableArchive->HasValidData())
252     Вызывает UE_LOG(LogPackageResourceManager, Warning, TEXT("Registered PreloadableArchive for package %s does not have valid data; this should be impossible. We will ignore the registered archive and load without preloading.") TEXT("\n\tIsInitialized = %s, Size = %" INT64_FMT "."), *PackageName.ToString(), *LexToString(PreloadableArchive->IsInitialized()), PreloadableArchive->TotalSize())
256     Записывает в OutResult значение FOpenPackageResult()
257     Возвращает false
261   Записывает в OutResult.Archive значение TUniquePtr<FArchive>(new FPreloadableArchiveProxy(PreloadableArchive))
263 Возвращает true
```

<a id="sym-1245241"></a>

## IPackageResourceManager::UnRegisterPreloadableArchive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 266 · function

```
bool IPackageResourceManager::UnRegisterPreloadableArchive(const FPackagePath & PackagePath)
```

AST · строки 266–276

```
268 Объявляет — FName PackageName = PackagePath.GetPackageFName();
269 Если (PackageName.IsNone())
271   Возвращает false
273 Объявляет — FScopeLock ScopeLock(&PreloadedPathsLock);
274 Объявляет — int32 NumRemoved = PreloadedPaths.Remove(PackageName);
275 Возвращает NumRemoved > 0
```

<a id="sym-1245242"></a>

## ExtensionToPackageFormat

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 279 · function

```
EPackageFormat ExtensionToPackageFormat(EPackageExtension Extension)
```

AST · строки 279–287

```
281 Выбор ветви — switch (Extension)
283   Ветка EPackageExtension::TextAsset
283     Возвращает EPackageFormat::Text
284   Ветка EPackageExtension::TextMap
284     Возвращает EPackageFormat::Text
285   Ветка default
285     Возвращает EPackageFormat::Binary
```

<a id="sym-1245243"></a>

## FOpenAsyncPackageResult::FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 289 · function

```
FOpenAsyncPackageResult::FOpenAsyncPackageResult(TUniquePtr<IAsyncReadFileHandle> && InHandle,EPackageFormat InFormat,bool bInNeedsEngineVersionChecks)
```

AST · строки 289–294

```
290 Инициализирует — : Handle(MoveTemp(InHandle)) , Format(InFormat) , bNeedsEngineVersionChecks(bInNeedsEngineVersionChecks)
293 Пустое тело функции.
```

<a id="sym-1245244"></a>

## FOpenAsyncPackageResult::~FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 296 · function

```
FOpenAsyncPackageResult::~FOpenAsyncPackageResult()
```

AST · строки 296–299

```
297 Пустое тело функции.
```

<a id="sym-1245245"></a>

## IsEditorDomainEnabled

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 302 · function

```
EEditorDomainEnabled IsEditorDomainEnabled()
```

AST · строки 302–331

```
304 Объявляет — static EEditorDomainEnabled EnabledValue = []() { if (!GIsEditor || (IsRunningCommandlet() && !IsRunningCookCommandlet())) { return EEditorDomainEnabled::Disabled; } if (FParse::Param(FCommandLine::Get(), TEXT("NoEditorDomain"))) { return EEditorDomainEnabled::Utilities; } if (FParse::Param(FCommandLine::Get(), TEXT("EditorDomain"))) { return EEditorDomainEnabled::PackageResourceManager; } bool bEnabledByConfig = true; GConfig->GetBool(TEXT("EditorDomain"), TEXT("EditorDomainEnabled"), bEnabledByConfig, GEditorIni); if (GConfig->GetBool(TEXT("CookSettings"), TEXT("EditorDomainEnabled"), bEnabledByConfig, GEditorIni)) { UE_LOGF(LogPackageResourceManager, Error, "Editor.ini:[CookSettings]:EditorDomainEnabled is deprecated, use Editor.ini:[EditorDomain]:EditorDomainEnabled instead."); } return bEnabledByConfig ? EEditorDomainEnabled::PackageResourceManager : EEditorDomainEnabled::Utilities; }();
330 Возвращает EnabledValue
```

<a id="sym-1245246"></a>

## IsEditorDomainEnabled::__anonbe66e1e10602

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManager.cpp, строка 305 · function

```
IsEditorDomainEnabled::__anonbe66e1e10602()
```

Лямбда AST · строки 305–329

```
304 Захват лямбды — []
306 Если (!GIsEditor || (IsRunningCommandlet() && !IsRunningCookCommandlet()))
308   Возвращает EEditorDomainEnabled::Disabled
311 Если (FParse::Param(FCommandLine::Get(), TEXT("NoEditorDomain")))
313   Возвращает EEditorDomainEnabled::Utilities
316 Если (FParse::Param(FCommandLine::Get(), TEXT("EditorDomain")))
318   Возвращает EEditorDomainEnabled::PackageResourceManager
321 Объявляет — bool bEnabledByConfig = true;
322 Вызывает GConfig->GetBool(TEXT("EditorDomain"), TEXT("EditorDomainEnabled"), bEnabledByConfig, GEditorIni)
323 Если (GConfig->GetBool(TEXT("CookSettings"), TEXT("EditorDomainEnabled"), bEnabledByConfig, GEditorIni))
325   Вызывает UE_LOGF(LogPackageResourceManager, Error, "Editor.ini:[CookSettings]:EditorDomainEnabled is deprecated, use Editor.ini:[EditorDomain]:EditorDomainEnabled instead.")
328 Возвращает bEnabledByConfig ? EEditorDomainEnabled::PackageResourceManager : EEditorDomainEnabled::Utilities
```

<a id="sym-1245247"></a>

## FPackageResourceManagerFile::FPackageResourceManagerFile

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 24 · prototype

```
FPackageResourceManagerFile::FPackageResourceManagerFile()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245271)

<a id="sym-1245248"></a>

## FPackageResourceManagerFile::~FPackageResourceManagerFile

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 25 · prototype

```
FPackageResourceManagerFile::~FPackageResourceManagerFile()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1245249"></a>

## FPackageResourceManagerFile::SupportsLocalOnlyPaths

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 27 · function

```
bool FPackageResourceManagerFile::SupportsLocalOnlyPaths()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-1245250"></a>

## FPackageResourceManagerFile::SupportsPackageOnlyPaths

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 32 · function

```
bool FPackageResourceManagerFile::SupportsPackageOnlyPaths()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1245251"></a>

## FPackageResourceManagerFile::DoesPackageExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 37 · prototype

```
bool FPackageResourceManagerFile::DoesPackageExist(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245273)

<a id="sym-1245252"></a>

## FPackageResourceManagerFile::FileSize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 39 · prototype

```
int64 FPackageResourceManagerFile::FileSize(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245275)

<a id="sym-1245253"></a>

## FPackageResourceManagerFile::OpenReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 41 · prototype

```
FOpenPackageResult FPackageResourceManagerFile::OpenReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245277)

<a id="sym-1245254"></a>

## FPackageResourceManagerFile::OpenAsyncReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 43 · prototype

```
FOpenAsyncPackageResult FPackageResourceManagerFile::OpenAsyncReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245279)

<a id="sym-1245255"></a>

## FPackageResourceManagerFile::OpenMappedHandleToPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 45 · prototype

```
IMappedFileHandle * FPackageResourceManagerFile::OpenMappedHandleToPackage(const FPackagePath & PackagePath,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245280)

<a id="sym-1245256"></a>

## FPackageResourceManagerFile::TryMatchCaseOnDisk

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 47 · prototype

```
bool FPackageResourceManagerFile::TryMatchCaseOnDisk(const FPackagePath & PackagePath,FPackagePath * OutPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245282)

<a id="sym-1245257"></a>

## FPackageResourceManagerFile::OpenReadExternalResource

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 49 · prototype

```
TUniquePtr<FArchive> FPackageResourceManagerFile::OpenReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245284)

<a id="sym-1245258"></a>

## FPackageResourceManagerFile::DoesExternalResourceExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 50 · prototype

```
bool FPackageResourceManagerFile::DoesExternalResourceExist(EPackageExternalResource ResourceType,FStringView Identifier)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245285)

<a id="sym-1245259"></a>

## FPackageResourceManagerFile::OpenAsyncReadExternalResource

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 51 · prototype

```
FOpenAsyncPackageResult FPackageResourceManagerFile::OpenAsyncReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245286)

<a id="sym-1245260"></a>

## FPackageResourceManagerFile::FindPackagesRecursive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 54 · prototype

```
void FPackageResourceManagerFile::FindPackagesRecursive(TArray<TPair<FPackagePath,EPackageSegment>> & OutPackages,FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FStringView BasenameWildcard)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245287)

<a id="sym-1245261"></a>

## FPackageResourceManagerFile::IteratePackagesInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 56 · prototype

```
void FPackageResourceManagerFile::IteratePackagesInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245292)

<a id="sym-1245262"></a>

## FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 58 · prototype

```
void FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245295)

<a id="sym-1245263"></a>

## FPackageResourceManagerFile::IteratePackagesStatInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 59 · prototype

```
void FPackageResourceManagerFile::IteratePackagesStatInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentStatVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245298)

<a id="sym-1245264"></a>

## FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 61 · prototype

```
void FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentStatVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245301)

<a id="sym-1245265"></a>

## FPackageResourceManagerFile::IteratePossibleFiles

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 79 · prototype

```
void FPackageResourceManagerFile::IteratePossibleFiles(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath,const CallbackType & Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245272)

Комментарий исходника

```
Enumerate the possible extensions for the given PackagePath and segment and call Callback on the full LocalPath.
Callback returns true if the given fullpath should be used, in which case iteration stops and OutUpdatedPath is
assigned the chosen extension.
PackagePaths without a LocalPath (PackageNameOnly PackagePaths) will result in no calls made to the Callback.
@param PackagePath The PackagePath used to construct the LocalPath.
@param CookedIndex The cooked index used by the bulkdata, other segment types can just pass in default
@param PackageSegment The PackageSegment used to construct the LocalPath.
@param OutUpdatedPath If non-null and a LocalPath is found for which Callback returns true, will be set equal
       to a copy of PackagePath, and if a header extension was found, will have the header extension set
@param Callback bool (*Callback)(const TCHAR* FullLocalPath, EPackageExtension Extension), the callback used to
       check whether an extension is the correct one (because the FullLocalPath exists)
```

<a id="sym-1245266"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::FDirectoryVisitorBaseMounted

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 93 · prototype

```
FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::FDirectoryVisitorBaseMounted(FStringView InPackageMount,FStringView InFileMount,FStringView InRootRelPath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245288)

<a id="sym-1245267"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::TryConvertToPackageVisit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 95 · prototype

```
bool FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::TryConvertToPackageVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory,FPackagePath & OutPackagePath,EPackageSegment & OutPackageSegment)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245289)

<a id="sym-1245268"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::FDirectoryVisitorBaseLocalOnly

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 108 · prototype

```
FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::FDirectoryVisitorBaseLocalOnly(FStringView InRootPath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245290)

<a id="sym-1245269"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::TryConvertToPackageVisit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 109 · prototype

```
bool FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::TryConvertToPackageVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory,FPackagePath & OutPackagePath,EPackageSegment & OutPackageSegment)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245291)

<a id="sym-1245270"></a>

## MakePackageResourceManagerFile

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 114 · function

```
IPackageResourceManager * MakePackageResourceManagerFile()
```

AST · строки 114–117

```
116 Возвращает new FPackageResourceManagerFile()
```

<a id="sym-1245271"></a>

## FPackageResourceManagerFile::FPackageResourceManagerFile

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 120 · function

```
FPackageResourceManagerFile::FPackageResourceManagerFile()
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1245272"></a>

## FPackageResourceManagerFile::IteratePossibleFiles

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 125 · function

```
void FPackageResourceManagerFile::IteratePossibleFiles(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath,const CallbackType & Callback)
```

AST · строки 125–162

```
128 Объявляет — TStringBuilder<256> FilePath;
129 Операция — FilePath << PackagePath.GetLocalBaseFilenameWithPath()
130 Объявляет — int32 BaseNameLen = FilePath.Len();
131 Если (BaseNameLen == 0)
133   Завершает вызов без значения
136 Если (!CookedIndex.IsDefault())
138   Операция — FilePath << CookedIndex.GetAsExtension()
139   Записывает в BaseNameLen значение FilePath.Len()
142 Перебор — for (EPackageExtension Extension : PackagePath.GetPossibleExtensions(PackageSegment))
144   Вызывает FilePath.RemoveSuffix(FilePath.Len() - BaseNameLen)
145   Операция — FilePath << ((Extension != EPackageExtension::Custom) ? FStringView(LexToString(Extension)) : PackagePath.GetExtensionString(EPackageSegment::Header))
147   Если (Callback(FilePath.ToString(), Extension))
149     Если (OutUpdatedPath)
151       Записывает в *OutUpdatedPath значение PackagePath
152       Если (PackageSegment == EPackageSegment::Header && PackagePath.GetHeaderExtension() == EPackageExtension::Unspecified)
155         Вызывает check(Extension != EPackageExtension::Custom)
156         Вызывает OutUpdatedPath->SetHeaderExtension(Extension, FStringView())
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1245273"></a>

## FPackageResourceManagerFile::DoesPackageExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 164 · function

```
bool FPackageResourceManagerFile::DoesPackageExist(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath)
```

AST · строки 164–180

```
167 Объявляет — bool bResult = false;
168 Объявляет — IFileManager* FileManager = &IFileManager::Get();
169 Вызывает IteratePossibleFiles(PackagePath, CookedIndex, PackageSegment, OutUpdatedPath, [FileManager, &bResult](const TCHAR* Filename, EPackageExtension Extension) { if (FileManager->FileExists(Filename)) { bResult = true; return true; } return false; })
179 Возвращает bResult
```

<a id="sym-1245274"></a>

## FPackageResourceManagerFile::DoesPackageExist::__anon62df89610102

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 171 · function

```
FPackageResourceManagerFile::DoesPackageExist::__anon62df89610102(const TCHAR* Filename, EPackageExtension Extension)
```

Лямбда AST · строки 171–178

```
170 Захват лямбды — [FileManager, &bResult]
172 Если (FileManager->FileExists(Filename))
174   Записывает в bResult значение true
175   Возвращает true
177 Возвращает false
```

<a id="sym-1245275"></a>

## FPackageResourceManagerFile::FileSize

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 182 · function

```
int64 FPackageResourceManagerFile::FileSize(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath)
```

AST · строки 182–199

```
185 Объявляет — int64 Result = INDEX_NONE;
187 Объявляет — IFileManager* FileManager = &IFileManager::Get();
188 Вызывает IteratePossibleFiles(PackagePath, CookedIndex, PackageSegment, OutUpdatedPath, [FileManager, &Result](const TCHAR* Filename, EPackageExtension Extension) { Result = FileManager->FileSize(Filename); if (Result != INDEX_NONE) { return true; } return false; })
198 Возвращает Result
```

<a id="sym-1245276"></a>

## FPackageResourceManagerFile::FileSize::__anon62df89610202

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 190 · function

```
FPackageResourceManagerFile::FileSize::__anon62df89610202(const TCHAR* Filename, EPackageExtension Extension)
```

Лямбда AST · строки 190–197

```
189 Захват лямбды — [FileManager, &Result]
191 Записывает в Result значение FileManager->FileSize(Filename)
192 Если (Result != INDEX_NONE)
194   Возвращает true
196 Возвращает false
```

<a id="sym-1245277"></a>

## FPackageResourceManagerFile::OpenReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 202 · function

```
FOpenPackageResult FPackageResourceManagerFile::OpenReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath)
```

AST с фрагментами · строки 202–235

```
205 Объявляет — FOpenPackageResult Result{ nullptr, EPackageFormat::Binary, true /* bNeedsEngineVersionChecks */};
207 Объявляет — IFileManager* FileManager = &IFileManager::Get();
208 Вызывает IteratePossibleFiles(PackagePath, CookedIndex, PackageSegment, OutUpdatedPath, [FileManager, &Result](const TCHAR* Filename, EPackageExtension Extension) { #if !WITH_TEXT_ARCHIVE_SUPPORT if (Extension == EPackageExtension::TextAsset || Extension == EPackageExtension::TextMap) { return false; } #endif Result.Archive = TUniquePtr<FArchive>(FileManager->CreateFileReader(Filename)); if (Result.Archive) { #if WITH_TEXT_ARCHIVE_SUPPORT if (Extension == EPackageExtension::TextAsset || Extension == EPackageExtension::TextMap) { Result.Format = EPackageFormat::Text; } else #endif { Result.Format = EPackageFormat::Binary; } return true; } return false; })
234 Возвращает Result
```

<a id="sym-1245278"></a>

## FPackageResourceManagerFile::OpenReadPackage::__anon62df89610302

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 210 · function

```
FPackageResourceManagerFile::OpenReadPackage::__anon62df89610302(const TCHAR* Filename, EPackageExtension Extension)
```

Лямбда AST с фрагментами · строки 210–233

```
209 Захват лямбды — [FileManager, &Result]
211 Ветка препроцессора — #if !WITH_TEXT_ARCHIVE_SUPPORT
212   Если (Extension == EPackageExtension::TextAsset || Extension == EPackageExtension::TextMap)
214     Возвращает false
217 Записывает в Result.Archive значение TUniquePtr<FArchive>(FileManager->CreateFileReader(Filename))
218 Если (Result.Archive)
220   Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
221     Если (Extension == EPackageExtension::TextAsset || Extension == EPackageExtension::TextMap)
223       Записывает в Result.Format значение EPackageFormat::Text
225     Фрагмент с неоднозначным синтаксисом — else
228   Записывает в Result.Format значение EPackageFormat::Binary
230   Возвращает true
232 Возвращает false
```

<a id="sym-1245279"></a>

## FPackageResourceManagerFile::OpenAsyncReadPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 237 · function

```
FOpenAsyncPackageResult FPackageResourceManagerFile::OpenAsyncReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment)
```

AST · строки 237–281

```
240 Объявляет — FOpenAsyncPackageResult Result { nullptr, EPackageFormat::Binary, true /* bNeedsEngineVersionChecks */ };
242 Объявляет — EPackageExtension Extension = EPackageExtension::Unspecified;
243 Объявляет — TConstArrayView<EPackageExtension> Extensions = PackagePath.GetPossibleExtensions(PackageSegment);
244 Если (Extensions.Num() == 1)
246   Записывает в Extension значение Extensions[0]
248 Иначе
248   Если (Extensions.Num() > 1)
250     Объявляет — FPackagePath UpdatedPackagePath;
251     Если (DoesPackageExist(PackagePath, CookedIndex, PackageSegment, &UpdatedPackagePath))
253       Объявляет — FStringView CustomExtension;
254       Записывает в Extension значение UpdatedPackagePath.GetExtension(PackageSegment, CustomExtension)
255       Вызывает check(Extension != EPackageExtension::Unspecified)
258 Если (Extension != EPackageExtension::Unspecified)
260   Объявляет — TStringBuilder<256> FilePath;
261   Операция — FilePath << PackagePath.GetLocalBaseFilenameWithPath()
262   Если (FilePath.Len() > 0)
264     Если (!CookedIndex.IsDefault())
266       Операция — FilePath << CookedIndex.GetAsExtension()
269     Операция — FilePath << ((Extension != EPackageExtension::Custom) ? FStringView(LexToString(Extension)) : PackagePath.GetExtensionString(EPackageSegment::Header))
271     Вызывает Result.Handle.Reset(FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(FilePath.ToString()))
272     Вызывает check(Result.Handle)
273     Записывает в Result.Format значение ExtensionToPackageFormat(Extension)
276 Если (!Result.Handle)
278   Вызывает Result.Handle.Reset(new FAsyncReadFileHandleNull())
280 Возвращает Result
```

<a id="sym-1245280"></a>

## FPackageResourceManagerFile::OpenMappedHandleToPackage

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 283 · function

```
IMappedFileHandle * FPackageResourceManagerFile::OpenMappedHandleToPackage(const FPackagePath & PackagePath,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath)
```

AST · строки 283–301

```
286 Объявляет — IMappedFileHandle* Result = nullptr;
288 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
289 Вызывает IteratePossibleFiles(PackagePath, FBulkDataCookedIndex::Default, PackageSegment, OutUpdatedPath, [PlatformFile, &Result](const TCHAR* Filename, EPackageExtension Extension) { FOpenMappedResult Value = PlatformFile->OpenMappedEx(Filename); if (Value.HasError()) { return false; } Result = Value.StealValue().Release(); return true; })
300 Возвращает Result
```

<a id="sym-1245281"></a>

## FPackageResourceManagerFile::OpenMappedHandleToPackage::__anon62df89610402

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 291 · function

```
FPackageResourceManagerFile::OpenMappedHandleToPackage::__anon62df89610402(const TCHAR* Filename, EPackageExtension Extension)
```

Лямбда AST · строки 291–299

```
290 Захват лямбды — [PlatformFile, &Result]
292 Объявляет — FOpenMappedResult Value = PlatformFile->OpenMappedEx(Filename);
293 Если (Value.HasError())
295   Возвращает false
297 Записывает в Result значение Value.StealValue().Release()
298 Возвращает true
```

<a id="sym-1245282"></a>

## FPackageResourceManagerFile::TryMatchCaseOnDisk

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 303 · function

```
bool FPackageResourceManagerFile::TryMatchCaseOnDisk(const FPackagePath & PackagePath,FPackagePath * OutPackagePath)
```

AST · строки 303–340

```
305 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
306 Объявляет — FString FilenameOnDisk;
307 Объявляет — EPackageExtension ExtensionOnDisk;
308 Вызывает IteratePossibleFiles(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, nullptr, [PlatformFile, &FilenameOnDisk, &ExtensionOnDisk](const TCHAR* Filename, EPackageExtension Extension) { // TODO: Optimize this function to only hit the disk once by creating a // IPlatformFile::GetFilenameOnDisk function that also returns whether the file exists if (PlatformFile->FileExists(Filename)) { FilenameOnDisk = PlatformFile->GetFilenameOnDisk(Filename); ExtensionOnDisk = Extension; return true; } return false; })
322 Если (!FilenameOnDisk.IsEmpty())
324   Если (OutPackagePath)
326     Если (!FPackagePath::TryMatchCase(PackagePath, FilenameOnDisk, *OutPackagePath))
328       Вызывает UE_LOGF(LogPackageName, Verbose, "TryMatchCaseOnDisk: Unexpected non-matching LocalPath \"%ls\" found when searching for PackagePath \"%ls\". Case will not be normalized.", *FilenameOnDisk, *PackagePath.GetLocalFullPath())
332     Вызывает OutPackagePath->SetHeaderExtension(ExtensionOnDisk, PackagePath.GetCustomExtension())
334   Возвращает true
336 Иначе
338   Возвращает false
```

<a id="sym-1245283"></a>

## FPackageResourceManagerFile::TryMatchCaseOnDisk::__anon62df89610502

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 310 · function

```
FPackageResourceManagerFile::TryMatchCaseOnDisk::__anon62df89610502(const TCHAR* Filename, EPackageExtension Extension)
```

Лямбда AST · строки 310–320

```
309 Захват лямбды — [PlatformFile, &FilenameOnDisk, &ExtensionOnDisk]
313 Если (PlatformFile->FileExists(Filename))
315   Записывает в FilenameOnDisk значение PlatformFile->GetFilenameOnDisk(Filename)
316   Записывает в ExtensionOnDisk значение Extension
317   Возвращает true
319 Возвращает false
```

<a id="sym-1245284"></a>

## FPackageResourceManagerFile::OpenReadExternalResource

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 342 · function

```
TUniquePtr<FArchive> FPackageResourceManagerFile::OpenReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

AST · строки 342–359

```
344 Выбор ветви — switch (ResourceType)
346   Ветка EPackageExternalResource::WorkspaceDomainFile
348     Объявляет — FPackagePath PackagePath;
349     Если (!FPackagePath::TryFromPackageName(Identifier, PackagePath))
351       Возвращает TUniquePtr<FArchive>()
353     Возвращает OpenReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header).Archive
355   Ветка default
356     Вызывает checkNoEntry()
357     Возвращает TUniquePtr<FArchive>()
```

<a id="sym-1245285"></a>

## FPackageResourceManagerFile::DoesExternalResourceExist

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 361 · function

```
bool FPackageResourceManagerFile::DoesExternalResourceExist(EPackageExternalResource ResourceType,FStringView Identifier)
```

AST · строки 361–378

```
363 Выбор ветви — switch (ResourceType)
365   Ветка EPackageExternalResource::WorkspaceDomainFile
367     Объявляет — FPackagePath PackagePath;
368     Если (!FPackagePath::TryFromPackageName(Identifier, PackagePath))
370       Возвращает false
372     Возвращает DoesPackageExist(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header)
374   Ветка default
375     Вызывает checkNoEntry()
376     Возвращает false
```

<a id="sym-1245286"></a>

## FPackageResourceManagerFile::OpenAsyncReadExternalResource

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 380 · function

```
FOpenAsyncPackageResult FPackageResourceManagerFile::OpenAsyncReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

AST · строки 380–398

```
383 Выбор ветви — switch (ResourceType)
385   Ветка EPackageExternalResource::WorkspaceDomainFile
387     Объявляет — FPackagePath PackagePath;
388     Если (!FPackagePath::TryFromPackageName(Identifier, PackagePath))
390       Возвращает FOpenAsyncPackageResult{ TUniquePtr<IAsyncReadFileHandle>(new FAsyncReadFileHandleNull()), EPackageFormat::Binary }
392     Возвращает OpenAsyncReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header)
394   Ветка default
395     Вызывает checkNoEntry()
396     Возвращает FOpenAsyncPackageResult{ TUniquePtr<IAsyncReadFileHandle>(new FAsyncReadFileHandleNull()), EPackageFormat::Binary }
```

<a id="sym-1245287"></a>

## FPackageResourceManagerFile::FindPackagesRecursive

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 401 · function

```
void FPackageResourceManagerFile::FindPackagesRecursive(TArray<TPair<FPackagePath,EPackageSegment>> & OutPackages,FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FStringView BasenameWildcard)
```

AST · строки 401–462

```
404 Вызывает check(PackageMount.EndsWith(TEXT("/")))
405 Вызывает check(FileMount.EndsWith(TEXT("/")))
406 Объявляет — FString FileMountAbsPath = FPaths::ConvertRelativePathToFull(FString(FileMount));
407 Если (!FileMountAbsPath.EndsWith(TEXT("/")))
409   Записывает в FileMountAbsPath значение FileMountAbsPath + TEXT("/")
411 Объявляет — TStringBuilder<256> RootFileAbsPath;
412 Операция — RootFileAbsPath << FileMountAbsPath << RootRelPath
414 Объявляет — TStringBuilder<256> BasenameWildcardNullTerminated;
415 Операция — BasenameWildcardNullTerminated << BasenameWildcard
417 Объявляет — TArray<FString> FoundFilenames;
418 Вызывает IFileManager::Get().FindFilesRecursive(FoundFilenames, RootFileAbsPath.ToString(), BasenameWildcardNullTerminated.ToString(), true /* Files */, false /* Directories */)
420 Вызывает OutPackages.Reserve(OutPackages.Num() + FoundFilenames.Num())
421 Объявляет — TStringBuilder<256> ResultFile;
422 Объявляет — FString BufferPath;
423 Перебор — for (const FString& Filename : FoundFilenames)
425   Объявляет — FStringView RelPath;
426   Если (Filename.StartsWith(FileMountAbsPath, ESearchCase::IgnoreCase))
428     Записывает в RelPath значение FStringView(Filename)
430   Иначе
434     Записывает в BufferPath значение FPaths::ConvertRelativePathToFull(Filename)
435     Если (BufferPath.StartsWith(FileMountAbsPath, ESearchCase::IgnoreCase))
437       Записывает в RelPath значение FStringView(BufferPath)
439     Иначе
441       Вызывает UE_LOGF(LogPackageResourceManager, Warning, "FindPackagesRecursive: Filename \"%ls\" returned from FindFilesRecursive does not start with RootPath \"%ls\". Ignoring it.", *Filename, *FileMountAbsPath)
444       Переходит к следующей итерации — continue;
447   Вызывает RelPath.RightChopInline(FileMountAbsPath.Len())
448   Объявляет — int32 ExtensionStart;
449   Объявляет — EPackageExtension Extension = FPackagePath::ParseExtension(RelPath, &ExtensionStart);
450   Если (Extension == EPackageExtension::Custom || // Files with unrecognized extensions on disk are not returned for IteratePackages Extension == EPackageExtension::Unspecified // An empty extension is not a valid package extension )
454     Переходит к следующей итерации — continue;
456   Записывает в RelPath значение RelPath.Left(ExtensionStart)
457   Объявляет — EPackageSegment PackageSegment = ExtensionToSegment(Extension);
458   Объявляет — FPackagePath OutPackagePath = FPackagePath::FromMountedComponents(PackageMount, FileMount, RelPath, PackageSegment == EPackageSegment::Header ? Extension : EPackageExtension::Unspecified);
460   Вызывает OutPackages.Add(TPair<FPackagePath, EPackageSegment>(MoveTemp(OutPackagePath), PackageSegment))
```

<a id="sym-1245288"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::FDirectoryVisitorBaseMounted

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 464 · function

```
FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::FDirectoryVisitorBaseMounted(FStringView InPackageMount,FStringView InFileMount,FStringView InRootRelPath)
```

Границы Ctags · строки 464–470

```
467 Записывает в PackageMount значение InPackageMount
468 Записывает в FileMount значение FPaths::ConvertRelativePathToFull(FString(InFileMount))
469 Записывает в RootDir значение FileMount + FString(InRootRelPath)
```

<a id="sym-1245289"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::TryConvertToPackageVisit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 472 · function

```
bool FPackageResourceManagerFile::FDirectoryVisitorBaseMounted::TryConvertToPackageVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory,FPackagePath & OutPackagePath,EPackageSegment & OutPackageSegment)
```

Границы Ctags · строки 472–511

```
475 Если (bIsDirectory)
477   Возвращает false
480 Объявляет — FStringView Filename(FilenameOrDirectory);
481 Объявляет — FString BufferPath;
482 Если (!Filename.StartsWith(FileMount, ESearchCase::IgnoreCase))
486   Записывает в BufferPath значение Filename
487   Записывает в BufferPath значение FPaths::ConvertRelativePathToFull(MoveTemp(BufferPath))
488   Записывает в Filename значение BufferPath
489   Если (!Filename.StartsWith(FileMount, ESearchCase::IgnoreCase))
491     Вызывает UE_LOGF(LogPackageResourceManager, Warning, "FDirectoryVisitorBaseMounted: FileManager IterateDirectoryRecursively(\"%ls\") returned file \"%ls\" that is not a subpath of the root \"%ls\".", *RootDir, FilenameOrDirectory, *FileMount)
494     Возвращает false
497 Объявляет — FStringView RelPath(Filename.RightChop(FileMount.Len()));
498 Объявляет — int32 ExtensionStart;
499 Объявляет — EPackageExtension Extension = FPackagePath::ParseExtension(RelPath, &ExtensionStart);
500 Если (Extension == EPackageExtension::Custom || // Files with unrecognized extensions on disk are not returned for IteratePackages Extension == EPackageExtension::Unspecified // Empty extension is not a valid package extension )
504   Возвращает false
506 Записывает в RelPath значение RelPath.Left(ExtensionStart)
507 Записывает в OutPackageSegment значение ExtensionToSegment(Extension)
508 Записывает в OutPackagePath значение FPackagePath::FromMountedComponents(PackageMount, FileMount, RelPath, OutPackageSegment == EPackageSegment::Header ? Extension : EPackageExtension::Unspecified)
510 Возвращает true
```

<a id="sym-1245290"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::FDirectoryVisitorBaseLocalOnly

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 513 · function

```
FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::FDirectoryVisitorBaseLocalOnly(FStringView InRootPath)
```

Границы Ctags · строки 513–516

```
515 Записывает в RootDir значение FPaths::ConvertRelativePathToFull(FString(InRootPath))
```

<a id="sym-1245291"></a>

## FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::TryConvertToPackageVisit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 518 · function

```
bool FPackageResourceManagerFile::FDirectoryVisitorBaseLocalOnly::TryConvertToPackageVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory,FPackagePath & OutPackagePath,EPackageSegment & OutPackageSegment)
```

Границы Ctags · строки 518–537

```
521 Если (bIsDirectory)
523   Возвращает false
525 Объявляет — FStringView Filename(FilenameOrDirectory);
526 Объявляет — int32 ExtensionStart;
527 Объявляет — EPackageExtension Extension = FPackagePath::ParseExtension(Filename, &ExtensionStart);
528 Если (Extension == EPackageExtension::Custom || // Files with unrecognized extensions on disk are not returned for IteratePackages Extension == EPackageExtension::Unspecified // Empty extension is not a valid package extension )
532   Возвращает false
534 Записывает в OutPackageSegment значение ExtensionToSegment(Extension)
535 Записывает в OutPackagePath значение FPackagePath::FromLocalPath(Filename)
536 Возвращает true
```

<a id="sym-1245292"></a>

## FPackageResourceManagerFile::IteratePackagesInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 539 · function

```
void FPackageResourceManagerFile::IteratePackagesInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentVisitor Callback)
```

AST · строки 539–567

```
542 Операция — class FPackageVisitor : public IPlatformFile::FDirectoryVisitor, public FDirectoryVisitorBaseMounted { public: FPackageSegmentVisitor Callback; explicit FPackageVisitor(FStringView InPackageMount, FStringView InFileMount, FStringView InRootRelPath, FPackageSegmentVisitor InCallback) : FDirectoryVisitorBaseMounted(InPackageMount, InFileMount, InRootRelPath) , Callback(InCallback) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { FPackagePath PackagePath; EPackageSegment PackageSegment; if (!TryConvertToPackageVisit(FilenameOrDirectory, bIsDirectory, PackagePath, PackageSegment)) { return true; } return Callback(PackagePath, PackageSegment); } }
565 Объявляет — FPackageVisitor PackageVisitor(PackageMount, FileMount, RootRelPath, Callback);
566 Вызывает IFileManager::Get().IterateDirectoryRecursively(*PackageVisitor.RootDir, PackageVisitor)
```

<a id="sym-1245293"></a>

## FPackageResourceManagerFile::IteratePackagesInPath::FPackageVisitor::FPackageVisitor

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 546 · function

```
FPackageResourceManagerFile::IteratePackagesInPath::FPackageVisitor::FPackageVisitor(FStringView InPackageMount,FStringView InFileMount,FStringView InRootRelPath,FPackageSegmentVisitor InCallback)
```

AST · строки 546–551

```
548 Инициализирует — : FDirectoryVisitorBaseMounted(InPackageMount, InFileMount, InRootRelPath) , Callback(InCallback)
550 Пустое тело функции.
```

<a id="sym-1245294"></a>

## FPackageResourceManagerFile::IteratePackagesInPath::FPackageVisitor::Visit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 553 · function

```
bool FPackageResourceManagerFile::IteratePackagesInPath::FPackageVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 553–562

```
555 Объявляет — FPackagePath PackagePath;
556 Объявляет — EPackageSegment PackageSegment;
557 Если (!TryConvertToPackageVisit(FilenameOrDirectory, bIsDirectory, PackagePath, PackageSegment))
559   Возвращает true
561 Возвращает Callback(PackagePath, PackageSegment)
```

<a id="sym-1245295"></a>

## FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 569 · function

```
void FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentVisitor Callback)
```

AST · строки 569–596

```
572 Операция — class FPackageVisitor : public IPlatformFile::FDirectoryVisitor, public FDirectoryVisitorBaseLocalOnly { public: FPackageSegmentVisitor Callback; explicit FPackageVisitor(FStringView InRootDir, FPackageSegmentVisitor InCallback) : FDirectoryVisitorBaseLocalOnly(InRootDir) , Callback(InCallback) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { FPackagePath PackagePath; EPackageSegment PackageSegment; if (!TryConvertToPackageVisit(FilenameOrDirectory, bIsDirectory, PackagePath, PackageSegment)) { return true; } return Callback(PackagePath, PackageSegment); } }
594 Объявляет — FPackageVisitor PackageVisitor(RootDir, Callback);
595 Вызывает IFileManager::Get().IterateDirectoryRecursively(*PackageVisitor.RootDir, PackageVisitor)
```

<a id="sym-1245296"></a>

## FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory::FPackageVisitor::FPackageVisitor

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 576 · function

```
FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory::FPackageVisitor::FPackageVisitor(FStringView InRootDir,FPackageSegmentVisitor InCallback)
```

AST · строки 576–580

```
577 Инициализирует — : FDirectoryVisitorBaseLocalOnly(InRootDir) , Callback(InCallback)
579 Пустое тело функции.
```

<a id="sym-1245297"></a>

## FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory::FPackageVisitor::Visit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 582 · function

```
bool FPackageResourceManagerFile::IteratePackagesInLocalOnlyDirectory::FPackageVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 582–591

```
584 Объявляет — FPackagePath PackagePath;
585 Объявляет — EPackageSegment PackageSegment;
586 Если (!TryConvertToPackageVisit(FilenameOrDirectory, bIsDirectory, PackagePath, PackageSegment))
588   Возвращает true
590 Возвращает Callback(PackagePath, PackageSegment)
```

<a id="sym-1245298"></a>

## FPackageResourceManagerFile::IteratePackagesStatInPath

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 598 · function

```
void FPackageResourceManagerFile::IteratePackagesStatInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentStatVisitor Callback)
```

AST · строки 598–626

```
601 Операция — class FPackageVisitor : public IPlatformFile::FDirectoryStatVisitor, public FDirectoryVisitorBaseMounted { public: FPackageSegmentStatVisitor Callback; explicit FPackageVisitor(FStringView InPackageMount, FStringView InFileMount, FStringView InRootRelPath, FPackageSegmentStatVisitor InCallback) : FDirectoryVisitorBaseMounted(InPackageMount, InFileMount, InRootRelPath) , Callback(InCallback) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) override { FPackagePath PackagePath; EPackageSegment PackageSegment; if (!TryConvertToPackageVisit(FilenameOrDirectory, StatData.bIsDirectory, PackagePath, PackageSegment)) { return true; } return Callback(PackagePath, PackageSegment, StatData); } }
624 Объявляет — FPackageVisitor PackageVisitor(PackageMount, FileMount, RootRelPath, Callback);
625 Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*PackageVisitor.RootDir, PackageVisitor)
```

<a id="sym-1245299"></a>

## FPackageResourceManagerFile::IteratePackagesStatInPath::FPackageVisitor::FPackageVisitor

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 605 · function

```
FPackageResourceManagerFile::IteratePackagesStatInPath::FPackageVisitor::FPackageVisitor(FStringView InPackageMount,FStringView InFileMount,FStringView InRootRelPath,FPackageSegmentStatVisitor InCallback)
```

AST · строки 605–610

```
607 Инициализирует — : FDirectoryVisitorBaseMounted(InPackageMount, InFileMount, InRootRelPath) , Callback(InCallback)
609 Пустое тело функции.
```

<a id="sym-1245300"></a>

## FPackageResourceManagerFile::IteratePackagesStatInPath::FPackageVisitor::Visit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 612 · function

```
bool FPackageResourceManagerFile::IteratePackagesStatInPath::FPackageVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 612–621

```
614 Объявляет — FPackagePath PackagePath;
615 Объявляет — EPackageSegment PackageSegment;
616 Если (!TryConvertToPackageVisit(FilenameOrDirectory, StatData.bIsDirectory, PackagePath, PackageSegment))
618   Возвращает true
620 Возвращает Callback(PackagePath, PackageSegment, StatData)
```

<a id="sym-1245301"></a>

## FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 628 · function

```
void FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentStatVisitor Callback)
```

AST · строки 628–655

```
631 Операция — class FPackageVisitor : public IPlatformFile::FDirectoryStatVisitor, public FDirectoryVisitorBaseLocalOnly { public: FPackageSegmentStatVisitor Callback; explicit FPackageVisitor(FStringView InRootDir, const FPackageSegmentStatVisitor& InCallback) : FDirectoryVisitorBaseLocalOnly(InRootDir) , Callback(InCallback) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) override { FPackagePath PackagePath; EPackageSegment PackageSegment; if (!TryConvertToPackageVisit(FilenameOrDirectory, StatData.bIsDirectory, PackagePath, PackageSegment)) { return true; } return Callback(PackagePath, PackageSegment, StatData); } }
653 Объявляет — FPackageVisitor PackageVisitor(RootDir, Callback);
654 Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*PackageVisitor.RootDir, PackageVisitor)
```

<a id="sym-1245302"></a>

## FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory::FPackageVisitor::FPackageVisitor

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 635 · function

```
FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory::FPackageVisitor::FPackageVisitor(FStringView InRootDir,const FPackageSegmentStatVisitor & InCallback)
```

AST · строки 635–639

```
636 Инициализирует — : FDirectoryVisitorBaseLocalOnly(InRootDir) , Callback(InCallback)
638 Пустое тело функции.
```

<a id="sym-1245303"></a>

## FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory::FPackageVisitor::Visit

Source/Runtime/CoreUObject/Private/UObject/PackageResourceManagerFile.cpp, строка 641 · function

```
bool FPackageResourceManagerFile::IteratePackagesStatInLocalOnlyDirectory::FPackageVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 641–650

```
643 Объявляет — FPackagePath PackagePath;
644 Объявляет — EPackageSegment PackageSegment;
645 Если (!TryConvertToPackageVisit(FilenameOrDirectory, StatData.bIsDirectory, PackagePath, PackageSegment))
647   Возвращает true
649 Возвращает Callback(PackagePath, PackageSegment, StatData)
```

<a id="sym-1245304"></a>

## UE::__anon2b5b34b10111::LogPackageOpenFailureMessage

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 45 · function

```
void UE::__anon2b5b34b10111::LogPackageOpenFailureMessage(const FString & DebugName)
```

AST · строки 45–61

```
48 Объявляет — const uint32 SystemError = FPlatformMisc::GetLastError();
51 Если (SystemError != 0)
53   Объявляет — TCHAR SystemErrorMsg[2048] = { 0 };
54   Вызывает FPlatformMisc::GetSystemErrorMessage(SystemErrorMsg, UE_ARRAY_COUNT(SystemErrorMsg), SystemError)
55   Вызывает UE_LOGF(LogSerialization, Error, "Could not open the file '%ls' for reading due to system error: '%ls' (%d))", *DebugName, SystemErrorMsg, SystemError)
57 Иначе
59   Вызывает UE_LOGF(LogSerialization, Error, "Could not open (%ls) to read FPackageTrailer with an unknown error", *DebugName)
```

<a id="sym-1245305"></a>

## UE::__anon2b5b34b10111::FindEntryInHeader

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 64 · function

```
const Private::FLookupTableEntry * UE::__anon2b5b34b10111::FindEntryInHeader(const FPackageTrailer::FHeader & Header,const FIoHash & Id)
```

AST · строки 64–72

```
66 Объявляет — const Private::FLookupTableEntry* Entry = Header.PayloadLookupTable.FindByPredicate([&Id](const Private::FLookupTableEntry& Entry)->bool { return Entry.Identifier == Id; });
71 Возвращает Entry
```

<a id="sym-1245306"></a>

## UE::__anon2b5b34b10111::FindEntryInHeader::__anon2b5b34b10202

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 67 · function

```
bool UE::__anon2b5b34b10111::FindEntryInHeader::__anon2b5b34b10202(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&Id]
68 Возвращает Entry.Identifier == Id
```

<a id="sym-1245307"></a>

## UE::__anon2b5b34b10111::FindEntryInHeader

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 75 · function

```
Private::FLookupTableEntry * UE::__anon2b5b34b10111::FindEntryInHeader(FPackageTrailer::FHeader & Header,const FIoHash & Id)
```

AST · строки 75–83

```
77 Объявляет — Private::FLookupTableEntry* Entry = Header.PayloadLookupTable.FindByPredicate([&Id](const Private::FLookupTableEntry& Entry)->bool { return Entry.Identifier == Id; });
82 Возвращает Entry
```

<a id="sym-1245308"></a>

## UE::__anon2b5b34b10111::FindEntryInHeader::__anon2b5b34b10302

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 78 · function

```
bool UE::__anon2b5b34b10111::FindEntryInHeader::__anon2b5b34b10302(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&Id]
79 Возвращает Entry.Identifier == Id
```

<a id="sym-1245309"></a>

## UE::__anon2b5b34b10111::IsEntryValid

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 95 · function

```
bool UE::__anon2b5b34b10111::IsEntryValid(const Private::FLookupTableEntry & Entry,uint64 PayloadDataEndPoint)
```

AST · строки 95–120

```
98 Если (Entry.IsVirtualized())
100   Возвращает true
104 Если (Entry.OffsetInFile < 0)
106   Возвращает false
110 Если (Entry.IsLocal())
113   Если ((uint64)Entry.OffsetInFile + Entry.CompressedSize > PayloadDataEndPoint)
115     Возвращает false
119 Возвращает true
```

<a id="sym-1245310"></a>

## UE::Private::FLookupTableEntry::FLookupTableEntry

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 127 · function

```
UE::Private::FLookupTableEntry::FLookupTableEntry(const FIoHash & InIdentifier,uint64 InRawSize)
```

AST · строки 127–132

```
128 Инициализирует — : Identifier(InIdentifier) , RawSize(InRawSize)
130 Пустое тело функции.
```

<a id="sym-1245311"></a>

## UE::Private::FLookupTableEntry::Serialize

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 134 · function

```
void UE::Private::FLookupTableEntry::Serialize(FArchive & Ar,EPackageTrailerVersion PackageTrailerVersion)
```

AST · строки 134–151

```
136 Операция — Ar << Identifier
137 Операция — Ar << OffsetInFile
138 Операция — Ar << CompressedSize
139 Операция — Ar << RawSize
141 Если (Ar.IsSaving() || PackageTrailerVersion >= EPackageTrailerVersion::PAYLOAD_FLAGS)
143   Операция — Ar << Flags
144   Операция — Ar << FilterFlags
147 Если (Ar.IsSaving() || PackageTrailerVersion >= EPackageTrailerVersion::ACCESS_PER_PAYLOAD)
149   Операция — Ar << AccessMode
```

<a id="sym-1245312"></a>

## UE::FPackageTrailerBuilder::CreateFromTrailer

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 155 · function

```
FPackageTrailerBuilder UE::FPackageTrailerBuilder::CreateFromTrailer(const FPackageTrailer & Trailer,FArchive & Ar,FString DebugContext)
```

AST · строки 155–192

```
157 Объявляет — FPackageTrailerBuilder Builder(MoveTemp(DebugContext));
159 Перебор — for (const Private::FLookupTableEntry& Entry : Trailer.Header.PayloadLookupTable)
161   Вызывает checkf(!Entry.Identifier.IsZero(), TEXT("PackageTrailer for package should not contain invalid FIoHash entry. Package '%s'"), *Builder.GetDebugContext())
163   Выбор ветви — switch (Entry.AccessMode)
165     Ветка EPayloadAccessMode::Local
167       Объявляет — FCompressedBuffer Payload = Trailer.LoadLocalPayload(Entry.Identifier, Ar);
168       Вызывает Builder.LocalEntries.Add(Entry.Identifier, LocalEntry(MoveTemp(Payload), Entry.FilterFlags))
170       Выходит из ближайшего цикла или switch — break;
172     Ветка EPayloadAccessMode::Referenced
174       Вызывает Builder.ReferencedEntries.Add(Entry.Identifier, ReferencedEntry(Entry.OffsetInFile, Entry.CompressedSize, Entry.RawSize))
176       Выходит из ближайшего цикла или switch — break;
178     Ветка EPayloadAccessMode::Virtualized
180       Вызывает Builder.VirtualizedEntries.Add(Entry.Identifier, VirtualizedEntry(Entry.RawSize))
182       Выходит из ближайшего цикла или switch — break;
184     Ветка default
186       Вызывает checkNoEntry()
191 Возвращает Builder
```

<a id="sym-1245313"></a>

## UE::FPackageTrailerBuilder::CreateReferenceToTrailer

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 194 · function

```
TUniquePtr<UE::FPackageTrailerBuilder> UE::FPackageTrailerBuilder::CreateReferenceToTrailer(const class FPackageTrailer & Trailer,FString DebugContext)
```

AST · строки 194–234

```
196 Объявляет — TUniquePtr<UE::FPackageTrailerBuilder> Builder = MakeUnique<UE::FPackageTrailerBuilder>(MoveTemp(DebugContext));
198 Перебор — for (const Private::FLookupTableEntry& Entry : Trailer.Header.PayloadLookupTable)
200   Вызывает checkf(!Entry.Identifier.IsZero(), TEXT("PackageTrailer for package should not contain invalid FIoHash entry. Package '%s'"), *Builder->GetDebugContext())
202   Выбор ветви — switch (Entry.AccessMode)
204     Ветка EPayloadAccessMode::Local
206       Объявляет — const int64 AbsoluteOffset = Trailer.FindPayloadOffsetInFile(Entry.Identifier);
207       Вызывает checkf(AbsoluteOffset != INDEX_NONE, TEXT("PackageTrailer for package should not contain invalid payload offsets. Package '%s'"), *Builder->GetDebugContext())
209       Вызывает Builder->ReferencedEntries.Add(Entry.Identifier, ReferencedEntry(AbsoluteOffset, Entry.CompressedSize, Entry.RawSize))
211       Выходит из ближайшего цикла или switch — break;
213     Ветка EPayloadAccessMode::Referenced
215       Вызывает checkf(false, TEXT("Attempting to create a reference to a trailer that already contains reference payload entries. Package '%s'"), *Builder->GetDebugContext())
217       Выходит из ближайшего цикла или switch — break;
219     Ветка EPayloadAccessMode::Virtualized
221       Вызывает Builder->VirtualizedEntries.Add(Entry.Identifier, VirtualizedEntry(Entry.RawSize))
223       Выходит из ближайшего цикла или switch — break;
225     Ветка default
227       Вызывает checkNoEntry()
233 Возвращает Builder
```

<a id="sym-1245314"></a>

## UE::FPackageTrailerBuilder::FPackageTrailerBuilder

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 236 · function

```
UE::FPackageTrailerBuilder::FPackageTrailerBuilder(FString && InDebugContext)
```

AST · строки 236–239

```
237 Инициализирует — : DebugContext(MoveTemp(InDebugContext))
238 Пустое тело функции.
```

<a id="sym-1245315"></a>

## UE::FPackageTrailerBuilder::AddPayload

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 241 · function

```
void UE::FPackageTrailerBuilder::AddPayload(const FIoHash & Identifier,FCompressedBuffer Payload,UE::Virtualization::EPayloadFilterReason FilterFlags,AdditionalDataCallback && Callback)
```

AST · строки 241–247

```
243 Вызывает Callbacks.Emplace(MoveTemp(Callback))
245 Вызывает AddPayload(Identifier, Payload, FilterFlags)
```

<a id="sym-1245316"></a>

## UE::FPackageTrailerBuilder::AddPayload

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 249 · function

```
void UE::FPackageTrailerBuilder::AddPayload(const FIoHash & Identifier,FCompressedBuffer Payload,UE::Virtualization::EPayloadFilterReason FilterFlags)
```

AST · строки 249–267

```
251 Если (!Identifier.IsZero())
258   Если (LocalEntry* Entry = LocalEntries.Find(Identifier))
260     Обновляет Entry->FilterFlags операцией |= с FilterFlags
262   Иначе
264     Вызывает LocalEntries.Add(Identifier, LocalEntry(MoveTemp(Payload), FilterFlags))
```

<a id="sym-1245317"></a>

## UE::FPackageTrailerBuilder::AddVirtualizedPayload

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 269 · function

```
void UE::FPackageTrailerBuilder::AddVirtualizedPayload(const FIoHash & Identifier,int64 RawSize)
```

AST · строки 269–275

```
271 Если (!Identifier.IsZero())
273   Вызывает VirtualizedEntries.FindOrAdd(Identifier, VirtualizedEntry(RawSize))
```

<a id="sym-1245318"></a>

## UE::FPackageTrailerBuilder::UpdatePayloadAsLocal

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 277 · function

```
bool UE::FPackageTrailerBuilder::UpdatePayloadAsLocal(const FIoHash & Identifier,FCompressedBuffer Payload)
```

AST · строки 277–290

```
279 Вызывает check(ReferencedEntries.IsEmpty())
281 Если (!Identifier.IsZero() && VirtualizedEntries.Remove(Identifier) > 0)
283   Вызывает check(LocalEntries.Find(Identifier) == nullptr)
284   Вызывает LocalEntries.Add(Identifier, LocalEntry(MoveTemp(Payload), UE::Virtualization::EPayloadFilterReason::None))
286   Возвращает true
289 Возвращает false
```

<a id="sym-1245319"></a>

## UE::FPackageTrailerBuilder::BuildAndAppendTrailer

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 292 · function

```
bool UE::FPackageTrailerBuilder::BuildAndAppendTrailer(FLinkerSave * Linker,FArchive & DataArchive)
```

AST · строки 292–296

```
294 Объявляет — int64 CurrentOffset = DataArchive.Tell();
295 Возвращает BuildAndAppendTrailer(Linker, DataArchive, CurrentOffset)
```

<a id="sym-1245320"></a>

## UE::FPackageTrailerBuilder::BuildAndAppendTrailer

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 298 · function

```
bool UE::FPackageTrailerBuilder::BuildAndAppendTrailer(FLinkerSave * Linker,FArchive & DataArchive,int64 & InOutArchiveOffset)
```

AST с фрагментами · строки 298–404

```
305 Вызывает RemoveDuplicateEntries()
307 Объявляет — FPackageTrailer Trailer;
309 Записывает в Trailer.Header.Tag значение FPackageTrailer::FHeader::HeaderTag
310 Записывает в Trailer.Header.Version значение (int32)EPackageTrailerVersion::AUTOMATIC_VERSION
312 Записывает в Trailer.Header.HeaderLength значение CalculatePotentialHeaderSize()
314 Записывает в Trailer.Header.PayloadsDataLength значение 0
315 Вызывает Trailer.Header.PayloadLookupTable.Reserve(LocalEntries.Num() + ReferencedEntries.Num() + VirtualizedEntries.Num())
317 Перебор — for (const TPair<FIoHash, LocalEntry>& It : LocalEntries)
319   Вызывает checkf(!It.Key.IsZero(), TEXT("PackageTrailer should not contain invalid FIoHash values. Package '%s'"), *DebugContext)
321   Объявляет — Private::FLookupTableEntry& Entry = Trailer.Header.PayloadLookupTable.AddDefaulted_GetRef();
322   Записывает в Entry.Identifier значение It.Key
323   Записывает в Entry.OffsetInFile значение Trailer.Header.PayloadsDataLength
324   Записывает в Entry.CompressedSize значение It.Value.Payload.GetCompressedSize()
325   Записывает в Entry.RawSize значение It.Value.Payload.GetRawSize()
326   Записывает в Entry.AccessMode значение EPayloadAccessMode::Local
327   Записывает в Entry.Flags значение EPayloadFlags::None
328   Записывает в Entry.FilterFlags значение It.Value.FilterFlags
330   Обновляет Trailer.Header.PayloadsDataLength операцией += с It.Value.Payload.GetCompressedSize()
333 Перебор — for (const TPair<FIoHash, ReferencedEntry>& It : ReferencedEntries)
335   Вызывает checkf(!It.Key.IsZero(), TEXT("PackageTrailer should not contain invalid FIoHash values. Package '%s'"), *DebugContext)
337   Объявляет — Private::FLookupTableEntry& Entry = Trailer.Header.PayloadLookupTable.AddDefaulted_GetRef();
338   Записывает в Entry.Identifier значение It.Key
339   Записывает в Entry.OffsetInFile значение It.Value.Offset
340   Записывает в Entry.CompressedSize значение It.Value.CompressedSize
341   Записывает в Entry.RawSize значение It.Value.RawSize
342   Записывает в Entry.AccessMode значение EPayloadAccessMode::Referenced
345 Перебор — for (const TPair<FIoHash, VirtualizedEntry>& It : VirtualizedEntries)
347   Вызывает checkf(!It.Key.IsZero(), TEXT("PackageTrailer should not contain invalid FIoHash values. Package '%s'"), *DebugContext)
349   Объявляет — Private::FLookupTableEntry& Entry = Trailer.Header.PayloadLookupTable.AddDefaulted_GetRef();
350   Записывает в Entry.Identifier значение It.Key
351   Записывает в Entry.OffsetInFile значение INDEX_NONE
352   Записывает в Entry.CompressedSize значение INDEX_NONE
353   Записывает в Entry.RawSize значение It.Value.RawSize
354   Записывает в Entry.AccessMode значение EPayloadAccessMode::Virtualized
359 Записывает в Trailer.PackageTrailerOffset значение InOutArchiveOffset
361 Объявляет — const int64 TrailerPositionInDataArchive = DataArchive.Tell();
362 Операция — DataArchive << Trailer.Header
364 Вызывает checkf((TrailerPositionInDataArchive + Trailer.Header.HeaderLength) == DataArchive.Tell(), TEXT("Header length was calculated as %d bytes but we wrote %" INT64_FMT " bytes!"), Trailer.Header.HeaderLength, DataArchive.Tell() - TrailerPositionInDataArchive)
369 Объявляет — const int64 PayloadPosInDataArchive = DataArchive.Tell();
371 Перебор — for (TPair<FIoHash, LocalEntry>& It : LocalEntries)
373   Операция — DataArchive << It.Value.Payload
376 Вызывает checkf((PayloadPosInDataArchive + Trailer.Header.PayloadsDataLength) == DataArchive.Tell(), TEXT("Total payload length was calculated as %" INT64_FMT " bytes but we wrote %" INT64_FMT " bytes!"), Trailer.Header.PayloadsDataLength, DataArchive.Tell() - PayloadPosInDataArchive)
381 Объявляет — FPackageTrailer::FFooter Footer = Trailer.CreateFooter();
382 Операция — DataArchive << Footer
384 Вызывает checkf((TrailerPositionInDataArchive + Footer.TrailerLength) == DataArchive.Tell(), TEXT("Trailer length was calculated as %" INT64_FMT " bytes but we wrote %" INT64_FMT " bytes!"), Footer.TrailerLength, DataArchive.Tell() - TrailerPositionInDataArchive)
391 Если (Linker != nullptr)
393   Перебор — for (const AdditionalDataCallback& Callback : Callbacks)
395     Вызывает Callback(*Linker, Trailer)
400 Вызывает check(CalculateTrailerLength() == (DataArchive.Tell() - TrailerPositionInDataArchive) || DataArchive.IsError())
401 Обновляет InOutArchiveOffset операцией += с DataArchive.Tell() - TrailerPositionInDataArchive
403 Возвращает !DataArchive.IsError()
```

<a id="sym-1245321"></a>

## UE::FPackageTrailerBuilder::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 406 · function

```
bool UE::FPackageTrailerBuilder::IsEmpty() const
```

AST · строки 406–409

```
408 Возвращает LocalEntries.IsEmpty() && ReferencedEntries.IsEmpty() && VirtualizedEntries.IsEmpty()
```

<a id="sym-1245322"></a>

## UE::FPackageTrailerBuilder::IsLocalPayloadEntry

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 411 · function

```
bool UE::FPackageTrailerBuilder::IsLocalPayloadEntry(const FIoHash & Identifier) const
```

AST · строки 411–414

```
413 Возвращает LocalEntries.Find(Identifier) != nullptr
```

<a id="sym-1245323"></a>

## UE::FPackageTrailerBuilder::IsReferencedPayloadEntry

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 416 · function

```
bool UE::FPackageTrailerBuilder::IsReferencedPayloadEntry(const FIoHash & Identifier) const
```

AST · строки 416–419

```
418 Возвращает ReferencedEntries.Find(Identifier) != nullptr
```

<a id="sym-1245324"></a>

## UE::FPackageTrailerBuilder::IsVirtualizedPayloadEntry

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 421 · function

```
bool UE::FPackageTrailerBuilder::IsVirtualizedPayloadEntry(const FIoHash & Identifier) const
```

AST · строки 421–424

```
423 Возвращает VirtualizedEntries.Find(Identifier) != nullptr
```

<a id="sym-1245325"></a>

## UE::FPackageTrailerBuilder::CalculateTrailerLength

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 426 · function

```
uint64 UE::FPackageTrailerBuilder::CalculateTrailerLength()
```

AST · строки 426–437

```
430 Вызывает RemoveDuplicateEntries()
432 Объявляет — const uint64 HeaderLength = (uint64)CalculatePotentialHeaderSize();
433 Объявляет — const uint64 PayloadsLength = CalculatePotentialPayloadSize();
434 Объявляет — const uint64 FooterLength = FPackageTrailer::FFooter::SizeOnDisk;
436 Возвращает HeaderLength + PayloadsLength + FooterLength
```

<a id="sym-1245326"></a>

## UE::FPackageTrailerBuilder::GetNumPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 439 · function

```
int32 UE::FPackageTrailerBuilder::GetNumPayloads() const
```

AST · строки 439–442

```
441 Возвращает GetNumLocalPayloads() + GetNumReferencedPayloads() + GetNumVirtualizedPayloads()
```

<a id="sym-1245327"></a>

## UE::FPackageTrailerBuilder::GetNumLocalPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 444 · function

```
int32 UE::FPackageTrailerBuilder::GetNumLocalPayloads() const
```

Возвращает результат LocalEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает LocalEntries.Num()
```

<a id="sym-1245328"></a>

## UE::FPackageTrailerBuilder::GetNumReferencedPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 449 · function

```
int32 UE::FPackageTrailerBuilder::GetNumReferencedPayloads() const
```

Возвращает результат ReferencedEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает ReferencedEntries.Num()
```

<a id="sym-1245329"></a>

## UE::FPackageTrailerBuilder::GetNumVirtualizedPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 454 · function

```
int32 UE::FPackageTrailerBuilder::GetNumVirtualizedPayloads() const
```

Возвращает результат VirtualizedEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает VirtualizedEntries.Num()
```

<a id="sym-1245330"></a>

## UE::FPackageTrailerBuilder::CalculatePotentialHeaderSize

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 459 · function

```
uint32 UE::FPackageTrailerBuilder::CalculatePotentialHeaderSize() const
```

AST · строки 459–464

```
461 Объявляет — const uint32 DynamicHeaderSizeOnDisk = (GetNumPayloads() * Private::FLookupTableEntry::SizeOnDisk);
463 Возвращает FPackageTrailer::FHeader::StaticHeaderSizeOnDisk + DynamicHeaderSizeOnDisk
```

<a id="sym-1245331"></a>

## UE::FPackageTrailerBuilder::CalculatePotentialPayloadSize

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 466 · function

```
uint64 UE::FPackageTrailerBuilder::CalculatePotentialPayloadSize() const
```

AST · строки 466–477

```
468 Объявляет — uint64 PayloadsLength = 0;
469 Перебор — for (const TPair<FIoHash, LocalEntry>& KV : LocalEntries)
471   Объявляет — const FCompressedBuffer& Payload = KV.Value.Payload;
473   Обновляет PayloadsLength операцией += с Payload.GetCompressedSize()
476 Возвращает PayloadsLength
```

<a id="sym-1245332"></a>

## UE::FPackageTrailerBuilder::RemoveDuplicateEntries

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 479 · function

```
void UE::FPackageTrailerBuilder::RemoveDuplicateEntries()
```

AST · строки 479–506

```
481 Цикл — for (auto Iter = LocalEntries.CreateIterator(); Iter; ++Iter)
483   Если (VirtualizedEntries.Contains(Iter.Key()))
485     Вызывает UE_LOGF(LogSerialization, Verbose, "Replacing localized payload '%ls' with the virtualized version when building the package trailer for '%ls'", *LexToString(Iter.Key()), *DebugContext)
490     Вызывает Iter.RemoveCurrent()
494 Цикл — for (auto Iter = ReferencedEntries.CreateIterator(); Iter; ++Iter)
496   Если (VirtualizedEntries.Contains(Iter.Key()))
498     Вызывает UE_LOGF(LogSerialization, Verbose, "Replacing localized payload '%ls' with the virtualized version when building the package trailer for '%ls'", *LexToString(Iter.Key()), *DebugContext)
503     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1245333"></a>

## UE::FPackageTrailer::TryLoadFromPackage

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 508 · function

```
bool UE::FPackageTrailer::TryLoadFromPackage(const FPackagePath & PackagePath,FPackageTrailer & OutTrailer)
```

AST · строки 508–523

```
511 Объявляет — TUniquePtr<FArchive> PackageAr = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName());
513 Если (PackageAr.IsValid())
515   Вызывает PackageAr->Seek(PackageAr->TotalSize())
516   Возвращает OutTrailer.TryLoadBackwards(*PackageAr)
518 Иначе
520   Вызывает LogPackageOpenFailureMessage(PackagePath.GetDebugName())
521   Возвращает false
```

<a id="sym-1245334"></a>

## UE::FPackageTrailer::TryLoadFromFile

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 525 · function

```
bool UE::FPackageTrailer::TryLoadFromFile(const FString & Path,FPackageTrailer & OutTrailer)
```

AST · строки 525–539

```
527 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileReader(*Path));
529 Если (PackageAr.IsValid())
531   Вызывает PackageAr->Seek(PackageAr->TotalSize())
532   Возвращает OutTrailer.TryLoadBackwards(*PackageAr)
534 Иначе
536   Вызывает LogPackageOpenFailureMessage(Path)
537   Возвращает false
```

<a id="sym-1245335"></a>

## UE::FPackageTrailer::TryLoadFromArchive

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 541 · function

```
bool UE::FPackageTrailer::TryLoadFromArchive(FArchive & Ar,FPackageTrailer & OutTrailer)
```

AST · строки 541–545

```
543 Вызывает Ar.Seek(Ar.TotalSize())
544 Возвращает OutTrailer.TryLoadBackwards(Ar)
```

<a id="sym-1245336"></a>

## UE::FPackageTrailer::TryLoad

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 547 · function

```
bool UE::FPackageTrailer::TryLoad(FArchive & Ar)
```

AST · строки 547–617

```
549 Вызывает check(Ar.IsLoading())
551 Записывает в PackageTrailerOffset значение Ar.Tell()
553 Записывает в Header.Tag значение 0
554 Операция — Ar << Header.Tag
557 Если (Header.Tag != FPackageTrailer::FHeader::HeaderTag)
559   Возвращает false
562 Операция — Ar << Header.Version
563 Операция — Ar << Header.HeaderLength
564 Операция — Ar << Header.PayloadsDataLength
567 Объявляет — const FGuardedInt64 FinalTrailerBytePos = FGuardedInt64(PackageTrailerOffset) + Header.HeaderLength + FGuardedInt64(Header.PayloadsDataLength);
568 Если (FinalTrailerBytePos.InvalidOrGreaterThan(Ar.TotalSize()))
570   Вызывает Ar.SetError()
571   Возвращает false
574 Объявляет — EPayloadAccessMode LegacyAccessMode = EPayloadAccessMode::Local;
575 Если (Header.Version < (uint32)EPackageTrailerVersion::ACCESS_PER_PAYLOAD)
577   Операция — Ar << LegacyAccessMode
580 Объявляет — int32 NumPayloads = 0;
581 Операция — Ar << NumPayloads
584 Если (Ar.IsError())
586   Возвращает false
590 Если (NumPayloads * Private::FLookupTableEntry::SizeOnDisk > Header.HeaderLength)
592   Вызывает Ar.SetError()
593   Возвращает false
596 Вызывает Header.PayloadLookupTable.Reserve(NumPayloads)
598 Цикл — for (int32 Index = 0; Index < NumPayloads; ++Index)
600   Объявляет — Private::FLookupTableEntry& Entry = Header.PayloadLookupTable.AddDefaulted_GetRef();
601   Вызывает Entry.Serialize(Ar, (EPackageTrailerVersion)Header.Version)
603   Если (!IsEntryValid(Entry, Header.PayloadsDataLength))
606     Вызывает Ar.SetError()
607     Возвращает false
610   Если (Header.Version < (uint32)EPackageTrailerVersion::ACCESS_PER_PAYLOAD)
612     Записывает в Entry.AccessMode значение Entry.OffsetInFile != INDEX_NONE ? LegacyAccessMode : EPayloadAccessMode::Virtualized
616 Возвращает !Ar.IsError()
```

<a id="sym-1245337"></a>

## UE::FPackageTrailer::TryLoadBackwards

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 619 · function

```
bool UE::FPackageTrailer::TryLoadBackwards(FArchive & Ar)
```

AST · строки 619–665

```
621 Вызывает check(Ar.IsLoading())
623 Объявляет — const int64 FooterPos = Ar.Tell() - (int64)FFooter::SizeOnDisk;
624 Если (FooterPos <= 0)
626   Возвращает false
629 Вызывает Ar.Seek(FooterPos)
631 Объявляет — FFooter Footer;
633 Операция — Ar << Footer.Tag
634 Операция — Ar << Footer.TrailerLength
635 Операция — Ar << Footer.PackageTag
638 Если (Ar.IsError())
640   Возвращает false
644 Если (Footer.PackageTag != PACKAGE_FILE_TAG)
646   Вызывает Ar.SetError()
647   Возвращает false
651 Если (Footer.Tag != FFooter::FooterTag)
653   Возвращает false
656 Вызывает Ar.Seek(Ar.Tell() - Footer.TrailerLength)
659 Если (Ar.IsError())
661   Возвращает false
664 Возвращает TryLoad(Ar)
```

<a id="sym-1245338"></a>

## UE::FPackageTrailer::LoadLocalPayload

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 667 · function

```
FCompressedBuffer UE::FPackageTrailer::LoadLocalPayload(const FIoHash & Id,FArchive & Ar) const
```

AST · строки 667–695

```
671 Объявляет — const Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Id);
673 Если (Entry == nullptr || Entry->AccessMode != EPayloadAccessMode::Local)
675   Возвращает FCompressedBuffer()
678 Объявляет — const FGuardedInt64 PayloadOffsetInFile = FGuardedInt64(PackageTrailerOffset) + Header.HeaderLength + Entry->OffsetInFile;
679 Если (PayloadOffsetInFile.InvalidOrLessThan(0) || PayloadOffsetInFile.InvalidOrGreaterOrEqual(Ar.TotalSize()))
681   Вызывает UE_LOGF(LogSerialization, Warning, "Unable to load payload '%ls' from disk, it's offset is outside of the valid range (0-%lld) from archive '%ls'", *LexToString(Id), Ar.Tell(), *Ar.GetArchiveName())
686   Возвращает FCompressedBuffer()
689 Вызывает Ar.Seek(PayloadOffsetInFile.Get(0))
691 Объявляет — FCompressedBuffer Payload;
692 Операция — Ar << Payload
694 Возвращает Payload
```

<a id="sym-1245339"></a>

## UE::FPackageTrailer::UpdatePayloadAsVirtualized

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 697 · function

```
bool UE::FPackageTrailer::UpdatePayloadAsVirtualized(const FIoHash & Identifier)
```

AST · строки 697–713

```
699 Объявляет — Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Identifier);
701 Если (Entry != nullptr)
703   Записывает в Entry->AccessMode значение EPayloadAccessMode::Virtualized
704   Записывает в Entry->OffsetInFile значение INDEX_NONE
705   Записывает в Entry->CompressedSize значение INDEX_NONE
707   Возвращает true
709 Иначе
711   Возвращает false
```

<a id="sym-1245340"></a>

## UE::FPackageTrailer::ForEachPayload

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 715 · function

```
void UE::FPackageTrailer::ForEachPayload(TFunctionRef<void (const FIoHash &,uint64,uint64,EPayloadAccessMode,UE::Virtualization::EPayloadFilterReason)> Callback) const
```

AST · строки 715–721

```
717 Перебор — for (const Private::FLookupTableEntry& Entry : Header.PayloadLookupTable)
719   Вызывает Callback(Entry.Identifier, Entry.CompressedSize, Entry.RawSize, Entry.AccessMode, Entry.FilterFlags)
```

<a id="sym-1245341"></a>

## UE::FPackageTrailer::FindPayloadStatus

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 723 · function

```
EPayloadStatus UE::FPackageTrailer::FindPayloadStatus(const FIoHash & Id) const
```

AST · строки 723–747

```
725 Объявляет — const Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Id);
727 Если (Entry == nullptr)
729   Возвращает EPayloadStatus::NotFound
732 Выбор ветви — switch (Entry->AccessMode)
734   Ветка EPayloadAccessMode::Local
735     Возвращает EPayloadStatus::StoredLocally
737   Ветка EPayloadAccessMode::Referenced
738     Возвращает EPayloadStatus::StoredAsReference
740   Ветка EPayloadAccessMode::Virtualized
741     Возвращает EPayloadStatus::StoredVirtualized
743   Ветка default
744     Вызывает checkNoEntry()
745     Возвращает EPayloadStatus::NotFound
```

<a id="sym-1245342"></a>

## UE::FPackageTrailer::FindPayloadOffsetInFile

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 749 · function

```
int64 UE::FPackageTrailer::FindPayloadOffsetInFile(const FIoHash & Id) const
```

AST · строки 749–780

```
751 Если (!Id.IsZero())
753   Объявляет — const Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Id);
756   Вызывает check(PackageTrailerOffset != INDEX_NONE)
757   Вызывает check(Header.PayloadsDataLength != INDEX_NONE)
758   Вызывает check(Entry != nullptr)
760   Выбор ветви — switch (Entry->AccessMode)
762     Ветка EPayloadAccessMode::Local
763       Возвращает PackageTrailerOffset + Header.HeaderLength + Entry->OffsetInFile
765     Ветка EPayloadAccessMode::Referenced
766       Возвращает Entry->OffsetInFile
768     Ветка EPayloadAccessMode::Virtualized
769       Возвращает INDEX_NONE
771     Ветка default
772       Вызывает checkNoEntry()
773       Возвращает INDEX_NONE
776 Иначе
778   Возвращает INDEX_NONE
```

<a id="sym-1245343"></a>

## UE::FPackageTrailer::FindPayloadSizeOnDisk

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 782 · function

```
int64 UE::FPackageTrailer::FindPayloadSizeOnDisk(const FIoHash & Id) const
```

AST · строки 782–795

```
784 Если (!Id.IsZero())
786   Объявляет — const Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Id);
788   Если (Entry != nullptr)
790     Возвращает Entry->CompressedSize
794 Возвращает INDEX_NONE
```

<a id="sym-1245344"></a>

## UE::FPackageTrailer::GetTrailerLength

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 797 · function

```
int64 UE::FPackageTrailer::GetTrailerLength() const
```

AST · строки 797–800

```
799 Возвращает Header.HeaderLength + Header.PayloadsDataLength + FFooter::SizeOnDisk
```

<a id="sym-1245345"></a>

## UE::FPackageTrailer::GetPayloadInfo

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 802 · function

```
FPayloadInfo UE::FPackageTrailer::GetPayloadInfo(const FIoHash & Id) const
```

AST · строки 802–823

```
804 Объявляет — const Private::FLookupTableEntry* Entry = FindEntryInHeader(Header, Id);
806 Если (Entry != nullptr)
808   Объявляет — FPayloadInfo Info;
810   Записывает в Info.OffsetInFile значение Entry->OffsetInFile
811   Записывает в Info.CompressedSize значение Entry->CompressedSize
812   Записывает в Info.RawSize значение Entry->RawSize
813   Записывает в Info.AccessMode значение Entry->AccessMode
814   Записывает в Info.Flags значение Entry->Flags
815   Записывает в Info.FilterFlags значение Entry->FilterFlags
817   Возвращает Info
819 Иначе
821   Возвращает FPayloadInfo()
```

<a id="sym-1245346"></a>

## UE::FPackageTrailer::GetPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 825 · function

```
TArray<FIoHash> UE::FPackageTrailer::GetPayloads(EPayloadStorageType StorageType) const
```

AST · строки 825–858

```
827 Объявляет — TArray<FIoHash> Identifiers;
828 Вызывает Identifiers.Reserve(Header.PayloadLookupTable.Num())
830 Перебор — for (const Private::FLookupTableEntry& Entry : Header.PayloadLookupTable)
832   Выбор ветви — switch (StorageType)
834     Ветка EPayloadStorageType::Any
835       Вызывает Identifiers.Add(Entry.Identifier)
836       Выходит из ближайшего цикла или switch — break;
838     Ветка EPayloadStorageType::Local
839       Если (Entry.IsLocal())
841         Вызывает Identifiers.Add(Entry.Identifier)
843       Выходит из ближайшего цикла или switch — break;
845     Ветка EPayloadStorageType::Virtualized
846       Если (Entry.IsVirtualized())
848         Вызывает Identifiers.Add(Entry.Identifier)
850       Выходит из ближайшего цикла или switch — break;
852     Ветка default
853       Вызывает checkNoEntry()
857 Возвращает Identifiers
```

<a id="sym-1245347"></a>

## UE::FPackageTrailer::GetNumPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 860 · function

```
int32 UE::FPackageTrailer::GetNumPayloads(EPayloadStorageType Type) const
```

AST · строки 860–887

```
862 Объявляет — int32 Count = 0;
864 Выбор ветви — switch (Type)
866   Ветка EPayloadStorageType::Any
867     Записывает в Count значение Header.PayloadLookupTable.Num()
868     Выходит из ближайшего цикла или switch — break;
870   Ветка EPayloadStorageType::Local
871     Записывает в Count значение (int32)Algo::CountIf(Header.PayloadLookupTable, [](const Private::FLookupTableEntry& Entry) { return Entry.AccessMode == EPayloadAccessMode::Local; })
872     Выходит из ближайшего цикла или switch — break;
874   Ветка EPayloadStorageType::Referenced
875     Записывает в Count значение (int32)Algo::CountIf(Header.PayloadLookupTable, [](const Private::FLookupTableEntry& Entry) { return Entry.AccessMode == EPayloadAccessMode::Referenced; })
876     Выходит из ближайшего цикла или switch — break;
878   Ветка EPayloadStorageType::Virtualized
879     Записывает в Count значение (int32)Algo::CountIf(Header.PayloadLookupTable, [](const Private::FLookupTableEntry& Entry) { return Entry.AccessMode == EPayloadAccessMode::Virtualized; })
880     Выходит из ближайшего цикла или switch — break;
882   Ветка default
883     Вызывает checkNoEntry()
886 Возвращает Count
```

<a id="sym-1245348"></a>

## UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10402

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 871 · function

```
UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10402(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 871–871

```
871 Захват лямбды — []
871 Возвращает Entry.AccessMode == EPayloadAccessMode::Local
```

<a id="sym-1245349"></a>

## UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10502

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 875 · function

```
UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10502(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — []
875 Возвращает Entry.AccessMode == EPayloadAccessMode::Referenced
```

<a id="sym-1245350"></a>

## UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10602

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 879 · function

```
UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10602(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 879–879

```
879 Захват лямбды — []
879 Возвращает Entry.AccessMode == EPayloadAccessMode::Virtualized
```

<a id="sym-1245351"></a>

## UE::FPackageTrailer::GetPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 889 · function

```
TArray<FIoHash> UE::FPackageTrailer::GetPayloads(EPayloadFilter Filter) const
```

AST · строки 889–911

```
891 Объявляет — TArray<FIoHash> Identifiers;
892 Вызывает Identifiers.Reserve(Header.PayloadLookupTable.Num())
894 Перебор — for (const Private::FLookupTableEntry& Entry : Header.PayloadLookupTable)
896   Выбор ветви — switch (Filter)
898     Ветка EPayloadFilter::CanVirtualize
899       Если (Entry.IsLocal() && Entry.FilterFlags == UE::Virtualization::EPayloadFilterReason::None)
901         Вызывает Identifiers.Add(Entry.Identifier)
903       Выходит из ближайшего цикла или switch — break;
905     Ветка default
906       Вызывает checkNoEntry()
910 Возвращает Identifiers
```

<a id="sym-1245352"></a>

## UE::FPackageTrailer::GetNumPayloads

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 913 · function

```
int32 UE::FPackageTrailer::GetNumPayloads(EPayloadFilter Filter) const
```

AST · строки 913–931

```
915 Объявляет — int32 Count = 0;
917 Выбор ветви — switch (Filter)
919   Ветка EPayloadFilter::CanVirtualize
920     Записывает в Count значение (int32)Algo::CountIf(Header.PayloadLookupTable, [](const Private::FLookupTableEntry& Entry) { return Entry.AccessMode == EPayloadAccessMode::Local && Entry.FilterFlags == UE::Virtualization::EPayloadFilterReason::None; })
924     Выходит из ближайшего цикла или switch — break;
926   Ветка default
927     Вызывает checkNoEntry()
930 Возвращает Count
```

<a id="sym-1245353"></a>

## UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10702

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 921 · function

```
UE::FPackageTrailer::GetNumPayloads::__anon2b5b34b10702(const Private::FLookupTableEntry& Entry)
```

Лямбда AST · строки 921–923

```
920 Захват лямбды — []
922 Возвращает Entry.AccessMode == EPayloadAccessMode::Local && Entry.FilterFlags == UE::Virtualization::EPayloadFilterReason::None
```

<a id="sym-1245354"></a>

## UE::FPackageTrailer::CreateFooter

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 932 · function

```
FPackageTrailer::FFooter UE::FPackageTrailer::CreateFooter() const
```

AST · строки 932–941

```
934 Объявляет — FFooter Footer;
936 Записывает в Footer.Tag значение FPackageTrailer::FFooter::FooterTag
937 Записывает в Footer.TrailerLength значение Header.HeaderLength + Header.PayloadsDataLength + FPackageTrailer::FFooter::SizeOnDisk
938 Записывает в Footer.PackageTag значение PACKAGE_FILE_TAG
940 Возвращает Footer
```

<a id="sym-1245355"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 943 · function

```
FArchive & UE::operator <<(FArchive & Ar,FPackageTrailer::FHeader & Header)
```

Границы Ctags · строки 943–962

```
946 Записывает в Header.Version значение (int32)EPackageTrailerVersion::AUTOMATIC_VERSION
948 Операция — Ar << Header.Tag
949 Операция — Ar << Header.Version
950 Операция — Ar << Header.HeaderLength
951 Операция — Ar << Header.PayloadsDataLength
953 Объявляет — int32 NumPayloads = Header.PayloadLookupTable.Num();
954 Операция — Ar << NumPayloads
956 Перебор — for (Private::FLookupTableEntry& Entry : Header.PayloadLookupTable)
958   Вызывает Entry.Serialize(Ar, (EPackageTrailerVersion)Header.Version)
961 Возвращает Ar
```

<a id="sym-1245356"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 964 · function

```
FArchive & UE::operator <<(FArchive & Ar,FPackageTrailer::FFooter & Footer)
```

Границы Ctags · строки 964–971

```
966 Операция — Ar << Footer.Tag
967 Операция — Ar << Footer.TrailerLength
968 Операция — Ar << Footer.PackageTag
970 Возвращает Ar
```

<a id="sym-1245357"></a>

## UE::FindPayloadsInPackageFile

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 973 · function

```
bool UE::FindPayloadsInPackageFile(const FPackagePath & PackagePath,EPayloadStorageType Filter,TArray<FIoHash> & OutPayloadIds)
```

AST · строки 973–1005

```
975 Если (FPackageName::IsTextPackageExtension(PackagePath.GetHeaderExtension()))
977   Вызывает UE_LOGF(LogSerialization, Warning, "Attempting to call 'FindPayloadsInPackageFile' on a text based asset '%ls' this is not currently supported", *PackagePath.GetDebugName())
978   Возвращает false
981 Объявляет — TUniquePtr<FArchive> Ar = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName());
983 Если (Ar.IsValid())
985   Вызывает Ar->Seek(Ar->TotalSize())
987   Объявляет — FPackageTrailer Trailer;
989   Если (Trailer.TryLoadBackwards(*Ar))
991     Записывает в OutPayloadIds значение Trailer.GetPayloads(Filter)
992     Возвращает true
994   Иначе
996     Вызывает UE_LOGF(LogSerialization, Warning, "Failed to parse the FPackageTrailer for '%ls'", *PackagePath.GetDebugName())
997     Возвращает false
1000 Иначе
1002   Вызывает UE_LOGF(LogSerialization, Warning, "Unable to open '%ls' for reading", *PackagePath.GetDebugName())
1003   Возвращает false
```

<a id="sym-1245358"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 1009 · function

```
FString LexToString(UE::Virtualization::EPayloadFilterReason FilterFlags)
```

AST · строки 1009–1077

```
1011 Объявляет — using namespace UE::Virtualization;
1013 Если (FilterFlags == EPayloadFilterReason::None)
1015   Возвращает TEXT("None")
1017 Иначе
1019   Объявляет — TStringBuilder<512> Builder;
1020   Объявляет — auto AddSeparatorIfNeeded = [&Builder]() { if (Builder.Len() != 0) { Builder << TEXT("|"); } };
1028   Если (EnumHasAllFlags(FilterFlags, EPayloadFilterReason::Asset))
1030     Операция — Builder << TEXT("Asset")
1033   Если (EnumHasAllFlags(FilterFlags, EPayloadFilterReason::Path))
1035     Вызывает AddSeparatorIfNeeded()
1036     Операция — Builder << TEXT("Path")
1039   Если (EnumHasAllFlags(FilterFlags, EPayloadFilterReason::MinSize))
1041     Вызывает AddSeparatorIfNeeded()
1042     Операция — Builder << TEXT("MinSize")
1045   Если (EnumHasAllFlags(FilterFlags, EPayloadFilterReason::EditorBulkDataCode))
1047     Вызывает AddSeparatorIfNeeded()
1048     Операция — Builder << TEXT("EditorBulkDataCode")
1051   Если (EnumHasAllFlags(FilterFlags, EPayloadFilterReason::MapContent))
1053     Вызывает AddSeparatorIfNeeded()
1054     Операция — Builder << TEXT("MapContent")
1062   Объявляет — const uint16 Mask = ~uint16( EPayloadFilterReason::Asset | EPayloadFilterReason::Path | EPayloadFilterReason::MinSize | EPayloadFilterReason::EditorBulkDataCode | EPayloadFilterReason::MapContent);
1068   Объявляет — const bool bHasUnknownBits = ((uint16)FilterFlags & Mask) != 0;
1069   Если (bHasUnknownBits)
1071     Вызывает AddSeparatorIfNeeded()
1072     Операция — Builder << TEXT("UnknownBits")
1075   Возвращает Builder.ToString()
```

<a id="sym-1245359"></a>

## LexToString::__anon2b5b34b10802

Source/Runtime/CoreUObject/Private/UObject/PackageTrailer.cpp, строка 1021 · function

```
LexToString::__anon2b5b34b10802()
```

Лямбда AST · строки 1021–1026

```
1020 Захват лямбды — [&Builder]
1022 Если (Builder.Len() != 0)
1024   Операция — Builder << TEXT("|")
```

<a id="sym-1245360"></a>

## PPXPreviewOverrides::SetPPXPreviewOverrides

Source/Runtime/CoreUObject/Private/UObject/PerPlatformProperties.cpp, строка 16 · function

```
void PPXPreviewOverrides::SetPPXPreviewOverrides(FName & InPerPlatformOverride,FName & InPerPlatformGroupOverride)
```

AST · строки 16–20

```
18 Записывает в PerPlatformOverride значение InPerPlatformOverride
19 Записывает в PerPlatformGroupOverride значение InPerPlatformGroupOverride
```

<a id="sym-1245361"></a>

## FPerPlatformInt::ToString

Source/Runtime/CoreUObject/Private/UObject/PerPlatformProperties.cpp, строка 34 · function

```
FString FPerPlatformInt::ToString() const
```

AST · строки 34–50

```
36 Объявляет — FString Result = FString::FromInt(Default);
38 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Объявляет — TArray<FName> SortedPlatforms;
40   Вызывает PerPlatform.GetKeys(/*out*/ SortedPlatforms)
41   Вызывает SortedPlatforms.Sort(FNameLexicalLess())
43   Перебор — for (FName Platform : SortedPlatforms)
45     Записывает в Result значение FString::Printf(TEXT("%s, %s=%d"), *Result, *Platform.ToString(), PerPlatform.FindChecked(Platform))
49 Возвращает Result
```

<a id="sym-1245362"></a>

## FPrimaryAssetType::ExportTextItem

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 12 · function

```
bool FPrimaryAssetType::ExportTextItem(FString & ValueStr,FPrimaryAssetType const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 12–24

```
14 Если (!(PortFlags & PPF_Delimited))
16   Обновляет ValueStr операцией += с ToString()
18 Иначе
20   Обновляет ValueStr операцией += с FString::Printf(TEXT("\"%s\""), *ToString().ReplaceCharWithEscapedChar())
23 Возвращает true
```

<a id="sym-1245363"></a>

## FPrimaryAssetType::ImportTextItem

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 26 · function

```
bool FPrimaryAssetType::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 26–41

```
29 Объявляет — FString ImportedString;
30 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, ImportedString, 1);
32 Если (!NewBuffer)
34   Возвращает false
37 Записывает в *this значение FPrimaryAssetType(*ImportedString)
38 Записывает в Buffer значение NewBuffer
40 Возвращает true
```

<a id="sym-1245364"></a>

## FPrimaryAssetType::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 43 · function

```
bool FPrimaryAssetType::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 43–61

```
45 Если (Tag.Type == NAME_NameProperty)
47   Объявляет — FName InName;
48   Операция — Slot << InName
49   Записывает в *this значение FPrimaryAssetType(InName)
50   Возвращает true
52 Иначе
52   Если (Tag.Type == NAME_StrProperty)
54     Объявляет — FString InString;
55     Операция — Slot << InString
56     Записывает в *this значение FPrimaryAssetType(*InString)
57     Возвращает true
60 Возвращает false
```

<a id="sym-1245365"></a>

## FPrimaryAssetId::ParseTypeAndName

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 63 · function

```
FPrimaryAssetId FPrimaryAssetId::ParseTypeAndName(const TCHAR * TypeAndName,uint32 Len)
```

AST · строки 63–76

```
65 Цикл — for (uint32 Idx = 0; Idx < Len; ++Idx)
67   Если (TypeAndName[Idx] == ':')
69     Объявляет — FName Type(Idx, TypeAndName);
70     Объявляет — FName Name(Len - Idx - 1, TypeAndName + Idx + 1);
71     Возвращает FPrimaryAssetId(Type, Name)
75 Возвращает FPrimaryAssetId()
```

<a id="sym-1245366"></a>

## FPrimaryAssetId::ParseTypeAndName

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 78 · function

```
FPrimaryAssetId FPrimaryAssetId::ParseTypeAndName(FName TypeAndName)
```

AST · строки 78–83

```
80 Объявляет — TCHAR Str[FName::StringBufferSize];
81 Объявляет — uint32 Len = TypeAndName.ToString(Str);
82 Возвращает ParseTypeAndName(Str, Len)
```

<a id="sym-1245367"></a>

## FPrimaryAssetId::ExportTextItem

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 85 · function

```
bool FPrimaryAssetId::ExportTextItem(FString & ValueStr,FPrimaryAssetId const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 85–97

```
87 Если (!(PortFlags & PPF_Delimited))
89   Обновляет ValueStr операцией += с ToString()
91 Иначе
93   Обновляет ValueStr операцией += с FString::Printf(TEXT("\"%s\""), *ToString().ReplaceCharWithEscapedChar())
96 Возвращает true
```

<a id="sym-1245368"></a>

## FPrimaryAssetId::ImportTextItem

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 99 · function

```
bool FPrimaryAssetId::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 99–114

```
102 Объявляет — FString ImportedString;
103 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, ImportedString, 1);
105 Если (!NewBuffer)
107   Возвращает false
110 Записывает в *this значение FPrimaryAssetId(ImportedString)
111 Записывает в Buffer значение NewBuffer
113 Возвращает true
```

<a id="sym-1245369"></a>

## FPrimaryAssetId::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 116 · function

```
bool FPrimaryAssetId::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 116–134

```
118 Если (Tag.Type == NAME_NameProperty)
120   Объявляет — FName InName;
121   Операция — Slot << InName
122   Записывает в *this значение FPrimaryAssetId(InName.ToString())
123   Возвращает true
125 Иначе
125   Если (Tag.Type == NAME_StrProperty)
127     Объявляет — FString InString;
128     Операция — Slot << InString
129     Записывает в *this значение FPrimaryAssetId(InString)
130     Возвращает true
133 Возвращает false
```

<a id="sym-1245370"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 136 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FPrimaryAssetId & Id)
```

Границы Ctags · строки 136–139

```
138 Возвращает Builder << Id.PrimaryAssetType.GetName() << ":" << Id.PrimaryAssetName
```

<a id="sym-1245371"></a>

## SerializeForLog

Source/Runtime/CoreUObject/Private/UObject/PrimaryAssetId.cpp, строка 141 · function

```
void SerializeForLog(FCbWriter & Writer,const FPrimaryAssetId & Value)
```

AST · строки 141–149

```
143 Вызывает Writer.BeginObject()
144 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("PrimaryAssetId"))
145 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<256>(Value.PrimaryAssetType.GetName(), ':', Value.PrimaryAssetName))
146 Вызывает Writer.AddString(ANSITEXTVIEW("PrimaryAssetType"), WriteToUtf8String<256>(Value.PrimaryAssetType))
147 Вызывает Writer.AddString(ANSITEXTVIEW("PrimaryAssetName"), WriteToUtf8String<256>(Value.PrimaryAssetName))
148 Вызывает Writer.EndObject()
```

<a id="sym-1245372"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogProperty)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1245373"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 616 · function

```
const TCHAR * LexToString(EPropertyObjectReferenceType Type)
```

AST · строки 616–632

```
618 Выбор ветви — switch(Type)
620   Ветка EPropertyObjectReferenceType::None
621     Возвращает TEXT("None")
622   Ветка EPropertyObjectReferenceType::Strong
623     Возвращает TEXT("Strong")
624   Ветка EPropertyObjectReferenceType::Weak
625     Возвращает TEXT("Weak")
626   Ветка EPropertyObjectReferenceType::Soft
627     Возвращает TEXT("Soft")
628   Ветка EPropertyObjectReferenceType::Conservative
629     Возвращает TEXT("Conservative")
631 Возвращает TEXT("Unknown")
```

<a id="sym-1245374"></a>

## IsValidTokenStart

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 636 · function

```
bool IsValidTokenStart(TCHAR FirstChar,bool bDottedNames)
```

AST · строки 636–639

```
638 Возвращает AlphaNumericChars.Test(FirstChar) || (bDottedNames && FirstChar == '/') || FirstChar > 255
```

<a id="sym-1245375"></a>

## ParsePropertyToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 641 · function

```
FStringView ParsePropertyToken(const TCHAR * Str,bool DottedNames)
```

AST · строки 641–650

```
643 Объявляет — constexpr FAsciiSet RegularTokenChars = AlphaNumericChars + '_' + '-' + '+';
644 Объявляет — constexpr FAsciiSet RegularNonTokenChars = ~RegularTokenChars;
645 Объявляет — constexpr FAsciiSet DottedNonTokenChars = ~(RegularTokenChars + '.' + '/' + (char)SUBOBJECT_DELIMITER_CHAR);
646 Объявляет — FAsciiSet CurrentNonTokenChars = DottedNames ? DottedNonTokenChars : RegularNonTokenChars;
648 Объявляет — const TCHAR* TokenEnd = FAsciiSet::FindFirstOrEnd(Str, CurrentNonTokenChars);
649 Возвращает FStringView(Str, UE_PTRDIFF_TO_INT32(TokenEnd - Str))
```

<a id="sym-1245376"></a>

## ReadPropertyToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 656 · function

```
const TCHAR * ReadPropertyToken(const TCHAR * Buffer,TStringType & Out,bool bDottedNames)
```

AST · строки 656–685

```
658 Если (*Buffer == TEXT('"'))
660   Объявляет — int32 NumCharsRead = 0;
661   Если (!FParse::QuotedString(Buffer, Out, &NumCharsRead))
663     Вызывает UE_LOGF(LogProperty, Warning, "ReadToken: Bad quoted string: %ls", Buffer)
664     Возвращает nullptr
666   Обновляет Buffer операцией += с NumCharsRead
670 Иначе
670   Если (IsValidTokenStart(*Buffer, bDottedNames))
672     Объявляет — FStringView Token = ParsePropertyToken(Buffer, bDottedNames);
673     Обновляет Out операцией += с Token
674     Обновляет Buffer операцией += с Token.Len()
676   Иначе
679     Если (*Buffer)
681       Обновляет Out операцией += с *Buffer
684 Возвращает Buffer
```

<a id="sym-1245377"></a>

## FPropertyHelpers::ReadToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 687 · function

```
const TCHAR * FPropertyHelpers::ReadToken(const TCHAR * Buffer,FString & Out,bool bDottedNames)
```

Возвращает результат ReadPropertyToken с аргументами Buffer, Out, bDottedNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает ReadPropertyToken(Buffer, Out, bDottedNames)
```

<a id="sym-1245378"></a>

## FPropertyHelpers::ReadToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 692 · function

```
const TCHAR * FPropertyHelpers::ReadToken(const TCHAR * Buffer,FStringBuilderBase & Out,bool bDottedNames)
```

Возвращает результат ReadPropertyToken с аргументами Buffer, Out, bDottedNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает ReadPropertyToken(Buffer, Out, bDottedNames)
```

<a id="sym-1245379"></a>

## ReadTerminatedPropertyToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 701 · function

```
const TCHAR * ReadTerminatedPropertyToken(const TCHAR * Buffer,TStringType & Out,const TCHAR Terminator,const int32 * MaxTokenLen)
```

AST · строки 701–727

```
703 Объявляет — TStringBuilder<256> Temp;
704 Цикл с условием — while (*Buffer && *Buffer != Terminator && (!MaxTokenLen || Temp.Len() < *MaxTokenLen)) // Walk to the Terminator, with an optional limit to guard against bad data
706   Если (*Buffer == TEXT('"'))
708     Объявляет — int32 NumCharsRead = 0;
709     Если (!FParse::QuotedString(Buffer, Temp, &NumCharsRead))
711       Вызывает UE_LOGF(LogProperty, Warning, "ReadTerminatedToken: Bad quoted string: %ls", Buffer)
712       Возвращает nullptr
714     Обновляет Buffer операцией += с NumCharsRead
716   Иначе
718     Обновляет Temp операцией += с *Buffer++
721 Если (*Buffer != Terminator)
723   Возвращает nullptr
725 Обновляет Out операцией += с Temp.ToView()
726 Возвращает Buffer
```

<a id="sym-1245380"></a>

## FPropertyHelpers::ReadTerminatedToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 729 · function

```
const TCHAR * FPropertyHelpers::ReadTerminatedToken(const TCHAR * Buffer,FString & Out,const TCHAR Terminator,const int32 * MaxTokenLen)
```

Возвращает результат ReadTerminatedPropertyToken с аргументами Buffer, Out, Terminator, MaxTokenLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает ReadTerminatedPropertyToken(Buffer, Out, Terminator, MaxTokenLen)
```

<a id="sym-1245381"></a>

## FPropertyHelpers::ReadTerminatedToken

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 734 · function

```
const TCHAR * FPropertyHelpers::ReadTerminatedToken(const TCHAR * Buffer,FStringBuilderBase & Out,const TCHAR Terminator,const int32 * MaxTokenLen)
```

Возвращает результат ReadTerminatedPropertyToken с аргументами Buffer, Out, Terminator, MaxTokenLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает ReadTerminatedPropertyToken(Buffer, Out, Terminator, MaxTokenLen)
```

<a id="sym-1245382"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 747 · function

```
IMPLEMENT_FIELD(FProperty)
```

Границы Ctags с фрагментами · строки 747–754

```
751 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ElementSize = NewSize;
753 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1245383"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 759 · function

```
FProperty::FProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 759–772

```
760 Инициализирует — : Super(InOwner, InName) , ArrayDim(1) , ElementSize(0) , PropertyFlags(CPF_None) , RepIndex(0) , BlueprintReplicationCondition(COND_None) , Offset_Internal(0) , PropertyLinkNext(nullptr) , NextRef(nullptr) , DestructorLinkNext(nullptr) , PostConstructLinkNext(nullptr)
771 Пустое тело функции.
```

<a id="sym-1245384"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 774 · function

```
FProperty::FProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 774–790

```
775 Инициализирует — : Super(InOwner, UTF8_TO_TCHAR(Prop.NameUTF8)) , ArrayDim(1) , ElementSize(0) , PropertyFlags(Prop.PropertyFlags | AdditionalPropertyFlags) , RepIndex(0) , BlueprintReplicationCondition(COND_None) , Offset_Internal(0) , PropertyLinkNext(nullptr) , NextRef(nullptr) , DestructorLinkNext(nullptr) , PostConstructLinkNext(nullptr)
787 Записывает в this->Offset_Internal значение Prop.Offset
789 Вызывает Init()
```

<a id="sym-1245385"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 792 · function

```
FProperty::FProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithoutOffset & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 792–806

```
793 Инициализирует — : Super(InOwner, UTF8_TO_TCHAR(Prop.NameUTF8)) , ArrayDim(1) , ElementSize(0) , PropertyFlags(Prop.PropertyFlags | AdditionalPropertyFlags) , RepIndex(0) , BlueprintReplicationCondition(COND_None) , Offset_Internal(0) , PropertyLinkNext(nullptr) , NextRef(nullptr) , DestructorLinkNext(nullptr) , PostConstructLinkNext(nullptr)
805 Вызывает Init()
```

<a id="sym-1245386"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 809 · function

```
FProperty::FProperty(UField * InField)
```

AST · строки 809–823

```
810 Инициализирует — : Super(InField) , PropertyLinkNext(nullptr) , NextRef(nullptr) , DestructorLinkNext(nullptr) , PostConstructLinkNext(nullptr)
816 Объявляет — UProperty* SourceProperty = CastChecked<UProperty>(InField);
817 Записывает в ArrayDim значение SourceProperty->ArrayDim
818 Вызывает SetElementSize(SourceProperty->ElementSize)
819 Записывает в PropertyFlags значение SourceProperty->PropertyFlags
820 Записывает в RepIndex значение SourceProperty->RepIndex
821 Записывает в Offset_Internal значение SourceProperty->Offset_Internal
822 Записывает в BlueprintReplicationCondition значение SourceProperty->BlueprintReplicationCondition
```

<a id="sym-1245387"></a>

## FProperty::Init

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 826 · function

```
void FProperty::Init()
```

AST · строки 826–844

```
828 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
832 Вызывает checkSlow(GetOwnerUField()->HasAllFlags(RF_Transient))
834 Если (GetOwner<UObject>())
836   Объявляет — UField* OwnerField = GetOwnerChecked<UField>();
837   Вызывает OwnerField->AddCppProperty(this)
839 Иначе
841   Объявляет — FField* OwnerField = GetOwnerChecked<FField>();
842   Вызывает OwnerField->AddCppProperty(this)
```

<a id="sym-1245388"></a>

## FProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 849 · function

```
void FProperty::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 849–894

```
852 Ветка препроцессора — #if WITH_EDITORONLY_DATA
853   Вызывает check(!Ar.IsFilterEditorOnly() || !IsEditorOnlyProperty())
856 Вызывает Super::Serialize(Ar)
858 Операция — Ar << ArrayDim
860 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << ElementSize;
863 Объявляет — const bool EnsureAgainstLargeProperties = UE::CoreUObject::Private::EnsureAgainstLargeProperties > 0;
864 Объявляет — constexpr int32 ExpectedMaxSize = (1 << 24);
865 Вызывает ensureMsgf(!EnsureAgainstLargeProperties || GetElementSize() < ExpectedMaxSize, TEXT("%s has ElementSize %d which will violate an upcoming change to lower the max ElementSize.  Consider breaking up the property. Disable this warning with CoreUObject.EnsureAgainstLargeProperties 0"), *GetName(), GetElementSize())
866 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EPropertyFlags SaveFlags = PropertyFlags & ~CPF_ComputedFlags;
870 Операция — Ar << (uint64&)SaveFlags
871 Если (Ar.IsLoading())
873   Записывает в PropertyFlags значение (SaveFlags & ~CPF_ComputedFlags) | (PropertyFlags & CPF_ComputedFlags)
877 Если (FPlatformProperties::HasEditorOnlyData() == false)
880   Вызывает check( !IsEditorOnlyProperty() )
883 Объявляет — decltype(RepIndex) DefaultRepIndex = 0;
884 Операция — Ar << DefaultRepIndex
885 Операция — Ar << RepNotifyFunc
887 Если (Ar.IsLoading())
889   Записывает в Offset_Internal значение 0
890   Записывает в DestructorLinkNext значение nullptr
893 Операция — Ar << BlueprintReplicationCondition
```

<a id="sym-1245389"></a>

## FProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 896 · function

```
void FProperty::PostDuplicate(const FField & InField)
```

AST · строки 896–908

```
898 Объявляет — const FProperty& Source = static_cast<const FProperty&>(InField);
899 Записывает в ArrayDim значение Source.ArrayDim
900 Вызывает SetElementSize(Source.GetElementSize())
901 Записывает в PropertyFlags значение Source.PropertyFlags
902 Записывает в RepIndex значение Source.RepIndex
903 Записывает в Offset_Internal значение Source.Offset_Internal
904 Записывает в RepNotifyFunc значение Source.RepNotifyFunc
905 Записывает в BlueprintReplicationCondition значение Source.BlueprintReplicationCondition
907 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245390"></a>

## FProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 910 · function

```
void FProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

Передаёт управление CopySingleValue с аргументами Dest, Src. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает CopySingleValue(Dest, Src)
```

<a id="sym-1245391"></a>

## FProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 915 · function

```
void FProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

Передаёт управление CopyCompleteValue с аргументами Dest, Src. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает CopyCompleteValue(Dest, Src)
```

<a id="sym-1245392"></a>

## FProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 920 · function

```
void FProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

Передаёт управление CopySingleValue с аргументами Dest, Src. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает CopySingleValue(Dest, Src)
```

<a id="sym-1245393"></a>

## FProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 925 · function

```
void FProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

Передаёт управление CopyCompleteValue с аргументами Dest, Src. Сам вызов записан как отдельная инструкция.

AST · строки 925–928

```
927 Вызывает CopyCompleteValue(Dest, Src)
```

<a id="sym-1245394"></a>

## FProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 930 · function

```
void FProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

AST · строки 930–941

```
932 Если (HasGetter())
934   Вызывает CallGetter(InContainer, OutValue)
936 Иначе
938   Объявляет — const void* InObj = ContainerPtrToValuePtr<uint8>(InContainer);
939   Вызывает CopyCompleteValue(OutValue, InObj)
```

<a id="sym-1245395"></a>

## FProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 943 · function

```
void FProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

AST · строки 943–954

```
945 Если (HasSetter())
947   Вызывает CallSetter(OutContainer, InValue)
949 Иначе
951   Объявляет — void* OutObj = ContainerPtrToValuePtr<uint8>(OutContainer);
952   Вызывает CopyCompleteValue(OutObj, InValue)
```

<a id="sym-1245396"></a>

## FProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 956 · function

```
void FProperty::ClearValueInternal(void * Data) const
```

AST · строки 956–959

```
958 Вызывает checkf(0, TEXT("%s failed to handle ClearValueInternal, but it was not CPF_NoDestructor | CPF_ZeroConstructor"), *GetFullName())
```

<a id="sym-1245397"></a>

## FProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 960 · function

```
void FProperty::DestroyValueInternal(void * Dest) const
```

AST · строки 960–963

```
962 Вызывает checkf(0, TEXT("%s failed to handle DestroyValueInternal, but it was not CPF_NoDestructor"), *GetFullName())
```

<a id="sym-1245398"></a>

## FProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 964 · function

```
void FProperty::InitializeValueInternal(void * Dest) const
```

AST · строки 964–967

```
966 Вызывает checkf(0, TEXT("%s failed to handle InitializeValueInternal, but it was not CPF_ZeroConstructor"), *GetFullName())
```

<a id="sym-1245399"></a>

## FProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 969 · function

```
bool FProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 969–972

```
971 Возвращает false
```

<a id="sym-1245400"></a>

## FProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 974 · function

```
void FProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 974–977

```
975 Пустое тело функции.
```

<a id="sym-1245401"></a>

## FProperty::ValidateImportFlags

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 986 · function

```
bool FProperty::ValidateImportFlags(uint32 PortFlags,FOutputDevice * ErrorHandler) const
```

AST · строки 986–1007

```
990 Если ((PortFlags & PPF_RestrictImportTypes) && (PropertyFlags & CPF_Config))
992   Объявляет — FString ErrorMsg = FString::Printf(TEXT("Import failed for '%s': property is config (Check to see if the property is listed in the DefaultProperties.  It should only be listed in the specific .ini file)"), *GetName());
994   Если (ErrorHandler)
996     Вызывает ErrorHandler->Logf(TEXT("%s"), *ErrorMsg)
998   Иначе
1000     Вызывает UE_LOGF(LogProperty, Warning, "%ls", *ErrorMsg)
1003   Возвращает false
1006 Возвращает true
```

<a id="sym-1245402"></a>

## FProperty::GetNameCPP

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1009 · function

```
FString FProperty::GetNameCPP() const
```

AST · строки 1009–1012

```
1011 Возвращает HasAnyPropertyFlags(CPF_Deprecated) ? GetName() + TEXT("_DEPRECATED") : GetName()
```

<a id="sym-1245403"></a>

## FProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1014 · function

```
FString FProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 1014–1019

```
1016 Записывает в ExtendedTypeText значение TEXT("F")
1017 Обновляет ExtendedTypeText операцией += с GetClass()->GetName()
1018 Возвращает TEXT("PROPERTY")
```

<a id="sym-1245404"></a>

## FProperty::ExportText_Direct

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1021 · function

```
bool FProperty::ExportText_Direct(FString & ValueStr,TNotNull<const void * > Data,const void * Delta,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 1021–1041

```
1023 Объявляет — const bool bExportOverride = FOverridableSerializationLogic::IsEnabled() && FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::T3DSerialization);
1024 Если ( Data==Delta || (bExportOverride && FOverridableSerializationLogic::GetOverriddenPropertyOperationForPortText(Data, Delta, PortFlags) != EOverriddenPropertyOperation::None) || (!bExportOverride && !Identical(Data,Delta,PortFlags)) )
1028   Вызывает ExportText_Internal( ValueStr, (uint8*)NotNullGet(Data), EPropertyPointerType::Direct, (uint8*)Delta, Parent, PortFlags, ExportRootScope )
1037   Возвращает true
1040 Возвращает false
```

<a id="sym-1245405"></a>

## FProperty::ShouldSerializeValue

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1043 · function

```
bool FProperty::ShouldSerializeValue(FArchive & Ar) const
```

AST · строки 1043–1119

```
1046 Если (Ar.ShouldSkipProperty(this))
1048   Возвращает false
1052 Если (!(PropertyFlags & CPF_SaveGame) && Ar.IsSaveGame())
1054   Возвращает false
1057 Объявляет — const uint64 SkipFlags = CPF_Transient | CPF_DuplicateTransient | CPF_NonPIEDuplicateTransient | CPF_NonTransactional | CPF_Deprecated | CPF_DevelopmentAssets | CPF_SkipSerialization;
1058 Если (!(PropertyFlags & SkipFlags))
1060   Возвращает true
1064 Если ((PropertyFlags & CPF_Transient) && Ar.IsPersistent() && !Ar.IsSerializingDefaults())
1066   Возвращает false
1070 Если ((PropertyFlags & CPF_DuplicateTransient) && (Ar.GetPortFlags() & PPF_Duplicate))
1072   Возвращает false
1076 Если ((PropertyFlags & CPF_NonPIEDuplicateTransient) && !(Ar.GetPortFlags() & PPF_DuplicateForPIE) && (Ar.GetPortFlags() & PPF_Duplicate))
1078   Возвращает false
1082 Если ((PropertyFlags & CPF_NonTransactional) && Ar.IsTransacting())
1084   Возвращает false
1088 Если ((PropertyFlags & CPF_Deprecated) && !Ar.HasAllPortFlags(PPF_UseDeprecatedProperties) && (Ar.IsSaving() || Ar.IsTransacting() || Ar.WantBinaryPropertySerialization()))
1090   Возвращает false
1094 Если ((PropertyFlags & CPF_SkipSerialization) && (Ar.WantBinaryPropertySerialization() || !Ar.HasAllPortFlags(PPF_ForceTaggedSerialization)))
1096   Возвращает false
1100 Если (IsEditorOnlyProperty() && Ar.IsFilterEditorOnly())
1102   Ветка препроцессора — #if WITH_METADATA
1105     Объявляет — bool bLoadingWithEditorData = FPlatformProperties::HasEditorOnlyData() && Ar.IsLoading();
1106     Объявляет — bool bAllowed = (bLoadingWithEditorData || Ar.IsSavingOptionalObject()) && HasMetaData("AllowedInOptional");
1107     Если (bAllowed)
1109       Вызывает UE_LOGF(LogInit, Display, "allowing serialize of EO property, even when filtering EO data in an Optional object - %ls", *GetFullName())
1111     Ветка препроцессора — #else
1112       Объявляет — bool bAllowed = false;
1114   Возвращает bAllowed
1118 Возвращает true
```

<a id="sym-1245406"></a>

## FProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1125 · function

```
bool FProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 1125–1129

```
1127 Вызывает SerializeItem( FStructuredArchiveFromArchive(Ar).GetSlot(), Data, NULL )
1128 Возвращает 1
```

<a id="sym-1245407"></a>

## FProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1131 · function

```
bool FProperty::SupportsNetSharedSerialization() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1131–1134

```
1133 Возвращает true
```

<a id="sym-1245408"></a>

## FProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1137 · function

```
void FProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 1137–1146

```
1139 Вызывает AppendHash(Builder, NamePrivate)
1142 Объявляет — uint8 FlagsRelevantToSchema = (IsEditorOnlyProperty() ? 1 : 0);
1143 Вызывает Builder.Update(&FlagsRelevantToSchema, sizeof(FlagsRelevantToSchema))
1144 Вызывает Builder.Update(&ArrayDim, sizeof(ArrayDim))
1145 Вызывает AppendHash(Builder, GetID())
```

<a id="sym-1245409"></a>

## FProperty::ShouldPort

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1153 · function

```
bool FProperty::ShouldPort(uint32 PortFlags) const
```

AST · строки 1153–1197

```
1156 Если (GetSize() <= 0)
1158   Возвращает false
1161 Если (HasAnyPropertyFlags(CPF_Deprecated) && !(PortFlags & (PPF_ParsingDefaultProperties | PPF_UseDeprecatedProperties)))
1163   Возвращает false
1167 Если (HasAnyPropertyFlags(CPF_Transient) && !(PortFlags & (PPF_ParsingDefaultProperties | PPF_IncludeTransient)))
1169   Возвращает false
1173 Если ((PortFlags & PPF_Copy) && HasAnyPropertyFlags(CPF_DuplicateTransient | CPF_TextExportTransient) && !(PortFlags & (PPF_ParsingDefaultProperties | PPF_IncludeTransient)))
1175   Возвращает false
1179 Если (!(PortFlags & PPF_DuplicateForPIE) && HasAnyPropertyFlags(CPF_NonPIEDuplicateTransient))
1181   Возвращает false
1185 Если ((PortFlags & PPF_SubobjectsOnly) && !ContainsInstancedObjectProperty())
1187   Возвращает false
1191 Если ((PortFlags & PPF_PropertyWindow) && !(PropertyFlags & CPF_Edit))
1193   Возвращает false
1196 Возвращает true
```

<a id="sym-1245410"></a>

## FProperty::GetID

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1202 · function

```
FName FProperty::GetID() const
```

AST · строки 1202–1205

```
1204 Возвращает GetClass()->GetFName()
```

<a id="sym-1245411"></a>

## FProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1207 · function

```
void FProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,struct FObjectInstancingGraph * InstanceGraph)
```

AST · строки 1207–1209

```
1208 Пустое тело функции.
```

<a id="sym-1245412"></a>

## FProperty::GetMinAlignment

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1211 · function

```
int32 FProperty::GetMinAlignment() const
```

AST · строки 1211–1214

```
1213 Возвращает 1
```

<a id="sym-1245413"></a>

## FProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1220 · function

```
void FProperty::LinkInternal(FArchive & Ar)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает check(0)
```

<a id="sym-1245414"></a>

## FProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1225 · function

```
EConvertFromTypeResult FProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 1225–1228

```
1227 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1245415"></a>

## UE::CoreUObject::Private::OnInvalidPropertySize

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1232 · function

```
void UE::CoreUObject::Private::OnInvalidPropertySize(uint32 InvalidPropertySize,const FProperty * Prop)
```

AST · строки 1232–1236

```
1234 Вызывает UE_LOGF(LogProperty, Fatal, "Invalid property size %u when linking property %ls of size %d", InvalidPropertySize, *Prop->GetFullName(), Prop->GetSize())
1235 Цикл — for (;;)
1235   Операция — ;
```

<a id="sym-1245416"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1240 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow FProperty::Visit(const FPropertyVisitorData & Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc) const
```

AST · строки 1240–1246

```
1242 Возвращает Visit(Data, [&InFunc](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { return InFunc(Context.Path, Context.Data); })
```

<a id="sym-1245417"></a>

## FProperty::Visit::__anoncfde3af72102

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1243 · function

```
EPropertyVisitorControlFlow FProperty::Visit::__anoncfde3af72102(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 1243–1245

```
1242 Захват лямбды — [&InFunc]
1244 Возвращает InFunc(Context.Path, Context.Data)
```

<a id="sym-1245418"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1249 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow FProperty::Visit(const FPropertyVisitorData & Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1249–1254

```
1251 Объявляет — FPropertyVisitorPath Path(FPropertyVisitorInfo(this));
1252 Объявляет — FPropertyVisitorContext Context(Path, Data);
1253 Возвращает Visit(Context, InFunc)
```

<a id="sym-1245419"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1256 · function

```
EPropertyVisitorControlFlow FProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1256–1261

```
1258 Вызывает checkf(Context.Path.Top().Property == this, TEXT("The property set in the info has to match to this property"))
1260 Возвращает InFunc(Context)
```

<a id="sym-1245420"></a>

## FProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1263 · function

```
void * FProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 1263–1267

```
1265 Объявляет — FPropertyVisitorPath Path(FPropertyVisitorInfo(this));
1266 Возвращает PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic(this, Path, Data, Info)
```

<a id="sym-1245421"></a>

## FProperty::SetupOffset

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1269 · function

```
int32 FProperty::SetupOffset()
```

AST · строки 1269–1288

```
1271 Объявляет — UObject* OwnerUObject = GetOwner<UObject>();
1272 Если (OwnerUObject && (OwnerUObject->GetClass()->ClassCastFlags & CASTCLASS_UStruct))
1274   Объявляет — UStruct* OwnerStruct = (UStruct*)OwnerUObject;
1275   Записывает в Offset_Internal значение Align(OwnerStruct->GetPropertiesSize(), GetMinAlignment())
1277 Иначе
1279   Записывает в Offset_Internal значение Align(0, GetMinAlignment())
1282 Объявляет — uint32 UnsignedTotal = (uint32)Offset_Internal + (uint32)GetSize();
1283 Если (UnsignedTotal >= (uint32)MAX_int32)
1285   Вызывает UE::CoreUObject::Private::OnInvalidPropertySize(UnsignedTotal, this)
1287 Возвращает (int32)UnsignedTotal
```

<a id="sym-1245422"></a>

## FProperty::SetOffset_Internal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1290 · function

```
void FProperty::SetOffset_Internal(int32 NewOffset)
```

Выполняет присваивание Offset_Internal из NewOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1290–1293

```
1292 Записывает в Offset_Internal значение NewOffset
```

<a id="sym-1245423"></a>

## FProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1295 · function

```
bool FProperty::SameType(const FProperty * Other) const
```

AST · строки 1295–1298

```
1297 Возвращает Other && (GetClass() == Other->GetClass())
```

<a id="sym-1245424"></a>

## FProperty::AllocateAndInitializeValue

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1300 · function

```
void * FProperty::AllocateAndInitializeValue() const
```

AST · строки 1300–1308

```
1302 Объявляет — void* Memory = (uint8*)FMemory::MallocZeroed(GetSize(), GetMinAlignment());
1303 Если (!HasAnyPropertyFlags(CPF_ZeroConstructor))
1305   Вызывает InitializeValue(Memory)
1307 Возвращает Memory
```

<a id="sym-1245425"></a>

## FProperty::DestroyAndFreeValue

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1310 · function

```
void FProperty::DestroyAndFreeValue(void * InMemory) const
```

AST · строки 1310–1317

```
1312 Если (InMemory)
1314   Вызывает DestroyValue(InMemory)
1315   Вызывает FMemory::Free(InMemory)
```

<a id="sym-1245426"></a>

## FProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1319 · function

```
void * FProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,int32 Index) const
```

AST · строки 1319–1324

```
1321 Вызывает checkf(Inner == nullptr, TEXT("%s should not have an inner property or it's missing specialized GetValueAddressAtIndex_Direct override"), *GetFullName())
1322 Вызывает checkf(Index < ArrayDim && Index >= 0, TEXT("Array index (%d) out of range"), Index)
1323 Возвращает (uint8*)InValueAddress + GetElementSize() * Index
```

<a id="sym-1245427"></a>

## FProperty::SetSingleValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1326 · function

```
void FProperty::SetSingleValue_InContainer(void * OutContainer,const void * InValue,int32 ArrayIndex) const
```

AST · строки 1326–1353

```
1328 Вызывает checkf(ArrayIndex <= ArrayDim, TEXT("ArrayIndex (%d) must be less than the property %s array size (%d)"), ArrayIndex, *GetFullName(), ArrayDim)
1329 Если (!HasSetter())
1332   Вызывает CopySingleValue(ContainerVoidPtrToValuePtrInternal((void*)OutContainer, ArrayIndex), InValue)
1334 Иначе
1336   Если (ArrayDim == 1)
1339     Вызывает CallSetter(OutContainer, InValue)
1341   Иначе
1344     Объявляет — uint8* ValueArray = (uint8*)AllocateAndInitializeValue();
1345     Вызывает GetValue_InContainer(OutContainer, ValueArray)
1347     Вызывает CopySingleValue(ValueArray + ArrayIndex * GetElementSize(), InValue)
1349     Вызывает CallSetter(OutContainer, ValueArray)
1350     Вызывает DestroyAndFreeValue(ValueArray)
```

<a id="sym-1245428"></a>

## FProperty::GetSingleValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1355 · function

```
void FProperty::GetSingleValue_InContainer(const void * InContainer,void * OutValue,int32 ArrayIndex) const
```

AST · строки 1355–1380

```
1357 Вызывает checkf(ArrayIndex <= ArrayDim, TEXT("ArrayIndex (%d) must be less than the property %s array size (%d)"), ArrayIndex, *GetFullName(), ArrayDim)
1358 Если (!HasGetter())
1361   Вызывает CopySingleValue(OutValue, ContainerVoidPtrToValuePtrInternal((void*)InContainer, ArrayIndex))
1363 Иначе
1365   Если (ArrayDim == 1)
1368     Вызывает CallGetter(InContainer, OutValue)
1370   Иначе
1373     Объявляет — uint8* ValueArray = (uint8*)AllocateAndInitializeValue();
1374     Вызывает GetValue_InContainer(InContainer, ValueArray)
1376     Вызывает CopySingleValue(OutValue, ValueArray + ArrayIndex * GetElementSize())
1377     Вызывает DestroyAndFreeValue(ValueArray)
```

<a id="sym-1245429"></a>

## FProperty::PerformOperationWithSetter

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1382 · function

```
void FProperty::PerformOperationWithSetter(void * OutContainer,void * DirectPropertyAddress,TFunctionRef<void (void *)> DirectValueAccessFunc) const
```

AST · строки 1382–1410

```
1384 Если (OutContainer && HasSetterOrGetter())
1388   Объявляет — void* LocalValuePtr = AllocateAndInitializeValue();
1390   Вызывает GetValue_InContainer(OutContainer, LocalValuePtr)
1393   Вызывает DirectValueAccessFunc(LocalValuePtr)
1396   Вызывает SetValue_InContainer(OutContainer, LocalValuePtr)
1398   Вызывает DestroyAndFreeValue(LocalValuePtr)
1400 Иначе
1403   Если (!DirectPropertyAddress)
1405     Вызывает checkf(OutContainer, TEXT("Container pointr must be valid if DirectPropertyAddress is not valid"))
1406     Записывает в DirectPropertyAddress значение PointerToValuePtr(OutContainer, EPropertyPointerType::Container)
1408   Вызывает DirectValueAccessFunc(DirectPropertyAddress)
```

<a id="sym-1245430"></a>

## FProperty::PerformOperationWithGetter

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1412 · function

```
void FProperty::PerformOperationWithGetter(void * OutContainer,const void * DirectPropertyAddress,TFunctionRef<void (const void *)> DirectValueAccessFunc) const
```

AST · строки 1412–1437

```
1414 Если (OutContainer && HasGetter())
1418   Объявляет — void* LocalValuePtr = AllocateAndInitializeValue();
1420   Вызывает GetValue_InContainer(OutContainer, LocalValuePtr)
1423   Вызывает DirectValueAccessFunc(LocalValuePtr)
1426   Вызывает DestroyAndFreeValue(LocalValuePtr)
1428 Иначе
1430   Если (!DirectPropertyAddress)
1432     Вызывает checkf(OutContainer, TEXT("Container pointr must be valid if DirectPropertyAddress is not valid"))
1433     Записывает в DirectPropertyAddress значение PointerToValuePtr(OutContainer, EPropertyPointerType::Container)
1435   Вызывает DirectValueAccessFunc(DirectPropertyAddress)
```

<a id="sym-1245431"></a>

## ReadArrayIndex

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1446 · function

```
const int32 ReadArrayIndex(const UStruct * ObjectStruct,const TCHAR * & Str,FOutputDevice * Warn)
```

AST · строки 1446–1519

```
1448 Объявляет — const TCHAR* Start = Str;
1449 Объявляет — int32 Index = INDEX_NONE;
1450 Вызывает SkipWhitespace(Str)
1452 Если (*Str == '(' || *Str == '[')
1454   Операция — Str++
1455   Объявляет — FString IndexText;
1456   Цикл с условием — while ( *Str && *Str != ')' && *Str != ']' )
1459     Если ( *Str == TCHAR('=') || *Str == TCHAR('<'))
1462       Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing ')' in default properties subscript: %s"), Start)
1463       Возвращает 0
1466     Обновляет IndexText операцией += с *Str++
1469   Если ( *Str++ )
1471     Если (IndexText.Len() > 0 )
1473       Если (FChar::IsAlpha(IndexText[0]))
1475         Объявляет — FName IndexTokenName = FName(*IndexText, FNAME_Find);
1476         Если (IndexTokenName != NAME_None)
1479           Записывает в Index значение IntCastChecked<int32>(UEnum::LookupEnumName(FName(), IndexTokenName, EFindFirstObjectOptions::NativeFirst /* Only native enums can be used as array indices */))
1480           Если (Index == INDEX_NONE)
1482             Записывает в Index значение 0
1483             Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid subscript in default properties: %s"), Start)
1486         Иначе
1488           Записывает в Index значение 0
1491           Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid subscript in default properties: %s"), Start)
1494       Иначе
1494         Если (FChar::IsDigit(IndexText[0]))
1496           Записывает в Index значение FCString::Atoi(*IndexText)
1498         Иначе
1501           Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid subscript in default properties: %s"), Start)
1504     Иначе
1506       Записывает в Index значение 0
1509       Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid subscript in default properties: %s"), Start)
1512   Иначе
1514     Записывает в Index значение 0
1515     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing ')' in default properties subscript: %s"), Start )
1518 Возвращает Index
```

<a id="sym-1245432"></a>

## ReadOverriddenOperation

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1528 · function

```
TOptional<EOverriddenPropertyOperation> ReadOverriddenOperation(const TCHAR * & Str,FOutputDevice * Warn)
```

AST · строки 1528–1577

```
1530 Объявляет — const TCHAR* Start = Str;
1531 Объявляет — TOptional<EOverriddenPropertyOperation> Operation;
1532 Вызывает SkipWhitespace(Str)
1534 Если (*Str == '<')
1536   Операция — Str++
1537   Объявляет — FString IndexText;
1538   Цикл с условием — while (*Str && *Str != '>')
1540     Если (*Str == TCHAR('='))
1543       Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing '>' in default properties subscript: %s"), Start)
1544       Возвращает Operation
1547     Обновляет IndexText операцией += с *Str++
1550   Если (*Str++)
1552     Если (IndexText.Len() > 0)
1554       Записывает в Operation значение GetOverriddenOperationFromString(IndexText)
1555       Если (!Operation.IsSet())
1558         Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid overridable in default properties: %s"), Start)
1561     Иначе
1564       Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Empty overridable operation: %s"), Start)
1567   Иначе
1569     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing '>' in default properties subscript: %s"), Start )
1572 Если (FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::T3DSerialization))
1574   Возвращает Operation
1576 Возвращает TOptional<EOverriddenPropertyOperation>()
```

<a id="sym-1245433"></a>

## IsPropertyValueSpecified

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1594 · function

```
bool IsPropertyValueSpecified(const TCHAR * Buffer)
```

AST · строки 1594–1597

```
1596 Возвращает Buffer && *Buffer && *Buffer != TCHAR(',') && *Buffer != TCHAR(')')
```

<a id="sym-1245434"></a>

## FProperty::ImportSingleProperty

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1599 · function

```
const TCHAR * FProperty::ImportSingleProperty(const TCHAR * Str,void * DestData,const UStruct * ObjectStruct,UObject * SubobjectOuter,int32 PortFlags,FOutputDevice * Warn,TArray<FDefinedProperty> & DefinedProperties)
```

AST с фрагментами · строки 1599–2325

```
1602 Вызывает check(ObjectStruct)
1604 Объявляет — constexpr FAsciiSet Whitespaces(" \t");
1605 Объявляет — constexpr FAsciiSet Delimiters("=([.<");
1608 Объявляет — const TCHAR* Start = FAsciiSet::Skip(Str, Whitespaces);
1609 Объявляет — FName PropertyName;
1611 Если (*Start == '"')
1613   Объявляет — int32 OutQuotedLen;
1614   Объявляет — FString OutUnquotedString;
1615   Вызывает FParse::QuotedString(Start, OutUnquotedString, &OutQuotedLen)
1616   Записывает в PropertyName значение FName(OutUnquotedString)
1619   Записывает в Str значение FAsciiSet::FindFirstOrEnd(Start + OutQuotedLen, Delimiters)
1621 Иначе
1624   Записывает в Str значение FAsciiSet::FindFirstOrEnd(Start, Delimiters)
1626   Если (*Str)
1629     Объявляет — int32 Len = UE_PTRDIFF_TO_INT32(Str - Start);
1630     Цикл с условием — while (Len > 0 && Whitespaces.Contains(Start[Len - 1]))
1632       Операция — --Len
1634     Записывает в PropertyName значение FName(Len, Start)
1638 Если (*Str && !PropertyName.IsNone())
1640   Объявляет — FProperty* Property = FindFProperty<FProperty>(ObjectStruct, PropertyName);
1642   Если (Property == nullptr)
1645     Объявляет — FName NewPropertyName = FindRedirectedPropertyName(ObjectStruct, PropertyName);
1647     Если (NewPropertyName != NAME_None)
1649       Записывает в Property значение FindFProperty<FProperty>(ObjectStruct, NewPropertyName)
1652     Если (!Property)
1654       Записывает в Property значение ObjectStruct->CustomFindProperty(PropertyName)
1658   Если (Property == NULL)
1660     Вызывает UE_SUPPRESS(LogExec, Verbose, Warn->Logf(TEXT("Unknown property in %s: %s "), *ObjectStruct->GetName(), Start))
1661     Возвращает Str
1664   Если (!Property->ShouldPort(PortFlags))
1666     Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Cannot perform text import on property '%s' here: %s"), *Property->GetName(), Start))
1667     Возвращает Str
1670   Объявляет — FOverridableTextPortPropertyPathScope Scope(Property);
1673   Операция — enum EArrayOp { ADO_None, ADO_Add, ADO_Remove, ADO_RemoveIndex, ADO_Empty, }
1682   Объявляет — EArrayOp ArrayOp = ADO_None;
1683   Если (*Str == '.')
1685     Операция — Str++
1686     Если (FParse::Command(&Str,TEXT("Empty")))
1688       Записывает в ArrayOp значение ADO_Empty
1690     Иначе
1690       Если (FParse::Command(&Str,TEXT("Add")))
1692         Записывает в ArrayOp значение ADO_Add
1694       Иначе
1694         Если (FParse::Command(&Str,TEXT("Remove")))
1696           Записывает в ArrayOp значение ADO_Remove
1698         Иначе
1698           Если (FParse::Command(&Str,TEXT("RemoveIndex")))
1700             Записывает в ArrayOp значение ADO_RemoveIndex
1703           Иначе
1703             Если (FStructProperty* const StructProperty = ExactCastField<FStructProperty>(Property))
1705               Объявляет — TArray<FDefinedProperty> StructDefinedProperties;
1706               Возвращает ImportSingleProperty(Str, Property->ContainerPtrToValuePtr<void>(DestData), StructProperty->Struct, SubobjectOuter, PortFlags, Warn, StructDefinedProperties)
1710   Объявляет — FArrayProperty* const ArrayProperty = ExactCastField<FArrayProperty>(Property);
1713   Объявляет — TOptional<EOverriddenPropertyOperation> Operation = ReadOverriddenOperation(Str, Warn);
1714   Объявляет — FOverriddenPropertySet* OverriddenProperties = nullptr;
1715   Объявляет — FPropertyVisitorPath* Path = nullptr;
1717   Если (Operation.IsSet())
1719     Записывает в OverriddenProperties значение FOverridableSerializationLogic::GetOverriddenProperties()
1720     Записывает в Path значение FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath()
1721     Если (OverriddenProperties && !Property->HasAllPropertyFlags(CPF_ExperimentalAlwaysOverriden) && Operation.GetValue() != EOverriddenPropertyOperation::Add && Operation.GetValue() != EOverriddenPropertyOperation::Remove)
1726       Вызывает checkf(Path, TEXT("Expecting a path"))
1727       Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
1728       Вызывает OverriddenProperties->ConditionallyRestoreOverriddenPropertyOperation(Operation.GetValue(), &Chain, /*Property*/nullptr)
1732   Объявляет — FMulticastDelegateProperty* const MulticastDelegateProperty = CastField<FMulticastDelegateProperty>(Property);
1733   Если ( MulticastDelegateProperty != NULL && ArrayOp != ADO_None )
1736     Если ( ArrayOp == ADO_Add || ArrayOp == ADO_Remove || ArrayOp == ADO_Empty )
1738       Вызывает SkipWhitespace(Str)
1739       Если (*Str++ != '(')
1741         Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing '(' in default properties multi-cast delegate operation: %s"), Start))
1742         Возвращает Str
1744       Вызывает SkipWhitespace(Str)
1746       Если ( ArrayOp == ADO_Empty )
1749         Вызывает MulticastDelegateProperty->ClearDelegate(SubobjectOuter, Property->ContainerPtrToValuePtr<void>(DestData))
1751       Иначе
1753         Объявляет — FStringOutputDevice ImportError;
1755         Объявляет — const TCHAR* Result = NULL;
1756         Если ( ArrayOp == ADO_Add )
1759           Записывает в Result значение MulticastDelegateProperty->ImportText_Add(Str, Property->ContainerPtrToValuePtr<void>(DestData), PortFlags, SubobjectOuter, &ImportError)
1761         Иначе
1761           Если ( ArrayOp == ADO_Remove )
1764             Записывает в Result значение MulticastDelegateProperty->ImportText_Remove(Str, Property->ContainerPtrToValuePtr<void>(DestData), PortFlags, SubobjectOuter, &ImportError)
1768         Если (ImportError.Len() > 0)
1770           Объявляет — TArray<FString> ImportErrors;
1771           Вызывает ImportError.ParseIntoArray(ImportErrors, LINE_TERMINATOR, true)
1773           Цикл — for ( int32 ErrorIndex = 0; ErrorIndex < ImportErrors.Num(); ErrorIndex++ )
1775             Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("%s"), *ImportErrors[ErrorIndex])
1778         Иначе
1778           Если (Result == NULL || Result == Str)
1780             Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Unable to parse parameter value '%s' in defaultproperties multi-cast delegate operation: %s"), Str, Start)
1783         Если (Result != NULL)
1785           Записывает в Str значение Result
1790     Иначе
1792       Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Unsupported operation on multi-cast delegate variable: %s"), Start))
1793       Возвращает Str
1795     Вызывает SkipWhitespace(Str)
1796     Если (*Str != ')')
1798       Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing ')' in default properties multi-cast delegate operation: %s"), Start))
1799       Возвращает Str
1801     Операция — Str++
1803   Иначе
1803     Если (ArrayOp != ADO_None)
1805       Если (ArrayProperty == NULL)
1807         Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Array operation performed on non-array variable: %s"), Start))
1808         Возвращает Str
1811       Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, DestData);
1812       Если (ArrayOp == ADO_Empty)
1814         Вызывает ArrayHelper.EmptyValues()
1815         Вызывает SkipWhitespace(Str)
1816         Если (*Str++ != '(')
1818           Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing '(' in default properties array operation: %s"), Start))
1819           Возвращает Str
1822       Иначе
1822         Если (ArrayOp == ADO_Add || ArrayOp == ADO_Remove)
1824           Вызывает SkipWhitespace(Str)
1825           Если (*Str++ != '(')
1827             Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing '(' in default properties array operation: %s"), Start))
1828             Возвращает Str
1830           Вызывает SkipWhitespace(Str)
1832           Если (ArrayOp == ADO_Add)
1834             Объявляет — int32 Index = ArrayHelper.AddValue();
1836             Объявляет — const TCHAR* Result = ArrayProperty->Inner->ImportText_Direct(Str, ArrayHelper.GetRawPtr(Index), SubobjectOuter, PortFlags, Warn);
1837             Если ( Result == NULL || Result == Str )
1839               Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Unable to parse parameter value '%s' in defaultproperties array operation: %s"), Str, Start)
1840               Возвращает Str
1842             Иначе
1844               Записывает в Str значение Result
1847           Иначе
1849             Объявляет — int32 Size = ArrayProperty->Inner->GetElementSize();
1851             Объявляет — uint8* Temp = (uint8*)FMemory_Alloca(Size);
1852             Вызывает ArrayProperty->Inner->InitializeValue(Temp)
1855             Объявляет — const TCHAR* Result = ArrayProperty->Inner->ImportText_Direct(Str, Temp, SubobjectOuter, PortFlags, Warn);
1856             Если ( Result == NULL || Result == Str )
1858               Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Unable to parse parameter value '%s' in defaultproperties array operation: %s"), Str, Start)
1859               Вызывает ArrayProperty->Inner->DestroyValue(Temp)
1860               Возвращает Str
1862             Иначе
1865               Объявляет — bool bFound = false;
1866               Цикл — for(uint32 Index = 0;Index < (uint32)ArrayHelper.Num();Index++)
1868                 Объявляет — const void* ElementDestData = ArrayHelper.GetRawPtr(Index);
1869                 Если (ArrayProperty->Inner->Identical(Temp,ElementDestData))
1871                   Вызывает ArrayHelper.RemoveValues(Index--)
1872                   Записывает в bFound значение true
1875               Если (!bFound)
1877                 Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("%s.Remove(): Value not found in array"), *ArrayProperty->GetName())
1879               Вызывает ArrayProperty->Inner->DestroyValue(Temp)
1880               Записывает в Str значение Result
1884         Иначе
1884           Если (ArrayOp == ADO_RemoveIndex)
1886             Вызывает SkipWhitespace(Str)
1887             Если (*Str++ != '(')
1889               Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing '(' in default properties array operation:: %s"), Start ))
1890               Возвращает Str
1892             Вызывает SkipWhitespace(Str)
1894             Объявляет — FString strIdx;
1895             Цикл с условием — while (*Str != ')')
1897               Если (*Str == 0)
1899                 Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing ')' in default properties array operation: %s"), Start))
1900                 Возвращает Str
1902               Обновляет strIdx операцией += с *Str
1903               Операция — Str++
1905             Объявляет — int32 removeIdx = FCString::Atoi(*strIdx);
1906             Если (ArrayHelper.IsValidIndex(removeIdx))
1908               Вызывает ArrayHelper.RemoveValues(removeIdx)
1910             Иначе
1912               Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("%s.RemoveIndex(%d): Index not found in array"), *ArrayProperty->GetName(), removeIdx)
1915       Вызывает SkipWhitespace(Str)
1916       Если (*Str != ')')
1918         Вызывает UE_SUPPRESS(LogExec, Warning, Warn->Logf(TEXT("Missing ')' in default properties array operation: %s"), Start))
1919         Возвращает Str
1921       Операция — Str++
1923     Иначе
1926       Объявляет — int32 Index = ReadArrayIndex(ObjectStruct, Str, Warn);
1929       Вызывает SkipWhitespace(Str)
1930       Если (*Str++ != '=')
1932         Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing '=' in default properties assignment: %s"), Start )
1933         Возвращает Str
1936       Вызывает SkipWhitespace(Str)
1938       Объявляет — auto ImportText = [SubobjectOuter, PortFlags, Warn, Start, ObjectStruct](const TCHAR* Buffer, const FProperty* Property, void* PropertyPtr) { FStringOutputDevice ImportError; const TCHAR* Result = Property->ImportText_Direct(Buffer, PropertyPtr, SubobjectOuter, PortFlags, &ImportError); // Spit any error we had while importing property if (ImportError.Len() > 0) { TArray<FString> ImportErrors; ImportError.ParseIntoArray(ImportErrors,LINE_TERMINATOR,true); Warn->Logf(ELogVerbosity::Warning, TEXT("While importing text for property '%s' in '%s':"), *Property->GetName(), *ObjectStruct->GetName()); for (int32 ErrorIndex = 0; ErrorIndex < ImportErrors.Num(); ErrorIndex++) { Warn->Logf(ELogVerbosity::Warning, TEXT("%s"), *ImportErrors[ErrorIndex]); } } else if (Result == Buffer && *Buffer == TCHAR('\0')) { Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid property value in defaults: %s"), Start); } return Result; };
1964       Если (Operation.IsSet() && Operation.GetValue() == EOverriddenPropertyOperation::SubObjectsShadowing)
1966         Возвращает Str
1970       Если (Operation.IsSet() && Operation.GetValue() != EOverriddenPropertyOperation::Replace)
1972         Если (ArrayProperty)
1974           Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, DestData);
1975           Выбор ветви — switch(Operation.GetValue())
1977             Ветка EOverriddenPropertyOperation::Remove
1979               Вызывает checkf(ArrayProperty->Inner->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Only instanced sub object is supporting remove operation"))
1980               Объявляет — const FObjectPropertyBase* InnerObjectProperty = CastFieldChecked<FObjectPropertyBase>(ArrayProperty->Inner);
1982               Объявляет — uint8* TempValueStorage = (uint8*)FMemory_Alloca(InnerObjectProperty->GetElementSize());
1983               Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
1985               Объявляет — const TCHAR* Result = ImportText(Str, InnerObjectProperty, TempValueStorage);
1986               Если (UObject* RemovedSubObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
1988                 Объявляет — const int32 ArrayNum = ArrayHelper.Num();
1989                 Цикл — for (int i = 0; i < ArrayNum; ++i)
1991                   Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i));
1992                   Если (CurrentObject->GetArchetype() == RemovedSubObject)
1994                     Вызывает ArrayHelper.RemoveValues(i)
1995                     Выходит из ближайшего цикла или switch — break;
1999                 Если (Path)
2002                   Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2003                   Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2006                     Вызывает OverriddenProperties->RestoreSubObjectOperation(EOverriddenPropertyOperation::Remove, *ArrayOverriddenPropertyNode, RemovedSubObject)
2011               Вызывает InnerObjectProperty->DestroyValue(TempValueStorage)
2012               Возвращает Result
2014             Ветка EOverriddenPropertyOperation::Add
2017               Если (const FObjectPropertyBase* InnerObjectProperty = ArrayProperty->Inner->HasAnyPropertyFlags(CPF_PersistentInstance) ? CastField<FObjectPropertyBase>(ArrayProperty->Inner) : nullptr)
2019                 Объявляет — uint8* TempValueStorage = (uint8*)FMemory_Alloca(InnerObjectProperty->GetElementSize());
2020                 Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
2022                 Объявляет — const TCHAR* Result = ImportText(Str, InnerObjectProperty, TempValueStorage);
2023                 Если (UObject* AddedSubObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
2025                   Объявляет — UObject* AddedSubObjectArchetype = AddedSubObject->GetArchetype();
2026                   Объявляет — const int32 ArrayNum = ArrayHelper.Num();
2027                   Цикл — for (int i = 0; i < ArrayNum; ++i)
2029                     Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i));
2030                     Если (CurrentObject == AddedSubObject || (CurrentObject == AddedSubObjectArchetype))
2032                       Записывает в Index значение i
2033                       Выходит из ближайшего цикла или switch — break;
2037                   Если (Index == INDEX_NONE)
2039                     Записывает в Index значение ArrayHelper.Num()
2040                     Вызывает ArrayHelper.ExpandForIndex(Index)
2043                   Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), AddedSubObject)
2045                   Если (Path)
2048                     Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2049                     Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2052                       Вызывает OverriddenProperties->RestoreSubObjectOperation(EOverriddenPropertyOperation::Add, *ArrayOverriddenPropertyNode, AddedSubObject)
2057                 Вызывает InnerObjectProperty->DestroyValue(TempValueStorage)
2058                 Возвращает Result
2061               Записывает в Index значение ArrayHelper.Num()
2062               Вызывает ArrayHelper.ExpandForIndex(Index)
2063               Выходит из ближайшего цикла или switch — break;
2065             Ветка EOverriddenPropertyOperation::Externalized
2067               Вызывает checkf(ArrayProperty->Inner->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Only instanced sub object is supporting externalized operation"))
2068               Объявляет — const FObjectPropertyBase* InnerObjectProperty = CastFieldChecked<FObjectPropertyBase>(ArrayProperty->Inner);
2070               Если (Path)
2072                 Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2073                 Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2075                   Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Externalized, *ArrayOverriddenPropertyNode, FOverriddenPropertyNodeID())
2079               Выходит из ближайшего цикла или switch — break;
2081             Ветка default
2082               Вызывает checkf(false, TEXT("Unsupported array operation while importing text"))
2083               Возвращает nullptr
2086         Иначе
2086           Если (FMapProperty* const MapProperty = ExactCastField<FMapProperty>(Property))
2088             Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, DestData);
2090             Объявляет — uint8* TempKeyValueStorage = (uint8*)FMemory_Alloca(MapProperty->MapLayout.SetLayout.Size);
2091             Вызывает MapProperty->KeyProp->InitializeValue(TempKeyValueStorage)
2092             Вызывает MapProperty->ValueProp->InitializeValue(TempKeyValueStorage + MapProperty->MapLayout.ValueOffset)
2093             Операция — ON_SCOPE_EXIT { MapProperty->KeyProp->DestroyValue(TempKeyValueStorage)
2096             Вызывает MapProperty->ValueProp->DestroyValue(TempKeyValueStorage + MapProperty->MapLayout.ValueOffset)
2097         Операция — ;
2099         Выбор ветви — switch(Operation.GetValue())
2101           Ветка EOverriddenPropertyOperation::Remove
2103             Объявляет — const TCHAR* Result = ImportText(Str, MapHelper.KeyProp, TempKeyValueStorage);
2104             Вызывает MapHelper.RemovePair(TempKeyValueStorage)
2106             Если (Path)
2109               Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2110               Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2113                 Объявляет — FOverriddenPropertyNodeID RemovedKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, TempKeyValueStorage);
2114                 Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Remove, *MapOverriddenPropertyNode, RemovedKeyID)
2118             Возвращает Result
2120           Ветка EOverriddenPropertyOperation::Modified
2122             Объявляет — const TCHAR* Result = Str;
2124             Вызывает SkipWhitespace(Result)
2125             Если (*Result++ != TCHAR('('))
2127               Возвращает nullptr
2129             Вызывает SkipWhitespace(Result)
2131             Записывает в Result значение ImportText(Result, MapHelper.KeyProp, TempKeyValueStorage)
2132             Объявляет — const int32 InternalIndex = MapHelper.FindMapPairIndexFromHash(TempKeyValueStorage);
2134             Вызывает SkipWhitespace(Result)
2135             Если (*Result++ != TCHAR(','))
2137               Возвращает nullptr
2140             Объявляет — uint8* ValuePtr = InternalIndex != INDEX_NONE ? MapHelper.GetValuePtr(InternalIndex) : TempKeyValueStorage + MapHelper.MapLayout.ValueOffset;
2141             Записывает в Result значение ImportText(Result, MapHelper.ValueProp, ValuePtr)
2143             Вызывает SkipWhitespace(Result)
2144             Если (*Result++ != TCHAR(')'))
2146               Возвращает nullptr
2149             Если (Path)
2152               Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2153               Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2156                 Объявляет — FOverriddenPropertyNodeID ModifiedKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, TempKeyValueStorage);
2157                 Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Modified, *MapOverriddenPropertyNode, ModifiedKeyID)
2160             Возвращает Result
2162           Ветка EOverriddenPropertyOperation::Add
2164             Объявляет — const TCHAR* Result = Str;
2165             Вызывает SkipWhitespace(Result)
2166             Если (*Result++ != TCHAR('('))
2168               Возвращает nullptr
2170             Вызывает SkipWhitespace(Result)
2172             Записывает в Result значение ImportText(Result, MapHelper.KeyProp, TempKeyValueStorage)
2174             Вызывает SkipWhitespace(Result)
2175             Если (*Result++ != TCHAR(','))
2177               Возвращает nullptr
2179             Вызывает SkipWhitespace(Result)
2181             Объявляет — void* ValuePtr = MapHelper.FindOrAdd(TempKeyValueStorage);
2181             Операция — ;
2182             Записывает в Result значение ImportText(Result, MapHelper.ValueProp, ValuePtr)
2184             Вызывает SkipWhitespace(Result)
2185             Если (*Result++ != TCHAR(')'))
2187               Возвращает nullptr
2190             Если (Path)
2193               Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
2194               Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, &Chain, /*Property*/nullptr) : nullptr)
2197                 Объявляет — FOverriddenPropertyNodeID AddedKeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->KeyProp, TempKeyValueStorage);
2198                 Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Add, *MapOverriddenPropertyNode, AddedKeyID)
2201             Возвращает Result
2203           Ветка default
2204             Вызывает checkf(false, TEXT("Unsupported map operation while importing text"))
2205             Возвращает nullptr
2211   Если (ArrayProperty == nullptr && Index >= Property->ArrayDim)
2213     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Out of bound array default property (%i/%i): %s"), Index, Property->ArrayDim, Start)
2214     Возвращает Str
2218   Объявляет — FDefinedProperty D;
2219   Записывает в D.Property значение Property
2220   Записывает в D.Index значение Index
2221   Если (DefinedProperties.Find(D) != INDEX_NONE)
2223     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("redundant data: %s"), Start)
2224     Возвращает Str
2226   Вызывает DefinedProperties.Add(D)
2228   Если (!IsPropertyValueSpecified(Str) && ArrayProperty == nullptr)
2233     Возвращает Str
2238   Если (Property->GetFName() != NAME_Name || !Property->GetOwnerVariant().IsUObject() || Property->GetOwner<UObject>()->GetFName() != NAME_Object)
2240     Если (Index > -1 && ArrayProperty != nullptr)
2242       Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, DestData);
2244       Вызывает ArrayHelper.ExpandForIndex(Index)
2246       Объявляет — const TCHAR* Result = ImportText(Str, ArrayProperty->Inner, ArrayHelper.GetRawPtr(Index));
2248       Если (Result != nullptr)
2250         Записывает в Str значение Result
2253     Иначе
2253       Если (FEnumProperty* const EnumProperty = ExactCastField<FEnumProperty>(Property))
2259         Если (Index == INDEX_NONE)
2261           Записывает в Index значение 0
2264         Вызывает SkipWhitespace(Str)
2266         Объявляет — bool bQuoteToBeConsumed = false;
2267         Если (*Str == TCHAR('"'))
2269           Операция — Str++
2270           Записывает в bQuoteToBeConsumed значение true
2273         Объявляет — const TCHAR* Result = ImportText(Str, Property, Property->ContainerPtrToValuePtr<void>(DestData, Index));
2275         Ветка препроцессора — #if WITH_EDITORONLY_DATA
2276           Вызывает UE::FInitializedPropertyValueState(ObjectStruct, DestData).Set(Property, Index)
2280         Если (Result != nullptr)
2282           Если (bQuoteToBeConsumed)
2284             Вызывает SkipWhitespace(Result)
2285             Если (*Result == TCHAR('"'))
2287               Записывает в Str значение Result + 1
2289             Иначе
2291               Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Property delineated by quotes is missing ending quote: %s"), Start)
2292               Записывает в Str значение Result
2295           Иначе
2297             Записывает в Str значение Result
2301       Иначе
2303         Если (Index == INDEX_NONE)
2305           Записывает в Index значение 0
2309         Объявляет — const TCHAR* Result = ImportText(Str, Property, Property->ContainerPtrToValuePtr<void>(DestData, Index));
2311         Ветка препроцессора — #if WITH_EDITORONLY_DATA
2312           Вызывает UE::FInitializedPropertyValueState(ObjectStruct, DestData).Set(Property, Index)
2316         Если (Result != nullptr)
2318           Записывает в Str значение Result
```

<a id="sym-1245435"></a>

## FProperty::ImportSingleProperty::__anoncfde3af72202

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 1939 · function

```
FProperty::ImportSingleProperty::__anoncfde3af72202(const TCHAR* Buffer, const FProperty* Property, void* PropertyPtr)
```

Лямбда AST · строки 1939–1960

```
1938 Захват лямбды — [SubobjectOuter, PortFlags, Warn, Start, ObjectStruct]
1940 Объявляет — FStringOutputDevice ImportError;
1941 Объявляет — const TCHAR* Result = Property->ImportText_Direct(Buffer, PropertyPtr, SubobjectOuter, PortFlags, &ImportError);
1944 Если (ImportError.Len() > 0)
1946   Объявляет — TArray<FString> ImportErrors;
1947   Вызывает ImportError.ParseIntoArray(ImportErrors,LINE_TERMINATOR,true)
1949   Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("While importing text for property '%s' in '%s':"), *Property->GetName(), *ObjectStruct->GetName())
1950   Цикл — for (int32 ErrorIndex = 0; ErrorIndex < ImportErrors.Num(); ErrorIndex++)
1952     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("%s"), *ImportErrors[ErrorIndex])
1955 Иначе
1955   Если (Result == Buffer && *Buffer == TCHAR('\0'))
1957     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid property value in defaults: %s"), Start)
1959 Возвращает Result
```

<a id="sym-1245436"></a>

## BuildCoreRedirectPropertyName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2328 · function

```
FCoreRedirectObjectName BuildCoreRedirectPropertyName(FName PropertyName,UE::FPropertyTypeName TypeName)
```

AST · строки 2328–2344

```
2330 Объявляет — FName OuterName = TypeName.GetName();
2331 Если (const int32 OuterCount = TypeName.GetParameterCount() - 1; OuterCount > 0)
2333   Объявляет — TStringBuilder<256> OuterChain;
2334   Цикл — for (int32 OuterIndex = 0; OuterIndex < OuterCount; ++OuterIndex)
2336     Операция — OuterChain << TypeName.GetParameterName(OuterIndex + 1) << (OuterIndex == 0 ? TEXT(':') : TEXT('.'))
2338   Операция — OuterChain << OuterName
2339   Записывает в OuterName значение FName(OuterChain)
2342 Объявляет — const FName PackageName = TypeName.GetParameterName(0);
2343 Возвращает FCoreRedirectObjectName(PropertyName, OuterName, PackageName)
```

<a id="sym-1245437"></a>

## FProperty::FindRedirectedPropertyName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2347 · function

```
FName FProperty::FindRedirectedPropertyName(const UStruct * ObjectStruct,FName OldName)
```

AST · строки 2347–2379

```
2349 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FProperty::FindRedirectedPropertyName"), STAT_LinkerLoad_FindRedirectedPropertyName, STATGROUP_LoadTimeVerbose)
2352 Объявляет — UPackage* StructPackage = ObjectStruct->GetOutermost();
2353 Объявляет — FName PackageName = StructPackage->GetFName();
2355 Объявляет — FName OuterName = (StructPackage == ObjectStruct->GetOuter()) ? ObjectStruct->GetFName() : FName(ObjectStruct->GetPathName(StructPackage));
2357 Объявляет — FCoreRedirectObjectName OldRedirectName(OldName, OuterName, PackageName);
2358 Объявляет — FCoreRedirectObjectName NewRedirectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Property, OldRedirectName);
2359 Если (NewRedirectName != OldRedirectName)
2361   Возвращает NewRedirectName.ObjectName
2364 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2366   Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(ObjectStruct); !OriginalType.IsEmpty())
2368     Записывает в OldRedirectName значение BuildCoreRedirectPropertyName(OldName, OriginalType)
2369     Записывает в NewRedirectName значение FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Property, OldRedirectName)
2370     Если (NewRedirectName != OldRedirectName)
2372       Возвращает NewRedirectName.ObjectName
2378 Возвращает NAME_None
```

<a id="sym-1245438"></a>

## FProperty::GetValueTypeHash

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2384 · function

```
uint32 FProperty::GetValueTypeHash(const void * Src) const
```

AST · строки 2384–2389

```
2386 Вызывает check(PropertyFlags & CPF_HasGetValueTypeHash)
2387 Вызывает check(Src)
2388 Возвращает GetValueTypeHashInternal(Src)
```

<a id="sym-1245439"></a>

## FProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2391 · function

```
void FProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 2391–2394

```
2393 Вызывает check(0)
```

<a id="sym-1245440"></a>

## FProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2396 · function

```
uint32 FProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 2396–2400

```
2398 Вызывает checkf(false, TEXT("Missing implementation for GetValueTypeHashInternal with ID %s and Name %s"), *GetID().ToString(), *GetName())
2399 Возвращает 0
```

<a id="sym-1245441"></a>

## FProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2402 · function

```
void FProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

AST · строки 2402–2405

```
2404 Вызывает checkf(false, TEXT("Missing implementation for InitializeIntrusiveUnsetOptionalValue for property type returning true from HasIntrusiveUnsetOptionalState"))
```

<a id="sym-1245442"></a>

## FProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2407 · function

```
bool FProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

AST · строки 2407–2411

```
2409 Вызывает checkf(false, TEXT("Missing implementation for IsIntrusiveOptionalValueSet for property type returning true from HasIntrusiveUnsetOptionalState"))
2410 Возвращает false
```

<a id="sym-1245443"></a>

## FProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2413 · function

```
void FProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 2413–2416

```
2415 Вызывает checkf(false, TEXT("Missing implementation for ClearIntrusiveOptionalValue for property type returning true from HasIntrusiveUnsetOptionalState"))
```

<a id="sym-1245444"></a>

## FProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2418 · function

```
void FProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 2418–2421

```
2420 Вызывает checkf(false, TEXT("Missing implementation for EmitIntrusiveOptionalReferenceInfo for property type returning true from HasIntrusiveUnsetOptionalState"))
```

<a id="sym-1245445"></a>

## FProperty::GetUPropertyWrapper

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2424 · function

```
UPropertyWrapper * FProperty::GetUPropertyWrapper()
```

AST · строки 2424–2457

```
2426 Объявляет — UStruct* OwnerStruct = GetOwnerStruct();
2427 Объявляет — UPropertyWrapper* Wrapper = nullptr;
2428 Если (OwnerStruct)
2431   Перебор — for (UPropertyWrapper* ExistingWrapper : OwnerStruct->PropertyWrappers)
2433     Если (ExistingWrapper->GetProperty() == this)
2435       Записывает в Wrapper значение ExistingWrapper
2436       Выходит из ближайшего цикла или switch — break;
2439   Если (!Wrapper)
2442     Объявляет — FString WrapperClassName = GetClass()->GetName();
2443     Обновляет WrapperClassName операцией += с TEXT("Wrapper")
2444     Объявляет — UClass* WrapperClass = Cast<UClass>(StaticFindObjectFast(UClass::StaticClass(), UPackage::StaticClass()->GetOutermost(), *WrapperClassName));
2445     Если (!WrapperClass)
2448       Записывает в WrapperClass значение UPropertyWrapper::StaticClass()
2450     Записывает в Wrapper значение NewObject<UPropertyWrapper>(OwnerStruct, WrapperClass, *FString::Printf(TEXT("%sWrapper"), *GetName()))
2451     Вызывает check(Wrapper)
2452     Вызывает Wrapper->SetProperty(this)
2453     Вызывает OwnerStruct->PropertyWrappers.Add(Wrapper)
2456 Возвращает Wrapper
```

<a id="sym-1245446"></a>

## FProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2460 · function

```
bool FProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

Возвращает результат Ar.WantBinaryPropertySerialization без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2460–2463

```
2462 Возвращает Ar.WantBinaryPropertySerialization()
```

<a id="sym-1245447"></a>

## FProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2465 · function

```
bool FProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 2465–2470

```
2467 Возвращает ensureMsgf(GetID() == Type.GetName(), TEXT("Failed to load property '%s' of type '%s' from type name '%s'"), *WriteToString<64>(GetFName()), *WriteToString<64>(GetID()), *WriteToString<64>(Type.GetName()))
```

<a id="sym-1245448"></a>

## FProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2472 · function

```
void FProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 2472–2475

```
2474 Вызывает Type.AddName(GetID())
```

<a id="sym-1245449"></a>

## FProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2477 · function

```
bool FProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 2477–2480

```
2479 Возвращает Type.GetName() == GetID()
```

<a id="sym-1245450"></a>

## UStruct::FindPropertyByName

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2482 · function

```
FProperty * UStruct::FindPropertyByName(FName InName) const
```

AST · строки 2482–2493

```
2484 Цикл — for (FProperty* Property = PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
2486   Если (Property->GetFName() == InName)
2488     Возвращает Property
2492 Возвращает nullptr
```

<a id="sym-1245451"></a>

## UStruct::FindPropertyByOffset

Source/Runtime/CoreUObject/Private/UObject/Property.cpp, строка 2495 · function

```
FProperty * UStruct::FindPropertyByOffset(int32 Offset) const
```

AST · строки 2495–2506

```
2497 Цикл — for (FProperty* Property = PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
2499   Если (Property->GetOffset_ForInternal() == Offset)
2501     Возвращает Property
2505 Возвращает nullptr
```

<a id="sym-1245452"></a>

## UE::PropertyAccessUtil::Private::IsRealNumberConversion

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 16 · function

```
bool UE::PropertyAccessUtil::Private::IsRealNumberConversion(const FProperty * InSrcProp,const FProperty * InDestProp)
```

AST · строки 16–26

```
18 Вызывает check(InSrcProp)
19 Вызывает check(InDestProp)
21 Объявляет — const bool bIsRealNumberConversion = (InSrcProp->IsA<FDoubleProperty>() && InDestProp->IsA<FFloatProperty>()) || (InSrcProp->IsA<FFloatProperty>() && InDestProp->IsA<FDoubleProperty>());
25 Возвращает bIsRealNumberConversion
```

<a id="sym-1245453"></a>

## UE::PropertyAccessUtil::Private::ConvertRealNumber

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 28 · function

```
void UE::PropertyAccessUtil::Private::ConvertRealNumber(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue,int InCount)
```

AST · строки 28–65

```
30 Вызывает check(InSrcProp)
31 Вызывает check(InSrcValue)
32 Вызывает check(InDestProp)
33 Вызывает check(InDestValue)
34 Вызывает check(InCount > 0)
35 Вызывает check(InCount <= InSrcProp->ArrayDim)
37 Если (const FDoubleProperty* SrcDoubleProp = CastField<FDoubleProperty>(InSrcProp))
39   Объявляет — const FFloatProperty* DestFloatProp = CastFieldChecked<FFloatProperty>(InDestProp);
40   Цикл — for (int32 Idx = 0; Idx < InCount; ++Idx)
42     Объявляет — const void* SrcElemValue = static_cast<const uint8*>(InSrcValue) + (InSrcProp->GetElementSize() * Idx);
43     Объявляет — void* DestElemValue = static_cast<uint8*>(InDestValue) + (InDestProp->GetElementSize() * Idx);
45     Объявляет — const double Value = SrcDoubleProp->GetFloatingPointPropertyValue(SrcElemValue);
46     Вызывает DestFloatProp->SetFloatingPointPropertyValue(DestElemValue, Value)
49 Иначе
49   Если (const FFloatProperty* SrcFloatProp = CastField<FFloatProperty>(InSrcProp))
51     Объявляет — const FDoubleProperty* DestDoubleProp = CastFieldChecked<FDoubleProperty>(InDestProp);
52     Цикл — for (int32 Idx = 0; Idx < InCount; ++Idx)
54       Объявляет — const void* SrcElemValue = static_cast<const uint8*>(InSrcValue) + (InSrcProp->GetElementSize() * Idx);
55       Объявляет — void* DestElemValue = static_cast<uint8*>(InDestValue) + (InDestProp->GetElementSize() * Idx);
57       Объявляет — const double Value = SrcFloatProp->GetFloatingPointPropertyValue(SrcElemValue);
58       Вызывает DestDoubleProp->SetFloatingPointPropertyValue(DestElemValue, Value)
61   Иначе
63     Вызывает checkf(false, TEXT("Invalid property type used with ConvertRealNumber!"))
```

<a id="sym-1245454"></a>

## UE::PropertyAccessUtil::Private::AreRealNumbersIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 67 · function

```
bool UE::PropertyAccessUtil::Private::AreRealNumbersIdentical(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,const void * InDestValue)
```

AST · строки 67–101

```
69 Вызывает check(InSrcProp)
70 Вызывает check(InSrcValue)
71 Вызывает check(InDestProp)
72 Вызывает check(InDestValue)
74 Объявляет — bool bIdentical = false;
76 Если (const FDoubleProperty* SrcDoubleProp = CastField<FDoubleProperty>(InSrcProp))
78   Объявляет — const FFloatProperty* DestFloatProp = CastFieldChecked<FFloatProperty>(InDestProp);
80   Объявляет — const double SrcValue = SrcDoubleProp->GetFloatingPointPropertyValue(InSrcValue);
81   Объявляет — const double DestValue = DestFloatProp->GetFloatingPointPropertyValue(InDestValue);
83   Записывает в bIdentical значение (SrcValue == DestValue)
86 Иначе
86   Если (const FFloatProperty* SrcFloatProp = CastField<FFloatProperty>(InSrcProp))
88     Объявляет — const FDoubleProperty* DestDoubleProp = CastFieldChecked<FDoubleProperty>(InDestProp);
90     Объявляет — const double SrcValue = SrcFloatProp->GetFloatingPointPropertyValue(InSrcValue);
91     Объявляет — const double DestValue = DestDoubleProp->GetFloatingPointPropertyValue(InDestValue);
93     Записывает в bIdentical значение (SrcValue == DestValue)
95   Иначе
97     Вызывает checkf(false, TEXT("Invalid property type used with AreRealNumbersIdentical!"))
100 Возвращает bIdentical
```

<a id="sym-1245455"></a>

## PropertyAccessUtil::GetPropertyEnumType

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 108 · function

```
const UEnum * PropertyAccessUtil::GetPropertyEnumType(const FProperty * InProp)
```

AST · строки 108–119

```
110 Если (const FByteProperty* ByteProp = CastField<FByteProperty>(InProp))
112   Возвращает ByteProp->Enum
114 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(InProp))
116   Возвращает EnumProp->GetEnum()
118 Возвращает nullptr
```

<a id="sym-1245456"></a>

## PropertyAccessUtil::GetPropertyEnumValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 121 · function

```
int64 PropertyAccessUtil::GetPropertyEnumValue(const FProperty * InProp,const void * InPropValue)
```

AST · строки 121–132

```
123 Если (const FByteProperty* ByteProp = CastField<FByteProperty>(InProp))
125   Возвращает ByteProp->GetSignedIntPropertyValue(InPropValue)
127 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(InProp))
129   Возвращает EnumProp->GetUnderlyingProperty()->GetSignedIntPropertyValue(InPropValue)
131 Возвращает INDEX_NONE
```

<a id="sym-1245457"></a>

## PropertyAccessUtil::SetPropertyEnumValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 134 · function

```
bool PropertyAccessUtil::SetPropertyEnumValue(const FProperty * InProp,void * InPropValue,const int64 InEnumValue)
```

AST · строки 134–147

```
136 Если (const FByteProperty* ByteProp = CastField<FByteProperty>(InProp))
138   Вызывает ByteProp->SetPropertyValue(InPropValue, (uint8)InEnumValue)
139   Возвращает true
141 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(InProp))
143   Вызывает EnumProp->GetUnderlyingProperty()->SetIntPropertyValue(InPropValue, InEnumValue)
144   Возвращает true
146 Возвращает false
```

<a id="sym-1245458"></a>

## PropertyAccessUtil::ArePropertiesCompatible

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 149 · function

```
bool PropertyAccessUtil::ArePropertiesCompatible(const FProperty * InSrcProp,const FProperty * InDestProp)
```

AST · строки 149–202

```
151 Объявляет — using namespace UE::PropertyAccessUtil::Private;
155 Если (const UEnum* DestEnumType = GetPropertyEnumType(InDestProp))
157   Объявляет — const UEnum* SrcEnumType = GetPropertyEnumType(InSrcProp);
158   Если (SrcEnumType == DestEnumType)
160     Возвращает true
165   Объявляет — const FByteProperty* SrcByteProp = CastField<FByteProperty>(InSrcProp);
166   Если (SrcByteProp && !SrcByteProp->Enum && InDestProp->IsA<FEnumProperty>())
168     Возвращает true
172 Если (IsRealNumberConversion(InSrcProp, InDestProp))
174   Возвращает true
178 Если (InSrcProp->GetClass() != InDestProp->GetClass())
180   Возвращает false
184 Если (const FArrayProperty* SrcArrayProp = CastField<FArrayProperty>(InSrcProp))
186   Объявляет — const FArrayProperty* DestArrayProp = CastFieldChecked<FArrayProperty>(InDestProp);
187   Возвращает ArePropertiesCompatible(SrcArrayProp->Inner, DestArrayProp->Inner)
189 Если (const FSetProperty* SrcSetProp = CastField<FSetProperty>(InSrcProp))
191   Объявляет — const FSetProperty* DestSetProp = CastFieldChecked<FSetProperty>(InDestProp);
192   Возвращает ArePropertiesCompatible(SrcSetProp->ElementProp, DestSetProp->ElementProp)
194 Если (const FMapProperty* SrcMapProp = CastField<FMapProperty>(InSrcProp))
196   Объявляет — const FMapProperty* DestMapProp = CastFieldChecked<FMapProperty>(InDestProp);
197   Возвращает ArePropertiesCompatible(SrcMapProp->KeyProp, DestMapProp->KeyProp) && ArePropertiesCompatible(SrcMapProp->ValueProp, DestMapProp->ValueProp)
201 Возвращает true
```

<a id="sym-1245459"></a>

## PropertyAccessUtil::IsSinglePropertyIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 204 · function

```
bool PropertyAccessUtil::IsSinglePropertyIdentical(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,const void * InDestValue)
```

AST · строки 204–229

```
206 Объявляет — using namespace UE::PropertyAccessUtil::Private;
208 Если (!ArePropertiesCompatible(InSrcProp, InDestProp))
210   Возвращает false
213 Если (const FBoolProperty* SrcBoolProp = CastField<FBoolProperty>(InSrcProp))
215   Объявляет — const FBoolProperty* DestBoolProp = CastFieldChecked<FBoolProperty>(InDestProp);
218   Объявляет — const bool bSrcBoolValue = SrcBoolProp->GetPropertyValue(InSrcValue);
219   Объявляет — const bool bDestBoolValue = DestBoolProp->GetPropertyValue(InDestValue);
220   Возвращает bSrcBoolValue == bDestBoolValue
223 Если (IsRealNumberConversion(InSrcProp, InDestProp))
225   Возвращает AreRealNumbersIdentical(InSrcProp, InSrcValue, InDestProp, InDestValue)
228 Возвращает InSrcProp->Identical(InSrcValue, InDestValue)
```

<a id="sym-1245460"></a>

## PropertyAccessUtil::IsCompletePropertyIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 231 · function

```
bool PropertyAccessUtil::IsCompletePropertyIdentical(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,const void * InDestValue)
```

AST · строки 231–241

```
233 Объявляет — bool bIsIdentical = InSrcProp->ArrayDim == InDestProp->ArrayDim;
234 Цикл — for (int32 Idx = 0; Idx < InSrcProp->ArrayDim && bIsIdentical; ++Idx)
236   Объявляет — const void* SrcElemValue = static_cast<const uint8*>(InSrcValue) + (InSrcProp->GetElementSize() * Idx);
237   Объявляет — const void* DestElemValue = static_cast<const uint8*>(InDestValue) + (InDestProp->GetElementSize() * Idx);
238   Обновляет bIsIdentical операцией &= с IsSinglePropertyIdentical(InSrcProp, SrcElemValue, InDestProp, DestElemValue)
240 Возвращает bIsIdentical
```

<a id="sym-1245461"></a>

## PropertyAccessUtil::CopySinglePropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 243 · function

```
bool PropertyAccessUtil::CopySinglePropertyValue(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

AST · строки 243–278

```
245 Объявляет — using namespace UE::PropertyAccessUtil::Private;
247 Если (!ArePropertiesCompatible(InSrcProp, InDestProp))
249   Возвращает false
254 Если (const UEnum* EnumType = GetPropertyEnumType(InDestProp))
256   Объявляет — const int64 SrcEnumValue = GetPropertyEnumValue(InSrcProp, InSrcValue);
257   Возвращает SetPropertyEnumValue(InDestProp, InDestValue, SrcEnumValue)
260 Если (const FBoolProperty* SrcBoolProp = CastField<FBoolProperty>(InSrcProp))
262   Объявляет — const FBoolProperty* DestBoolProp = CastFieldChecked<FBoolProperty>(InDestProp);
265   Объявляет — const bool bBoolValue = SrcBoolProp->GetPropertyValue(InSrcValue);
266   Вызывает DestBoolProp->SetPropertyValue(InDestValue, bBoolValue)
267   Возвращает true
270 Если (IsRealNumberConversion(InSrcProp, InDestProp))
272   Вызывает ConvertRealNumber(InSrcProp, InSrcValue, InDestProp, InDestValue, 1)
273   Возвращает true
276 Вызывает InSrcProp->CopySingleValue(InDestValue, InSrcValue)
277 Возвращает true
```

<a id="sym-1245462"></a>

## PropertyAccessUtil::CopyCompletePropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 280 · function

```
bool PropertyAccessUtil::CopyCompletePropertyValue(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

AST · строки 280–366

```
282 Объявляет — using namespace UE::PropertyAccessUtil::Private;
284 Если (!ArePropertiesCompatible(InSrcProp, InDestProp) || InSrcProp->ArrayDim != InDestProp->ArrayDim)
286   Если (InDestProp->ArrayDim > 1)
289     Если (const FArrayProperty* SrcArray = CastField<FArrayProperty>(InSrcProp))
291       Если (ArePropertiesCompatible(SrcArray->Inner, InDestProp))
293         Объявляет — FScriptArrayHelper SrcArrayHelper(SrcArray, InSrcValue);
294         Если (SrcArrayHelper.Num() == InDestProp->ArrayDim)
296           Цикл — for (int32 I = 0; I < InDestProp->ArrayDim; ++I)
298             Объявляет — void* DestValue = static_cast<uint8*>(InDestValue) + InDestProp->GetElementSize() * I;
299             Вызывает CopySinglePropertyValue(SrcArray->Inner, SrcArrayHelper.GetElementPtr(I), InDestProp, DestValue)
301           Возвращает true
306   Иначе
306     Если (InSrcProp->ArrayDim > 1)
309       Если (const FArrayProperty* DstArray = CastField<FArrayProperty>(InDestProp))
311         Если (ArePropertiesCompatible(DstArray->Inner, InSrcProp))
313           Объявляет — FScriptArrayHelper DstArrayHelper(DstArray, InDestValue);
314           Вызывает DstArrayHelper.Resize(InSrcProp->ArrayDim)
315           Цикл — for (int32 I = 0; I < InSrcProp->ArrayDim; ++I)
317             Объявляет — const void* SrcValue = static_cast<const uint8*>(InSrcValue) + InSrcProp->GetElementSize() * I;
318             Вызывает CopySinglePropertyValue(InSrcProp, SrcValue, DstArray->Inner, DstArrayHelper.GetElementPtr(I))
320           Возвращает true
324   Возвращает false
329 Если (const UEnum* EnumType = GetPropertyEnumType(InDestProp))
331   Объявляет — bool bSuccess = true;
332   Цикл — for (int32 Idx = 0; Idx < InSrcProp->ArrayDim; ++Idx)
334     Объявляет — const void* SrcElemValue = static_cast<const uint8*>(InSrcValue) + (InSrcProp->GetElementSize() * Idx);
335     Объявляет — void* DestElemValue = static_cast<uint8*>(InDestValue) + (InDestProp->GetElementSize() * Idx);
337     Объявляет — const int64 SrcEnumValue = GetPropertyEnumValue(InSrcProp, SrcElemValue);
338     Обновляет bSuccess операцией &= с SetPropertyEnumValue(InDestProp, DestElemValue, SrcEnumValue)
340   Возвращает bSuccess
343 Если (const FBoolProperty* SrcBoolProp = CastField<FBoolProperty>(InSrcProp))
345   Объявляет — const FBoolProperty* DestBoolProp = CastFieldChecked<FBoolProperty>(InDestProp);
346   Цикл — for (int32 Idx = 0; Idx < InSrcProp->ArrayDim; ++Idx)
348     Объявляет — const void* SrcElemValue = static_cast<const uint8*>(InSrcValue) + (InSrcProp->GetElementSize() * Idx);
349     Объявляет — void* DestElemValue = static_cast<uint8*>(InDestValue) + (InDestProp->GetElementSize() * Idx);
352     Объявляет — const bool bBoolValue = SrcBoolProp->GetPropertyValue(SrcElemValue);
353     Вызывает DestBoolProp->SetPropertyValue(DestElemValue, bBoolValue)
355   Возвращает true
358 Если (IsRealNumberConversion(InSrcProp, InDestProp))
360   Вызывает ConvertRealNumber(InSrcProp, InSrcValue, InDestProp, InDestValue, InSrcProp->ArrayDim)
361   Возвращает true
364 Вызывает InSrcProp->CopyCompleteValue(InDestValue, InSrcValue)
365 Возвращает true
```

<a id="sym-1245463"></a>

## PropertyAccessUtil::GetPropertyValue_Object

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 368 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_Object(const FProperty * InObjectProp,const UObject * InObject,const FProperty * InDestProp,void * InDestValue,const int32 InArrayIndex)
```

AST · строки 368–372

```
370 Вызывает check(InObject->IsA(InObjectProp->GetOwnerClass()))
371 Возвращает GetPropertyValue_InContainer(InObjectProp, InObject, InDestProp, InDestValue, InArrayIndex)
```

<a id="sym-1245464"></a>

## PropertyAccessUtil::GetPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 374 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_InContainer(const FProperty * InContainerProp,const void * InContainerData,const FProperty * InDestProp,void * InDestValue,const int32 InArrayIndex)
```

AST · строки 374–387

```
376 Если (InArrayIndex == INDEX_NONE || InContainerProp->ArrayDim == 1)
378   Объявляет — const void* SrcValue = InContainerProp->ContainerPtrToValuePtr<void>(InContainerData);
379   Возвращает GetPropertyValue_DirectComplete(InContainerProp, SrcValue, InDestProp, InDestValue)
381 Иначе
383   Вызывает check(InArrayIndex < InContainerProp->ArrayDim)
384   Объявляет — const void* SrcValue = InContainerProp->ContainerPtrToValuePtr<void>(InContainerData, InArrayIndex);
385   Возвращает GetPropertyValue_DirectSingle(InContainerProp, SrcValue, InDestProp, InDestValue)
```

<a id="sym-1245465"></a>

## PropertyAccessUtil::GetPropertyValue_DirectSingle

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 389 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_DirectSingle(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

AST · строки 389–401

```
391 Объявляет — EPropertyAccessResultFlags Result = CanGetPropertyValue(InSrcProp);
392 Если (Result != EPropertyAccessResultFlags::Success)
394   Возвращает Result
397 Возвращает GetPropertyValue([InSrcProp, InSrcValue, InDestProp, InDestValue]() { return CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue); })
```

<a id="sym-1245466"></a>

## PropertyAccessUtil::GetPropertyValue_DirectSingle::__anon0dde74470102

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 398 · function

```
PropertyAccessUtil::GetPropertyValue_DirectSingle::__anon0dde74470102()
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [InSrcProp, InSrcValue, InDestProp, InDestValue]
399 Возвращает CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue)
```

<a id="sym-1245467"></a>

## PropertyAccessUtil::GetPropertyValue_DirectComplete

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 403 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_DirectComplete(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

AST · строки 403–415

```
405 Объявляет — EPropertyAccessResultFlags Result = CanGetPropertyValue(InSrcProp);
406 Если (Result != EPropertyAccessResultFlags::Success)
408   Возвращает Result
411 Возвращает GetPropertyValue([InSrcProp, InSrcValue, InDestProp, InDestValue]() { return CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue); })
```

<a id="sym-1245468"></a>

## PropertyAccessUtil::GetPropertyValue_DirectComplete::__anon0dde74470202

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 412 · function

```
PropertyAccessUtil::GetPropertyValue_DirectComplete::__anon0dde74470202()
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [InSrcProp, InSrcValue, InDestProp, InDestValue]
413 Возвращает CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue)
```

<a id="sym-1245469"></a>

## PropertyAccessUtil::GetPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 417 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue(const FPropertyAccessGetFunc & InGetFunc)
```

AST · строки 417–423

```
419 Объявляет — const bool bGetResult = InGetFunc();
420 Возвращает bGetResult ? EPropertyAccessResultFlags::Success : EPropertyAccessResultFlags::ConversionFailed
```

<a id="sym-1245470"></a>

## PropertyAccessUtil::CanGetPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 425 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::CanGetPropertyValue(const FProperty * InProp)
```

AST · строки 425–433

```
427 Если (!InProp->HasAnyPropertyFlags(CPF_Edit | CPF_BlueprintVisible | CPF_BlueprintAssignable))
429   Возвращает EPropertyAccessResultFlags::PermissionDenied | EPropertyAccessResultFlags::AccessProtected
432 Возвращает EPropertyAccessResultFlags::Success
```

<a id="sym-1245471"></a>

## PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 435 · function

```
bool PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue(const FProperty * InObjectProp,UObject * InObject,TArray<UObject * > & OutArchetypeInstances)
```

AST · строки 435–543

```
438 Вызывает OutArchetypeInstances.Empty()
440 Если (!InObjectProp || !InObject)
443   Возвращает false
446 Если (!InObject->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
449   Возвращает false
453 Объявляет — TArray<UObject*> Instances;
454 Вызывает InObject->GetArchetypeInstances(Instances)
457 Объявляет — const bool bIsSparseProp = !InObject->GetClass()->HasProperty(InObjectProp);
460 Объявляет — const void* ObjectContainerData = bIsSparseProp ? InObject->GetClass()->GetOrCreateSparseClassData() : InObject;
461 Объявляет — const void* ObjectReferenceValue = InObjectProp->ContainerPtrToValuePtr<void>(ObjectContainerData);
468 Объявляет — TSet<UObject*> SameValueInstances;
469 Объявляет — TSet<UObject*> DifferentValueInstances;
470 Перебор — for (UObject* CandidateInstance : Instances)
474   Если (DifferentValueInstances.Contains(CandidateInstance))
476     Переходит к следующей итерации — continue;
480   Объявляет — UObject* InstIter = CandidateInstance;
481   Объявляет — bool bInheritsArchetypeValue = true;
482   Тело цикла — do
484     Если (SameValueInstances.Contains(InstIter))
489     Иначе
489       Если (DifferentValueInstances.Contains(InstIter))
493         Записывает в bInheritsArchetypeValue значение false
494         Переходит к следующей итерации — continue;
496       Иначе
502         Объявляет — void* ContainerData = bIsSparseProp ? InstIter->GetClass()->GetOrCreateSparseClassData() : InstIter;
503         Если (ContainerData != nullptr)
506           Объявляет — void* InstanceValue = InObjectProp->ContainerPtrToValuePtr<void>(ContainerData);
508           Если (PropertyAccessUtil::IsCompletePropertyIdentical(InObjectProp, ObjectReferenceValue, InObjectProp, InstanceValue))
510             Вызывает SameValueInstances.Add(InstIter)
512           Иначе
514             Вызывает DifferentValueInstances.Add(InstIter)
515             Записывает в bInheritsArchetypeValue значение false
516             Переходит к следующей итерации — continue;
519         Иначе
524           Записывает в bInheritsArchetypeValue значение false
525           Переходит к следующей итерации — continue;
531     Записывает в InstIter значение InstIter->GetArchetype()
532     Вызывает ensureMsgf(InstIter, TEXT("Unexpected: while traveling up archetypes did not encounter the base archetype"))
482   Условие продолжения — (InstIter && InstIter != InObject && bInheritsArchetypeValue)
535   Если (bInheritsArchetypeValue && InstIter == InObject)
537     Вызывает OutArchetypeInstances.Add(CandidateInstance)
542 Возвращает true
```

<a id="sym-1245472"></a>

## PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 545 · function

```
bool PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(const FProperty * InObjectProp,UObject * InObject,TArray<void * > & OutArchetypeInstContainers)
```

AST · строки 545–583

```
547 Вызывает OutArchetypeInstContainers.Empty()
550 Объявляет — TArray<UObject*> CandidateInstances;
551 Вызывает GetArchetypeInstancesInheritingPropertyValue(InObjectProp, InObject, CandidateInstances)
556 Объявляет — const bool bIsSparseProp = !InObject->GetClass()->HasProperty(InObjectProp);
557 Объявляет — const void* ObjectContainerData = bIsSparseProp ? InObject->GetClass()->GetOrCreateSparseClassData() : InObject;
558 Перебор — for (UObject* CandidateInstance : CandidateInstances)
560   Если (bIsSparseProp)
563     Объявляет — void* CandidateContainerData = CandidateInstance->GetClass()->GetOrCreateSparseClassData();
567     Если (CandidateContainerData != ObjectContainerData)
571       Вызывает OutArchetypeInstContainers.AddUnique(CandidateContainerData)
574   Иначе
578     Вызывает OutArchetypeInstContainers.Add(CandidateInstance)
582 Возвращает false
```

<a id="sym-1245473"></a>

## PropertyAccessUtil::SetPropertyValue_Object

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 585 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_Object(const FProperty * InObjectProp,UObject * InObject,const FProperty * InSrcProp,const void * InSrcValue,const int32 InArrayIndex,const uint64 InReadOnlyFlags,const EPropertyAccessChangeNotifyMode InNotifyMode)
```

AST · строки 585–601

```
587 Вызывает check(InObject->IsA(InObjectProp->GetOwnerClass()))
591 Объявляет — TArray<void*> PropInheritingInstContainers;
592 Если (InObject->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
594   Вызывает GetArchetypeInstancesInheritingPropertyValue_AsContainerData(InObjectProp, InObject, PropInheritingInstContainers)
597 Возвращает SetPropertyValue_InContainer(InObjectProp, InObject, PropInheritingInstContainers, InSrcProp, InSrcValue, InArrayIndex, InReadOnlyFlags, IsObjectTemplate(InObject), [InObjectProp, InObject, InNotifyMode]() { return BuildBasicChangeNotify(InObjectProp, InObject, InNotifyMode, /*ChangeType=*/EPropertyChangeType::ValueSet); })
```

<a id="sym-1245474"></a>

## PropertyAccessUtil::SetPropertyValue_Object::__anon0dde74470302

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 598 · function

```
PropertyAccessUtil::SetPropertyValue_Object::__anon0dde74470302()
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [InObjectProp, InObject, InNotifyMode]
599 Возвращает BuildBasicChangeNotify(InObjectProp, InObject, InNotifyMode, /*ChangeType=*/EPropertyChangeType::ValueSet)
```

<a id="sym-1245475"></a>

## PropertyAccessUtil::SetPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 603 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_InContainer(const FProperty * InContainerProp,void * InContainerData,const TArray<void * > & InArchetypeInstContainerData,const FProperty * InSrcProp,const void * InSrcValue,const int32 InArrayIndex,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

AST · строки 603–630

```
608 Объявляет — TArray<void*> ArchetypeInstDestValues;
609 Если (InOwnerIsTemplate)
611   Вызывает ArchetypeInstDestValues.Reserve(InArchetypeInstContainerData.Num())
612   Перебор — for (void* InstContainerData : InArchetypeInstContainerData)
614     Объявляет — void* InstValuePtr = InContainerProp->ContainerPtrToValuePtr<void>(InstContainerData);
615     Вызывает ArchetypeInstDestValues.Add(InstValuePtr)
619 Если (InArrayIndex == INDEX_NONE || InContainerProp->ArrayDim == 1)
621   Объявляет — void* DestValue = InContainerProp->ContainerPtrToValuePtr<void>(InContainerData);
622   Возвращает SetPropertyValue_DirectComplete(InSrcProp, InSrcValue, InContainerProp, DestValue, ArchetypeInstDestValues, InReadOnlyFlags, InOwnerIsTemplate, InBuildChangeNotifyFunc)
624 Иначе
626   Вызывает check(InArrayIndex < InContainerProp->ArrayDim)
627   Объявляет — void* DestValue = InContainerProp->ContainerPtrToValuePtr<void>(InContainerData, InArrayIndex);
628   Возвращает SetPropertyValue_DirectSingle(InSrcProp, InSrcValue, InContainerProp, DestValue, ArchetypeInstDestValues, InReadOnlyFlags, InOwnerIsTemplate, InBuildChangeNotifyFunc)
```

<a id="sym-1245476"></a>

## PropertyAccessUtil::SetPropertyValue_DirectSingle

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 632 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_DirectSingle(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue,const TArray<void * > & InArchetypeInstDestValues,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

AST · строки 632–667

```
634 Объявляет — EPropertyAccessResultFlags Result = CanSetPropertyValue(InDestProp, InReadOnlyFlags, InOwnerIsTemplate);
635 Если (Result != EPropertyAccessResultFlags::Success)
637   Возвращает Result
640 Возвращает SetPropertyValue([InSrcProp, InSrcValue, InDestProp, InDestValue, InArchetypeInstDestValues, InOwnerIsTemplate](const FPropertyAccessChangeNotify* InChangeNotify) { bool bResult = true; const bool bIdenticalValue = IsSinglePropertyIdentical(InSrcProp, InSrcValue, InDestProp, InDestValue); EmitPreChangeNotify(InChangeNotify, bIdenticalValue); if (!bIdenticalValue) { // Special case: modifying an archetype, process instances if (InOwnerIsTemplate) { // Fill archetype instances who currently have the same value as the archetype for (void* ArchetypeInstDestValue : InArchetypeInstDestValues) { // Only expecting to get archetype instances passed in whose current value is the same as the pre-change archetype value ensureMsgf(IsSinglePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue), TEXT("SetPropertyValue modifying archetype instance which had non-inherited value")); // Write the new property to the archetype instance CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, ArchetypeInstDestValue); } } bResult = CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue); } EmitPostChangeNotify(InChangeNotify, bIdenticalValue); return bResult; }, InBuildChangeNotifyFunc)
```

<a id="sym-1245477"></a>

## PropertyAccessUtil::SetPropertyValue_DirectSingle::__anon0dde74470402

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 641 · function

```
PropertyAccessUtil::SetPropertyValue_DirectSingle::__anon0dde74470402(const FPropertyAccessChangeNotify* InChangeNotify)
```

Лямбда AST · строки 641–666

```
640 Захват лямбды — [InSrcProp, InSrcValue, InDestProp, InDestValue, InArchetypeInstDestValues, InOwnerIsTemplate]
642 Объявляет — bool bResult = true;
643 Объявляет — const bool bIdenticalValue = IsSinglePropertyIdentical(InSrcProp, InSrcValue, InDestProp, InDestValue);
644 Вызывает EmitPreChangeNotify(InChangeNotify, bIdenticalValue)
645 Если (!bIdenticalValue)
648   Если (InOwnerIsTemplate)
651     Перебор — for (void* ArchetypeInstDestValue : InArchetypeInstDestValues)
654       Вызывает ensureMsgf(IsSinglePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue), TEXT("SetPropertyValue modifying archetype instance which had non-inherited value"))
657       Вызывает CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, ArchetypeInstDestValue)
661   Записывает в bResult значение CopySinglePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue)
663 Вызывает EmitPostChangeNotify(InChangeNotify, bIdenticalValue)
665 Возвращает bResult
```

<a id="sym-1245478"></a>

## PropertyAccessUtil::SetPropertyValue_DirectComplete

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 669 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_DirectComplete(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue,const TArray<void * > & InArchetypeInstDestValues,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

AST · строки 669–712

```
671 Объявляет — EPropertyAccessResultFlags Result = CanSetPropertyValue(InDestProp, InReadOnlyFlags, InOwnerIsTemplate);
672 Если (Result != EPropertyAccessResultFlags::Success)
674   Возвращает Result
677 Возвращает SetPropertyValue([InSrcProp, InSrcValue, InDestProp, InDestValue, InArchetypeInstDestValues, InOwnerIsTemplate](const FPropertyAccessChangeNotify* InChangeNotify) { bool bResult = true; const bool bIdenticalValue = IsCompletePropertyIdentical(InSrcProp, InSrcValue, InDestProp, InDestValue); EmitPreChangeNotify(InChangeNotify, bIdenticalValue); if (!bIdenticalValue) { // Special case: modifying an archetype, process instances if (InOwnerIsTemplate) { // Fill archetype instances who currently have the same value as the archetype for (void* ArchetypeInstDestValue : InArchetypeInstDestValues) { #if DO_ENSURE // Only expecting to get archetype instances passed in whose current value is the same as the pre-change archetype value if (!IsCompletePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue)) { FString A, B; InDestProp->ExportTextItem_Direct(A, InDestValue, nullptr, nullptr, 0); InDestProp->ExportTextItem_Direct(B, ArchetypeInstDestValue, nullptr, nullptr, 0); ensureMsgf(IsCompletePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue), TEXT("SetPropertyValue modifying archetype instance which had non-inherited value: %s (template) vs. %s (instance)"), *A, *B); } #endif // Write the new property to the archetype instance CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, ArchetypeInstDestValue); } } bResult = CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue); } EmitPostChangeNotify(InChangeNotify, bIdenticalValue); return bResult; }, InBuildChangeNotifyFunc)
```

<a id="sym-1245479"></a>

## PropertyAccessUtil::SetPropertyValue_DirectComplete::__anon0dde74470502

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 678 · function

```
PropertyAccessUtil::SetPropertyValue_DirectComplete::__anon0dde74470502(const FPropertyAccessChangeNotify* InChangeNotify)
```

Лямбда AST · строки 678–711

```
677 Захват лямбды — [InSrcProp, InSrcValue, InDestProp, InDestValue, InArchetypeInstDestValues, InOwnerIsTemplate]
679 Объявляет — bool bResult = true;
680 Объявляет — const bool bIdenticalValue = IsCompletePropertyIdentical(InSrcProp, InSrcValue, InDestProp, InDestValue);
681 Вызывает EmitPreChangeNotify(InChangeNotify, bIdenticalValue)
682 Если (!bIdenticalValue)
685   Если (InOwnerIsTemplate)
688     Перебор — for (void* ArchetypeInstDestValue : InArchetypeInstDestValues)
690       Ветка препроцессора — #if DO_ENSURE
692         Если (!IsCompletePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue))
694           Объявляет — FString A, B;
695           Вызывает InDestProp->ExportTextItem_Direct(A, InDestValue, nullptr, nullptr, 0)
696           Вызывает InDestProp->ExportTextItem_Direct(B, ArchetypeInstDestValue, nullptr, nullptr, 0)
697           Вызывает ensureMsgf(IsCompletePropertyIdentical(InDestProp, InDestValue, InDestProp, ArchetypeInstDestValue), TEXT("SetPropertyValue modifying archetype instance which had non-inherited value: %s (template) vs. %s (instance)"), *A, *B)
702       Вызывает CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, ArchetypeInstDestValue)
706   Записывает в bResult значение CopyCompletePropertyValue(InSrcProp, InSrcValue, InDestProp, InDestValue)
708 Вызывает EmitPostChangeNotify(InChangeNotify, bIdenticalValue)
710 Возвращает bResult
```

<a id="sym-1245480"></a>

## PropertyAccessUtil::SetPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 714 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue(const FPropertyAccessSetFunc & InSetFunc,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

AST · строки 714–721

```
716 Объявляет — TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = InBuildChangeNotifyFunc();
717 Объявляет — const bool bSetResult = InSetFunc(ChangeNotify.Get());
718 Возвращает bSetResult ? EPropertyAccessResultFlags::Success : EPropertyAccessResultFlags::ConversionFailed
```

<a id="sym-1245481"></a>

## PropertyAccessUtil::CanSetPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 723 · function

```
EPropertyAccessResultFlags PropertyAccessUtil::CanSetPropertyValue(const FProperty * InProp,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate)
```

AST · строки 723–751

```
725 Если (!InProp->HasAnyPropertyFlags(CPF_Edit | CPF_BlueprintVisible | CPF_BlueprintAssignable))
727   Возвращает EPropertyAccessResultFlags::PermissionDenied | EPropertyAccessResultFlags::AccessProtected
730 Если (InOwnerIsTemplate)
732   Если (InProp->HasAnyPropertyFlags(CPF_DisableEditOnTemplate))
734     Возвращает EPropertyAccessResultFlags::PermissionDenied | EPropertyAccessResultFlags::CannotEditTemplate
737 Иначе
739   Если (InProp->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
741     Возвращает EPropertyAccessResultFlags::PermissionDenied | EPropertyAccessResultFlags::CannotEditInstance
745 Если (InProp->HasAnyPropertyFlags(InReadOnlyFlags))
747   Возвращает EPropertyAccessResultFlags::PermissionDenied | EPropertyAccessResultFlags::ReadOnly
750 Возвращает EPropertyAccessResultFlags::Success
```

<a id="sym-1245482"></a>

## PropertyAccessUtil::EmitPreChangeNotify

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 753 · function

```
void PropertyAccessUtil::EmitPreChangeNotify(const FPropertyAccessChangeNotify * InChangeNotify,const bool InIdenticalValue)
```

AST · строки 753–767

```
755 Ветка препроцессора — #if WITH_EDITOR
756   Если (InChangeNotify && InChangeNotify->NotifyMode != EPropertyAccessChangeNotifyMode::Never)
758     Вызывает check(InChangeNotify->ChangedObject)
760     Если (!InIdenticalValue || InChangeNotify->NotifyMode == EPropertyAccessChangeNotifyMode::Always)
763       Вызывает InChangeNotify->ChangedObject->PreEditChange(const_cast<FEditPropertyChain&>(InChangeNotify->ChangedPropertyChain))
```

<a id="sym-1245483"></a>

## PropertyAccessUtil::EmitPostChangeNotify

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 769 · function

```
void PropertyAccessUtil::EmitPostChangeNotify(const FPropertyAccessChangeNotify * InChangeNotify,const bool InIdenticalValue)
```

AST с фрагментами · строки 769–799

```
771 Ветка препроцессора — #if WITH_EDITOR
772   Если (InChangeNotify && InChangeNotify->NotifyMode != EPropertyAccessChangeNotifyMode::Never)
774     Вызывает check(InChangeNotify->ChangedObject)
776     Если (!InIdenticalValue || InChangeNotify->NotifyMode == EPropertyAccessChangeNotifyMode::Always)
779       Объявляет — TArray<TMap<FString, int32>> ArrayIndicesPerObject;
782       Объявляет — FPropertyChangedEvent PropertyEvent(InChangeNotify->ChangedPropertyChain.GetActiveNode()->GetValue(), InChangeNotify->ChangeType, MakeArrayView(&InChangeNotify->ChangedObject, 1));
783       Вызывает PropertyEvent.SetActiveMemberProperty(InChangeNotify->ChangedPropertyChain.GetActiveMemberNode()->GetValue())
785       Если (!InChangeNotify->ElementIndicesMap.IsEmpty())
787         Вызывает ArrayIndicesPerObject.Add(InChangeNotify->ElementIndicesMap)
788         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PropertyEvent.SetArrayIndexPerObject(MakeArrayView(ArrayIndicesPerObject));
790         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PropertyEvent.ObjectIteratorIndex = 0;
794       Объявляет — FPropertyChangedChainEvent PropertyChainEvent(const_cast<FEditPropertyChain&>(InChangeNotify->ChangedPropertyChain), PropertyEvent);
795       Вызывает InChangeNotify->ChangedObject->PostEditChangeChainProperty(PropertyChainEvent)
```

<a id="sym-1245484"></a>

## PropertyAccessUtil::BuildBasicChangeNotify

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 801 · function

```
TUniquePtr<FPropertyAccessChangeNotify> PropertyAccessUtil::BuildBasicChangeNotify(const FProperty * InProp,const UObject * InObject,const EPropertyAccessChangeNotifyMode InNotifyMode,const EPropertyChangeType::Type ChangeType)
```

AST · строки 801–821

```
803 Объявляет — const UScriptStruct* SparseStruct = InObject->GetClass()->GetSparseClassDataStruct();
804 Объявляет — const bool bIsValidSparseProp = SparseStruct && SparseStruct->IsChildOf(InProp->GetOwnerStruct());
806 Вызывает check(InObject->IsA(InProp->GetOwnerClass()) || bIsValidSparseProp)
807 Ветка препроцессора — #if WITH_EDITOR
808   Если (InNotifyMode != EPropertyAccessChangeNotifyMode::Never)
810     Объявляет — TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = MakeUnique<FPropertyAccessChangeNotify>();
811     Записывает в ChangeNotify->ChangeType значение ChangeType
812     Записывает в ChangeNotify->ChangedObject значение const_cast<UObject*>(InObject)
813     Вызывает ChangeNotify->ChangedPropertyChain.AddHead(const_cast<FProperty*>(InProp))
814     Вызывает ChangeNotify->ChangedPropertyChain.SetActivePropertyNode(const_cast<FProperty*>(InProp))
815     Вызывает ChangeNotify->ChangedPropertyChain.SetActiveMemberPropertyNode(const_cast<FProperty*>(InProp))
816     Записывает в ChangeNotify->NotifyMode значение InNotifyMode
817     Возвращает ChangeNotify
820 Возвращает nullptr
```

<a id="sym-1245485"></a>

## PropertyAccessUtil::IsObjectTemplate

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 823 · function

```
bool PropertyAccessUtil::IsObjectTemplate(const UObject * InObject)
```

AST · строки 823–850

```
826 Если (InObject->IsTemplate())
828   Возвращает true
832 Если (!InObject->IsPackageExternal() && InObject->IsAsset())
834   Возвращает true
838 Если (InObject->GetClass()->HasAnyClassFlags(CLASS_EditInlineNew))
840   Цикл — for (const UObject* Outer = InObject->GetOuter(); Outer; Outer = Outer->GetOuter())
842     Если (Outer->IsAsset())
844       Возвращает true
849 Возвращает false
```

<a id="sym-1245486"></a>

## PropertyAccessUtil::FindPropertyByName

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 852 · function

```
FProperty * PropertyAccessUtil::FindPropertyByName(const FName InPropName,const UStruct * InStruct)
```

AST · строки 852–871

```
854 Объявляет — FProperty* Prop = InStruct->FindPropertyByName(InPropName);
856 Если (!Prop)
858   Объявляет — const FName NewPropName = FProperty::FindRedirectedPropertyName(const_cast<UStruct*>(InStruct), InPropName);
859   Если (!NewPropName.IsNone())
861     Записывает в Prop значение InStruct->FindPropertyByName(NewPropName)
865 Если (!Prop)
867   Записывает в Prop значение InStruct->CustomFindProperty(InPropName)
870 Возвращает Prop
```

<a id="sym-1245487"></a>

## PropertyAccessUtil::ImportDefaultPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyAccessUtil.cpp, строка 873 · function

```
bool PropertyAccessUtil::ImportDefaultPropertyValue(const FProperty * InProp,void * InPropValue,const FString & InDefaultValue,FOutputDevice * ErrorText)
```

AST · строки 873–918

```
875 Если (InDefaultValue.IsEmpty() && !(InProp->IsA<FStrProperty>() || InProp->IsA<FTextProperty>()))
877   Возвращает false
880 Объявляет — bool bImportedText = false;
883 Если (const FStructProperty* StructProp = CastField<FStructProperty>(InProp))
885   Если (StructProp->Struct == TBaseStructure<FVector>::Get())
887     Объявляет — FVector* Vector = (FVector*)InPropValue;
888     Записывает в bImportedText значение FDefaultValueHelper::ParseVector(InDefaultValue, *Vector)
890   Иначе
890     Если (StructProp->Struct == TBaseStructure<FVector2D>::Get())
892       Объявляет — FVector2D* Vector2D = (FVector2D*)InPropValue;
893       Записывает в bImportedText значение FDefaultValueHelper::ParseVector2D(InDefaultValue, *Vector2D)
895     Иначе
895       Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
897         Объявляет — FRotator* Rotator = (FRotator*)InPropValue;
898         Записывает в bImportedText значение FDefaultValueHelper::ParseRotator(InDefaultValue, *Rotator)
900       Иначе
900         Если (StructProp->Struct == TBaseStructure<FColor>::Get())
902           Объявляет — FColor* Color = (FColor*)InPropValue;
903           Записывает в bImportedText значение FDefaultValueHelper::ParseColor(InDefaultValue, *Color)
905         Иначе
905           Если (StructProp->Struct == TBaseStructure<FLinearColor>::Get())
907             Объявляет — FLinearColor* LinearColor = (FLinearColor*)InPropValue;
908             Записывает в bImportedText значение FDefaultValueHelper::ParseLinearColor(InDefaultValue, *LinearColor)
912 Если (!bImportedText)
914   Записывает в bImportedText значение InProp->ImportText_Direct(*InDefaultValue, InPropValue, nullptr, PPF_None, ErrorText) != nullptr
917 Возвращает bImportedText
```

<a id="sym-1245488"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 22 · function

```
IMPLEMENT_FIELD(FArrayProperty)
```

Границы Ctags · строки 22–30

```
28 Записывает в ArrayFlags значение InArrayPropertyFlags
29 Вызывает SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1245489"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 32 · function

```
FArrayProperty::FArrayProperty(FFieldVariant InOwner,const UECodeGen_Private::FArrayPropertyParams & Prop)
```

AST · строки 32–38

```
33 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop) , Inner(nullptr)
36 Записывает в ArrayFlags значение Prop.ArrayFlags
37 Вызывает SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1245490"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 41 · function

```
FArrayProperty::FArrayProperty(UField * InField)
```

AST · строки 41–52

```
42 Инициализирует — : Super(InField) , ArrayFlags(EArrayPropertyFlags::None)
45 Объявляет — UArrayProperty* SourceProperty = CastChecked<UArrayProperty>(InField);
46 Записывает в Inner значение CastField<FProperty>(SourceProperty->Inner->GetAssociatedFField())
47 Если (!Inner)
49   Записывает в Inner значение CastField<FProperty>(CreateFromUField(SourceProperty->Inner))
50   Вызывает SourceProperty->Inner->SetAssociatedFField(Inner)
```

<a id="sym-1245491"></a>

## FArrayProperty::~FArrayProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 55 · function

```
FArrayProperty::~FArrayProperty()
```

AST · строки 55–59

```
57 Операция — delete Inner
58 Записывает в Inner значение nullptr
```

<a id="sym-1245492"></a>

## FArrayProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 61 · function

```
void FArrayProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 61–68

```
63 Вызывает Super::GetPreloadDependencies(OutDeps)
64 Если (Inner)
66   Вызывает Inner->GetPreloadDependencies(OutDeps)
```

<a id="sym-1245493"></a>

## FArrayProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 70 · function

```
void FArrayProperty::PostDuplicate(const FField & InField)
```

AST · строки 70–75

```
72 Объявляет — const FArrayProperty& Source = static_cast<const FArrayProperty&>(InField);
73 Записывает в Inner значение CastFieldChecked<FProperty>(FField::Duplicate(Source.Inner, this))
74 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245494"></a>

## FArrayProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 77 · function

```
void FArrayProperty::LinkInternal(FArchive & Ar)
```

AST · строки 77–88

```
85 Вызывает Inner->Link(Ar)
87 Вызывает SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1245495"></a>

## FArrayProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 89 · function

```
bool FArrayProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 89–116

```
91 Вызывает checkSlow(Inner)
93 Объявляет — FScriptArrayHelper ArrayHelperA(this, A);
95 Объявляет — const int32 ArrayNum = ArrayHelperA.Num();
96 Если (B == nullptr)
98   Возвращает ArrayNum == 0
101 Объявляет — FScriptArrayHelper ArrayHelperB(this, B);
102 Если (ArrayNum != ArrayHelperB.Num())
104   Возвращает false
107 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayNum; ArrayIndex++)
109   Если (!Inner->Identical(ArrayHelperA.GetRawPtr(ArrayIndex), ArrayHelperB.GetRawPtr(ArrayIndex), PortFlags))
111     Возвращает false
115 Возвращает true
```

<a id="sym-1245496"></a>

## CanBulkSerialize

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 118 · function

```
bool CanBulkSerialize(FProperty * Property)
```

AST · строки 118–131

```
120 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
122   Объявляет — uint64 CastFlags = Property->GetClass()->GetCastFlags();
123   Если (!!(CastFlags & CASTCLASS_FNumericProperty))
125     Объявляет — bool bEnumAsByte = (CastFlags & CASTCLASS_FByteProperty) != 0 && static_cast<FByteProperty*>(Property)->Enum;
126     Возвращает !bEnumAsByte
130 Возвращает false
```

<a id="sym-1245497"></a>

## FArrayProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 133 · function

```
void FArrayProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST с фрагментами · строки 133–943

```
135 Вызывает check(Inner)
136 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
137 Объявляет — const bool bIsTextFormat = UnderlyingArchive.IsTextFormat();
138 Объявляет — const bool bUPS = UnderlyingArchive.UseUnversionedPropertySerialization();
139 Объявляет — bool bExperimentalOverridableLogic = HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic);
140 Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
141 Объявляет — TOptional<FPropertyTag> MaybeInnerTag;
146 Объявляет — FScriptArrayHelper ArrayHelper(this, Value);
147 Объявляет — int32 ElementCount = ArrayHelper.Num();
150 Если (bUPS)
152   Вызывает checkf(!UnderlyingArchive.ArUseCustomPropertyList, TEXT("Custom property lists are not supported with UPS"))
153   Вызывает checkf(!bIsTextFormat, TEXT("Text-based archives are not supported with UPS"))
155   Если (CanBulkSerialize(Inner))
159     Объявляет — FStructuredArchiveStream Stream = Slot.EnterStream();
161     Операция — Stream.EnterElement() << ElementCount
163     Если (UnderlyingArchive.IsLoading())
165       Вызывает ArrayHelper.EmptyAndAddUninitializedValues(ElementCount)
168     Вызывает Stream.EnterElement().Serialize(ArrayHelper.GetRawPtr(), ElementCount * Inner->GetElementSize())
170   Иначе
172     Объявляет — FStructuredArchiveArray Array = Slot.EnterArray(ElementCount);
174     Если (UnderlyingArchive.IsLoading())
176       Вызывает ArrayHelper.EmptyAndAddValues(ElementCount)
179     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
180     Цикл — for (int32 i = 0; i < ElementCount; ++i)
182       Ветка препроцессора — #if WITH_EDITOR
183         Объявляет — static const FName NAME_UArraySerialize = FName("FArrayProperty::Serialize");
184         Объявляет — FName NAME_UArraySerializeCount = FName(NAME_UArraySerialize);
185         Вызывает NAME_UArraySerializeCount.SetNumber(i)
186         Объявляет — FArchive::FScopeAddDebugData P(UnderlyingArchive, NAME_UArraySerializeCount);
188       Вызывает Inner->SerializeItem(Array.EnterElement(), ArrayHelper.GetRawPtr(i))
192   Завершает вызов без значения
195 Если (bIsTextFormat && Inner->IsA<FStructProperty>() && UnderlyingArchive.UEVer() < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
197   Вызывает MaybeInnerTag.Emplace(Inner, /*Index*/ 0, (uint8*)NotNullGet(Value))
199   Объявляет — FName StructName;
200   Объявляет — FGuid StructGuid;
201   Операция — Slot << SA_ATTRIBUTE(TEXT("InnerStructName"), StructName)
202   Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("InnerStructGuid"), StructGuid, FGuid())
204   Объявляет — UE::FPropertyTypeNameBuilder Builder;
205   Вызывает Builder.AddName(NAME_StructProperty)
206   Вызывает Builder.BeginParameters()
207   Вызывает Builder.AddName(StructName)
208   Если (StructGuid.IsValid())
210     Вызывает Builder.AddGuid(StructGuid)
212   Вызывает Builder.EndParameters()
213   Вызывает MaybeInnerTag->SetType(Builder.Build())
216 Объявляет — TOptional<FPropertyTag> SerializeFromMismatchedTag;
218 Объявляет — auto SerializeContainerItem = [this, &SerializeFromMismatchedTag](FStructuredArchiveSlot Slot, uint8* Item) { if (const FPropertyTag* Tag = SerializeFromMismatchedTag.GetPtrOrNull()) { const int64 StartOfProperty = Slot.GetUnderlyingArchive().Tell(); FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Inner); switch (StructProperty->ConvertFromType(*Tag, Slot, Item, nullptr, nullptr)) { case EConvertFromTypeResult::Converted: case EConvertFromTypeResult::Serialized: return; case EConvertFromTypeResult::CannotConvert: // FStructProperty::ConvertFromType doesn't handle setting the default, so do it here. StructProperty->Struct->InitializeDefaultValue(Item); Slot.GetUnderlyingArchive().Seek(StartOfProperty + Tag->Size); // Skip this item return; case EConvertFromTypeResult::UseSerializeItem: // Fall through to default SerializeItem break; } } Inner->SerializeItem(Slot, Item); };
243 Объявляет — const FPropertyTag* PropertyTag = FPropertyTagScope::GetCurrentPropertyTag();
246 Если (UnderlyingArchive.IsLoading() && PropertyTag)
248   Записывает в bExperimentalOverridableLogic значение PropertyTag->bExperimentalOverridableLogic
252 Если (bExperimentalOverridableLogic)
254   Вызывает checkf(!UnderlyingArchive.ArUseCustomPropertyList, TEXT("Using custom property list is not supported by overridable serialization"))
257   Объявляет — FOverridableObjectArrayOverrides ContainerOverrides;
259   Объявляет — const FObjectPropertyBase* InnerObjectProperty = CastField<FObjectPropertyBase>(Inner);
262   Объявляет — const bool bCouldUseExternalObjects = InnerObjectProperty && HasAnyPropertyFlags(CPF_ExperimentalExternalObjects) && UnderlyingArchive.IsPersistent() && !UnderlyingArchive.HasAnyPortFlags(PPF_DuplicateForPIE);
266   Объявляет — const bool bTaggedUsingExternalsObjects = PropertyTag ? PropertyTag->bExperimentalExternalObjects.Get(false) : false;
268   Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
269   Если (UnderlyingArchive.IsLoading())
271     Ветка препроцессора — #if WITH_EDITOR
272       Объявляет — bool bUsingExternalObjects = bTaggedUsingExternalsObjects && bCouldUseExternalObjects;
274       Если (bCouldUseExternalObjects)
278         Объявляет — bool bUseHandlerForUsingExternalObjects = false;
279         Если (PropertyTag && !PropertyTag->bExperimentalExternalObjects.IsSet())
281           Записывает в bUseHandlerForUsingExternalObjects значение true
285         Вызывает check(Context->SerializedObject)
286         Если ((bTaggedUsingExternalsObjects || bUseHandlerForUsingExternalObjects))
288           Объявляет — bool bHandlerUsingExternalObjects = FPropertyArrayExternalObjectHandler::Get().GetExternalOverrides(Context->SerializedObject, this, &ContainerOverrides);
289           Если (bUseHandlerForUsingExternalObjects)
291             Записывает в bUsingExternalObjects значение bHandlerUsingExternalObjects
293           Иначе
296             Вызывает check(bHandlerUsingExternalObjects == bUsingExternalObjects)
300       Ветка препроцессора — #else
301         Вызывает check(!bTaggedUsingExternalsObjects)
302         Объявляет — const bool bUsingExternalObjects = false;
305     Объявляет — int32 NumReplaced = 0;
306     Объявляет — FStructuredArchive::FArray ReplacedArray = Record.EnterArray(TEXT("Replaced"), NumReplaced);
307     Если (NumReplaced != INDEX_NONE)
309       Если (bUsingExternalObjects)
311         Вызывает check(ContainerOverrides.ObjectsOperation == EOverriddenPropertyOperation::Replace)
312         Вызывает check(NumReplaced == 0)
314       Иначе
316         Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
318         Вызывает ArrayHelper.EmptyAndAddValues(NumReplaced)
320         Цикл — for (int32 i = 0; i < NumReplaced; i++)
322           Вызывает SerializeContainerItem(ReplacedArray.EnterElement(), ArrayHelper.GetRawPtr(i))
326     Иначе
329       Вызывает checkf(InnerObjectProperty->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Only supported code path here is the instanced subobjects"))
331       Объявляет — FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties();
333       Ветка препроцессора — #if WITH_EDITORONLY_DATA
334         Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
335         Объявляет — const bool bIsLoadingToPropertyBagObject = SerializeContext->bIsLoadingToPropertyBagObject;
336         Ветка препроцессора — #else
337           Объявляет — const bool bIsLoadingToPropertyBagObject = false;
339       Вызывает checkf(Defaults || bIsLoadingToPropertyBagObject, TEXT("Expecting overridable serialization to have defaults to compare to"))
341       Объявляет — FScriptArrayHelper DefaultsArrayHelper(this, Defaults);
345       Вызывает checkf (bUsingExternalObjects || bIsLoadingToPropertyBagObject || (DefaultsArrayHelper.Num() == ArrayHelper.Num()), TEXT("The array \'%s\' is expected to be the same size as it default for removal logic."), *GetName())
347       Объявляет — auto FindObject = [InnerObjectProperty](UObject* Object, UObject* Object2, FScriptArrayHelper& ArrayHelper) -> int32 { if (Object) { const int32 ArrayNum = ArrayHelper.Num(); for (int i = 0; i < ArrayNum; ++i) { UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i)); if (CurrentObject == Object || (Object2 && CurrentObject == Object2)) { return i; } } } return INDEX_NONE; };
364       Объявляет — uint8* TempValueStorage = nullptr;
365       Операция — ON_SCOPE_EXIT { if (TempValueStorage) { InnerObjectProperty->DestroyValue(TempValueStorage); FMemory::Free(TempValueStorage); } }
374       Объявляет — int32 NumRemoved = 0;
375       Объявляет — FStructuredArchive::FArray RemovedArray = Record.EnterArray(TEXT("Removed"), NumRemoved);
376       Если (NumRemoved != 0)
378         Объявляет — TArray<int32> IndicesToRemove;
379         Записывает в TempValueStorage значение (uint8*)FMemory::Malloc(InnerObjectProperty->GetElementSize())
380         Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
382         Цикл — for (int32 i = 0; i < NumRemoved; ++i)
385           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
386           Вызывает SerializeContainerItem(RemovedArray.EnterElement(), TempValueStorage)
389           Если (UObject* RemovedSubObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
393             Если (!bIsLoadingToPropertyBagObject)
395               Объявляет — int32 Index = FindObject(RemovedSubObject, nullptr, DefaultsArrayHelper);
396               Если (Index != INDEX_NONE)
398                 Вызывает IndicesToRemove.Add(Index)
400               Иначе
402                 Вызывает UE_LOGF(LogOverridableObject, VeryVerbose, "Unable to load removed item %ls(0x%p)", *GetNameSafe(RemovedSubObject), RemovedSubObject)
406             Вызывает ContainerOverrides.RemovedArchetypes.Add(RemovedSubObject)
410         Вызывает IndicesToRemove.Sort(TGreater<>())
411         Перебор — for (int32 IndexToRemove : IndicesToRemove)
413           Вызывает ArrayHelper.RemoveValues(IndexToRemove)
418       Объявляет — int32 NumModified = 0;
419       Объявляет — FStructuredArchive::FArray ModifiedArray = Record.EnterArray(TEXT("Modified"), NumModified);
420       Если (NumModified != 0)
422         Если (!TempValueStorage)
424           Записывает в TempValueStorage значение (uint8*)FMemory::Malloc(InnerObjectProperty->GetElementSize())
425           Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
428         Цикл — for (int32 i = 0; i < NumModified; ++i)
431           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
432           Вызывает SerializeContainerItem(ModifiedArray.EnterElement(), TempValueStorage)
435           Если (UObject* ModifiedObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
437             Объявляет — int32 Index = FindObject(ModifiedObject->GetArchetype(), ModifiedObject, ArrayHelper);
438             Если (Index != INDEX_NONE)
440               Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), ModifiedObject)
447       Если (UnderlyingArchive.UEVer() >= EUnrealEngineObjectUE5Version::OS_SUB_OBJECT_SHADOW_SERIALIZATION)
449         Объявляет — int32 NumShadowed = 0;
450         Объявляет — FStructuredArchive::FArray ShadowedArray = Record.EnterArray(TEXT("Shadowed"), NumShadowed);
451         Если (NumShadowed != 0)
453           Если (!TempValueStorage)
455             Записывает в TempValueStorage значение (uint8*)FMemory::Malloc(InnerObjectProperty->GetElementSize())
456             Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
459           Цикл — for (int32 i = 0; i < NumShadowed; ++i)
462             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
463             Вызывает SerializeContainerItem(ShadowedArray.EnterElement(), TempValueStorage)
467             Ветка препроцессора — #if WITH_EDITORONLY_DATA
468               Если (Context->bImpersonateProperties)
470                 Объявляет — int32 AddIndex = ArrayHelper.Num();
471                 Если (UObject* ShadowedObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
473                   Объявляет — int32 Index = FindObject(ShadowedObject->GetArchetype(), ShadowedObject, ArrayHelper);
474                   Если (Index == INDEX_NONE)
476                     Вызывает ArrayHelper.AddValue()
477                     Записывает в Index значение AddIndex++
479                   Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), ShadowedObject)
489       Объявляет — int32 NumAdded = 0;
490       Объявляет — FStructuredArchive::FArray AddedArray = Record.EnterArray(TEXT("Added"), NumAdded);
491       Если (NumAdded != 0)
493         Если (!TempValueStorage)
495           Записывает в TempValueStorage значение (uint8*)FMemory::Malloc(InnerObjectProperty->GetElementSize())
496           Вызывает InnerObjectProperty->InitializeValue(TempValueStorage)
499         Объявляет — int32 AddIndex = ArrayHelper.Num();
500         Цикл — for (int32 i = 0; i < NumAdded; ++i)
503           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
504           Вызывает SerializeContainerItem(AddedArray.EnterElement(), TempValueStorage)
507           Если (UObject* AddedSubObject = InnerObjectProperty->GetObjectPropertyValue(TempValueStorage))
509             Объявляет — int32 Index = FindObject(AddedSubObject->GetArchetype(), AddedSubObject, ArrayHelper);
510             Если (Index == INDEX_NONE)
512               Вызывает ArrayHelper.AddValue()
513               Записывает в Index значение AddIndex++
515             Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), AddedSubObject)
517             Вызывает ContainerOverrides.Added.Add(AddedSubObject)
527       Если (bTaggedUsingExternalsObjects)
529         Если (OverriddenProperties)
531           Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
533             Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Externalized, *ArrayOverriddenPropertyNode, FOverriddenPropertyNodeID())
539       Цикл — for (int32 i = 0; i < ContainerOverrides.RemovedArchetypes.Num(); i++)
542         Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
545           Вызывает OverriddenProperties->RestoreSubObjectOperation(EOverriddenPropertyOperation::Remove, *ArrayOverriddenPropertyNode, ContainerOverrides.RemovedArchetypes[i])
548       Цикл — for (int32 i = 0; i < ContainerOverrides.Added.Num(); i++)
551         Если (FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
554           Вызывает OverriddenProperties->RestoreSubObjectOperation(EOverriddenPropertyOperation::Add, *ArrayOverriddenPropertyNode, ContainerOverrides.Added[i])
560   Иначе
562     Объявляет — bool bUsingExternalObjects = bTaggedUsingExternalsObjects && bCouldUseExternalObjects;
565     Объявляет — TArray<int32> RemovedIndices;
566     Объявляет — TArray<int32> AddedIndices;
567     Объявляет — TArray<int32> ShadowIndices;
569     Объявляет — bool bReplaceArray = !Defaults || !UnderlyingArchive.DoDelta() || UnderlyingArchive.IsTransacting();
571     Если (!bReplaceArray)
573       Объявляет — EOverriddenPropertyOperation ArrayOverrideOp = EOverriddenPropertyOperation::None;
574       Объявляет — FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties();
575       Если (OverriddenProperties)
577         Записывает в ArrayOverrideOp значение OverriddenProperties->GetOverriddenPropertyOperation(UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr)
578         Записывает в bReplaceArray значение ArrayOverrideOp == EOverriddenPropertyOperation::Replace
580       Иначе
583         Записывает в bReplaceArray значение true
586       Если (!bReplaceArray)
588         Объявляет — FScriptArrayHelper DefaultsArrayHelper(this, Defaults);
590         Если (FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject(this))
592           Объявляет — const int32 ArrayNum = ArrayHelper.Num();
593           Цикл — for( int i = 0; i < ArrayNum; i++)
595             Вызывает ShadowIndices.Add(i)
600         Вызывает checkf(InnerObjectProperty&& InnerObjectProperty->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Expecting only arrays of instanced subobjects"))
602         Если (OverriddenProperties && ArrayOverrideOp != EOverriddenPropertyOperation::None)
604           Объявляет — auto FindObject = [InnerObjectProperty](const FOverriddenPropertyNodeID& ObjectToFind, FScriptArrayHelper& ArrayHelper) -> int32 { const int32 ArrayNum = ArrayHelper.Num(); for (int i = 0; i < ArrayNum; ++i) { if (UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i))) { if (ObjectToFind == FOverriddenPropertyNodeID(CurrentObject)) { return i; } } } return INDEX_NONE; };
621           Если (const FOverriddenPropertyNode* ArrayOverriddenPropertyNode = OverriddenProperties->GetOverriddenPropertyNode(UnderlyingArchive.GetSerializedPropertyChain()))
623             Перебор — for (const FOverriddenPropertyNode& SubNode : ArrayOverriddenPropertyNode->GetSubPropertyNodes())
625               Выбор ветви — switch (SubNode.GetOperation())
627                 Ветка EOverriddenPropertyOperation::Remove
629                   Объявляет — const int32 DefaultIndex = FindObject(SubNode.GetNodeID(), DefaultsArrayHelper);
630                   Если (DefaultIndex != INDEX_NONE)
632                     Вызывает RemovedIndices.Add(DefaultIndex)
634                   Иначе
636                     Вызывает UE_LOGF(LogOverridableObject, VeryVerbose, "Unable to save deleted item %ls", *SubNode.GetNodeID().ToDebugString())
638                   Выходит из ближайшего цикла или switch — break;
640                 Ветка EOverriddenPropertyOperation::Add
642                   Объявляет — const int32 Index = FindObject(SubNode.GetNodeID(), ArrayHelper);
643                   Если (Index != INDEX_NONE)
645                     Вызывает ShadowIndices.Remove(Index)
646                     Вызывает AddedIndices.Add(Index)
648                   Иначе
650                     Вызывает UE_LOGF(LogOverridableObject, VeryVerbose, "Unable to save added item %ls", *SubNode.GetNodeID().ToDebugString())
652                   Выходит из ближайшего цикла или switch — break;
654                 Ветка EOverriddenPropertyOperation::Externalized
657                   Выходит из ближайшего цикла или switch — break;
659                 Ветка default
660                   Вызывает checkf(false, TEXT("Unsupported operation type"))
661                   Выходит из ближайшего цикла или switch — break;
668       Записывает в ContainerOverrides.ObjectsOperation значение ArrayOverrideOp
671     Если (bReplaceArray)
673       Если (bUsingExternalObjects)
676         Объявляет — int32 NumReplaced = 0;
677         Объявляет — FStructuredArchive::FArray ReplacedArray = Record.EnterArray(TEXT("Replaced"), NumReplaced);
679       Иначе
681         Объявляет — int32 NumReplaced = ArrayHelper.Num();
682         Объявляет — FStructuredArchive::FArray ReplacedArray = Record.EnterArray(TEXT("Replaced"), NumReplaced);
684         Цикл — for (int32 i = 0; i < NumReplaced; ++i)
686           Вызывает SerializeContainerItem(ReplacedArray.EnterElement(), ArrayHelper.GetRawPtr(i))
690     Иначе
692       Объявляет — FScriptArrayHelper DefaultsArrayHelper(this, Defaults);
694       Ветка препроцессора — #if WITH_EDITOR
695         Если (bUsingExternalObjects)
699           Объявляет — int32 NoOpReplaced = INDEX_NONE;
700           Объявляет — int32 NoOp = 0;
701           Вызывает Record.EnterArray(TEXT("Replaced"), NoOpReplaced)
702           Вызывает Record.EnterArray(TEXT("Removed"), NoOp)
703           Вызывает Record.EnterArray(TEXT("Modified"), NoOp)
704           Вызывает Record.EnterArray(TEXT("Shadowed"), NoOp)
705           Вызывает Record.EnterArray(TEXT("Added"), NoOp)
707         Фрагмент с неоднозначным синтаксисом — else
710       Объявляет — int32 NumReplaced = INDEX_NONE;
711       Вызывает Record.EnterArray(TEXT("Replaced"), NumReplaced)
713       Объявляет — int32 NumRemoved = RemovedIndices.Num();
714       Объявляет — FStructuredArchive::FArray RemovedArray = Record.EnterArray(TEXT("Removed"), NumRemoved);
715       Перебор — for (int32 i : RemovedIndices)
717         Вызывает SerializeContainerItem(RemovedArray.EnterElement(), DefaultsArrayHelper.GetRawPtr(i))
721       Объявляет — int32 NumModified = 0;
722       Объявляет — FStructuredArchive::FArray ModifiedArray = Record.EnterArray(TEXT("Modified"), NumModified);
726       Объявляет — int32 NumShadowed = ShadowIndices.Num();
727       Объявляет — FStructuredArchive::FArray ShadowedArray = Record.EnterArray(TEXT("Shadowed"), NumShadowed);
728       Перебор — for (int32 i : ShadowIndices)
730         Вызывает SerializeContainerItem(ShadowedArray.EnterElement(), ArrayHelper.GetRawPtr(i))
733       Объявляет — int32 NumAdded = AddedIndices.Num();
734       Объявляет — FStructuredArchive::FArray AddedArray = Record.EnterArray(TEXT("Added"), NumAdded);
735       Перебор — for (int32 i : AddedIndices)
737         Вызывает SerializeContainerItem(AddedArray.EnterElement(), ArrayHelper.GetRawPtr(i))
742   Завершает вызов без значения
745 Объявляет — FStructuredArchiveArray Array = Slot.EnterArray(ElementCount);
747 Если (UnderlyingArchive.IsLoading())
750   Если (UnderlyingArchive.ArUseCustomPropertyList || UnderlyingArchive.ArPreserveArrayElements)
752     Объявляет — const int32 OldNum = ArrayHelper.Num();
753     Если (ElementCount > OldNum)
755       Вызывает ArrayHelper.AddValues(ElementCount - OldNum)
757     Иначе
757       Если (ElementCount < OldNum)
759         Вызывает ArrayHelper.RemoveValues(ElementCount, OldNum - ElementCount)
762   Иначе
764     Вызывает ArrayHelper.EmptyAndAddValues(ElementCount)
767 Вызывает ArrayHelper.CountBytes(UnderlyingArchive)
770 Если (UnderlyingArchive.UEVer() < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME && UnderlyingArchive.UEVer() >= VER_UE4_INNER_ARRAY_TAG_INFO && Inner->IsA<FStructProperty>())
774   Если (!MaybeInnerTag)
776     Вызывает MaybeInnerTag.Emplace(Inner, 0, (uint8*)NotNullGet(Value))
777     Операция — UnderlyingArchive << MaybeInnerTag.GetValue()
780   Объявляет — FPropertyTag& InnerTag = MaybeInnerTag.GetValue();
782   Если (UnderlyingArchive.IsLoading())
784     Если (UE::FPropertyTypeName NewTypeName = ApplyRedirectsToPropertyType(InnerTag.GetType(), Inner); !NewTypeName.IsEmpty())
786       Вызывает InnerTag.SetType(NewTypeName)
790     Если (!Inner->CanSerializeFromTypeName(InnerTag.GetType()))
792       Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Inner);
795       Объявляет — const FName StructName = InnerTag.GetType().GetParameterName(0);
796       Если ((StructProperty->Struct->StructFlags & STRUCT_SerializeFromMismatchedTag) && (InnerTag.Type != NAME_StructProperty || StructName != StructProperty->Struct->GetFName()))
798         Записывает в SerializeFromMismatchedTag значение InnerTag
800       Иначе
802         Вызывает UE_LOGF(LogClass, Warning, "Array Property %ls has a struct type mismatch (tag %ls != prop %ls) in package: %ls. If that struct got renamed, add an entry to ActiveStructRedirects.", *WriteToString<32>(InnerTag.Name), *WriteToString<64>(InnerTag.GetType().GetParameter(0)), *WriteToString<64>(UE::FPropertyTypeName(StructProperty).GetParameter(0)), *UnderlyingArchive.GetArchiveName())
805         Ветка препроцессора — #if WITH_EDITOR
807           Цикл — for (int32 i = 0; i < ElementCount; i++)
809             Вызывает StructProperty->Struct->InitializeDefaultValue(ArrayHelper.GetRawPtr(i))
813         Если (!bIsTextFormat)
816           Объявляет — const int64 StartOfProperty = UnderlyingArchive.Tell();
817           Объявляет — const int64 RemainingSize = InnerTag.Size - (UnderlyingArchive.Tell() - StartOfProperty);
818           Объявляет — uint8 B;
819           Цикл — for (int64 i = 0; i < RemainingSize; i++)
821             Операция — UnderlyingArchive << B
824         Завершает вызов без значения
829   Ветка препроцессора — #if WITH_EDITORONLY_DATA
830     Если (Context->bTrackSerializedPropertyPath)
833       Если (const int32 SegmentIndex = Context->SerializedPropertyPath.GetSegmentCount() - 1; SegmentIndex >= 0)
835         Объявляет — UE::FPropertyPathNameSegment Segment = Context->SerializedPropertyPath.GetSegment(SegmentIndex);
836         Если (Segment.Type.GetName() == NAME_ArrayProperty)
838           Объявляет — const UE::FPropertyTypeName InnerTypeName = Segment.Type.GetParameter(0);
839           Если (InnerTypeName.GetName() == NAME_StructProperty && InnerTypeName.GetParameterCount() == 0)
841             Объявляет — UE::FPropertyTypeNameBuilder NewTypeBuilder;
842             Вызывает NewTypeBuilder.AddName(NAME_ArrayProperty)
843             Вызывает NewTypeBuilder.BeginParameters()
844             Вызывает NewTypeBuilder.AddType(InnerTag.GetType())
845             Вызывает NewTypeBuilder.EndParameters()
846             Записывает в Segment.Type значение NewTypeBuilder.Build()
847             Вызывает Context->SerializedPropertyPath.SetSegment(SegmentIndex, Segment)
856 Объявляет — int64 DataOffset = UnderlyingArchive.Tell();
859 Объявляет — int32 i = 0;
860 Объявляет — bool bSerializeRemainingItems = true;
861 Объявляет — bool bUsingCustomPropertyList = UnderlyingArchive.ArUseCustomPropertyList;
862 Если (bUsingCustomPropertyList && UnderlyingArchive.ArCustomPropertyList != nullptr)
865   Записывает в bSerializeRemainingItems значение false
867   Объявляет — const FCustomPropertyListNode* CustomPropertyList = UnderlyingArchive.ArCustomPropertyList;
868   Объявляет — const FCustomPropertyListNode* PropertyNode = CustomPropertyList;
869   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
870   Цикл с условием — while (PropertyNode && i < ElementCount && !bSerializeRemainingItems)
872     Если (PropertyNode->Property != Inner)
875       Если (PropertyNode->Property == nullptr)
877         Записывает в i значение PropertyNode->ArrayIndex
880       Записывает в bSerializeRemainingItems значение true
882     Иначе
885       Объявляет — FCustomPropertyListNode ItemNode = *PropertyNode;
886       Записывает в ItemNode.ArrayIndex значение 0
887       Записывает в ItemNode.PropertyListNext значение nullptr
888       Записывает в UnderlyingArchive.ArCustomPropertyList значение &ItemNode
891       Записывает в i значение PropertyNode->ArrayIndex
892       Вызывает SerializeContainerItem(Array.EnterElement(), ArrayHelper.GetRawPtr(i))
893       Записывает в PropertyNode значение PropertyNode->PropertyListNext
896       Записывает в UnderlyingArchive.ArCustomPropertyList значение CustomPropertyList
901 Если (bSerializeRemainingItems)
904   Записывает в UnderlyingArchive.ArUseCustomPropertyList значение false
907   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Inner, this);
908   Цикл с условием — while (i < ElementCount)
910     Ветка препроцессора — #if WITH_EDITOR
911       Объявляет — static const FName NAME_UArraySerialize = FName("FArrayProperty::Serialize");
912       Объявляет — FName NAME_UArraySerializeCount = FName(NAME_UArraySerialize);
913       Вызывает NAME_UArraySerializeCount.SetNumber(i)
914       Объявляет — FArchive::FScopeAddDebugData P(UnderlyingArchive, NAME_UArraySerializeCount);
916     Вызывает SerializeContainerItem(Array.EnterElement(), ArrayHelper.GetRawPtr(i++))
920   Записывает в UnderlyingArchive.ArUseCustomPropertyList значение bUsingCustomPropertyList
923 Если (MaybeInnerTag.IsSet() && UnderlyingArchive.IsSaving() && !bIsTextFormat)
925   Объявляет — FPropertyTag& InnerTag = MaybeInnerTag.GetValue();
928   Записывает в InnerTag.Size значение IntCastChecked<int32>(UnderlyingArchive.Tell() - DataOffset)
930   Если (InnerTag.Size > 0)
933     Записывает в DataOffset значение UnderlyingArchive.Tell()
936     Вызывает UnderlyingArchive.Seek(InnerTag.SizeOffset)
937     Операция — UnderlyingArchive << InnerTag.Size
940     Вызывает UnderlyingArchive.Seek(DataOffset)
```

<a id="sym-1245498"></a>

## FArrayProperty::SerializeItem::__anonf2b424160102

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 219 · function

```
FArrayProperty::SerializeItem::__anonf2b424160102(FStructuredArchiveSlot Slot, uint8* Item)
```

Лямбда AST · строки 219–241

```
218 Захват лямбды — [this, &SerializeFromMismatchedTag]
220 Если (const FPropertyTag* Tag = SerializeFromMismatchedTag.GetPtrOrNull())
222   Объявляет — const int64 StartOfProperty = Slot.GetUnderlyingArchive().Tell();
223   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Inner);
224   Выбор ветви — switch (StructProperty->ConvertFromType(*Tag, Slot, Item, nullptr, nullptr))
226     Ветка EConvertFromTypeResult::Converted
227     Ветка EConvertFromTypeResult::Serialized
228       Завершает вызов без значения
229     Ветка EConvertFromTypeResult::CannotConvert
231       Вызывает StructProperty->Struct->InitializeDefaultValue(Item)
232       Вызывает Slot.GetUnderlyingArchive().Seek(StartOfProperty + Tag->Size)
233       Завершает вызов без значения
234     Ветка EConvertFromTypeResult::UseSerializeItem
236       Выходит из ближайшего цикла или switch — break;
240 Вызывает Inner->SerializeItem(Slot, Item)
```

<a id="sym-1245499"></a>

## FArrayProperty::SerializeItem::__anonf2b424160202

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 348 · function

```
int32 FArrayProperty::SerializeItem::__anonf2b424160202(UObject* Object, UObject* Object2, FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 348–362

```
347 Захват лямбды — [InnerObjectProperty]
349 Если (Object)
351   Объявляет — const int32 ArrayNum = ArrayHelper.Num();
352   Цикл — for (int i = 0; i < ArrayNum; ++i)
354     Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i));
355     Если (CurrentObject == Object || (Object2 && CurrentObject == Object2))
357       Возвращает i
361 Возвращает INDEX_NONE
```

<a id="sym-1245500"></a>

## FArrayProperty::SerializeItem::__anonf2b424160302

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 605 · function

```
int32 FArrayProperty::SerializeItem::__anonf2b424160302(const FOverriddenPropertyNodeID& ObjectToFind, FScriptArrayHelper& ArrayHelper)
```

Лямбда AST · строки 605–619

```
604 Захват лямбды — [InnerObjectProperty]
606 Объявляет — const int32 ArrayNum = ArrayHelper.Num();
607 Цикл — for (int i = 0; i < ArrayNum; ++i)
609   Если (UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetElementPtr(i)))
611     Если (ObjectToFind == FOverriddenPropertyNodeID(CurrentObject))
613       Возвращает i
618 Возвращает INDEX_NONE
```

<a id="sym-1245501"></a>

## FArrayProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 945 · function

```
bool FArrayProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 945–949

```
947 Вызывает UE_LOGF(LogProperty, Fatal, "Deprecated code path")
948 Возвращает 1
```

<a id="sym-1245502"></a>

## FArrayProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 951 · function

```
void FArrayProperty::Serialize(FArchive & Ar)
```

AST · строки 951–957

```
953 Вызывает Super::Serialize(Ar)
955 Вызывает SerializeSingleField(Ar, Inner, this)
956 Вызывает checkSlow(Inner)
```

<a id="sym-1245503"></a>

## FArrayProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 958 · function

```
void FArrayProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 958–965

```
960 Вызывает Super::AddReferencedObjects(Collector)
961 Если (Inner)
963   Вызывает Inner->AddReferencedObjects(Collector)
```

<a id="sym-1245504"></a>

## FArrayProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 967 · function

```
FString FArrayProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & InnerTypeText,const FString & InInnerExtendedTypeText) const
```

AST · строки 967–985

```
969 Если (ExtendedTypeText != nullptr)
971   Объявляет — FString InnerExtendedTypeText = InInnerExtendedTypeText;
972   Если (InnerExtendedTypeText.Len() && InnerExtendedTypeText.Right(1) == TEXT(">"))
975     Обновляет InnerExtendedTypeText операцией += с TEXT(" ")
977   Иначе
977     Если (!InnerExtendedTypeText.Len() && InnerTypeText.Len() && InnerTypeText.Right(1) == TEXT(">"))
980       Обновляет InnerExtendedTypeText операцией += с TEXT(" ")
982   Записывает в *ExtendedTypeText значение FString::Printf(TEXT("<%s%s>"), *InnerTypeText, *InnerExtendedTypeText)
984 Возвращает TEXT("TArray")
```

<a id="sym-1245505"></a>

## FArrayProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 987 · function

```
FString FArrayProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 987–997

```
989 Вызывает checkSlow(Inner)
990 Объявляет — FString InnerExtendedTypeText;
991 Объявляет — FString InnerTypeText;
992 Если (ExtendedTypeText != nullptr)
994   Записывает в InnerTypeText значение Inner->GetCPPType(&InnerExtendedTypeText, CPPExportFlags & ~CPPF_ArgumentOrReturnValue)
996 Возвращает GetCPPTypeCustom(ExtendedTypeText, CPPExportFlags, InnerTypeText, InnerExtendedTypeText)
```

<a id="sym-1245506"></a>

## FArrayProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 999 · function

```
FString FArrayProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 999–1004

```
1001 Вызывает checkSlow(Inner)
1002 Записывает в ExtendedTypeText значение Inner->GetCPPType()
1003 Возвращает TEXT("TARRAY")
```

<a id="sym-1245507"></a>

## FArrayProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1005 · function

```
void FArrayProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST с фрагментами · строки 1005–1039

```
1007 Вызывает checkSlow(Inner)
1009 Объявляет — uint8* TempArrayStorage = nullptr;
1010 Объявляет — void* PropertyValuePtr = nullptr;
1011 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
1014   Записывает в TempArrayStorage значение (uint8*)AllocateAndInitializeValue()
1015   Записывает в PropertyValuePtr значение TempArrayStorage
1016   Вызывает FProperty::GetValue_InContainer(ContainerOrPropertyPtr, PropertyValuePtr)
1018 Иначе
1020   Записывает в PropertyValuePtr значение PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType)
1023 Операция — ON_SCOPE_EXIT { DestroyAndFreeValue(TempArrayStorage); }
1028 Объявляет — FScriptArrayHelper ArrayHelper(this, PropertyValuePtr);
1030 Объявляет — int32 DefaultSize = 0;
1031 Если (DefaultValue)
1033   Объявляет — FScriptArrayHelper DefaultArrayHelper(this, DefaultValue);
1034   Записывает в DefaultSize значение DefaultArrayHelper.Num()
1035   Записывает в DefaultValue значение DefaultArrayHelper.GetRawPtr(0)
1038 Вызывает ExportTextInnerItem(ValueStr, Inner, ArrayHelper.GetRawPtr(0), ArrayHelper.Num(), DefaultValue, DefaultSize, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1245508"></a>

## FArrayProperty::ExportTextInnerItem

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1041 · function

```
void FArrayProperty::ExportTextInnerItem(FString & ValueStr,const FProperty * Inner,const void * PropertyValue,int32 NumElements,const void * DefaultValue,int32 DefaultSize,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

AST · строки 1041–1119

```
1043 Вызывает checkSlow(Inner)
1044 Вызывает checkSlow(PropertyValue || NumElements == 0)
1046 Объявляет — uint8* StructDefaults = nullptr;
1047 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Inner);
1049 Объявляет — const bool bReadableForm = (0 != (PPF_BlueprintDebugView & PortFlags));
1050 Объявляет — const bool bExternalEditor = (0 != (PPF_ExternalEditor & PortFlags));
1056 Если (StructProperty != nullptr && Inner->ArrayDim == 1 && !bExternalEditor)
1058   Вызывает checkSlow(StructProperty->Struct)
1059   Записывает в StructDefaults значение (uint8*)FMemory::Malloc(StructProperty->Struct->GetStructureSize() * Inner->ArrayDim)
1060   Вызывает StructProperty->InitializeValue(StructDefaults)
1063 Объявляет — int32 Count = 0;
1064 Цикл — for (int32 i = 0; i < NumElements; i++)
1066   Операция — ++Count
1067   Если (!bReadableForm)
1069     Если (Count == 1)
1071       Обновляет ValueStr операцией += с TCHAR('(')
1073     Иначе
1075       Обновляет ValueStr операцией += с TCHAR(',')
1078   Иначе
1080     Если (Count > 1)
1082       Обновляет ValueStr операцией += с TCHAR('\n')
1084     Обновляет ValueStr операцией += с FString::Printf(TEXT("[%i] "), i)
1087   Объявляет — uint8* PropData = (uint8*)PropertyValue + i * Inner->GetElementSize();
1090   Объявляет — uint8* PropDefault = nullptr;
1091   Если (bExternalEditor)
1093     Записывает в PropDefault значение PropData
1095   Иначе
1095     Если (StructProperty)
1097       Записывает в PropDefault значение StructDefaults
1099     Иначе
1101       Если (DefaultValue && DefaultSize > i)
1103         Записывает в PropDefault значение (uint8*)DefaultValue + i * Inner->GetElementSize()
1107   Вызывает Inner->ExportTextItem_Direct(ValueStr, PropData, PropDefault, Parent, PortFlags|PPF_Delimited, ExportRootScope)
1110 Если ((Count > 0) && !bReadableForm)
1112   Обновляет ValueStr операцией += с TEXT(")")
1114 Если (StructDefaults)
1116   Вызывает StructProperty->DestroyValue(StructDefaults)
1117   Вызывает FMemory::Free(StructDefaults)
```

<a id="sym-1245509"></a>

## FArrayProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1121 · function

```
const TCHAR * FArrayProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST с фрагментами · строки 1121–1150

```
1123 Объявляет — uint8* TempArrayStorage = nullptr;
1124 Операция — ON_SCOPE_EXIT { if (TempArrayStorage) { // TempArrayStorage is used by property setter so if it was allocated call the setter now FProperty::SetValue_InContainer(ContainerOrPropertyPtr, TempArrayStorage); // Destroy and free the temp array used by property setter DestroyAndFreeValue(TempArrayStorage); } }
1136 Объявляет — void* ArrayPtr = nullptr;
1137 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
1140   Записывает в TempArrayStorage значение (uint8*)AllocateAndInitializeValue()
1141   Записывает в ArrayPtr значение TempArrayStorage
1143 Иначе
1145   Записывает в ArrayPtr значение PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType)
1148 Объявляет — FScriptArrayHelper ArrayHelper(this, ArrayPtr);
1149 Возвращает ImportTextInnerItem(Buffer, Inner, ArrayPtr, PortFlags, OwnerObject, &ArrayHelper, ErrorText)
```

<a id="sym-1245510"></a>

## FArrayProperty::ImportTextInnerItem

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1152 · function

```
const TCHAR * FArrayProperty::ImportTextInnerItem(const TCHAR * Buffer,const FProperty * Inner,void * Data,int32 PortFlags,UObject * Parent,FScriptArrayHelper * ArrayHelper,FOutputDevice * ErrorText)
```

AST · строки 1152–1239

```
1154 Вызывает checkSlow(Inner)
1158 Если (*Buffer == TCHAR('\0') || *Buffer == TCHAR(')') || *Buffer == TCHAR(','))
1160   Если (ArrayHelper)
1162     Вызывает ArrayHelper->EmptyValues()
1164   Возвращает Buffer
1167 Если (*Buffer++ != TCHAR('('))
1169   Возвращает nullptr
1172 Если (ArrayHelper)
1174   Вызывает ArrayHelper->EmptyValues()
1175   Вызывает ArrayHelper->ExpandForIndex(0)
1178 Вызывает SkipWhitespace(Buffer)
1180 Если (*Buffer == TCHAR(')'))
1183   Если (ArrayHelper)
1185     Вызывает ArrayHelper->EmptyValues()
1187   Операция — ++Buffer
1188   Возвращает Buffer
1191 Объявляет — int32 Index = 0;
1192 Цикл с условием — while (*Buffer != TCHAR(')'))
1194   Вызывает SkipWhitespace(Buffer)
1196   Если (*Buffer != TCHAR(','))
1198     Объявляет — uint8* Address = ArrayHelper ? ArrayHelper->GetRawPtr(Index) : ((uint8*)Data + Inner->GetElementSize() * Index);
1200     Вызывает checkf(ArrayHelper == nullptr || Inner->GetOffset_ForInternal() == 0, TEXT("Expected the Inner property of the FArrayProperty."))
1201     Записывает в Buffer значение Inner->ImportText_Direct(Buffer, Address, Parent, PortFlags | PPF_Delimited, ErrorText)
1203     Если (!Buffer)
1205       Возвращает nullptr
1208     Вызывает SkipWhitespace(Buffer)
1212   Если (*Buffer == TCHAR(','))
1214     Операция — Buffer++
1215     Операция — Index++
1216     Если (ArrayHelper)
1218       Вызывает ArrayHelper->ExpandForIndex(Index)
1220     Иначе
1220       Если (Index >= Inner->ArrayDim)
1222         Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s is a fixed-sized array of %i values. Additional data after %i has been ignored during import."), *Inner->GetName(), Inner->ArrayDim, Inner->ArrayDim)
1223         Выходит из ближайшего цикла или switch — break;
1226   Иначе
1228     Выходит из ближайшего цикла или switch — break;
1233 Если (*Buffer++ != TCHAR(')'))
1235   Возвращает nullptr
1238 Возвращает Buffer
```

<a id="sym-1245511"></a>

## FArrayProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1242 · function

```
void FArrayProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 1242–1249

```
1244 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
1245 Если (Inner)
1247   Вызывает Inner->AppendSchemaHash(Builder, bSkipEditorOnly)
```

<a id="sym-1245512"></a>

## FArrayProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1252 · function

```
void FArrayProperty::AddCppProperty(FProperty * Property)
```

AST · строки 1252–1258

```
1254 Вызывает check(!Inner)
1255 Вызывает check(Property)
1257 Записывает в Inner значение Property
```

<a id="sym-1245513"></a>

## FArrayProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1260 · function

```
void FArrayProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST с фрагментами · строки 1260–1328

```
1262 Вызывает check(Count == 1)
1263 Объявляет — FScriptArrayHelper SrcArrayHelper(this, Src);
1264 Объявляет — FScriptArrayHelper DestArrayHelper(this, Dest);
1266 Объявляет — int32 Num = SrcArrayHelper.Num();
1267 Если (!(Inner->PropertyFlags & CPF_IsPlainOldData))
1269   Вызывает DestArrayHelper.EmptyAndAddValues(Num)
1271 Иначе
1273   Вызывает DestArrayHelper.EmptyAndAddUninitializedValues(Num)
1276 Если (Num)
1278   Объявляет — size_t Size = Inner->GetElementSize();
1279   Объявляет — uint8* SrcData = (uint8*)SrcArrayHelper.GetRawPtr();
1280   Объявляет — uint8* DestData = (uint8*)DestArrayHelper.GetRawPtr();
1281   Если (!(Inner->PropertyFlags & CPF_IsPlainOldData))
1287     Если (AutoRTFM::IsClosed() && (Inner->GetClass() == FObjectProperty::StaticClass()))
1289       Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1293         Объявляет — UE::RemoteExecutor::FSpeculationExecutionScope AvoidMigrationsInTheOpen;
1301       Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { // This optimization assumes that `FObjectProperty` is just backed by a `TObjectPtr` which when copying // does not do any heap allocations, just pulls over the pointer to the underlying `UObject` and then // marks it as reachable for incremental reachability analysis. Lets check that this is still the case // here so that if anyone ever changes that in future this line will shout at them! static_assert(std::is_same_v<decltype(FObjectProperty::GetDefaultPropertyValue()), TObjectPtr<UObject>>)
1309       Цикл — for (int32 i = 0; i < Num; i++)
1311         Вызывает Inner->CopyCompleteValue(DestData + i * Size, SrcData + i * Size)
1313     Операция — ;
1315   Иначе
1317     Цикл — for (int32 i = 0; i < Num; i++)
1319       Вызывает Inner->CopyCompleteValue(DestData + i * Size, SrcData + i * Size)
1323 Иначе
1325   Вызывает FMemory::Memcpy(DestData, SrcData, Num * Size)
```

<a id="sym-1245514"></a>

## FArrayProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1329 · function

```
void FArrayProperty::ClearValueInternal(void * Data) const
```

AST · строки 1329–1333

```
1331 Объявляет — FScriptArrayHelper ArrayHelper(this, Data);
1332 Вызывает ArrayHelper.EmptyValues()
```

<a id="sym-1245515"></a>

## FArrayProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1334 · function

```
void FArrayProperty::DestroyValueInternal(void * Dest) const
```

AST · строки 1334–1341

```
1336 Объявляет — FScriptArrayHelper ArrayHelper(this, Dest);
1337 Вызывает ArrayHelper.EmptyValues()
1340 Вызывает ArrayHelper.DestroyContainer_Unsafe()
```

<a id="sym-1245516"></a>

## FArrayProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1343 · function

```
bool FArrayProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 1343–1347

```
1345 Вызывает check(Inner)
1346 Возвращает Inner->ContainsFinishDestroy(EncounteredStructProps)
```

<a id="sym-1245517"></a>

## FArrayProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1349 · function

```
void FArrayProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 1349–1364

```
1351 Если (!Data)
1353   Завершает вызов без значения
1355 Вызывает check(Inner)
1356 Если ((Inner->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)) == 0)
1358   Объявляет — FScriptArrayHelper ArrayHelper(this, Data);
1359   Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ElementIndex++)
1361     Вызывает Inner->FinishDestroy(ArrayHelper.GetRawPtr(ElementIndex))
```

<a id="sym-1245518"></a>

## FArrayProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1374 · function

```
void FArrayProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 1374–1400

```
1376 Если (Data && (Inner->ContainsInstancedObjectProperty() || InOwner->GetClass()->ShouldUseDynamicSubobjectInstancing()))
1379   Объявляет — FScriptArrayHelper ArrayHelper(this, Data);
1380   Объявляет — FScriptArrayHelper DefaultArrayHelper(this, DefaultData);
1382   Объявляет — int32 InnerElementSize = Inner->GetElementSize();
1383   Объявляет — void* TempElement = FMemory_Alloca(InnerElementSize);
1385   Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ElementIndex++)
1387     Объявляет — uint8* DefaultValue = (DefaultData && ElementIndex < DefaultArrayHelper.Num()) ? DefaultArrayHelper.GetRawPtr(ElementIndex) : nullptr;
1388     Вызывает FMemory::Memmove(TempElement, ArrayHelper.GetRawPtr(ElementIndex), InnerElementSize)
1389     Вызывает Inner->InstanceSubobjects(TempElement, DefaultValue, InOwner, InstanceGraph)
1390     Если (ElementIndex < ArrayHelper.Num())
1392       Вызывает FMemory::Memmove(ArrayHelper.GetRawPtr(ElementIndex), TempElement, InnerElementSize)
1394     Иначе
1396       Вызывает Inner->DestroyValue(TempElement)
```

<a id="sym-1245519"></a>

## FArrayProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1402 · function

```
bool FArrayProperty::SameType(const FProperty * Other) const
```

AST · строки 1402–1405

```
1404 Возвращает Super::SameType(Other) && Inner && Inner->SameType(((FArrayProperty*)Other)->Inner)
```

<a id="sym-1245520"></a>

## FArrayProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1407 · function

```
EConvertFromTypeResult FArrayProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 1407–1504

```
1409 Если (Tag.Type != NAME_ArrayProperty)
1411   Возвращает EConvertFromTypeResult::UseSerializeItem
1414 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1416 Объявляет — const FPackageFileVersion Version = UnderlyingArchive.UEVer();
1417 Если (Version >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
1419   Если (CanSerializeFromTypeName(Tag.GetType()))
1421     Возвращает EConvertFromTypeResult::UseSerializeItem
1424 Иначе
1426   Объявляет — const FName InnerTypeName = Tag.GetType().GetParameterName(0);
1427   Если (InnerTypeName.IsNone() || InnerTypeName == Inner->GetID())
1429     Возвращает EConvertFromTypeResult::UseSerializeItem
1433 Если (Tag.bExperimentalOverridableLogic)
1435   Возвращает EConvertFromTypeResult::CannotConvert
1438 Объявляет — int32 ElementCount = 0;
1439 Если (UnderlyingArchive.IsTextFormat())
1441   Вызывает Slot.EnterArray(ElementCount)
1443 Иначе
1445   Операция — UnderlyingArchive << ElementCount
1448 Объявляет — FScriptArrayHelper ScriptArrayHelper(this, ContainerPtrToValuePtr<void>(Data));
1449 Вызывает ScriptArrayHelper.EmptyAndAddValues(ElementCount)
1451 Объявляет — FPropertyTag InnerPropertyTag;
1452 Вызывает InnerPropertyTag.SetProperty(Inner)
1453 Вызывает InnerPropertyTag.SetType(Tag.GetType().GetParameter(0))
1454 Записывает в InnerPropertyTag.Name значение Tag.Name
1455 Записывает в InnerPropertyTag.ArrayIndex значение 0
1457 Если (Version < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME && Version >= VER_UE4_INNER_ARRAY_TAG_INFO && InnerPropertyTag.Type == NAME_StructProperty)
1459   Операция — UnderlyingArchive << InnerPropertyTag
1462 Если (ElementCount == 0)
1464   Возвращает EConvertFromTypeResult::Converted
1467 Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
1468 Объявляет — FStructuredArchive::FStream ValueStream = Slot.EnterStream();
1470 Объявляет — TOptional<FBoolProperty> InnerBool;
1471 Если (InnerPropertyTag.Type == NAME_BoolProperty)
1475   Вызывает InnerBool.Emplace(this, GetFName())
1478 Объявляет — FStructuredArchive::FSlot FirstElementSlot = ValueStream.EnterElement();
1479 Если (InnerBool)
1481   Вызывает InnerBool->SerializeItem(FirstElementSlot, &InnerPropertyTag.BoolVal, nullptr)
1483 Объявляет — EConvertFromTypeResult ConvertResult = Inner->ConvertFromType(InnerPropertyTag, FirstElementSlot, ScriptArrayHelper.GetRawPtr(0), DefaultsStruct, nullptr);
1484 Если (ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
1486   Цикл — for (int32 ElementIndex = 1; ElementIndex < ElementCount; ++ElementIndex)
1488     Объявляет — FStructuredArchive::FSlot ElementSlot = ValueStream.EnterElement();
1489     Если (InnerBool)
1491       Вызывает InnerBool->SerializeItem(ElementSlot, &InnerPropertyTag.BoolVal, nullptr)
1493     Записывает в ConvertResult значение Inner->ConvertFromType(InnerPropertyTag, ElementSlot, ScriptArrayHelper.GetRawPtr(ElementIndex), DefaultsStruct, nullptr)
1494     Вызывает check(ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
1496   Возвращает ConvertResult
1498 Иначе
1500   Вызывает UE_LOGF(LogClass, Warning, "Array Inner Type mismatch in %ls - Previous (%ls) Current(%ls) in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(InnerPropertyTag.GetType()), *WriteToString<32>(UE::FPropertyTypeName(Inner)), *UnderlyingArchive.GetArchiveName())
1502   Возвращает EConvertFromTypeResult::CannotConvert
```

<a id="sym-1245521"></a>

## FArrayProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1506 · function

```
FField * FArrayProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 1506–1513

```
1508 Если (Inner && Inner->GetFName() == InName)
1510   Возвращает Inner
1512 Возвращает nullptr
```

<a id="sym-1245522"></a>

## FArrayProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1515 · function

```
void FArrayProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 1515–1522

```
1517 Если (Inner)
1519   Вызывает OutFields.Add(Inner)
1520   Вызывает Inner->GetInnerFields(OutFields)
```

<a id="sym-1245523"></a>

## FArrayProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1524 · function

```
void * FArrayProperty::GetValueAddressAtIndex_Direct(const FProperty * InInner,void * InValueAddress,int32 Index) const
```

AST · строки 1524–1536

```
1526 Объявляет — FScriptArrayHelper ArrayHelper(this, InValueAddress);
1527 Вызывает checkf(Inner == InInner, TEXT("Passed in inner must be identical to the array property inner property"))
1528 Если (Index < ArrayHelper.Num() && Index >= 0)
1530   Возвращает ArrayHelper.GetRawPtr(Index)
1532 Иначе
1534   Возвращает nullptr
```

<a id="sym-1245524"></a>

## FArrayProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1538 · function

```
bool FArrayProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

AST · строки 1538–1548

```
1540 Если (Super::UseBinaryOrNativeSerialization(Ar))
1542   Возвращает true
1545 Объявляет — const FProperty* LocalInner = Inner;
1546 Вызывает check(LocalInner)
1547 Возвращает LocalInner->UseBinaryOrNativeSerialization(Ar)
```

<a id="sym-1245525"></a>

## FArrayProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1550 · function

```
bool FArrayProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 1550–1566

```
1552 Если (!Super::LoadTypeName(Type, Tag))
1554   Возвращает false
1557 Объявляет — const UE::FPropertyTypeName InnerType = Type.GetParameter(0);
1558 Объявляет — FField* Field = FField::TryConstruct(InnerType.GetName(), this, GetFName());
1559 Если (FProperty* Property = CastField<FProperty>(Field); Property && Property->LoadTypeName(InnerType, Tag))
1561   Записывает в Inner значение Property
1562   Возвращает true
1564 Операция — delete Field
1565 Возвращает false
```

<a id="sym-1245526"></a>

## FArrayProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1568 · function

```
void FArrayProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 1568–1577

```
1570 Вызывает Super::SaveTypeName(Type)
1572 Объявляет — const FProperty* LocalInner = Inner;
1573 Вызывает check(LocalInner)
1574 Вызывает Type.BeginParameters()
1575 Вызывает LocalInner->SaveTypeName(Type)
1576 Вызывает Type.EndParameters()
```

<a id="sym-1245527"></a>

## FArrayProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1579 · function

```
bool FArrayProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 1579–1589

```
1581 Если (!Super::CanSerializeFromTypeName(Type))
1583   Возвращает false
1586 Объявляет — const FProperty* LocalInner = Inner;
1587 Вызывает check(LocalInner)
1588 Возвращает LocalInner->CanSerializeFromTypeName(Type.GetParameter(0))
```

<a id="sym-1245528"></a>

## FArrayProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1591 · function

```
EPropertyVisitorControlFlow FArrayProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1591–1622

```
1593 Объявляет — FScriptArrayHelper ArrayHelper(this, Context.Data.PropertyData);
1594 Объявляет — const int32 ArrayNum = ArrayHelper.Num();
1597 Записывает в Context.Path.Top().bContainsInnerProperties значение ArrayNum > 0
1599 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
1601 Если (RetVal == EPropertyVisitorControlFlow::StepInto)
1603   Вызывает checkf(Inner, TEXT("Expecting a valid inner property type"))
1605   Цикл — for (int32 ContainerIndex = 0; ContainerIndex < ArrayNum; ContainerIndex++)
1607     Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(Inner, ContainerIndex, EPropertyVisitorInfoType::ContainerIndex));
1608     Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(ArrayHelper.GetRawPtr(ContainerIndex));
1610     Записывает в RetVal значение Inner->Visit(SubContext, InFunc)
1611     Если (RetVal == EPropertyVisitorControlFlow::Stop)
1613       Возвращает EPropertyVisitorControlFlow::Stop
1615     Если (RetVal == EPropertyVisitorControlFlow::StepOut)
1617       Возвращает EPropertyVisitorControlFlow::StepOver
1621 Возвращает RetVal
```

<a id="sym-1245529"></a>

## FArrayProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1624 · function

```
void * FArrayProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 1624–1632

```
1626 Если (Info.PropertyInfo == EPropertyVisitorInfoType::ContainerIndex && Info.Property == Inner)
1628   Возвращает GetValueAddressAtIndex_Direct(Info.Property, Data, Info.Index)
1631 Возвращает nullptr
```

<a id="sym-1245530"></a>

## FArrayProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1634 · function

```
bool FArrayProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1634–1637

```
1636 Возвращает true
```

<a id="sym-1245531"></a>

## FArrayProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1639 · function

```
void FArrayProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление Super::InitializeIntrusiveUnsetOptionalValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 1639–1643

```
1642 Вызывает Super::InitializeIntrusiveUnsetOptionalValue(Data)
```

<a id="sym-1245532"></a>

## FArrayProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1645 · function

```
bool FArrayProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

Возвращает результат Super::IsIntrusiveOptionalValueSet с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1645–1649

```
1648 Возвращает Super::IsIntrusiveOptionalValueSet(Data)
```

<a id="sym-1245533"></a>

## FArrayProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyArray.cpp, строка 1651 · function

```
void FArrayProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 1651–1662

```
1654 Если (IsIntrusiveOptionalValueSet(Data))
1656   Объявляет — FScriptArrayHelper ArrayHelper(this, Data);
1657   Вызывает ArrayHelper.EmptyValues()
1660   Вызывает Super::ClearIntrusiveOptionalValue(Data)
```

<a id="sym-1245534"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPropertyBagRepository,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1245535"></a>

## UE::CopyTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 44 · prototype

```
void UE::CopyTaggedProperties(const UObject * Source,UObject * Dest)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243908)

Комментарий исходника

```
Defined in InstanceDataObjectUtils.cpp
```

<a id="sym-1245536"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::Get

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 50 · function

```
FPropertyBagPlaceholderTypeRegistry & UE::FPropertyBagPlaceholderTypeRegistry::Get()
```

Границы Ctags · строки 50–54

```
52 Объявляет — static FPropertyBagPlaceholderTypeRegistry Instance;
53 Возвращает Instance
```

<a id="sym-1245537"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::Add

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 56 · function

```
void UE::FPropertyBagPlaceholderTypeRegistry::Add(const UStruct * Type)
```

Передаёт управление PendingPlaceholderTypes.Enqueue с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает PendingPlaceholderTypes.Enqueue(Type)
```

<a id="sym-1245538"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::Remove

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 61 · function

```
void UE::FPropertyBagPlaceholderTypeRegistry::Remove(const UStruct * Type)
```

Передаёт управление PlaceholderTypes.Remove с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает PlaceholderTypes.Remove(Type)
```

<a id="sym-1245539"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::Contains

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 66 · function

```
bool UE::FPropertyBagPlaceholderTypeRegistry::Contains(const UStruct * Type)
```

AST · строки 66–70

```
68 Вызывает ConsumePendingPlaceholderTypes()
69 Возвращает PlaceholderTypes.Contains(Type)
```

<a id="sym-1245540"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::GetTypes

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 72 · function

```
void UE::FPropertyBagPlaceholderTypeRegistry::GetTypes(TSet<TObjectPtr<const UStruct>> & OutTypes)
```

AST · строки 72–78

```
74 Вызывает ConsumePendingPlaceholderTypes()
76 Объявляет — FScopeLock ScopeLock(&CriticalSection);
77 Вызывает OutTypes.Append(PlaceholderTypes)
```

<a id="sym-1245541"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::Num

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 80 · function

```
int32 UE::FPropertyBagPlaceholderTypeRegistry::Num() const
```

Возвращает результат PlaceholderTypes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает PlaceholderTypes.Num()
```

<a id="sym-1245542"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::FPropertyBagPlaceholderTypeRegistry

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 86 · prototype

```
UE::FPropertyBagPlaceholderTypeRegistry::FPropertyBagPlaceholderTypeRegistry()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1245543"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::FPropertyBagPlaceholderTypeRegistry

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 87 · prototype

```
UE::FPropertyBagPlaceholderTypeRegistry::FPropertyBagPlaceholderTypeRegistry(const FPropertyBagPlaceholderTypeRegistry &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1245544"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::operator =

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 88 · prototype

```
FPropertyBagPlaceholderTypeRegistry & UE::FPropertyBagPlaceholderTypeRegistry::operator =(const FPropertyBagPlaceholderTypeRegistry &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1245545"></a>

## UE::FPropertyBagPlaceholderTypeRegistry::ConsumePendingPlaceholderTypes

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 90 · function

```
void UE::FPropertyBagPlaceholderTypeRegistry::ConsumePendingPlaceholderTypes()
```

AST · строки 90–102

```
92 Если (!PendingPlaceholderTypes.IsEmpty())
94   Объявляет — FScopeLock ScopeLock(&CriticalSection);
96   Объявляет — TObjectPtr<const UStruct> PendingType;
97   Цикл с условием — while(PendingPlaceholderTypes.Dequeue(PendingType))
99     Вызывает PlaceholderTypes.Add(PendingType)
```

<a id="sym-1245546"></a>

## UE::FPropertyBagRepositoryLock::FPropertyBagRepositoryLock

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 120 · function

```
UE::FPropertyBagRepositoryLock::FPropertyBagRepositoryLock(const FPropertyBagRepository * InRepo)
```

AST · строки 120–135

```
122 Ветка препроцессора — #if THREADSAFE_UOBJECTS
123   Если (!(IsGarbageCollectingAndLockingUObjectHashTables() && IsInGameThread()))
125     Записывает в Repo значение InRepo
126     Вызывает InRepo->Lock()
128   Иначе
130     Записывает в Repo значение nullptr
132   Ветка препроцессора — #else
133     Вызывает check(IsInGameThread())
```

<a id="sym-1245547"></a>

## UE::FPropertyBagRepositoryLock::~FPropertyBagRepositoryLock

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 136 · function

```
UE::FPropertyBagRepositoryLock::~FPropertyBagRepositoryLock()
```

AST · строки 136–144

```
138 Ветка препроцессора — #if THREADSAFE_UOBJECTS
139   Если (Repo)
141     Вызывает Repo->Unlock()
```

<a id="sym-1245548"></a>

## UE::FArchetypeMatchingArchive::FArchetypeMatchingArchive

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 151 · function

```
UE::FArchetypeMatchingArchive::FArchetypeMatchingArchive(FArchive & InInnerArchive,UObject * InObject,UObject * InArchetype)
```

AST · строки 151–156

```
152 Инициализирует — : FArchiveProxy(InInnerArchive) , Object(InObject) , Archetype(InArchetype)
155 Пустое тело функции.
```

<a id="sym-1245549"></a>

## UE::FArchetypeMatchingArchive::GetArchetypeFromLoader

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 158 · function

```
UObject * UE::FArchetypeMatchingArchive::GetArchetypeFromLoader(const UObject * Obj)
```

AST · строки 158–168

```
160 Если (Archetype && (Obj == Object))
162   Возвращает Archetype
164 Иначе
166   Возвращает InnerArchive.GetArchetypeFromLoader(Obj)
```

<a id="sym-1245550"></a>

## UE::FPropertyBagRepository::FPropertyBagAssociationData::Destroy

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 176 · function

```
void UE::FPropertyBagRepository::FPropertyBagAssociationData::Destroy()
```

Границы Ctags · строки 176–182

```
178 Если (InstanceDataObject && InstanceDataObject->IsValidLowLevel())
180   Записывает в InstanceDataObject значение nullptr
```

<a id="sym-1245551"></a>

## UE::FPropertyBagRepository::FPropertyBagRepository

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 184 · function

```
UE::FPropertyBagRepository::FPropertyBagRepository()
```

AST · строки 184–189

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Вызывает FCoreUObjectDelegates::OnPostObjectPropertyChanged.AddRaw(this, &FPropertyBagRepository::PostEditChangeChainProperty)
```

<a id="sym-1245552"></a>

## UE::FPropertyBagRepository::Get

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 191 · function

```
FPropertyBagRepository & UE::FPropertyBagRepository::Get()
```

Границы Ctags · строки 191–195

```
193 Объявляет — static FPropertyBagRepository Repo;
194 Возвращает Repo
```

<a id="sym-1245553"></a>

## UE::FPropertyBagRepository::ReassociateObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 197 · function

```
void UE::FPropertyBagRepository::ReassociateObjects(const TMap<UObject *,UObject * > & ReplacedObjects)
```

AST · строки 197–236

```
199 Если (!IsInstanceDataObjectSupportEnabled())
201   Завершает вызов без значения
204 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
205 Объявляет — FPropertyBagAssociationData OldBagData;
206 Перебор — for (const TPair<UObject*, UObject*>& Pair : ReplacedObjects)
208   Если (AssociatedData.RemoveAndCopyValue(Pair.Key, OldBagData))
210     Вызывает InstanceDataObjectToOwner.Remove(OldBagData.InstanceDataObject)
212     Если (FPropertyBagAssociationData* NewBagData = AssociatedData.Find(Pair.Value))
217       Вызывает CopyTaggedProperties(Pair.Value, NewBagData->InstanceDataObject)
219       Ветка препроцессора — #if !UE_BUILD_SHIPPING_WITH_EDITOR
221         Объявляет — TObjectPtr<UObject> InOutInstance = const_cast<UObject*>(Pair.Value);
222         Вызывает UE::FInstanceDataTransforms::Get().PatchInstanceDataObject(NewBagData->InstanceDataObject, InOutInstance)
226     Вызывает OldBagData.Destroy()
228   Иначе
228     Если (UStruct* TypeObject = Cast<UStruct>(Pair.Key))
230       Если (IsPropertyBagPlaceholderType(TypeObject))
232         Вызывает FPropertyBagPlaceholderTypeRegistry::Get().Remove(TypeObject)
```

<a id="sym-1245554"></a>

## UE::FindPropertyByNameAndType

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 238 · function

```
FProperty * UE::FindPropertyByNameAndType(const UStruct * Struct,const FProperty * SourceProperty)
```

AST · строки 238–241

```
240 Возвращает FindPropertyByNameAndTypeName(Struct, SourceProperty->GetFName(), FPropertyTypeName(SourceProperty))
```

<a id="sym-1245555"></a>

## UE::CopyProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 243 · function

```
void UE::CopyProperty(const FProperty * SourceProperty,const void * SourceValue,const FProperty * DestProperty,void * DestValue)
```

AST · строки 243–331

```
245 Вызывает check(SourceProperty->GetID() == DestProperty->GetID())
246 Если (SourceProperty->SameType(DestProperty))
248   Вызывает SourceProperty->CopySingleValue(DestValue, SourceValue)
250 Иначе
250   Если (const FStructProperty* SourcePropertyAsStruct = CastField<FStructProperty>(SourceProperty))
252     Объявляет — const UStruct* SourceStruct = SourcePropertyAsStruct->Struct;
253     Объявляет — UStruct* DestStruct = CastFieldChecked<FStructProperty>(DestProperty)->Struct;
254     Перебор — for (FProperty* SourceChild : TFieldRange<FProperty>(SourceStruct))
256       Если (FProperty* DestChild = FindPropertyByNameAndType(DestStruct, SourceChild))
258         Вызывает CopyProperty(SourceChild, SourceChild->ContainerPtrToValuePtr<void>(SourceValue), DestChild, DestChild->ContainerPtrToValuePtr<void>(DestValue))
263   Иначе
263     Если (const FOptionalProperty* SourcePropertyAsOptional = CastField<FOptionalProperty>(SourceProperty))
265       Объявляет — const FOptionalProperty* DestPropertyAsOptional = CastFieldChecked<FOptionalProperty>(DestProperty);
266       Объявляет — FOptionalPropertyLayout SourceOptionalLayout(SourcePropertyAsOptional->GetValueProperty());
267       Объявляет — FOptionalPropertyLayout DestOptionalLayout(DestPropertyAsOptional->GetValueProperty());
268       Если (!SourceOptionalLayout.IsSet(SourceValue))
270         Вызывает DestOptionalLayout.MarkUnset(DestValue)
272       Иначе
274         Объявляет — const void* SourceChildValue = SourceOptionalLayout.GetValuePointerForRead(SourceValue);
275         Объявляет — void* DestChildValue = DestOptionalLayout.MarkSetAndGetInitializedValuePointerToReplace(DestValue);
277         Вызывает CopyProperty(SourceOptionalLayout.GetValueProperty(), SourceChildValue, DestOptionalLayout.GetValueProperty(), DestChildValue)
281     Иначе
281       Если (const FArrayProperty* SourcePropertyAsArray = CastField<FArrayProperty>(SourceProperty))
283         Объявляет — const FArrayProperty* DestPropertyAsArray = CastFieldChecked<FArrayProperty>(DestProperty);
284         Объявляет — FScriptArrayHelper SourceArray(SourcePropertyAsArray, SourceValue);
285         Объявляет — FScriptArrayHelper DestArray(DestPropertyAsArray, DestValue);
286         Вызывает DestArray.Resize(SourceArray.Num())
287         Цикл — for (int32 I = 0; I < SourceArray.Num(); ++I)
289           Вызывает CopyProperty(SourcePropertyAsArray->Inner, SourceArray.GetElementPtr(I), DestPropertyAsArray->Inner, DestArray.GetElementPtr(I))
293       Иначе
293         Если (const FSetProperty* SourcePropertyAsSet = CastField<FSetProperty>(SourceProperty))
295           Объявляет — const FSetProperty* DestPropertyAsSet = CastFieldChecked<FSetProperty>(DestProperty);
296           Объявляет — FScriptSetHelper SourceSet(SourcePropertyAsSet, SourceValue);
297           Объявляет — FScriptSetHelper DestSet(DestPropertyAsSet, DestValue);
298           Вызывает DestSet.Set->Empty(0, DestSet.SetLayout)
299           Цикл — for (FScriptSetHelper::FIterator Itr = SourceSet.CreateIterator(); Itr; ++Itr)
301             Объявляет — void* DestChild = DestSet.GetElementPtr(DestSet.AddUninitializedValue());
302             Вызывает DestSet.ElementProp->InitializeValue(DestChild)
304             Вызывает CopyProperty(SourceSet.ElementProp, SourceSet.GetElementPtr(Itr.GetInternalIndex()), DestSet.ElementProp, DestChild)
307           Вызывает DestSet.Rehash()
309         Иначе
309           Если (const FMapProperty* SourcePropertyAsMap = CastField<FMapProperty>(SourceProperty))
311             Объявляет — const FMapProperty* DestPropertyAsMap = CastFieldChecked<FMapProperty>(DestProperty);
312             Объявляет — FScriptMapHelper SourceMap(SourcePropertyAsMap, SourceValue);
313             Объявляет — FScriptMapHelper DestMap(DestPropertyAsMap, DestValue);
314             Вызывает DestMap.EmptyValues()
315             Цикл — for (FScriptMapHelper::FIterator Itr = SourceMap.CreateIterator(); Itr; ++Itr)
317               Объявляет — void* DestChildKey = DestMap.GetKeyPtr(DestMap.AddUninitializedValue());
318               Вызывает DestMap.KeyProp->InitializeValue(DestChildKey)
320               Вызывает CopyProperty(SourceMap.KeyProp, SourceMap.GetKeyPtr(Itr.GetInternalIndex()), DestMap.KeyProp, DestChildKey)
323               Объявляет — void* DestChildValue = DestMap.GetValuePtr(DestMap.AddUninitializedValue());
324               Вызывает DestMap.ValueProp->InitializeValue(DestChildValue)
326               Вызывает CopyProperty(SourceMap.ValueProp, SourceMap.GetValuePtr(Itr.GetInternalIndex()), DestMap.ValueProp, DestChildValue)
329             Вызывает DestMap.Rehash()
```

<a id="sym-1245556"></a>

## UE::FRemappedChainEvent::FRemappedChainEvent

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 339 · function

```
UE::FRemappedChainEvent::FRemappedChainEvent(const FPropertyChangedChainEvent & InEvent,const UObject * InSourceObject,const UObject * InObjectToResolve)
```

AST · строки 339–553

```
340 Инициализирует — : FPropertyChangedChainEvent(this->FRemappedChainEvent::PropertyChain, InEvent) , SourceEvent(InEvent) , SourceChainNode(nullptr) , ResolvedChainNode(nullptr) , SourceField(InSourceObject->GetClass()) , ResolvedField(InObjectToResolve->GetClass()) , SourceMemoryPtr(const_cast<UObject*>(InSourceObject)) , ResolvedMemoryPtr(const_cast<UObject*>(InObjectToResolve)) , SourceObject(InSourceObject) , ObjectToResolve(InObjectToResolve)
351 Вызывает ResolvedArrayIndices.AddDefaulted(InEvent.ObjectIteratorIndex + 1)
352 Вызывает SetArrayIndexPerObject(ResolvedArrayIndices)
355 Цикл с условием — while(!ConstructionComplete())
357   Если (UStruct* ResolvedStruct = ResolvedField.Get<UStruct>())
359     Записывает в SourceChainNode значение (SourceChainNode) ? SourceChainNode->GetNextNode() : SourceEvent.PropertyChain.GetActiveMemberNode()
360     Вызывает check(SourceChainNode)
362     Записывает в SourceField значение SourceChainNode->GetValue()
363     Записывает в SourceMemoryPtr значение SourceMemoryPtr ? SourceField.Get<FProperty>()->ContainerPtrToValuePtr<void>(SourceMemoryPtr) : nullptr
365     Записывает в ResolvedChainNode значение ResolveCurChainNode(ResolvedStruct, SourceField.Get<FProperty>())
366     Записывает в ResolvedField значение ResolvedChainNode ? ResolvedChainNode->GetValue() : nullptr
367     Записывает в ResolvedMemoryPtr значение (ResolvedChainNode && ResolvedMemoryPtr) ? ResolvedField.Get<FProperty>()->ContainerPtrToValuePtr<void>(ResolvedMemoryPtr) : nullptr
369   Иначе
369     Если (UObject* ResolvedObject = ResolvedField.Get<UObject>())
371       Вызывает check(false)
373     Иначе
373       Если (FArrayProperty* ResolvedArrayProperty = ResolvedField.Get<FArrayProperty>())
375         Объявляет — FArrayProperty* SourceArrayProperty = SourceField.Get<FArrayProperty>();
376         Объявляет — int32 ArrayIndex = SourceEvent.GetArrayIndex(SourceArrayProperty->GetName());
377         Если (ArrayIndex == INDEX_NONE)
379           Вызывает checkf(SourceChainNode->GetNextNode() == nullptr, TEXT("Expected this to be the last property because there's no index"))
380           Записывает в SourceField значение nullptr
381           Записывает в ResolvedChainNode значение nullptr
382           Записывает в ResolvedField значение nullptr
384         Иначе
386           Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceMemoryPtr);
387           Объявляет — FScriptArrayHelper ResolvedArrayHelper(ResolvedArrayProperty, ResolvedMemoryPtr);
388           Если (ResolvedMemoryPtr && !ResolvedArrayHelper.IsValidIndex(ArrayIndex))
390             Если (ChangeType & EPropertyChangeType::ArrayAdd)
392               Вызывает check(ResolvedArrayHelper.Num() == ArrayIndex)
393               Вызывает ResolvedArrayHelper.Resize(ArrayIndex + 1)
395             Иначе
397               Записывает в ResolvedMemoryPtr значение nullptr
400           Вызывает ResolvedArrayIndices[SourceEvent.ObjectIteratorIndex].Add(ResolvedArrayProperty->GetName(), ArrayIndex)
401           Записывает в SourceMemoryPtr значение SourceMemoryPtr ? SourceArrayHelper.GetRawPtr(ArrayIndex) : nullptr
402           Записывает в ResolvedMemoryPtr значение ResolvedMemoryPtr ? ResolvedArrayHelper.GetRawPtr(ArrayIndex) : nullptr
403           Записывает в SourceField значение SourceArrayProperty->Inner
404           Записывает в ResolvedField значение ResolvedArrayProperty->Inner
407       Иначе
407         Если (FSetProperty* ResolvedSetProperty = ResolvedField.Get<FSetProperty>())
409           Объявляет — FSetProperty* SourceSetProperty = SourceField.Get<FSetProperty>();
410           Объявляет — int32 SetIndex = SourceEvent.GetArrayIndex(SourceSetProperty->GetName());
411           Если (SetIndex == INDEX_NONE)
413             Вызывает checkf(SourceChainNode->GetNextNode() == nullptr, TEXT("Expected this to be the last property because there's no index"))
414             Записывает в SourceField значение nullptr
415             Записывает в ResolvedChainNode значение nullptr
416             Записывает в ResolvedField значение nullptr
418           Иначе
420             Объявляет — FScriptSetHelper SourceSetHelper(SourceSetProperty, SourceMemoryPtr);
421             Объявляет — FScriptSetHelper ResolvedSetHelper(ResolvedSetProperty, ResolvedMemoryPtr);
422             Если (ResolvedMemoryPtr && !ResolvedSetHelper.IsValidIndex(SetIndex))
424               Если (ChangeType & EPropertyChangeType::ArrayAdd)
426                 Вызывает check(ResolvedSetHelper.Num() == SetIndex)
427                 Объявляет — int32 AddedIndex = ResolvedSetHelper.AddUninitializedValue();
428                 Вызывает check(AddedIndex == SetIndex)
430               Иначе
432                 Записывает в ResolvedMemoryPtr значение nullptr
435             Вызывает ResolvedArrayIndices[SourceEvent.ObjectIteratorIndex].Add(ResolvedSetProperty->GetName(), SetIndex)
436             Записывает в SourceMemoryPtr значение SourceMemoryPtr ? SourceSetHelper.GetElementPtr(SetIndex) : nullptr
437             Записывает в ResolvedMemoryPtr значение ResolvedMemoryPtr ? ResolvedSetHelper.GetElementPtr(SetIndex) : nullptr
438             Записывает в SourceField значение SourceSetProperty->ElementProp
439             Записывает в ResolvedField значение ResolvedSetProperty->ElementProp
442         Иначе
442           Если (FMapProperty* ResolvedMapProperty = ResolvedField.Get<FMapProperty>())
444             Объявляет — FMapProperty* SourceMapProperty = SourceField.Get<FMapProperty>();
445             Объявляет — int32 MapIndex = SourceEvent.GetArrayIndex(SourceMapProperty->GetName());
446             Если (MapIndex == INDEX_NONE)
448               Вызывает checkf(SourceChainNode->GetNextNode() == nullptr, TEXT("Expected this to be the last property because there's no index"))
449               Записывает в SourceField значение nullptr
450               Записывает в ResolvedChainNode значение nullptr
451               Записывает в ResolvedField значение nullptr
453             Иначе
455               Объявляет — FScriptMapHelper SourceMapHelper(SourceMapProperty, SourceMemoryPtr);
456               Объявляет — FScriptMapHelper ResolvedMapHelper(ResolvedMapProperty, ResolvedMemoryPtr);
457               Если (ResolvedMemoryPtr && !ResolvedMapHelper.IsValidIndex(MapIndex))
459                 Если (ChangeType & EPropertyChangeType::ArrayAdd)
461                   Вызывает check(ResolvedMapHelper.Num() == MapIndex)
462                   Объявляет — int32 AddedIndex = ResolvedMapHelper.AddUninitializedValue();
463                   Вызывает check(AddedIndex == MapIndex)
465                 Иначе
467                   Записывает в ResolvedMemoryPtr значение nullptr
470               Вызывает ResolvedArrayIndices[SourceEvent.ObjectIteratorIndex].Add(ResolvedMapProperty->GetName(), MapIndex)
471               Записывает в SourceMemoryPtr значение SourceMemoryPtr ? SourceMapHelper.GetValuePtr(MapIndex) : nullptr
472               Записывает в ResolvedMemoryPtr значение ResolvedMemoryPtr ? ResolvedMapHelper.GetValuePtr(MapIndex) : nullptr
473               Записывает в SourceField значение SourceMapProperty->ValueProp
474               Записывает в ResolvedField значение ResolvedMapProperty->ValueProp
477           Иначе
477             Если (FStructProperty* ResolvedStructProperty = ResolvedField.Get<FStructProperty>())
479               Объявляет — FStructProperty* SourceStructProperty = SourceField.Get<FStructProperty>();
480               Записывает в SourceField значение SourceStructProperty->Struct
481               Записывает в ResolvedField значение ResolvedStructProperty->Struct
483             Иначе
483               Если (FObjectProperty* ResolvedObjectProperty = ResolvedField.Get<FObjectProperty>())
485                 Объявляет — UObject* ResolvedSubObject = GetObjectRefFromProperty(ResolvedObjectProperty, ResolvedMemoryPtr, ObjectToResolve);
486                 Записывает в ResolvedField значение ResolvedSubObject ? ResolvedSubObject->GetClass() : ResolvedObjectProperty->PropertyClass.Get()
487                 Записывает в ResolvedMemoryPtr значение ResolvedSubObject
489                 Объявляет — FObjectProperty* SourceObjectProperty = SourceField.Get<FObjectProperty>();
490                 Объявляет — UObject* SourceSubObject = GetObjectRefFromProperty(SourceObjectProperty, SourceMemoryPtr, SourceObject);
491                 Записывает в SourceField значение SourceSubObject ? SourceSubObject->GetClass() : SourceObjectProperty->PropertyClass.Get()
492                 Записывает в SourceMemoryPtr значение SourceSubObject
494               Иначе
494                 Если (FOptionalProperty* ResolvedOptionalProperty = ResolvedField.Get<FOptionalProperty>())
496                   Объявляет — FOptionalProperty* SourceOptionalProperty = SourceField.Get<FOptionalProperty>();
498                   Записывает в SourceField значение SourceOptionalProperty->GetValueProperty()
499                   Записывает в ResolvedField значение ResolvedOptionalProperty->GetValueProperty()
500                   Если (SourceMemoryPtr)
502                     Если (SourceOptionalProperty->IsSet(SourceMemoryPtr))
504                       Записывает в SourceMemoryPtr значение SourceOptionalProperty->GetValuePointerForReadOrReplace(SourceMemoryPtr)
507                     Если (ResolvedMemoryPtr)
509                       Если (!ResolvedOptionalProperty->IsSet(ResolvedMemoryPtr))
511                         Записывает в ResolvedMemoryPtr значение ResolvedOptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(ResolvedMemoryPtr)
513                       Иначе
515                         Записывает в ResolvedMemoryPtr значение ResolvedOptionalProperty->GetValuePointerForReadOrReplace(ResolvedMemoryPtr)
520                 Иначе
522                   Вызывает checkf(SourceChainNode->GetNextNode() == nullptr, TEXT("Expected this to be the last property in the chain because it's not a type known to contain properties"))
523                   Записывает в SourceChainNode значение nullptr
524                   Записывает в SourceField значение nullptr
526                   Записывает в ResolvedChainNode значение nullptr
527                   Записывает в ResolvedField значение nullptr
530   Если (SourceEvent.Property == SourceField.Get<FProperty>())
532     Записывает в Property значение ResolvedField.Get<FProperty>()
534   Если (SourceEvent.MemberProperty == SourceField.Get<FProperty>())
536     Записывает в MemberProperty значение ResolvedField.Get<FProperty>()
538   Если (SourceEvent.PropertyChain.GetActiveNode() == SourceChainNode)
540     Вызывает PropertyChain.SetActivePropertyNode(ResolvedChainNode ? ResolvedChainNode->GetValue() : nullptr)
542   Если (SourceEvent.PropertyChain.GetActiveMemberNode() == SourceChainNode)
544     Вызывает PropertyChain.SetActiveMemberPropertyNode(ResolvedChainNode ? ResolvedChainNode->GetValue() : nullptr)
549 Если (int32 AddChangeIndex = SourceEvent.GetArrayIndex(SourceField.GetName()); AddChangeIndex != INDEX_NONE)
551   Вызывает ResolvedArrayIndices[SourceEvent.ObjectIteratorIndex].Add(ResolvedField.GetName(), AddChangeIndex)
```

<a id="sym-1245557"></a>

## UE::FRemappedChainEvent::ConstructionComplete

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 555 · function

```
bool UE::FRemappedChainEvent::ConstructionComplete() const
```

AST · строки 555–572

```
557 Если (!ResolvedField)
560   Возвращает true
562 Если (FProperty* SourceProperty = SourceField.Get<FProperty>())
564   Если (SourceEvent.GetArrayIndex(SourceProperty->GetName()) != INDEX_NONE && SourceProperty->Owner.Get<FProperty>() == SourceEvent.Property)
566     Возвращает false
568   Возвращает SourceProperty == SourceEvent.Property
570 Вызывает check(SourceField.IsValid())
571 Возвращает SourceEvent.PropertyChain.GetActiveMemberNode() == nullptr
```

<a id="sym-1245558"></a>

## UE::FRemappedChainEvent::ResolveCurChainNode

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 574 · function

```
FEditPropertyChain::TDoubleLinkedListNode * UE::FRemappedChainEvent::ResolveCurChainNode(const UStruct * ResolvedStruct,const FProperty * SourceProperty)
```

AST · строки 574–582

```
576 Если (FProperty* FoundProperty = FindPropertyByNameAndType(ResolvedStruct, SourceProperty))
578   Вызывает PropertyChain.AddTail(FoundProperty)
579   Возвращает PropertyChain.GetTail()
581 Возвращает nullptr
```

<a id="sym-1245559"></a>

## UE::FRemappedChainEvent::GetObjectRefFromProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 584 · function

```
UObject * UE::FRemappedChainEvent::GetObjectRefFromProperty(const FObjectProperty * Property,const void * Memory,const UObject * OwningObject)
```

AST · строки 584–599

```
586 Если (!Memory)
588   Возвращает nullptr
590 Объявляет — UObject* SubObject = Property->GetObjectPropertyValue(Memory);
591 Если (SubObject && UE::IsClassOfInstanceDataObjectClass(OwningObject->GetClass()))
593   Если (UObject* FoundIdo = FPropertyBagRepository::Get().FindInstanceDataObject(SubObject))
595     Записывает в SubObject значение FoundIdo
598 Возвращает SubObject
```

<a id="sym-1245560"></a>

## UE::FPropertyBagRepository::PostEditChangeChainProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 617 · function

```
void UE::FPropertyBagRepository::PostEditChangeChainProperty(UObject * Object,const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 617–659

```
619 Ветка препроцессора — #if WITH_EDITOR
620   Объявляет — static TSet<TSoftObjectPtr<UObject>> ChangeCallbacksToSkip;
621   Если (ChangeCallbacksToSkip.Remove(Object))
624     Завершает вызов без значения
627   Объявляет — auto CopyChanges = [&PropertyChangedEvent](const UObject* Source, UObject* Dest) { FRemappedChainEvent RemappedChainEvent(PropertyChangedEvent, Source, Dest); FProperty* SourceProperty = RemappedChainEvent.SourceField.Get<FProperty>(); FProperty* DestProperty = RemappedChainEvent.ResolvedField.Get<FProperty>(); if (SourceProperty && DestProperty && RemappedChainEvent.SourceMemoryPtr && RemappedChainEvent.ResolvedMemoryPtr) { Dest->PreEditChange(RemappedChainEvent.PropertyChain); CopyProperty( SourceProperty, RemappedChainEvent.SourceMemoryPtr, DestProperty, RemappedChainEvent.ResolvedMemoryPtr); Dest->PostEditChangeChainProperty(RemappedChainEvent); } };
646   Если (UObject* Ido = Get().FindInstanceDataObject(Object))
649     Вызывает ChangeCallbacksToSkip.Add(Ido)
650     Вызывает CopyChanges(Object, Ido)
652   Иначе
652     Если (UObject* Instance = const_cast<UObject*>(Get().FindInstanceForDataObject(Object)))
655       Вызывает ChangeCallbacksToSkip.Add(Instance)
656       Вызывает CopyChanges(Object, Instance)
```

<a id="sym-1245561"></a>

## UE::FPropertyBagRepository::PostEditChangeChainProperty::__anon3912f8810102

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 628 · function

```
UE::FPropertyBagRepository::PostEditChangeChainProperty::__anon3912f8810102(const UObject* Source, UObject* Dest)
```

Лямбда AST · строки 628–644

```
627 Захват лямбды — [&PropertyChangedEvent]
629 Объявляет — FRemappedChainEvent RemappedChainEvent(PropertyChangedEvent, Source, Dest);
632 Объявляет — FProperty* SourceProperty = RemappedChainEvent.SourceField.Get<FProperty>();
633 Объявляет — FProperty* DestProperty = RemappedChainEvent.ResolvedField.Get<FProperty>();
634 Если (SourceProperty && DestProperty && RemappedChainEvent.SourceMemoryPtr && RemappedChainEvent.ResolvedMemoryPtr)
636   Вызывает Dest->PreEditChange(RemappedChainEvent.PropertyChain)
637   Вызывает CopyProperty( SourceProperty, RemappedChainEvent.SourceMemoryPtr, DestProperty, RemappedChainEvent.ResolvedMemoryPtr)
642   Вызывает Dest->PostEditChangeChainProperty(RemappedChainEvent)
```

<a id="sym-1245562"></a>

## UE::FPropertyBagRepository::PostLoadInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 661 · function

```
void UE::FPropertyBagRepository::PostLoadInstanceDataObject(const UObject * Owner)
```

AST · строки 661–696

```
664 Объявляет — FPropertyBagAssociationData* BagData = nullptr;
666 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
667 Записывает в BagData значение AssociatedData.Find(Owner)
669 Если (BagData)
671   Если (BagData->InstanceDataObject)
674     Вызывает CopyTaggedProperties(Owner, BagData->InstanceDataObject)
679     Объявляет — TArray<UObject*> InstancedSubObjects;
680     Вызывает GetObjectsWithOuter(Owner, InstancedSubObjects, EGetObjectsFlags::None)
681     Перебор — for (UObject* InstancedSubObject : InstancedSubObjects)
683       Если (!InstancedSubObject->HasAnyFlags(RF_NeedPostLoad))
685         Вызывает PostLoadInstanceDataObject(InstancedSubObject)
689     Ветка препроцессора — #if !UE_BUILD_SHIPPING_WITH_EDITOR && !UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
691       Объявляет — TObjectPtr<UObject> InOutInstance = const_cast<UObject*>(Owner);
692       Вызывает UE::FInstanceDataTransforms::Get().PatchInstanceDataObject(BagData->InstanceDataObject, InOutInstance)
```

<a id="sym-1245563"></a>

## UE::FPropertyBagRepository::DestroyOuterBag

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 699 · function

```
void UE::FPropertyBagRepository::DestroyOuterBag(const UObject * Owner)
```

AST · строки 699–703

```
701 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
702 Вызывает RemoveAssociationUnsafe(Owner)
```

<a id="sym-1245564"></a>

## UE::FPropertyBagRepository::RequiresFixup

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 705 · function

```
bool UE::FPropertyBagRepository::RequiresFixup(const UObject * Object,bool bIncludeOuter) const
```

AST · строки 705–724

```
707 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Object).Find();
708 Объявляет — bool bResult = UnknownPropertyTree ? !UnknownPropertyTree->IsEmpty() : false;
709 Если (!bResult && bIncludeOuter)
711   Вызывает ForEachObjectWithOuterBreakable(Object, [&bResult, this](UObject* Object) { TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Object).Find(); if (UnknownPropertyTree && !UnknownPropertyTree->IsEmpty()) { bResult = true; return false; } return true; }, EGetObjectsFlags::IncludeNestedObjects)
723 Возвращает bResult
```

<a id="sym-1245565"></a>

## UE::FPropertyBagRepository::RequiresFixup::__anon3912f8810202

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 713 · function

```
UE::FPropertyBagRepository::RequiresFixup::__anon3912f8810202(UObject* Object)
```

Лямбда AST · строки 713–721

```
712 Захват лямбды — [&bResult, this]
714 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Object).Find();
715 Если (UnknownPropertyTree && !UnknownPropertyTree->IsEmpty())
717   Записывает в bResult значение true
718   Возвращает false
720 Возвращает true
```

<a id="sym-1245566"></a>

## UE::FPropertyBagRepository::RequiresFixup

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 726 · function

```
bool UE::FPropertyBagRepository::RequiresFixup(const UObject * Object,const FPropertyPathName & Path) const
```

AST · строки 726–747

```
728 Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Object).Find();
729 Если (!UnknownPropertyTree || UnknownPropertyTree->IsEmpty())
731   Возвращает false
736 Объявляет — UE::FPropertyPathName SubPath = Path;
737 Цикл с условием — while (SubPath.GetSegmentCount() > 0)
739   Если (UE::FPropertyPathNameTree::FNode Found = UnknownPropertyTree->Find(SubPath))
741     Возвращает (SubPath.GetSegmentCount() == Path.GetSegmentCount()) || (!Found.GetSubTree())
743   Вызывает SubPath.Pop()
746 Возвращает false
```

<a id="sym-1245567"></a>

## UE::FPropertyBagRepository::RemoveAssociationUnsafe

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 749 · function

```
bool UE::FPropertyBagRepository::RemoveAssociationUnsafe(const UObject * Owner)
```

AST · строки 749–766

```
751 Объявляет — const UStruct* OwnerAsTypeObject = Cast<const UStruct>(Owner);
752 Если (OwnerAsTypeObject && IsPropertyBagPlaceholderType(OwnerAsTypeObject))
754   Вызывает FPropertyBagPlaceholderTypeRegistry::Get().Remove(OwnerAsTypeObject)
755   Возвращает true
758 Объявляет — FPropertyBagAssociationData OldData;
759 Если (AssociatedData.RemoveAndCopyValue(Owner, OldData))
761   Вызывает InstanceDataObjectToOwner.Remove(OldData.InstanceDataObject)
762   Вызывает OldData.Destroy()
763   Возвращает true
765 Возвращает false
```

<a id="sym-1245568"></a>

## UE::FPropertyBagRepository::HasInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 768 · function

```
bool UE::FPropertyBagRepository::HasInstanceDataObject(const UObject * Object) const
```

AST · строки 768–773

```
770 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
772 Возвращает AssociatedData.Contains(Object)
```

<a id="sym-1245569"></a>

## UE::FPropertyBagRepository::FindInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 775 · function

```
UObject * UE::FPropertyBagRepository::FindInstanceDataObject(const UObject * Object)
```

AST · строки 775–780

```
777 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
778 Объявляет — const FPropertyBagAssociationData* BagData = AssociatedData.Find(Object);
779 Возвращает BagData ? BagData->InstanceDataObject : nullptr
```

<a id="sym-1245570"></a>

## UE::FPropertyBagRepository::FindInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 782 · function

```
const UObject * UE::FPropertyBagRepository::FindInstanceDataObject(const UObject * Object) const
```

AST · строки 782–785

```
784 Возвращает const_cast<FPropertyBagRepository*>(this)->FindInstanceDataObject(Object)
```

<a id="sym-1245571"></a>

## UE::FPropertyBagRepository::FindNestedInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 787 · function

```
void UE::FPropertyBagRepository::FindNestedInstanceDataObject(const UObject * Owner,bool bRequiresFixupOnly,TFunctionRef<void (UObject *)> Callback)
```

AST · строки 787–806

```
789 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
791 Если (const FPropertyBagAssociationData* BagData = AssociatedData.Find(Owner); BagData && BagData->InstanceDataObject && (!bRequiresFixupOnly || RequiresFixup(Owner, false)))
794   Вызывает Callback(BagData->InstanceDataObject)
797 Вызывает ForEachObjectWithOuter(Owner, [this, bRequiresFixupOnly, Callback](UObject* Object) { if (const FPropertyBagAssociationData* BagData = AssociatedData.Find(Object); BagData && BagData->InstanceDataObject && (!bRequiresFixupOnly || RequiresFixup(Object, false))) { Callback(BagData->InstanceDataObject); } }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1245572"></a>

## UE::FPropertyBagRepository::FindNestedInstanceDataObject::__anon3912f8810302

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 799 · function

```
UE::FPropertyBagRepository::FindNestedInstanceDataObject::__anon3912f8810302(UObject* Object)
```

Лямбда AST · строки 799–805

```
798 Захват лямбды — [this, bRequiresFixupOnly, Callback]
800 Если (const FPropertyBagAssociationData* BagData = AssociatedData.Find(Object); BagData && BagData->InstanceDataObject && (!bRequiresFixupOnly || RequiresFixup(Object, false)))
803   Вызывает Callback(BagData->InstanceDataObject)
```

<a id="sym-1245573"></a>

## UE::FPropertyBagRepository::AddReferencedInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 808 · function

```
void UE::FPropertyBagRepository::AddReferencedInstanceDataObject(const UObject * Object,FReferenceCollector & Collector)
```

AST · строки 808–821

```
810 Объявляет — TObjectPtr<UObject> InstanceDataObject;
812 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
813 Объявляет — FPropertyBagAssociationData* BagData = AssociatedData.Find(Object);
814 Если (!BagData || !BagData->InstanceDataObject)
816   Завершает вызов без значения
818 Записывает в InstanceDataObject значение BagData->InstanceDataObject
820 Вызывает Collector.AddReferencedObject(InstanceDataObject, Object)
```

<a id="sym-1245574"></a>

## UE::FPropertyBagRepository::FindInstanceForDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 823 · function

```
const UObject * UE::FPropertyBagRepository::FindInstanceForDataObject(const UObject * InstanceDataObject) const
```

AST · строки 823–828

```
825 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
826 Объявляет — const UObject* const* Owner = InstanceDataObjectToOwner.Find(InstanceDataObject);
827 Возвращает Owner ? *Owner : nullptr
```

<a id="sym-1245575"></a>

## UE::FPropertyBagRepository::ReinstanceWithCachedUnknownPropertyTree

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 830 · function

```
UObject * UE::FPropertyBagRepository::ReinstanceWithCachedUnknownPropertyTree(UObject * Owner)
```

AST · строки 830–876

```
832 Если (FPropertyBagRepositoryLock LockRepo(this); FPropertyBagAssociationData* BagData = AssociatedData.Find(Owner))
834   Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree = FUnknownPropertyTree(Owner).FindOrCreate();
835   Объявляет — FUnknownEnumNames UnknownEnumNames = FUnknownEnumNames(Owner);
837   Объявляет — UObject* IDO = BagData->InstanceDataObject;
838   Объявляет — UClass* NewIdoClass = CreateInstanceDataObjectClass(UnknownPropertyTree.Get(), &UnknownEnumNames, Owner->GetClass(), IDO->GetClass()->GetOuter());
840   Объявляет — UObject* OwnerArchetype = nullptr;
841   Если (FArchive* Archive = Owner->GetLinker())
843     Записывает в OwnerArchetype значение Archive->GetArchetypeFromLoader(Owner)
845   Если (!OwnerArchetype)
847     Записывает в OwnerArchetype значение Owner->GetArchetype()
849   Объявляет — UObject* Template = GetTemplateForInstanceDataObject(Owner, OwnerArchetype, NewIdoClass);
852   Объявляет — FStaticConstructObjectParameters ConstructParams(NewIdoClass);
853   Обновляет ConstructParams.SetFlags операцией |= с EObjectFlags::RF_Transactional
855   Если (IDO->HasAllFlags(EObjectFlags::RF_ArchetypeObject))
857     Обновляет ConstructParams.SetFlags операцией |= с EObjectFlags::RF_ArchetypeObject
860   Записывает в ConstructParams.Name значение MakeUniqueObjectName(IDO->GetOuter(), ConstructParams.Class, Owner->GetFName(), EUniqueObjectNameOptions::UniversallyUnique)
861   Записывает в ConstructParams.Outer значение IDO->GetOuter()
862   Записывает в ConstructParams.Template значение Template
864   Объявляет — UObject* NewIDO = StaticConstructObject_Internal(ConstructParams);
866   Вызывает CopyTaggedProperties(IDO, NewIDO)
869   Вызывает InstanceDataObjectToOwner.Remove(BagData->InstanceDataObject)
870   Записывает в BagData->InstanceDataObject значение NewIDO
871   Вызывает InstanceDataObjectToOwner.Add(NewIDO, Owner)
873   Возвращает NewIDO
875 Возвращает nullptr
```

<a id="sym-1245576"></a>

## UE::FPropertyBagRepository::CreateInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 878 · function

```
UObject * UE::FPropertyBagRepository::CreateInstanceDataObject(UObject * Owner,FArchive & Archive,int64 StartOffset,int64 EndOffset,bool bIsArchetype)
```

AST с фрагментами · строки 878–970

```
881 Если (FPropertyBagRepositoryLock LockRepo(this); FPropertyBagAssociationData* BagData = AssociatedData.Find(Owner))
883   Вызывает check(BagData->InstanceDataObject)
884   Возвращает BagData->InstanceDataObject
888 Объявляет — UObject* Outer = nullptr;
889 Если (IsInstanceDataObjectOuterChainEnabled())
891   Объявляет — FPropertyBagRepositoryLock LockRepo(this);
892   Если (const FPropertyBagAssociationData* OuterData = AssociatedData.Find(Owner->GetOuter()))
894     Записывает в Outer значение OuterData->InstanceDataObject
897 Если (!Outer)
899   Записывает в Outer значение GetTransientPackage()
903 Объявляет — TSharedPtr<FPropertyPathNameTree> PropertyTree = FUnknownPropertyTree(Owner).Find();
904 Объявляет — const FUnknownEnumNames EnumNames(Owner);
905 Объявляет — const FUnknownEnumNames* EnumNamesPtr = !EnumNames.IsEmpty() ? &EnumNames : nullptr;
907 Если (!PropertyTree || PropertyTree->IsEmpty())
909   Возвращает nullptr
911 Объявляет — const UClass* InstanceDataObjectClass = CreateInstanceDataObjectClass(PropertyTree.Get(), EnumNamesPtr, Owner->GetClass(), GetTransientPackage());
916 Объявляет — UObject* OwnerArchetype = Archive.GetArchetypeFromLoader(Owner);
917 Если (!OwnerArchetype)
919   Записывает в OwnerArchetype значение Owner->GetArchetype()
921 Объявляет — UObject* Template = GetTemplateForInstanceDataObject(Owner, OwnerArchetype, InstanceDataObjectClass);
924 Объявляет — FStaticConstructObjectParameters Params(InstanceDataObjectClass);
925 Обновляет Params.SetFlags операцией |= с EObjectFlags::RF_Transactional
927 Если (bIsArchetype || Owner->HasAllFlags(EObjectFlags::RF_ArchetypeObject))
929   Обновляет Params.SetFlags операцией |= с EObjectFlags::RF_ArchetypeObject
932 Записывает в Params.Name значение MakeUniqueObjectName(Outer, Params.Class, Owner->GetFName(), EUniqueObjectNameOptions::UniversallyUnique)
933 Записывает в Params.Outer значение Outer
934 Записывает в Params.Template значение Template
936 Объявляет — UObject* InstanceDataObject = StaticConstructObject_Internal(Params);
938 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
939 Вызывает InstanceDataObjectToOwner.Add(InstanceDataObject, Owner)
941 Объявляет — FPropertyBagAssociationData& BagData = AssociatedData.Add(Owner);
942 Записывает в BagData.InstanceDataObject значение InstanceDataObject
945 Если (StartOffset != EndOffset)
947   Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
950     Объявляет — FArchive& ArchiveWrapper = Archive;
951     Ветка препроцессора — #else // !UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
954       Объявляет — FArchetypeMatchingArchive ArchiveWrapper(Archive, InstanceDataObject, Template);
957   Объявляет — const int64 OffsetToRestore = ArchiveWrapper.Tell();
958   Объявляет — FScopedObjectSerializeContext ObjectSerializeContext(InstanceDataObject, ArchiveWrapper);
959   Вызывает ArchiveWrapper.Seek(StartOffset)
961   Вызывает FGuardValue_Bitfield(ArchiveWrapper.ArMergeOverrides, true)
962   Вызывает InstanceDataObject->SerializeScriptProperties(ArchiveWrapper)
964   Вызывает ensureMsgf(ArchiveWrapper.Tell() == EndOffset, TEXT("Serializing %s into its IDO consumed %" INT64_FMT " bytes when %" INT64_FMT " bytes were expected."), *Owner->GetPathName(), ArchiveWrapper.Tell() - StartOffset, EndOffset - StartOffset)
967   Вызывает ArchiveWrapper.Seek(OffsetToRestore)
969 Возвращает BagData.InstanceDataObject
```

<a id="sym-1245577"></a>

## UE::FPropertyBagRepository::ShrinkMaps

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 973 · function

```
void UE::FPropertyBagRepository::ShrinkMaps()
```

AST · строки 973–978

```
975 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
976 Вызывает AssociatedData.Compact()
977 Вызывает InstanceDataObjectToOwner.Compact()
```

<a id="sym-1245578"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderType

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 980 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(const UStruct * Type)
```

AST · строки 980–988

```
982 Если (!Type)
984   Возвращает false
987 Возвращает FPropertyBagPlaceholderTypeRegistry::Get().Contains(Type)
```

<a id="sym-1245579"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 990 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject(const UObject * Object)
```

AST · строки 990–998

```
992 Если (!Object)
994   Возвращает false
997 Возвращает IsPropertyBagPlaceholderType(Object->GetClass())
```

<a id="sym-1245580"></a>

## UE::Private::PropertyBagPlaceholderObjectFeatureFlag

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1004 · function

```
uint32 UE::Private::PropertyBagPlaceholderObjectFeatureFlag(EPlaceholderObjectFeature Feature)
```

AST · строки 1004–1007

```
1006 Возвращает 1 << static_cast<std::underlying_type_t<EPlaceholderObjectFeature>>(Feature)
```

<a id="sym-1245581"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1032 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(ReplaceMissingTypeImportsOnLoad)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245582"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1033 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(SerializeExportReferencesOnLoad)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245583"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1034 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(ReplaceMissingReinstancedTypes)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245584"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1035 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(ReplaceDeadClassInstanceTypes)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245585"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1036 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(DoNotRestrictMissingTypeImports)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245586"></a>

## UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1037 · prototype

```
UE::Private::DEFINE_IDO_PLACEHOLDER_FEATURE_FLAG_CVAR(AllowSavingPlaceholderExports)
```

[Одноимённые определения макроса](macros.md#macro-413)

<a id="sym-1245587"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1041 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled()
```

AST · строки 1041–1048

```
1043 Ветка препроцессора — #if WITH_EDITOR && UE_WITH_OBJECT_HANDLE_TYPE_SAFETY
1044   Возвращает IsInstanceDataObjectSupportEnabled() && IsInstanceDataObjectPlaceholderObjectSupportEnabled()
1045   Ветка препроцессора — #else
1046     Возвращает false
```

<a id="sym-1245588"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1050 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(EPlaceholderObjectFeature Feature)
```

AST · строки 1050–1062

```
1052 Ветка препроцессора — #if WITH_EDITOR
1053   Если (!IsPropertyBagPlaceholderObjectSupportEnabled())
1055     Возвращает false
1058   Возвращает !!(Private::PropertyBagPlaceholderObjectEnabledFeaturesMask & Private::PropertyBagPlaceholderObjectFeatureFlag(Feature))
1059   Ветка препроцессора — #else
1060     Возвращает false
```

<a id="sym-1245589"></a>

## UE::FPropertyBagRepository::CreatePropertyBagPlaceholderType

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1064 · function

```
UStruct * UE::FPropertyBagRepository::CreatePropertyBagPlaceholderType(UObject * Outer,UClass * Class,FName Name,EObjectFlags Flags,UStruct * SuperStruct)
```

AST · строки 1064–1102

```
1067 Объявляет — UStruct* PlaceholderType = NewObject<UStruct>(Outer, Class, Name, Flags);
1068 Вызывает PlaceholderType->SetSuperStruct(SuperStruct)
1069 Вызывает PlaceholderType->Bind()
1070 Вызывает PlaceholderType->StaticLink(/*bRelinkExistingProperties =*/ true)
1073 Если (UClass* PlaceholderTypeAsClass = Cast<UClass>(PlaceholderType))
1076   Объявляет — UObject* PlaceholderClassDefaults = PlaceholderTypeAsClass->GetDefaultObject();
1080   Если (!PlaceholderClassDefaults->IsA<UClass>())
1082     Вызывает PlaceholderTypeAsClass->PostLoadDefaultObject(PlaceholderClassDefaults)
1086   Обновляет PlaceholderTypeAsClass->ClassFlags операцией |= с CLASS_Hidden | CLASS_HideDropDown
1089   Вызывает PlaceholderTypeAsClass->AssembleReferenceTokenStream()
1092 Если (UVerseClass* PlaceholderTypeAsVerseClass = Cast<UVerseClass>(PlaceholderType))
1094   Обновляет PlaceholderTypeAsVerseClass->SolClassFlags операцией |= с VCLASS_FinalSuper | VCLASS_Castable | VCLASS_Concrete
1099 Вызывает FPropertyBagPlaceholderTypeRegistry::Get().Add(PlaceholderType)
1101 Возвращает PlaceholderType
```

<a id="sym-1245590"></a>

## UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1104 · function

```
UObject * UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup(const UClass * Class)
```

AST · строки 1104–1123

```
1106 Объявляет — UObject* FoundInstance = nullptr;
1108 Вызывает ForEachObjectOfClass(Class, [this, &FoundInstance](UObject* Instance) { // Quickly return if already found (No breakable version of ForEachObjectOfClass). if (FoundInstance != nullptr) { return; } if (RequiresFixup(Instance)) { FoundInstance = Instance; } }, /*bIncludeDerivedClasses =*/ false)
1122 Возвращает FoundInstance
```

<a id="sym-1245591"></a>

## UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup::__anon3912f8810402

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1109 · function

```
UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup::__anon3912f8810402(UObject* Instance)
```

Лямбда AST · строки 1109–1120

```
1108 Захват лямбды — [this, &FoundInstance]
1111 Если (FoundInstance != nullptr)
1113   Завершает вызов без значения
1116 Если (RequiresFixup(Instance))
1118   Записывает в FoundInstance значение Instance
```

<a id="sym-1245592"></a>

## UE::FPropertyBagRepository::GatherStats

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1126 · function

```
void UE::FPropertyBagRepository::GatherStats(FPropertyBagRepositoryStats & Stats)
```

AST · строки 1126–1151

```
1128 Вызывает FMemory::Memset(Stats, 0)
1130 Записывает в Stats.NumPlaceholderTypes значение FPropertyBagPlaceholderTypeRegistry::Get().Num()
1132 Объявляет — FPropertyBagRepositoryLock LockRepo(this);
1134 Перебор — for (const TPair<const UObject*, FPropertyBagAssociationData>& Pair : AssociatedData)
1136   Объявляет — const FPropertyBagAssociationData& BagData = Pair.Value;
1138   Если (BagData.InstanceDataObject != nullptr)
1140     Операция — ++Stats.NumIDOs
1142     Объявляет — FArchiveCountMem MemoryCount(BagData.InstanceDataObject);
1143     Обновляет Stats.IDOMemoryBytes операцией += с MemoryCount.GetMax()
1145     Если (RequiresFixup(Pair.Key))
1147       Операция — ++Stats.NumIDOsWithLooseProperties
```

<a id="sym-1245593"></a>

## UE::FPropertyBagRepository::DumpIDOs

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1154 · function

```
void UE::FPropertyBagRepository::DumpIDOs(FOutputDevice & OutputDevice)
```

AST · строки 1154–1177

```
1156 Вызывает OutputDevice.Log(TEXT("Instance Data Objects:"))
1157 Вызывает OutputDevice.Log(TEXT("------------------------------"))
1159 Объявляет — int32 NumIDOs = 0;
1161 Перебор — for (const TPair<const UObject*, FPropertyBagAssociationData>& Pair : AssociatedData)
1163   Объявляет — const FPropertyBagAssociationData& BagData = Pair.Value;
1165   Если (BagData.InstanceDataObject != nullptr)
1167     Операция — ++NumIDOs
1169     Вызывает OutputDevice.Logf(TEXT("%s"), *BagData.InstanceDataObject->GetFullName())
1171     Объявляет — const UObject* Owner = FindInstanceForDataObject(BagData.InstanceDataObject);
1172     Вызывает OutputDevice.Logf(TEXT("  Owner: %s"), (Owner ? *Owner->GetFullName() : TEXT("NULL")))
1176 Вызывает OutputDevice.Logf(TEXT("%d IDO(s)"), NumIDOs)
```

<a id="sym-1245594"></a>

## UE::FPropertyBagRepository::DumpPropertyBagPlaceholderTypes

Source/Runtime/CoreUObject/Private/UObject/PropertyBagRepository.cpp, строка 1179 · function

```
void UE::FPropertyBagRepository::DumpPropertyBagPlaceholderTypes(FOutputDevice & OutputDevice)
```

AST · строки 1179–1193

```
1181 Вызывает OutputDevice.Log(TEXT("Placeholder Types:"))
1182 Вызывает OutputDevice.Log(TEXT("------------------------------"))
1184 Объявляет — TSet<TObjectPtr<const UStruct>> Types;
1185 Вызывает FPropertyBagPlaceholderTypeRegistry::Get().GetTypes(Types)
1187 Перебор — for (TObjectPtr<const UStruct> Type : Types)
1189   Вызывает OutputDevice.Logf(TEXT("%s"), *Type->GetFullName())
1192 Вызывает OutputDevice.Logf(TEXT("%d Placeholder type(s)"), Types.Num())
```

<a id="sym-1245595"></a>

## UE::CoreUObject::Private::GetNonNullableBehavior

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 31 · function

```
ENonNullableBehavior UE::CoreUObject::Private::GetNonNullableBehavior()
```

AST · строки 31–39

```
33 Объявляет — int32 Value = CVarNonNullableBehavior.GetValueOnAnyThread();
34 Если (Value < 0 || Value > 2)
36   Записывает в Value значение 2
38 Возвращает (ENonNullableBehavior)Value
```

<a id="sym-1245596"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 45 · function

```
IMPLEMENT_FIELD(FObjectPropertyBase)
```

Границы Ctags · строки 45–51

```
50 Пустое тело функции.
```

<a id="sym-1245597"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 53 · function

```
FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParams & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 53–57

```
54 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop, AdditionalPropertyFlags)
56 Записывает в PropertyClass значение Prop.ClassFunc ? Prop.ClassFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1245598"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 58 · function

```
FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParamsWithoutClass & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 58–62

```
59 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop, AdditionalPropertyFlags) , PropertyClass(nullptr)
61 Пустое тело функции.
```

<a id="sym-1245599"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 65 · function

```
FObjectPropertyBase::FObjectPropertyBase(UField * InField)
```

AST · строки 65–70

```
66 Инициализирует — : Super(InField)
68 Объявляет — UObjectPropertyBase* SourceProperty = CastChecked<UObjectPropertyBase>(InField);
69 Записывает в PropertyClass значение SourceProperty->PropertyClass
```

<a id="sym-1245600"></a>

## FObjectPropertyBase::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 73 · function

```
void FObjectPropertyBase::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 73–95

```
75 Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
77   Объявляет — TObjectPtr<UObject> CurrentObjectPtr = GetObjectPtrPropertyValue((uint8*)Data + ArrayIndex * GetElementSize());
78   Объявляет — UObject* CurrentValue = CurrentObjectPtr.Get();
79   Если (CurrentObjectPtr.IsResolved() && CurrentValue)
81     Объявляет — TObjectPtr<UObject> SubobjectTemplate = DefaultData ? GetObjectPtrPropertyValue((uint8*)DefaultData + ArrayIndex * GetElementSize()): nullptr;
82     Объявляет — EInstancePropertyValueFlags Flags = EInstancePropertyValueFlags::None;
83     Если (HasAnyPropertyFlags(CPF_InstancedReference))
85       Обновляет Flags операцией |= с EInstancePropertyValueFlags::CausesInstancing
87     Если (HasAnyPropertyFlags(CPF_AllowSelfReference))
89       Обновляет Flags операцией |= с EInstancePropertyValueFlags::AllowSelfReference
91     Объявляет — UObject* NewValue = InstanceGraph->InstancePropertyValue(SubobjectTemplate, CurrentValue, InOwner, Flags);
92     Вызывает SetObjectPropertyValue((uint8*)Data + ArrayIndex * GetElementSize(), NewValue)
```

<a id="sym-1245601"></a>

## FObjectPropertyBase::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 97 · function

```
bool FObjectPropertyBase::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 97–110

```
101 Если ((PortFlags & PPF_DuplicateForPIE) != 0)
103   Возвращает false
106 Объявляет — UObject* ObjectA = GetObjectPropertyValue(A);
107 Объявляет — UObject* ObjectB = B ? GetObjectPropertyValue(B) : nullptr;
109 Возвращает StaticIdentical(ObjectA, ObjectB, PortFlags)
```

<a id="sym-1245602"></a>

## FObjectPropertyBase::StaticIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 112 · function

```
bool FObjectPropertyBase::StaticIdentical(UObject * ObjectA,UObject * ObjectB,uint32 PortFlags)
```

AST · строки 112–155

```
114 Если (ObjectA == ObjectB)
116   Возвращает true
118 Если (!ObjectA || !ObjectB)
120   Возвращает false
123 Объявляет — bool bResult = false;
126 Если (ObjectA->GetClass() == ObjectB->GetClass() && ObjectA->GetFName() == ObjectB->GetFName())
128   Объявляет — bool bPerformDeepComparison = (PortFlags&PPF_DeepComparison) != 0;
129   Если (((PortFlags&PPF_DeepCompareInstances) != 0) && !bPerformDeepComparison)
131     Записывает в bPerformDeepComparison значение !(ObjectA->IsTemplate() && ObjectB->IsTemplate())
134   Если (bPerformDeepComparison)
136     Если ((PortFlags&PPF_DeepCompareDSOsOnly) != 0)
138       Если (UObject* DSO = ObjectA->GetClass()->GetDefaultSubobjectByName(ObjectA->GetFName()))
140         Вызывает checkSlow(ObjectA->IsDefaultSubobject() && ObjectB->IsDefaultSubobject() && DSO == ObjectB->GetClass()->GetDefaultSubobjectByName(ObjectB->GetFName()))
142       Иначе
144         Записывает в bPerformDeepComparison значение false
148     Если (bPerformDeepComparison)
150       Записывает в bResult значение AreInstancedObjectsIdentical(ObjectA, ObjectB, PortFlags)
154 Возвращает bResult
```

<a id="sym-1245603"></a>

## FObjectPropertyBase::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 157 · function

```
bool FObjectPropertyBase::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 157–167

```
159 Объявляет — UObject* Object = GetObjectPropertyValue(Data);
160 Объявляет — bool Result = Map->SerializeObject( Ar, PropertyClass, Object );
162 Если (!Object || IsValidChecked(Object))
164   Вызывает SetObjectPropertyValue(Data, Object)
166 Возвращает Result
```

<a id="sym-1245604"></a>

## FObjectPropertyBase::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 168 · function

```
void FObjectPropertyBase::Serialize(FArchive & Ar)
```

AST · строки 168–182

```
170 Вызывает Super::Serialize( Ar )
171 Операция — Ar << PropertyClass
173 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
174   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
176     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyClass))
178       Вызывает PlaceholderClass->AddReferencingProperty(this)
```

<a id="sym-1245605"></a>

## FObjectPropertyBase::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 184 · function

```
void FObjectPropertyBase::PostDuplicate(const FField & InField)
```

AST · строки 184–189

```
186 Объявляет — const FObjectPropertyBase& Source = static_cast<const FObjectPropertyBase&>(InField);
187 Записывает в PropertyClass значение Source.PropertyClass
188 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245606"></a>

## FObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 192 · function

```
void FObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

AST · строки 192–204

```
194 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewPropertyClass))
196   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
199 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyClass))
201   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
203 Записывает в PropertyClass значение NewPropertyClass
```

<a id="sym-1245607"></a>

## FObjectPropertyBase::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 207 · function

```
void FObjectPropertyBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 207–211

```
209 Вызывает Collector.AddReferencedObject( PropertyClass )
210 Вызывает Super::AddReferencedObjects( Collector )
```

<a id="sym-1245608"></a>

## FObjectPropertyBase::GetExportPath

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 213 · function

```
FString FObjectPropertyBase::GetExportPath(FTopLevelAssetPath ClassPathName,const FString & ObjectPathName)
```

AST · строки 213–218

```
215 Объявляет — TStringBuilder<256> StringBuilder;
216 Операция — StringBuilder << ClassPathName.GetPackageName() << "." << ClassPathName.GetAssetName() << "'" << ObjectPathName << "'"
217 Возвращает FString(StringBuilder)
```

<a id="sym-1245609"></a>

## FObjectPropertyBase::GetExportPath

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 220 · function

```
FString FObjectPropertyBase::GetExportPath(const TObjectPtr<const UObject> & Object,const UObject * Parent,const UObject * ExportRootScope,const uint32 PortFlags)
```

AST · строки 220–265

```
222 Объявляет — bool bExportFullyQualified = true;
226 Объявляет — const UObject* StopOuter = nullptr;
227 Если (PortFlags & PPF_ExportsNotFullyQualified)
229   Записывает в StopOuter значение (ExportRootScope || (Parent == nullptr)) ? ExportRootScope : Parent->GetOutermost()
230   Записывает в bExportFullyQualified значение StopOuter && !Object->IsIn(StopOuter)
233   Если (bExportFullyQualified)
235     Записывает в StopOuter значение StopOuter->GetOuter()
236     Записывает в bExportFullyQualified значение (StopOuter == nullptr) || (!Object->IsIn(StopOuter))
241 Если (bExportFullyQualified)
243   Записывает в StopOuter значение nullptr
244   Если ( (PortFlags&PPF_SimpleObjectText) != 0 && Parent != nullptr )
246     Записывает в StopOuter значение Parent->GetOutermost()
249 Иначе
249   Если (Parent != nullptr && Object->IsIn(Parent))
251     Записывает в StopOuter значение Parent
256 Объявляет — FString PathName = StopOuter ? Object->GetPathName(StopOuter) : Object.GetPathName();
257 Объявляет — const FTopLevelAssetPath ClassPathName = Object.GetClass()->GetClassPathName();
258 Объявляет — FString ExportPath = GetExportPath(ClassPathName, *PathName);
260 Если (PortFlags & PPF_Delimited)
262   Записывает в ExportPath значение FString::Printf(TEXT("\"%s\""), *ExportPath.ReplaceQuotesWithEscapedQuotes())
264 Возвращает ExportPath
```

<a id="sym-1245610"></a>

## FObjectPropertyBase::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 267 · function

```
void FObjectPropertyBase::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 267–317

```
269 Объявляет — TObjectPtr<UObject> Temp;
271 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
273   Вызывает GetValue_InContainer(PropertyValueOrContainer, &Temp)
275 Иначе
277   Записывает в Temp значение GetObjectPtrPropertyValue(PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType))
280 Если (!Temp)
282   Обновляет ValueStr операцией += с TEXT("None")
284 Иначе
286   Если (PortFlags & PPF_DebugDump)
288     Обновляет ValueStr операцией += с Temp ? Temp->GetFullName() : TEXT("None")
290   Иначе
290     Если ( Parent && !Parent->HasAnyFlags(RF_ClassDefaultObject) // @NOTE: OBJPTR: In the event that we're trying to handle a default subobject, the requirement would 
				 // be that it's inside the package we are currently in, which means the Temp pointer should be resolved // already. So don't move forward with the check unless it's resolved, we don't want to force a deferred
				 // loaded asset if we don't have to with this check. && Temp.IsResolved() && Temp && Temp->IsDefaultSubobject() // Use short name only if import will find it by searching Parent's outer chain. // Import searches upward for objects with matching name, // so Temp->GetOuter() must be Parent or an ancestor of Parent to avoid ambiguity. && (Temp->GetOuter() && (Temp->GetOuter() == Parent || Parent->IsInOuter(Temp->GetOuter()))) )
303       Если (PortFlags & PPF_Delimited)
305         Обновляет ValueStr операцией += с Temp ? FString::Printf(TEXT("\"%s\""), *Temp->GetName().ReplaceQuotesWithEscapedQuotes()) : TEXT("None")
307       Иначе
309         Обновляет ValueStr операцией += с Temp.GetName()
312     Иначе
314       Обновляет ValueStr операцией += с GetExportPath(Temp, Parent, ExportRootScope, PortFlags)
```

<a id="sym-1245611"></a>

## FObjectPropertyBase::ParseObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 333 · function

```
bool FObjectPropertyBase::ParseObjectPropertyValue(const FProperty * Property,UObject * OwnerObject,UClass * RequiredMetaClass,uint32 PortFlags,const TCHAR * & Buffer,TObjectPtr<UObject> & out_ResolvedValue,FUObjectSerializeContext * InSerializeContext,bool bAllowAnyPackage)
```

AST · строки 333–413

```
335 Вызывает check(Property)
336 Если (!RequiredMetaClass)
338   Вызывает UE_LOGF(LogProperty, Error, "ParseObjectPropertyValue Error: RequiredMetaClass is null, for property: %ls ", *Property->GetFullName())
339   Записывает в out_ResolvedValue значение nullptr
340   Возвращает false
343 Объявляет — const TCHAR* InBuffer = Buffer;
345 Объявляет — TStringBuilder<256> Temp;
346 Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, /* out */ Temp, true)
347 Если ( Buffer == nullptr )
349   Возвращает false
352 Если ( Temp == TEXTVIEW("None") )
354   Записывает в out_ResolvedValue значение nullptr
356 Иначе
358   Объявляет — UClass* ObjectClass = RequiredMetaClass;
360   Вызывает SkipWhitespace(Buffer)
362   Объявляет — bool bWarnOnnullptr = (PortFlags&PPF_CheckReferences)!=0;
364   Если (*Buffer == TEXT('\''))
370     Вызывает Temp.Reset()
372     Объявляет — const int32 MaxTokenLength = FName::StringBufferSize - 1;
373     Записывает в Buffer значение FPropertyHelpers::ReadTerminatedToken(++Buffer, /*Out*/Temp, TEXT('\''), &MaxTokenLength)
375     Если (!Buffer || *Buffer++ != TEXT('\''))
377       Возвращает false
382     Записывает в out_ResolvedValue значение FObjectPropertyBase::FindImportedObject(Property, OwnerObject, ObjectClass, RequiredMetaClass, *Temp, PortFlags, InSerializeContext, bAllowAnyPackage)
384   Иначе
387     Записывает в out_ResolvedValue значение FObjectPropertyBase::FindImportedObject(Property, OwnerObject, ObjectClass, RequiredMetaClass, *Temp, PortFlags, InSerializeContext, bAllowAnyPackage)
390   Если ( out_ResolvedValue != nullptr && !out_ResolvedValue.GetClass()->IsChildOf(RequiredMetaClass) )
392     Если (bWarnOnnullptr )
394       Вызывает UE_LOGF(LogProperty, Error, "%ls: bad cast in '%ls'", *Property->GetFullName(), InBuffer )
397     Записывает в out_ResolvedValue значение nullptr
398     Возвращает false
402   Если ( out_ResolvedValue == nullptr )
404     Если ( bWarnOnnullptr )
406       Вызывает UE_LOGF(LogProperty, Warning, "%ls: unresolved reference to '%ls'", *Property->GetFullName(), InBuffer )
408     Возвращает false
412 Возвращает true
```

<a id="sym-1245612"></a>

## FObjectPropertyBase::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 415 · function

```
const TCHAR * FObjectPropertyBase::ImportText_Internal(const TCHAR * InBuffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 415–474

```
417 Объявляет — const TCHAR* Buffer = InBuffer;
418 Объявляет — TObjectPtr<UObject> Result = nullptr;
420 Объявляет — bool bOk = ParseObjectPropertyValue(this, Parent, PropertyClass, PortFlags, Buffer, Result, FUObjectThreadContext::Get().GetSerializeContext());
422 Объявляет — bool bNeedsInstancing = false;
423 Если (Result && ((PortFlags & PPF_InstanceSubobjects) != 0))
425   Если (HasAnyPropertyFlags(CPF_InstancedReference))
428     Записывает в bNeedsInstancing значение true
430   Иначе
430     Если (Parent && Parent->GetClass()->ShouldUseDynamicSubobjectInstancing())
433       Если (Result->IsInOuter(Parent) || Result->IsInOuter(Parent->GetArchetype()))
435         Записывает в bNeedsInstancing значение true
440 Если (bNeedsInstancing)
442   Объявляет — FName DesiredName = Result->GetFName();
446   Если (UObject* ExistingObject = static_cast<UObject*>(FindObjectWithOuter(Parent, nullptr, DesiredName)))
448     Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
451   Объявляет — const EObjectFlags MaskedOuterFlags = Parent ? Parent->GetMaskedFlags(RF_PropagateToSubObjects) : RF_AllFlags;
452   Объявляет — FObjectDuplicationParameters ObjectDuplicationParams = InitStaticDuplicateObjectParams(Result, Parent, DesiredName, MaskedOuterFlags);
453   Вызывает EnumRemoveFlags(ObjectDuplicationParams.FlagMask, RF_ArchetypeObject)
454   Если (Parent && Parent->IsTemplate())
456     Вызывает EnumAddFlags(ObjectDuplicationParams.ApplyFlags, RF_ArchetypeObject)
458   Иначе
460     Вызывает EnumRemoveFlags(ObjectDuplicationParams.ApplyFlags, RF_ArchetypeObject)
462   Записывает в Result значение StaticDuplicateObjectEx(ObjectDuplicationParams)
465 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
467   Вызывает SetObjectPtrPropertyValue_InContainer(ContainerOrPropertyPtr, Result)
469 Иначе
471   Вызывает SetObjectPtrPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), Result)
473 Возвращает Buffer
```

<a id="sym-1245613"></a>

## FObjectPropertyBase::FindImportedObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 476 · function

```
TObjectPtr<UObject> FObjectPropertyBase::FindImportedObject(const FProperty * Property,UObject * OwnerObject,UClass * ObjectClass,UClass * RequiredMetaClass,const TCHAR * Text,uint32 PortFlags,FUObjectSerializeContext * InSerializeContext,bool bAllowAnyPackage)
```

AST с фрагментами · строки 476–631

```
478 Объявляет — TObjectPtr<UObject> Result = nullptr;
479 Вызывает check( ObjectClass->IsChildOf(RequiredMetaClass) )
481 Объявляет — bool AttemptNonQualifiedSearch = (PortFlags & PPF_AttemptNonQualifiedSearch) != 0;
485 Если (PortFlags & PPF_ParsingDefaultProperties)
487   Цикл — for (UObject* SearchStart = OwnerObject; Result == nullptr && SearchStart != nullptr; SearchStart = SearchStart->GetOuter())
489     Объявляет — UObject* ScopedSearchRoot = SearchStart;
490     Цикл с условием — while (Result == nullptr && ScopedSearchRoot != nullptr)
492       Записывает в Result значение StaticFindObjectSafe(ObjectClass, ScopedSearchRoot, Text)
494       Если (Result != nullptr && !Result->IsTemplate(RF_ClassDefaultObject))
496         Записывает в Result значение nullptr
499       Записывает в ScopedSearchRoot значение ScopedSearchRoot->GetArchetype()
501     Если (SearchStart->HasAnyFlags(RF_ClassDefaultObject))
503       Выходит из ближайшего цикла или switch — break;
512 Объявляет — UObject* ScopedSearchRoot = OwnerObject;
513 Цикл с условием — while (Result == nullptr && ScopedSearchRoot != nullptr)
515   Записывает в Result значение StaticFindObjectSafe(ObjectClass, ScopedSearchRoot, Text)
519   Если (Result != nullptr && (PortFlags & PPF_ParsingDefaultProperties) && Result->IsTemplate(RF_ClassDefaultObject))
521     Записывает в Result значение nullptr
524   Записывает в ScopedSearchRoot значение ScopedSearchRoot->GetOuter()
527 Если (Result == nullptr)
530   Записывает в Result значение StaticFindObjectSafe(ObjectClass, nullptr, Text)
532   Если (Result == nullptr && (PortFlags & PPF_SerializedAsImportText))
535     Объявляет — FSoftObjectPath Path(Text);
536     Если (Path.PreSavePath())
538       Записывает в Result значение StaticFindObjectSafe(ObjectClass, nullptr, *Path.ToString())
542   Если (Result == nullptr && bAllowAnyPackage)
546     Записывает в Result значение StaticFindFirstObject(ObjectClass, Text, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("FindImportedObject"))
548     Если (Result != nullptr && (PortFlags & PPF_ParsingDefaultProperties) && Result->IsTemplate(RF_ClassDefaultObject))
550       Записывает в Result значение nullptr
556 Если (!Result)
558   Объявляет — const TCHAR* Dot = FCString::Strrchr(Text, '.');
559   Если (Dot && AttemptNonQualifiedSearch)
562     Записывает в Result значение FindImportedObject(Property, OwnerObject, ObjectClass, RequiredMetaClass, Dot + 1, 0)
564   Объявляет — FString NewText(Text);
566   Если (!Dot && !Result)
568     Объявляет — int32 LastSlash = NewText.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
569     Если (LastSlash >= 0)
571       Обновляет NewText операцией += с TEXT(".")
572       Обновляет NewText операцией += с (Text + LastSlash + 1)
573       Записывает в Dot значение FCString::Strrchr(*NewText, '.')
577   Если (!Result && Dot && !UE::IsSavingPackage())
579     Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
580       Объявляет — FSoftObjectPath Path(Text);
581       Если (UE::LinkerLoad::TryLazyLoad(*RequiredMetaClass, Path, Result))
583         Возвращает Result
587     Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
588       Объявляет — FLinkerLoad* Linker = (OwnerObject != nullptr) ? OwnerObject->GetClass()->GetLinker() : nullptr;
589       Если (Linker == nullptr)
592         Записывает в Linker значение Property->GetLinker()
594       Объявляет — const bool bDeferAssetImports = (Linker != nullptr) && (Linker->LoadFlags & LOAD_DeferDependencyLoads);
596       Если (bDeferAssetImports)
598         Записывает в Result значение Linker->RequestPlaceholderValue(Property, ObjectClass, Text)
601       Если (Result == nullptr)
601         Операция — 
604     Объявляет — const uint32 LoadFlags = LOAD_NoWarn | LOAD_FindIfFail;
606     Вызывает UE_LOGF(LogProperty, Verbose, "FindImportedObject is attempting to import [%ls] (class = %ls) with StaticLoadObject", Text, *GetFullNameSafe(ObjectClass))
607     Записывает в Result значение StaticLoadObject(ObjectClass, nullptr, Text, nullptr, LoadFlags, nullptr, true)
609     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
610       Вызывает check(!bDeferAssetImports || !Result || !FBlueprintSupport::IsInBlueprintPackage(Result))
617 Если (Result && !Result->HasAnyFlags(RF_Public) && OwnerObject && !OwnerObject->HasAnyFlags(RF_Transient) && Result->GetOutermostObject() != OwnerObject->GetOutermostObject() && Result->GetPackage() != OwnerObject->GetPackage())
621   Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property);
622   Если (!ObjectProperty || !ObjectProperty->AllowCrossLevel())
624     Вызывает UE_LOGF(LogProperty, Warning, "Illegal TEXT reference to a private object in external package (%ls) from referencer (%ls).  Import failed...", *Result->GetFullName(), *OwnerObject->GetFullName())
625     Записывает в Result значение nullptr
629 Вызывает check(!Result || Result->IsA(RequiredMetaClass))
630 Возвращает Result
```

<a id="sym-1245614"></a>

## FObjectPropertyBase::GetID

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 633 · function

```
FName FObjectPropertyBase::GetID() const
```

AST · строки 633–636

```
635 Возвращает NAME_ObjectProperty
```

<a id="sym-1245615"></a>

## FObjectPropertyBase::GetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 638 · function

```
UObject * FObjectPropertyBase::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 638–642

```
640 Вызывает unimplemented()
641 Возвращает nullptr
```

<a id="sym-1245616"></a>

## FObjectPropertyBase::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 644 · function

```
TObjectPtr<UObject> FObjectPropertyBase::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 644–648

```
646 Вызывает unimplemented()
647 Возвращает TObjectPtr<UObject>()
```

<a id="sym-1245617"></a>

## FObjectPropertyBase::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 650 · function

```
UObject * FObjectPropertyBase::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 650–654

```
652 Вызывает unimplemented()
653 Возвращает nullptr
```

<a id="sym-1245618"></a>

## FObjectPropertyBase::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 656 · function

```
TObjectPtr<UObject> FObjectPropertyBase::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 656–660

```
658 Вызывает unimplemented()
659 Возвращает TObjectPtr<UObject>()
```

<a id="sym-1245619"></a>

## FObjectPropertyBase::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 662 · function

```
void FObjectPropertyBase::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 662–665

```
664 Вызывает unimplemented()
```

<a id="sym-1245620"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 667 · function

```
void FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 667–670

```
669 Вызывает unimplemented()
```

<a id="sym-1245621"></a>

## FObjectPropertyBase::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 672 · function

```
void FObjectPropertyBase::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает unimplemented()
```

<a id="sym-1245622"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 677 · function

```
void FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 677–680

```
679 Вызывает unimplemented()
```

<a id="sym-1245623"></a>

## FObjectPropertyBase::SetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 682 · function

```
void FObjectPropertyBase::SetObjectPropertyValue(void * PropertyValueAddress,UObject * Value) const
```

AST · строки 682–692

```
684 Если (Value || !HasAnyPropertyFlags(CPF_NonNullable) || (UE::CoreUObject::AllowSetNullOnNonNullableBehavior() == UE::CoreUObject::EAllowSetNullOnNonNullableBehavior::Enabled))
686   Вызывает SetObjectPropertyValueUnchecked(PropertyValueAddress, Value)
688 Иначе
690   Вызывает UE_LOGF(LogProperty, Verbose /*Warning*/, "Trying to assign null object value to non-nullable \"%ls\"", *GetFullName())
```

<a id="sym-1245624"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 694 · function

```
void FObjectPropertyBase::SetObjectPtrPropertyValue(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

AST · строки 694–704

```
696 Если (Ptr || !HasAnyPropertyFlags(CPF_NonNullable) || (UE::CoreUObject::AllowSetNullOnNonNullableBehavior() == UE::CoreUObject::EAllowSetNullOnNonNullableBehavior::Enabled))
698   Вызывает SetObjectPtrPropertyValueUnchecked(PropertyValueAddress, Ptr)
700 Иначе
702   Вызывает UE_LOGF(LogProperty, Verbose /*Warning*/, "Trying to assign null object value to non-nullable \"%ls\"", *GetFullName())
```

<a id="sym-1245625"></a>

## FObjectPropertyBase::SetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 706 · function

```
void FObjectPropertyBase::SetObjectPropertyValue_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

AST · строки 706–716

```
708 Если (Value || !HasAnyPropertyFlags(CPF_NonNullable) || (UE::CoreUObject::AllowSetNullOnNonNullableBehavior() == UE::CoreUObject::EAllowSetNullOnNonNullableBehavior::Enabled))
710   Вызывает SetObjectPropertyValueUnchecked_InContainer(ContainerAddress, Value, ArrayIndex)
712 Иначе
714   Вызывает UE_LOGF(LogProperty, Verbose /*Warning*/, "Trying to assign null object value to non-nullable \"%ls\"", *GetFullName())
```

<a id="sym-1245626"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 718 · function

```
void FObjectPropertyBase::SetObjectPtrPropertyValue_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

AST · строки 718–728

```
720 Если (Ptr || !HasAnyPropertyFlags(CPF_NonNullable) || (UE::CoreUObject::AllowSetNullOnNonNullableBehavior() == UE::CoreUObject::EAllowSetNullOnNonNullableBehavior::Enabled))
722   Вызывает SetObjectPtrPropertyValueUnchecked_InContainer(ContainerAddress, Ptr, ArrayIndex)
724 Иначе
726   Вызывает UE_LOGF(LogProperty, Verbose /*Warning*/, "Trying to assign null object value to non-nullable \"%ls\"", *GetFullName())
```

<a id="sym-1245627"></a>

## FObjectPropertyBase::AllowCrossLevel

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 730 · function

```
bool FObjectPropertyBase::AllowCrossLevel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 730–733

```
732 Возвращает false
```

<a id="sym-1245628"></a>

## FObjectPropertyBase::AllowObjectTypeReinterpretationTo

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 735 · function

```
bool FObjectPropertyBase::AllowObjectTypeReinterpretationTo(const FObjectPropertyBase * Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 735–738

```
737 Возвращает false
```

<a id="sym-1245629"></a>

## CanPropertyHoldObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 740 · function

```
bool CanPropertyHoldObject(const FObjectPropertyBase * Prop,TObjectPtr<const UObject> Obj,FString * FailReason=nullptr)
```

AST с фрагментами · строки 740–788

```
742 Объявляет — UClass* PropertyClass = Prop->PropertyClass;
743 Вызывает checkSlow(PropertyClass)
745 Объявляет — UClass* ObjectClass = Obj.GetClass();
746 Вызывает checkSlow(ObjectClass)
748 Объявляет — UClass* InterfaceClassToCheck = nullptr;
750 Ветка препроцессора — #if WITH_METADATA
752   Объявляет — UClass* MetaDataClass = Prop->GetOwnerProperty()->GetClassMetaData(TEXT("ObjectMustImplement"));
753   Если (MetaDataClass)
755     Записывает в InterfaceClassToCheck значение MetaDataClass
757   Фрагмент с неоднозначным синтаксисом — else
761 Если (!ObjectClass->IsChildOf(PropertyClass) && !ObjectClass->GetAuthoritativeClass()->IsChildOf(PropertyClass))
763   Если (!PropertyClass->IsChildOf<UInterface>())
765     Если (FailReason)
767       Записывает в *FailReason значение FString::Printf(TEXT("object '%s' is incompatible with object property of type '%s'"), *ObjectClass->GetName(), *PropertyClass->GetName())
769     Возвращает false
773   Записывает в InterfaceClassToCheck значение PropertyClass
778 Если (InterfaceClassToCheck && !ObjectClass->ImplementsInterface(InterfaceClassToCheck))
780   Если (FailReason)
782     Записывает в *FailReason значение FString::Printf(TEXT("class '%s' does not implement interface '%s'"), *ObjectClass->GetName(), *InterfaceClassToCheck->GetName())
784   Возвращает false
787 Возвращает true
```

<a id="sym-1245630"></a>

## FObjectPropertyBase::ConstructDefaultObjectValueIfNecessary

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 790 · function

```
UObject * FObjectPropertyBase::ConstructDefaultObjectValueIfNecessary(UObject * ExistingValue,FString * OutFailureReason,const void * Defaults) const
```

AST с фрагментами · строки 790–911

```
792 Объявляет — UObject* Template = nullptr;
793 Объявляет — UClass* NewClass = PropertyClass;
794 Объявляет — UObject* NewDefaultObjectValue = nullptr;
795 Объявляет — bool bCanPropertyHoldExistingValue = false;
797 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
798 Объявляет — UObject* Outer = SerializeContext ? SerializeContext->SerializedObject : nullptr;
799 Если (!Outer)
801   Записывает в Outer значение GetTransientPackage()
804 Если (ExistingValue)
806   Объявляет — UClass* ExistingValueClass = ExistingValue->GetClass();
808   Если (ExistingValueClass && CanPropertyHoldObject(this, ExistingValue))
810     Если (ExistingValue->IsTemplate() && // Existing value is a template so we can construct a new value with it as the archetype ExistingValue->GetOuter() != Outer)
814       Записывает в Template значение ExistingValue
815       Записывает в NewClass значение ExistingValueClass
817     Иначе
821       Записывает в NewDefaultObjectValue значение ExistingValue
824     Записывает в bCanPropertyHoldExistingValue значение true
829 Если (!NewDefaultObjectValue)
831   Ветка препроцессора — #if WITH_METADATA
832     Объявляет — UClass* MetaDataClass = this->GetOwnerProperty()->GetClassMetaData(TEXT("ObjectMustImplement"));
835   Если (!ensureMsgf(PropertyClass, TEXT("Malformed %s: PropertyClass=null."), *GetFullName()))
837     Если (OutFailureReason)
839       Записывает в *OutFailureReason значение TEXT("malformed property: PropertyClass=null")
842   Иначе
842     Если (NewClass->HasAnyClassFlags(CLASS_Abstract))
844       Если (OutFailureReason)
846         Записывает в *OutFailureReason значение FString::Printf(TEXT("class '%s' is abstract"), *NewClass->GetName())
849   Ветка препроцессора — #if WITH_METADATA
852     Объявляет — else if (!bCanPropertyHoldExistingValue && MetaDataClass)
854     Если (OutFailureReason)
856       Записывает в *OutFailureReason значение FString::Printf(TEXT("interface '%s' cannot be instantiated"), *MetaDataClass->GetName())
860   Операция — else { FName ExistingName = ExistingValue ? ExistingValue->GetFName() : NAME_None; UObject* ObjectWithExistingName = (ExistingName != NAME_None) ? StaticFindObjectFastInternal(/*Class*/nullptr, Outer, ExistingName, EFindObjectFlags::ExactClass) : nullptr
867   Объявляет — bool bCanReplaceObjectWithExistingName = !ObjectWithExistingName || ObjectWithExistingName->GetClass()->IsChildOf(NewClass);
869   Объявляет — FName NewName = (bCanReplaceObjectWithExistingName) ? ExistingName : NAME_None;
873   Объявляет — EObjectFlags NewFlags = Outer->GetMaskedFlags(RF_PropagateToSubObjects);
874   Если (ExistingValue && ExistingValue != Template)
876     Обновляет NewFlags операцией |= с ExistingValue->GetMaskedFlags(RF_Load | RF_Transient)
881   Если (SerializeContext && Outer->HasAnyFlags(RF_WasLoaded) && !Outer->HasAnyFlags(RF_LoadCompleted))
883     Обновляет NewFlags операцией |= с RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects
886   Если (!Template && Defaults)
888     Записывает в Template значение GetObjectPropertyValue(Defaults)
891   Если (Template && !Template->IsA(NewClass))
893     Записывает в Template значение nullptr
899   Записывает в NewDefaultObjectValue значение NewObject<UObject>(Outer, NewClass, NewName, NewFlags, Template)
902   Если (SerializeContext && NewDefaultObjectValue->HasAnyFlags(RF_NeedLoad))
904     Вызывает NewDefaultObjectValue->ClearFlags(RF_NeedLoad)
905     Вызывает SerializeContext->AddLoadedObject(NewDefaultObjectValue)
```

<a id="sym-1245631"></a>

## FObjectPropertyBase::CheckValidObject

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 913 · function

```
void FObjectPropertyBase::CheckValidObject(void * ValueAddress,TObjectPtr<UObject> OldValue,const void * Defaults) const
```

AST · строки 913–1047

```
915 Объявляет — const TObjectPtr<UObject> Object = GetObjectPtrPropertyValue(ValueAddress);
916 Если (!Object)
918   Завершает вызов без значения
920 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
923   Если (Object.GetResidence() != EResidence::Local)
925     Завершает вызов без значения
932 Объявляет — UClass* ObjectClass = Object.GetClass();
933 Вызывает UE_CLOGF(!ObjectClass, LogProperty, Fatal, "Object without class referenced by %ls, object: 0x%016llx %ls", *GetPathName(), (int64)(PTRINT)ValueAddress, *Object.GetPathName())
935 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
936   Объявляет — auto IsDeferringValueLoad = [&]() { FLinkerLoad* PropertyLinker = GetLinker(); return ((PropertyLinker == nullptr) || (PropertyLinker->LoadFlags & LOAD_DeferDependencyLoads)) && (ObjectClass->IsChildOf<ULinkerPlaceholderExportObject>() || ObjectClass->IsChildOf<ULinkerPlaceholderClass>()); };
943   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
944     Вызывает check( IsDeferringValueLoad() || (!Object->IsA<ULinkerPlaceholderExportObject>() && !Object->IsA<ULinkerPlaceholderClass>()) )
947   Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
948     Объявляет — auto IsDeferringValueLoad = [&]() { return false; };
952 Объявляет — FString HoldFailReasonString;
953 Если ((PropertyClass != nullptr) && !CanPropertyHoldObject(this, Object, &HoldFailReasonString))
962   Объявляет — bool bIsReplacingClassRefs = PropertyClass && PropertyClass->HasAnyClassFlags(CLASS_NewerVersionExists) != ObjectClass->HasAnyClassFlags(CLASS_NewerVersionExists);
963   Если (!bIsReplacingClassRefs && !IsDeferringValueLoad())
965     Объявляет — UObject* DefaultValue = nullptr;
967     Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
968     Объявляет — UObject* Outer = SerializeContext ? SerializeContext->SerializedObject : nullptr;
969     Если (!Outer)
971       Записывает в Outer значение GetTransientPackage()
973     Если (!HasAnyPropertyFlags(CPF_NonNullable))
975       Вызывает UE_LOGF(LogProperty, Warning, "Serialized %ls for a property of %ls. Reference will be nulled.\n    ReferencingObject = %ls\n    Property = %ls\n    Item = %ls", *ObjectClass->GetFullName(), *PropertyClass->GetFullName(), *GetFullNameSafe(Outer), *GetFullName(), *Object.GetFullName() )
984     Иначе
986       Объявляет — using UE::CoreUObject::Private::ENonNullableBehavior;
987       Объявляет — using UE::CoreUObject::Private::GetNonNullableBehavior;
989       Объявляет — ENonNullableBehavior NonNullableBehavior = GetNonNullableBehavior();
990       Объявляет — FString DefaultValueFailureReason;
991       Если (NonNullableBehavior == ENonNullableBehavior::CreateDefaultObjectIfPossible)
993         Записывает в DefaultValue значение ConstructDefaultObjectValueIfNecessary(OldValue, &DefaultValueFailureReason, Defaults)
994         Если (!DefaultValueFailureReason.IsEmpty())
996           Вызывает DefaultValueFailureReason.InsertAt(0, TEXT(" as "))
1000       Если (DefaultValue)
1002         Вызывает UE_LOGF(LogProperty, Warning, "Serialized %ls for a non-nullable property of %ls but %ls. Reference will be defaulted to %ls (previously: %ls).\n    ReferencingObject = %ls\n    Property = %ls\n    Item = %ls", *ObjectClass->GetFullName(), *PropertyClass->GetFullName(), *HoldFailReasonString, *GetFullNameSafe(DefaultValue), *GetFullNameSafe(OldValue), *GetFullNameSafe(Outer), *GetFullName(), *Object.GetFullName() )
1014       Иначе
1014         Если (NonNullableBehavior == ENonNullableBehavior::LogWarning)
1016           Вызывает UE_LOGF(LogProperty, Warning, "Serialized %ls for a non-nullable property of %ls but %ls. Reference will be nulled%ls (previously: %ls) - will cause a runtime error if accessed.\n    ReferencingObject = %ls\n    Property = %ls\n    Item = %ls", *ObjectClass->GetFullName(), *PropertyClass->GetFullName(), *HoldFailReasonString, *DefaultValueFailureReason, *GetFullNameSafe(OldValue), *GetFullNameSafe(Outer), *GetFullName(), *Object.GetFullName() )
1028         Иначе
1030           Вызывает UE_LOGF(LogProperty, Error, "Serialized %ls for a non-nullable property of %ls but %ls. Reference will be nulled%ls (previously: %ls) - will cause a runtime error if accessed.\n    ReferencingObject = %ls\n    Property = %ls\n    Item = %ls", *ObjectClass->GetFullName(), *PropertyClass->GetFullName(), *HoldFailReasonString, *DefaultValueFailureReason, *GetFullNameSafe(OldValue), *GetFullNameSafe(Outer), *GetFullName(), *Object.GetFullName() )
1044     Вызывает SetObjectPropertyValueUnchecked(ValueAddress, DefaultValue)
```

<a id="sym-1245632"></a>

## FObjectPropertyBase::CheckValidObject::__anon3d253ea90102

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 937 · function

```
FObjectPropertyBase::CheckValidObject::__anon3d253ea90102()
```

Лямбда AST · строки 937–941

```
936 Захват лямбды — [&]
938 Объявляет — FLinkerLoad* PropertyLinker = GetLinker();
939 Возвращает ((PropertyLinker == nullptr) || (PropertyLinker->LoadFlags & LOAD_DeferDependencyLoads)) && (ObjectClass->IsChildOf<ULinkerPlaceholderExportObject>() || ObjectClass->IsChildOf<ULinkerPlaceholderClass>())
```

<a id="sym-1245633"></a>

## FObjectPropertyBase::CheckValidObject::__anon3d253ea90202

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 948 · function

```
FObjectPropertyBase::CheckValidObject::__anon3d253ea90202()
```

Лямбда AST · строки 948–948

```
948 Захват лямбды — [&]
948 Возвращает false
```

<a id="sym-1245634"></a>

## FObjectPropertyBase::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 1049 · function

```
bool FObjectPropertyBase::SameType(const FProperty * Other) const
```

AST · строки 1049–1053

```
1051 Возвращает (Super::SameType(Other) || (Other && Other->IsA<FObjectPropertyBase>() && ((FObjectPropertyBase*)Other)->AllowObjectTypeReinterpretationTo(this))) && (PropertyClass == ((FObjectPropertyBase*)Other)->PropertyClass)
```

<a id="sym-1245635"></a>

## FObjectPropertyBase::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 1055 · function

```
EPropertyVisitorControlFlow FObjectPropertyBase::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1055–1072

```
1058 Записывает в Context.Path.Top().bContainsInnerProperties значение true
1060 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
1062 Если (RetVal == EPropertyVisitorControlFlow::StepInto)
1064   Если (const TObjectPtr<UObject> Object = GetObjectPropertyValue(Context.Data.PropertyData))
1066     Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(Object.Get());
1068     Записывает в RetVal значение Object.GetClass()->Visit(SubContext, InFunc)
1071 Возвращает RetVal
```

<a id="sym-1245636"></a>

## FObjectPropertyBase::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertyBaseObject.cpp, строка 1074 · function

```
void * FObjectPropertyBase::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 1074–1082

```
1076 Если (const TObjectPtr<UObject> Object = GetObjectPropertyValue(Data))
1078   Возвращает Object.GetClass()->ResolveVisitedPathInfo(Object.Get(), Info)
1081 Возвращает nullptr
```

<a id="sym-1245637"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 13 · function

```
IMPLEMENT_FIELD(FBoolProperty)
```

Передаёт управление SetBoolSize с аргументами 1, false, 1. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 13–23

```
22 Вызывает SetBoolSize(1, false, 1)
```

<a id="sym-1245638"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 25 · function

```
FBoolProperty::FBoolProperty(FFieldVariant InOwner,const UECodeGen_Private::FBoolPropertyParams & Prop)
```

AST · строки 25–42

```
26 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithoutOffset&)Prop, CPF_HasGetValueTypeHash) , FieldSize(0) , ByteOffset(0) , ByteMask(1) , FieldMask(1)
32 Объявляет — uint32 Offset = 0;
33 Объявляет — uint32 BitMask = 0;
34 Если (Prop.SetBitFunc)
36   Вызывает DetermineBitfieldOffsetAndMask(Offset, BitMask, Prop.SetBitFunc, Prop.SizeOfOuter)
37   Вызывает check(BitMask)
40 Вызывает SetOffset_Internal(Offset)
41 Вызывает SetBoolSize(Prop.ElementSize, !!(Prop.Flags & UECodeGen_Private::EPropertyGenFlags::NativeBool), BitMask)
```

<a id="sym-1245639"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 45 · function

```
FBoolProperty::FBoolProperty(UField * InField)
```

AST · строки 45–53

```
46 Инициализирует — : Super(InField)
48 Объявляет — UBoolProperty* SourceProperty = CastChecked<UBoolProperty>(InField);
49 Записывает в FieldSize значение SourceProperty->FieldSize
50 Записывает в ByteOffset значение SourceProperty->ByteOffset
51 Записывает в ByteMask значение SourceProperty->ByteMask
52 Записывает в FieldMask значение SourceProperty->FieldMask
```

<a id="sym-1245640"></a>

## FBoolProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 56 · function

```
void FBoolProperty::PostDuplicate(const FField & InField)
```

AST · строки 56–64

```
58 Объявляет — const FBoolProperty& Source = static_cast<const FBoolProperty&>(InField);
59 Записывает в FieldSize значение Source.FieldSize
60 Записывает в ByteOffset значение Source.ByteOffset
61 Записывает в ByteMask значение Source.ByteMask
62 Записывает в FieldMask значение Source.FieldMask
63 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245641"></a>

## FBoolProperty::SetBoolSize

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 66 · function

```
void FBoolProperty::SetBoolSize(const uint32 InSize,const bool bIsNativeBool,const uint32 InBitMask)
```

AST · строки 66–96

```
68 Если (bIsNativeBool)
70   Обновляет PropertyFlags операцией |= с (CPF_IsPlainOldData | CPF_NoDestructor | CPF_ZeroConstructor)
72 Иначе
74   Обновляет PropertyFlags операцией &= с ~(CPF_IsPlainOldData | CPF_ZeroConstructor)
75   Обновляет PropertyFlags операцией |= с CPF_NoDestructor
77 Объявляет — uint32 TestBitmask = InBitMask ? InBitMask : 1;
78 Вызывает SetElementSize(InSize)
79 Записывает в FieldSize значение (uint8)GetElementSize()
80 Записывает в ByteOffset значение 0
81 Если (bIsNativeBool)
83   Записывает в ByteMask значение true
84   Записывает в FieldMask значение 255
86 Иначе
89   Цикл — for (ByteOffset = 0; ByteOffset < InSize && ((ByteMask = *((uint8*)&TestBitmask + ByteOffset)) == 0); ByteOffset++)
89     Операция — ;
90   Записывает в FieldMask значение ByteMask
92 Вызывает check((int32)FieldSize == GetElementSize())
93 Вызывает check(GetElementSize() != 0)
94 Вызывает check(FieldMask != 0)
95 Вызывает check(ByteMask != 0)
```

<a id="sym-1245642"></a>

## FBoolProperty::DetermineBitfieldOffsetAndMask

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 98 · function

```
void FBoolProperty::DetermineBitfieldOffsetAndMask(uint32 & Offset,uint32 & BitMask,void (* SetBit)(void * Obj),SIZE_T SizeOf)
```

AST · строки 98–117

```
100 Объявляет — TUniquePtr<uint8[]> Buffer = MakeUnique<uint8[]>(SizeOf);
102 Вызывает SetBit(Buffer.Get())
107 Цикл — for (uint32 TestOffset = 0; TestOffset < SizeOf; TestOffset++)
109   Если (uint8 Mask = Buffer[TestOffset])
111     Записывает в Offset значение TestOffset
112     Записывает в BitMask значение (uint32)Mask
113     Вызывает check(FMath::RoundUpToPowerOfTwo(BitMask) == BitMask)
114     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1245643"></a>

## FBoolProperty::GetMinAlignment

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 119 · function

```
int32 FBoolProperty::GetMinAlignment() const
```

AST · строки 119–136

```
121 Объявляет — int32 Alignment = 0;
122 Выбор ветви — switch(GetElementSize())
124   Ветка sizeof(uint8)
125     Записывает в Alignment значение alignof(uint8)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка sizeof(uint16)
127     Записывает в Alignment значение alignof(uint16)
127     Выходит из ближайшего цикла или switch — break;
128   Ветка sizeof(uint32)
129     Записывает в Alignment значение alignof(uint32)
129     Выходит из ближайшего цикла или switch — break;
130   Ветка sizeof(uint64)
131     Записывает в Alignment значение alignof(uint64)
131     Выходит из ближайшего цикла или switch — break;
132   Ветка default
133     Вызывает UE_LOGF(LogProperty, Fatal, "Unsupported FBoolProperty %ls size %d.", *GetName(), (int32)GetElementSize())
135 Возвращает Alignment
```

<a id="sym-1245644"></a>

## FBoolProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 137 · function

```
void FBoolProperty::LinkInternal(FArchive & Ar)
```

AST · строки 137–171

```
139 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
141   Если (UObject* Obj = GetOwnerUObject(); Obj && Obj->IsNative())
144     Объявляет — bool bIsNativeBool = IsNativeBool();
145     Объявляет — uint32 Offset = 0;
146     Объявляет — uint32 BitMask = 0;
147     Если (SetBitFunc)
150       Вызывает DetermineBitfieldOffsetAndMask(Offset, BitMask, SetBitFunc, GetOwnerChecked<UStruct>()->PropertiesSize)
151       Вызывает check(BitMask)
154     Вызывает SetOffset_Internal(Offset)
155     Вызывает SetBoolSize(GetElementSize(), bIsNativeBool, BitMask)
159 Вызывает check(FieldSize != 0)
160 Вызывает SetElementSize(FieldSize)
161 Если (IsNativeBool())
163   Обновляет PropertyFlags операцией |= с (CPF_IsPlainOldData | CPF_NoDestructor | CPF_ZeroConstructor)
165 Иначе
167   Обновляет PropertyFlags операцией &= с ~(CPF_IsPlainOldData | CPF_ZeroConstructor)
168   Обновляет PropertyFlags операцией |= с CPF_NoDestructor
170 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245645"></a>

## FBoolProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 172 · function

```
void FBoolProperty::Serialize(FArchive & Ar)
```

AST · строки 172–195

```
174 Вызывает Super::Serialize( Ar )
176 Операция — Ar << FieldSize
177 Операция — Ar << ByteOffset
178 Операция — Ar << ByteMask
179 Операция — Ar << FieldMask
182 Объявляет — uint8 BoolSize = (uint8)GetElementSize();
183 Операция — Ar << BoolSize
184 Объявляет — uint8 NativeBool = false;
185 Если ( Ar.IsLoading())
187   Операция — Ar << NativeBool
188   Вызывает SetBoolSize( BoolSize, !!NativeBool )
190 Иначе
192   Записывает в NativeBool значение Ar.IsSaving() ? (IsNativeBool() ? 1 : 0) : 0
193   Операция — Ar << NativeBool
```

<a id="sym-1245646"></a>

## FBoolProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 196 · function

```
FString FBoolProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 196–226

```
198 Вызывает check(FieldSize != 0)
200 Если (IsNativeBool() || ((CPPExportFlags & (CPPF_Implementation|CPPF_ArgumentOrReturnValue)) == (CPPF_Implementation|CPPF_ArgumentOrReturnValue)) || ((CPPExportFlags & CPPF_BlueprintCppBackend) != 0))
205   Возвращает TEXT("bool")
207 Иначе
210   Выбор ветви — switch(GetElementSize())
212     Ветка sizeof(uint64)
213       Возвращает TEXT("uint64")
214     Ветка sizeof(uint32)
215       Возвращает TEXT("uint32")
216     Ветка sizeof(uint16)
217       Возвращает TEXT("uint16")
218     Ветка sizeof(uint8)
219       Возвращает TEXT("uint8")
220     Ветка default
221       Вызывает UE_LOGF(LogProperty, Fatal, "Unsupported FBoolProperty %ls size %d.", *GetName(), GetElementSize())
222       Выходит из ближайшего цикла или switch — break;
225 Возвращает TEXT("uint32")
```

<a id="sym-1245647"></a>

## FBoolProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 228 · function

```
FString FBoolProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 228–253

```
230 Вызывает check(FieldSize != 0)
231 Если (IsNativeBool())
233   Возвращает TEXT("UBOOL")
235 Иначе
237   Выбор ветви — switch(GetElementSize())
239     Ветка sizeof(uint64)
240       Возвращает TEXT("UBOOL64")
241     Ветка sizeof(uint32)
242       Возвращает TEXT("UBOOL32")
243     Ветка sizeof(uint16)
244       Возвращает TEXT("UBOOL16")
245     Ветка sizeof(uint8)
246       Возвращает TEXT("UBOOL8")
247     Ветка default
248       Вызывает UE_LOGF(LogProperty, Fatal, "Unsupported FBoolProperty %ls size %d.", *GetName(), GetElementSize())
249       Выходит из ближайшего цикла или switch — break;
252 Возвращает TEXT("UBOOL32")
```

<a id="sym-1245648"></a>

## LoadFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 256 · function

```
void LoadFromType(FBoolProperty * Property,const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data)
```

AST с фрагментами · строки 256–282

```
258 Объявляет — T IntValue;
259 Операция — Slot << IntValue
261 Если (IntValue != 0)
263   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
264     Если (IntValue != 1)
266       Если (std::is_unsigned_v<T>)
268         Вызывает UE_LOG(LogClass, Log, TEXT("Loading %s property (%s) that is now a bool - value '%" UINT64_FMT "', expecting 0 or 1. Value set to true."), *Tag.Type.ToString(), *Property->GetPathName(), (uint64)IntValue)
270       Иначе
272         Вызывает UE_LOG(LogClass, Log, TEXT("Loading %s property (%s) that is now a bool - value '%" INT64_FMT "', expecting 0 or 1. Value set to true."), *Tag.Type.ToString(), *Property->GetPathName(), (int64)IntValue)
276   Вызывает Property->SetPropertyValue_InContainer(Data, true, Tag.ArrayIndex)
278 Иначе
280   Вызывает Property->SetPropertyValue_InContainer(Data, false, Tag.ArrayIndex)
```

<a id="sym-1245649"></a>

## FBoolProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 284 · function

```
EConvertFromTypeResult FBoolProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 284–336

```
286 Если (Tag.Type == NAME_IntProperty)
288   Вызывает LoadFromType<int32>(this, Tag, Slot, Data)
290 Иначе
290   Если (Tag.Type == NAME_Int8Property)
292     Вызывает LoadFromType<int8>(this, Tag, Slot, Data)
294   Иначе
294     Если (Tag.Type == NAME_Int16Property)
296       Вызывает LoadFromType<int16>(this, Tag, Slot, Data)
298     Иначе
298       Если (Tag.Type == NAME_Int64Property)
300         Вызывает LoadFromType<int64>(this, Tag, Slot, Data)
302       Иначе
302         Если (Tag.Type == NAME_ByteProperty)
305           Если (Tag.GetType().GetParameterCount() > 0)
307             Возвращает EConvertFromTypeResult::UseSerializeItem
311           Если (GetOwner<FProperty>() && Slot.GetArchiveState().UEVer() < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
313             Возвращает EConvertFromTypeResult::UseSerializeItem
316           Вызывает LoadFromType<uint8>(this, Tag, Slot, Data)
318         Иначе
318           Если (Tag.Type == NAME_UInt16Property)
320             Вызывает LoadFromType<uint16>(this, Tag, Slot, Data)
322           Иначе
322             Если (Tag.Type == NAME_UInt32Property)
324               Вызывает LoadFromType<uint32>(this, Tag, Slot, Data)
326             Иначе
326               Если (Tag.Type == NAME_UInt64Property)
328                 Вызывает LoadFromType<uint64>(this, Tag, Slot, Data)
330               Иначе
332                 Возвращает EConvertFromTypeResult::UseSerializeItem
335 Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1245650"></a>

## FBoolProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 339 · function

```
void FBoolProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 339–345

```
341 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
342 Вызывает Builder.Update(&ByteOffset, sizeof(ByteOffset))
343 Вызывает Builder.Update(&ByteMask, sizeof(ByteMask))
344 Вызывает Builder.Update(&FieldMask, sizeof(FieldMask))
```

<a id="sym-1245651"></a>

## FBoolProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 349 · function

```
void FBoolProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 349–365

```
351 Вызывает check(FieldSize != 0)
352 Объявляет — uint8 LocalByteValue = 0;
353 Объявляет — bool bValue = false;
354 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
356   Вызывает GetValue_InContainer(ContainerOrPropertyPtr, &bValue)
358 Иначе
360   Записывает в LocalByteValue значение *((uint8*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) + ByteOffset)
361   Записывает в bValue значение 0 != (LocalByteValue & FieldMask)
363 Объявляет — const TCHAR* Temp = (bValue ? TEXT("True") : TEXT("False"));
364 Обновляет ValueStr операцией += с FString::Printf( TEXT("%s"), Temp )
```

<a id="sym-1245652"></a>

## FBoolProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 366 · function

```
const TCHAR * FBoolProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 366–415

```
368 Объявляет — FString Temp;
369 Записывает в Buffer значение FPropertyHelpers::ReadToken( Buffer, Temp )
370 Если ( !Buffer )
372   Возвращает NULL
375 Вызывает check(FieldSize != 0)
376 Объявляет — uint8 LocalByteValue = 0;
377 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
379   Объявляет — bool bValue = false;
380   Вызывает GetValue_InContainer(ContainerOrPropertyPtr, &bValue)
381   Записывает в LocalByteValue значение bValue ? FieldMask : 0
383 Иначе
385   Записывает в LocalByteValue значение *((uint8*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) + ByteOffset)
388 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
389 Если ( Temp==TEXT("1") || Temp==TEXT("True") || Temp==*CoreTexts.True.ToString() || Temp == TEXT("Yes") || Temp == *CoreTexts.Yes.ToString() )
391   Обновляет LocalByteValue операцией |= с ByteMask
393 Иначе
394   Если ( Temp==TEXT("0") || Temp==TEXT("False") || Temp==*CoreTexts.False.ToString() || Temp == TEXT("No") || Temp == *CoreTexts.No.ToString() )
396     Обновляет LocalByteValue операцией &= с ~FieldMask
398   Иначе
401     Возвращает NULL
404 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
406   Объявляет — bool bValue = 0 != (LocalByteValue & FieldMask);
407   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, &bValue)
409 Иначе
411   Записывает в *((uint8*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) + ByteOffset) значение LocalByteValue
414 Возвращает Buffer
```

<a id="sym-1245653"></a>

## FBoolProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 416 · function

```
bool FBoolProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 416–422

```
418 Вызывает check(FieldSize != 0)
419 Объявляет — const uint8* ByteValueA = (const uint8*)NotNullGet(A) + ByteOffset;
420 Объявляет — const uint8* ByteValueB = (const uint8*)B + ByteOffset;
421 Возвращает ((*ByteValueA ^ (B ? *ByteValueB : 0)) & FieldMask) == 0
```

<a id="sym-1245654"></a>

## FBoolProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 424 · function

```
void FBoolProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 424–431

```
426 Вызывает check(FieldSize != 0)
427 Объявляет — uint8* ByteValue = (uint8*)NotNullGet(Value) + ByteOffset;
428 Объявляет — uint8 B = (*ByteValue & FieldMask) ? 1 : 0;
429 Операция — Slot << B
430 Записывает в *ByteValue значение ((*ByteValue) & ~FieldMask) | (B ? ByteMask : 0)
```

<a id="sym-1245655"></a>

## FBoolProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 433 · function

```
bool FBoolProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 433–441

```
435 Вызывает check(FieldSize != 0)
436 Объявляет — uint8* ByteValue = (uint8*)NotNullGet(Data) + ByteOffset;
437 Объявляет — uint8 Value = ((*ByteValue & FieldMask)!=0);
438 Вызывает Ar.SerializeBits( &Value, 1 )
439 Записывает в *ByteValue значение ((*ByteValue) & ~FieldMask) | (Value ? ByteMask : 0)
440 Возвращает true
```

<a id="sym-1245656"></a>

## FBoolProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 442 · function

```
void FBoolProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST · строки 442–451

```
444 Вызывает check(FieldSize != 0 && !IsNativeBool())
445 Цикл — for (int32 Index = 0; Index < Count; Index++)
447   Объявляет — uint8* DestByteValue = (uint8*)Dest + Index * GetElementSize() + ByteOffset;
448   Объявляет — uint8* SrcByteValue = (uint8*)Src + Index * GetElementSize() + ByteOffset;
449   Записывает в *DestByteValue значение (*DestByteValue & ~FieldMask) | (*SrcByteValue & FieldMask)
```

<a id="sym-1245657"></a>

## FBoolProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 452 · function

```
void FBoolProperty::ClearValueInternal(void * Data) const
```

AST · строки 452–457

```
454 Вызывает check(FieldSize != 0)
455 Объявляет — uint8* ByteValue = (uint8*)Data + ByteOffset;
456 Обновляет *ByteValue операцией &= с ~FieldMask
```

<a id="sym-1245658"></a>

## FBoolProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 459 · function

```
void FBoolProperty::InitializeValueInternal(void * Data) const
```

AST · строки 459–464

```
461 Вызывает check(FieldSize != 0)
462 Объявляет — uint8* ByteValue = (uint8*)Data + ByteOffset;
463 Обновляет *ByteValue операцией &= с ~FieldMask
```

<a id="sym-1245659"></a>

## FBoolProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyBool.cpp, строка 466 · function

```
uint32 FBoolProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 466–470

```
468 Объявляет — uint8* SrcByteValue = (uint8*)Src + ByteOffset;
469 Возвращает GetTypeHash(*SrcByteValue & FieldMask)
```

<a id="sym-1245660"></a>

## TryLoadEnumValueByName

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 16 · prototype

```
bool TryLoadEnumValueByName(FStructuredArchive::FSlot Slot,FArchive & UnderlyingArchive,UEnum * Enum,FName & OutEnumValueName,int64 & OutEnumValue)
```

Комментарий исходника

```
Implemented in EnumProperty.cpp
```

<a id="sym-1245661"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 22 · function

```
IMPLEMENT_FIELD(FByteProperty)
```

Границы Ctags · строки 22–28

```
27 Пустое тело функции.
```

<a id="sym-1245662"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 30 · function

```
FByteProperty::FByteProperty(FFieldVariant InOwner,const UECodeGen_Private::FBytePropertyParams & Prop)
```

AST · строки 30–34

```
31 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
33 Записывает в this->Enum значение Prop.EnumFunc ? Prop.EnumFunc(ETypeConstructPhase::Outer) : nullptr
```

<a id="sym-1245663"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 37 · function

```
FByteProperty::FByteProperty(UField * InField)
```

AST · строки 37–42

```
38 Инициализирует — : Super(InField)
40 Объявляет — UByteProperty* SourceProperty = CastChecked<UByteProperty>(InField);
41 Записывает в Enum значение SourceProperty->Enum
```

<a id="sym-1245664"></a>

## FByteProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 45 · function

```
void FByteProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 45–49

```
47 Вызывает Super::GetPreloadDependencies(OutDeps)
48 Вызывает OutDeps.Add(Enum)
```

<a id="sym-1245665"></a>

## FByteProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 51 · function

```
void FByteProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 51–114

```
53 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
55 Объявляет — uint8* ByteValuePtr = (uint8*)NotNullGet(Value);
57 Если (Enum && UnderlyingArchive.UseToResolveEnumerators())
59   Вызывает Slot.EnterStream()
60   Объявляет — const int64 ResolvedIndex = Enum->ResolveEnumerator(UnderlyingArchive, *ByteValuePtr);
61   Записывает в *ByteValuePtr значение static_cast<uint8>(ResolvedIndex)
62   Завершает вызов без значения
66 Объявляет — const bool bUseBinarySerialization = (Enum == NULL) || (!UnderlyingArchive.IsLoading() && !UnderlyingArchive.IsSaving());
67 Если ( bUseBinarySerialization )
69   Вызывает Super::SerializeItem(Slot, ByteValuePtr, Defaults)
72 Иначе
72   Если (UnderlyingArchive.IsLoading())
74     Объявляет — FName EnumValueName;
75     Объявляет — int64 EnumValue = 0;
76     Если (!TryLoadEnumValueByName(Slot, UnderlyingArchive, Enum, EnumValueName, EnumValue))
78       Ветка препроцессора — #if WITH_EDITORONLY_DATA
79         Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
80         Если (UNLIKELY(SerializeContext->bTrackUnknownEnumNames))
82           Вызывает UE::FUnknownEnumNames(SerializeContext->SerializedObject).Add(Enum, UE::FindOriginalType(this), EnumValueName)
86     Записывает в *ByteValuePtr значение IntCastChecked<uint8>(EnumValue)
89   Иначе
91     Объявляет — FName EnumValueName;
92     Объявляет — uint8 ByteValue = *ByteValuePtr;
96     Если ( Enum->IsValidEnumValue(ByteValue) )
98       Записывает в EnumValueName значение Enum->GetNameByValue(ByteValue)
100       Ветка препроцессора — #if WITH_EDITORONLY_DATA
102         Если (UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
104           Записывает в EnumValueName значение FName(EnumValueName.ToString().Replace(*Enum->GetName(), *OriginalType.GetName().ToString()))
108     Иначе
110       Записывает в EnumValueName значение NAME_None
112     Операция — Slot << EnumValueName
```

<a id="sym-1245666"></a>

## FByteProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 115 · function

```
bool FByteProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 115–129

```
117 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
119 Если (Ar.EngineNetVer() < FEngineNetworkCustomVersion::EnumSerializationCompat)
121   Вызывает Ar.SerializeBits(Data, Enum ? FMath::CeilLogTwo64(Enum->GetMaxEnumValue()) : 8)
123 Иначе
125   Вызывает Ar.SerializeBits(Data, GetMaxNetSerializeBits())
128 Возвращает true
```

<a id="sym-1245667"></a>

## FByteProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 130 · function

```
void FByteProperty::Serialize(FArchive & Ar)
```

AST · строки 130–138

```
132 Вызывает Super::Serialize( Ar )
133 Операция — Ar << Enum
134 Если (Enum != nullptr)
136   Вызывает Ar.Preload(Enum)
```

<a id="sym-1245668"></a>

## FByteProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 140 · function

```
void FByteProperty::PostDuplicate(const FField & InField)
```

AST · строки 140–145

```
142 Объявляет — const FByteProperty& Source = static_cast<const FByteProperty&>(InField);
143 Записывает в Enum значение Source.Enum
144 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245669"></a>

## FByteProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 147 · function

```
void FByteProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 147–151

```
149 Вызывает Collector.AddReferencedObject(Enum, nullptr)
150 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1245670"></a>

## FByteProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 152 · function

```
FString FByteProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 152–193

```
154 Если (Enum)
156   Объявляет — const bool bEnumClassForm = Enum->GetCppForm() == UEnum::ECppForm::EnumClass;
157   Объявляет — const bool bNonNativeEnum = Enum->GetClass() != UEnum::StaticClass();
158   Объявляет — const bool bRawParam = (CPPExportFlags & CPPF_ArgumentOrReturnValue) && (((PropertyFlags & CPF_ReturnParm) || !(PropertyFlags & CPF_OutParm)) || bNonNativeEnum);
161   Объявляет — const bool bConvertedCode = (CPPExportFlags & CPPF_BlueprintCppBackend) && bNonNativeEnum;
163   Объявляет — FString FullyQualifiedEnumName;
164   Если (!Enum->CppType.IsEmpty())
166     Записывает в FullyQualifiedEnumName значение Enum->CppType
168   Иначе
172     Если ((CPPExportFlags & CPPF_BlueprintCppBackend) && bNonNativeEnum)
174       Вызывает ensure(Enum->CppType.IsEmpty())
175       Записывает в FullyQualifiedEnumName значение ::UnicodeToCPPIdentifier(Enum->GetName(), false, TEXT("E__"))
177     Иначе
179       Записывает в FullyQualifiedEnumName значение Enum->GetName()
183   Если (bEnumClassForm || bRawParam || bConvertedCode)
185     Возвращает FullyQualifiedEnumName
187   Иначе
189     Возвращает FString::Printf(TEXT("TEnumAsByte<%s>"), *FullyQualifiedEnumName)
192 Возвращает Super::GetCPPType(ExtendedTypeText, CPPExportFlags)
```

<a id="sym-1245671"></a>

## TConvertIntToEnumProperty::Convert

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 198 · function

```
void TConvertIntToEnumProperty::Convert(FStructuredArchive::FSlot Slot,FByteProperty * Property,UEnum * Enum,void * Obj,const FPropertyTag & Tag)
```

AST · строки 198–204

```
200 Объявляет — OldIntType OldValue;
201 Операция — Slot << OldValue
203 Вызывает ConvertValue(OldValue, Property, Enum, Obj, Tag)
```

<a id="sym-1245672"></a>

## TConvertIntToEnumProperty::ConvertValue

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 206 · function

```
void TConvertIntToEnumProperty::ConvertValue(OldIntType OldValue,FByteProperty * Property,UEnum * Enum,void * Obj,const FPropertyTag & Tag)
```

AST с фрагментами · строки 206–240

```
208 Объявляет — uint8 NewValue = (uint8)OldValue;
209 Если (OldValue > (OldIntType)TNumericLimits<uint8>::Max() || !Enum->IsValidEnumValue(NewValue))
211   Если (std::is_unsigned_v<OldIntType>)
213     Вызывает UE_LOG( LogClass, Warning, TEXT("Failed to find valid enum value '%" UINT64_FMT "' for enum type '%s' when converting property '%s' during property loading - setting to '%s'"), (uint64)OldValue, *Enum->GetName(), *Property->GetName(), *Enum->GetNameByValue(Enum->GetMaxEnumValue()).ToString() )
223   Иначе
225     Вызывает UE_LOG( LogClass, Warning, TEXT("Failed to find valid enum value '%" INT64_FMT "' for enum type '%s' when converting property '%s' during property loading - setting to '%s'"), (int64)OldValue, *Enum->GetName(), *Property->GetName(), *Enum->GetNameByValue(Enum->GetMaxEnumValue()).ToString() )
236   Записывает в NewValue значение IntCastChecked<uint8>(Enum->GetMaxEnumValue())
239 Вызывает Property->SetPropertyValue_InContainer(Obj, NewValue, Tag.ArrayIndex)
```

<a id="sym-1245673"></a>

## FByteProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 243 · function

```
EConvertFromTypeResult FByteProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 243–387

```
245 Объявляет — const EName* TagType= Tag.Type.ToEName();
246 Если (UNLIKELY(Tag.Type.GetNumber() || !TagType))
248   Возвращает EConvertFromTypeResult::UseSerializeItem
251 Выбор ветви — switch (*TagType)
253   Ветка default
254     Возвращает EConvertFromTypeResult::UseSerializeItem
255   Ветка NAME_ByteProperty
256     Если ((Tag.GetType().GetParameterCount() == 0) != (Enum == nullptr))
259       Объявляет — uint8 PreviousValue = 0;
260       Если (Enum)
263         Если (GetOwner<FProperty>() && Slot.GetArchiveState().UEVer() < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
265           Возвращает EConvertFromTypeResult::UseSerializeItem
269         Операция — Slot << PreviousValue
271       Иначе
274         Записывает в PreviousValue значение (uint8)ReadEnumAsInt64(Slot, DefaultsStruct, Tag)
277       Вызывает SetPropertyValue_InContainer(Data, PreviousValue, Tag.ArrayIndex)
278       Возвращает EConvertFromTypeResult::Converted
280   Ветка препроцессора — #if WITH_EDITORONLY_DATA
281     Если (UNLIKELY(Enum && FUObjectThreadContext::Get().GetSerializeContext()->bTrackUnknownProperties && !CanSerializeFromTypeName(Tag.GetType())))
283       Объявляет — FName EnumValueName;
284       Объявляет — int64 EnumValue = 0;
285       Вызывает TryLoadEnumValueByName(Slot, Slot.GetUnderlyingArchive(), Enum, EnumValueName, EnumValue)
286       Вызывает SetPropertyValue_InContainer(Data, IntCastChecked<uint8>(EnumValue), Tag.ArrayIndex)
287       Возвращает EConvertFromTypeResult::Converted
290   Возвращает EConvertFromTypeResult::UseSerializeItem
291   Ветка NAME_EnumProperty
292     Если (Enum)
294       Объявляет — FName EnumValueName;
295       Объявляет — int64 EnumValue = 0;
296       Вызывает TryLoadEnumValueByName(Slot, Slot.GetUnderlyingArchive(), Enum, EnumValueName, EnumValue)
297       Вызывает SetPropertyValue_InContainer(Data, IntCastChecked<uint8>(EnumValue), Tag.ArrayIndex)
299     Иначе
302       Объявляет — uint8 PreviousValue = (uint8)ReadEnumAsInt64(Slot, DefaultsStruct, Tag);
303       Вызывает SetPropertyValue_InContainer(Data, PreviousValue, Tag.ArrayIndex)
305     Возвращает EConvertFromTypeResult::Converted
306   Ветка NAME_Int8Property
307     Если (Enum)
309       Вызывает TConvertIntToEnumProperty<int8>::Convert(Slot, this, Enum, Data, Tag)
311     Иначе
313       Вызывает ConvertFromArithmeticValue<int8>(Slot, Data, Tag)
315     Возвращает EConvertFromTypeResult::Converted
316   Ветка NAME_Int16Property
317     Если (Enum)
319       Вызывает TConvertIntToEnumProperty<int16>::Convert(Slot, this, Enum, Data, Tag)
321     Иначе
323       Вызывает ConvertFromArithmeticValue<int16>(Slot, Data, Tag)
325     Возвращает EConvertFromTypeResult::Converted
326   Ветка NAME_IntProperty
327     Если (Enum)
329       Вызывает TConvertIntToEnumProperty<int32>::Convert(Slot, this, Enum, Data, Tag)
331     Иначе
333       Вызывает ConvertFromArithmeticValue<int32>(Slot, Data, Tag)
335     Возвращает EConvertFromTypeResult::Converted
336   Ветка NAME_Int64Property
337     Если (Enum)
339       Вызывает TConvertIntToEnumProperty<int64>::Convert(Slot, this, Enum, Data, Tag)
341     Иначе
343       Вызывает ConvertFromArithmeticValue<int64>(Slot, Data, Tag)
345     Возвращает EConvertFromTypeResult::Converted
346   Ветка NAME_UInt16Property
347     Если (Enum)
349       Вызывает TConvertIntToEnumProperty<uint16>::Convert(Slot, this, Enum, Data, Tag)
351     Иначе
353       Вызывает ConvertFromArithmeticValue<uint16>(Slot, Data, Tag)
355     Возвращает EConvertFromTypeResult::Converted
356   Ветка NAME_UInt32Property
357     Если (Enum)
359       Вызывает TConvertIntToEnumProperty<uint32>::Convert(Slot, this, Enum, Data, Tag)
361     Иначе
363       Вызывает ConvertFromArithmeticValue<uint32>(Slot, Data, Tag)
365     Возвращает EConvertFromTypeResult::Converted
366   Ветка NAME_UInt64Property
367     Если (Enum)
369       Вызывает TConvertIntToEnumProperty<uint64>::Convert(Slot, this, Enum, Data, Tag)
371     Иначе
373       Вызывает ConvertFromArithmeticValue<uint64>(Slot, Data, Tag)
375     Возвращает EConvertFromTypeResult::Converted
376   Ветка NAME_BoolProperty
377     Если (Enum)
379       Вызывает TConvertIntToEnumProperty<uint64>::ConvertValue(Tag.BoolVal, this, Enum, Data, Tag)
381     Иначе
383       Вызывает SetPropertyValue_InContainer(Data, Tag.BoolVal, Tag.ArrayIndex)
385     Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1245674"></a>

## FByteProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 390 · function

```
void FByteProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 390–404

```
392 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
393 Если (Enum)
395   Объявляет — FNameBuilder NameBuilder;
396   Вызывает Enum->GetPathName(nullptr, NameBuilder)
397   Вызывает Builder.Update(NameBuilder.GetData(), NameBuilder.Len() * sizeof(NameBuilder.GetData()[0]))
398   Объявляет — int32 Num = Enum->NumEnums();
399   Цикл — for (int32 Index = 0; Index < Num; ++Index)
401     Вызывает AppendHash(Builder, Enum->GetNameByIndex(Index))
```

<a id="sym-1245675"></a>

## FByteProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 407 · function

```
void FByteProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 407–416

```
409 Если (!Enum || (PortFlags & PPF_ConsoleVariable))
411   Вызывает Super::ExportText_Internal(ValueStr, PropertyValueOrContainer, PropertyPointerType, DefaultValue, Parent, PortFlags, ExportRootScope)
412   Завершает вызов без значения
415 Вызывает UE::CoreUObject::Private::ExportEnumToBuffer(Enum, this, this, ValueStr, PropertyValueOrContainer, PropertyPointerType, DefaultValue, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1245676"></a>

## FByteProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 417 · function

```
const TCHAR * FByteProperty::ImportText_Internal(const TCHAR * InBuffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 417–477

```
419 Если ( Enum && (PortFlags & PPF_ConsoleVariable) == 0 )
421   Возвращает UE::CoreUObject::Private::ImportEnumFromBuffer(Enum, this, this, TEXT("FByteProperty"), InBuffer, ContainerOrPropertyPtr, PropertyPointerType, ErrorText)
428 Объявляет — FString Temp;
429 Объявляет — const TCHAR* Buffer = FPropertyHelpers::ReadToken(InBuffer, Temp);
430 Если (!Buffer)
432   Возвращает nullptr
435 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
437 Если (Temp == TEXT("True") || Temp == *(CoreTexts.True.ToString()))
439   Объявляет — uint64 TrueValue = 1ull;
440   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
442     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, static_cast<uint8>(TrueValue))
444   Иначе
446     Вызывает SetIntPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), TrueValue)
449   Если (Enum)
451     Вызывает UE_LOGF(LogClass, Warning, "ConsoleVariable-Backed Enum Property of type '%ls' was set from a string. Please update the cvar in your ini files.", *Enum->GetPathName())
454   Возвращает Buffer
456 Иначе
456   Если (Temp == TEXT("False") || Temp == *(CoreTexts.False.ToString()))
458     Объявляет — uint64 FalseValue = 0ull;
459     Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
461       Вызывает SetValue_InContainer(ContainerOrPropertyPtr, static_cast<uint8>(FalseValue))
463     Иначе
465       Вызывает SetIntPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), FalseValue)
468     Если (Enum)
470       Вызывает UE_LOGF(LogClass, Warning, "ConsoleVariable-Backed Enum Property of type '%ls' was set from a string. Please update the cvar in your ini files.", *Enum->GetPathName())
473     Возвращает Buffer
476 Возвращает Super::ImportText_Internal( InBuffer, ContainerOrPropertyPtr, PropertyPointerType, Parent, PortFlags, ErrorText )
```

<a id="sym-1245677"></a>

## FByteProperty::GetIntPropertyEnum

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 479 · function

```
UEnum * FByteProperty::GetIntPropertyEnum() const
```

AST · строки 479–482

```
481 Возвращает Enum
```

<a id="sym-1245678"></a>

## FByteProperty::GetMaxNetSerializeBits

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 484 · function

```
uint64 FByteProperty::GetMaxNetSerializeBits() const
```

AST · строки 484–490

```
486 Объявляет — const uint64 MaxBits = 8;
487 Объявляет — const uint64 DesiredBits = Enum ? FMath::CeilLogTwo64(Enum->GetMaxEnumValue() + 1) : MaxBits;
489 Возвращает FMath::Min(DesiredBits, MaxBits)
```

<a id="sym-1245679"></a>

## FByteProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 492 · function

```
bool FByteProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 492–517

```
494 Если (!Super::LoadTypeName(Type, Tag))
496   Возвращает false
499 Объявляет — const UE::FPropertyTypeName TypePath = Type.GetParameter(0);
500 Если (TypePath.IsEmpty())
502   Возвращает true
505 Если ((Enum = UE::FindObjectByTypePath<UEnum>(TypePath)))
507   Возвращает true
510 Ветка препроцессора — #if WITH_EDITORONLY_DATA
511   Записывает в Enum значение StaticEnum<EFallbackEnum>()
512   Вызывает SetMetaData(UE::NAME_OriginalType, *WriteToString<256>(TypePath))
513   Возвращает true
514   Ветка препроцессора — #else
515     Возвращает false
```

<a id="sym-1245680"></a>

## FByteProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 519 · function

```
void FByteProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST с фрагментами · строки 519–538

```
521 Вызывает Super::SaveTypeName(Type)
523 Если (const UEnum* LocalEnum = Enum)
525   Вызывает Type.BeginParameters()
526   Ветка препроцессора — #if WITH_EDITORONLY_DATA
527     Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
529       Вызывает Type.AddType(OriginalType)
531     Фрагмент с неоднозначным синтаксисом — else
534   Вызывает Type.AddPath(LocalEnum)
536   Вызывает Type.EndParameters()
```

<a id="sym-1245681"></a>

## FByteProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyByte.cpp, строка 540 · function

```
bool FByteProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 540–565

```
542 Если (!Super::CanSerializeFromTypeName(Type))
544   Возвращает false
547 Объявляет — const FName EnumName = Type.GetParameterName(0);
548 Если (const UEnum* LocalEnum = Enum)
550   Если (EnumName == LocalEnum->GetFName())
552     Возвращает true
555   Ветка препроцессора — #if WITH_EDITORONLY_DATA
556     Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
558       Возвращает EnumName == OriginalType.GetName()
562   Возвращает false
564 Возвращает EnumName.IsNone()
```

<a id="sym-1245682"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 16 · function

```
IMPLEMENT_FIELD(FClassProperty)
```

Границы Ctags · строки 16–22

```
21 Пустое тело функции.
```

<a id="sym-1245683"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 24 · function

```
FClassProperty::FClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FClassPropertyParams & Prop)
```

AST · строки 24–32

```
25 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FObjectPropertyParams&)Prop)
27 Если (!PropertyClass)
29   Записывает в PropertyClass значение UClass::StaticClass()
31 Записывает в MetaClass значение Prop.MetaClassFunc ? Prop.MetaClassFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1245684"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 35 · function

```
FClassProperty::FClassProperty(UField * InField)
```

AST · строки 35–40

```
36 Инициализирует — : Super(InField)
38 Объявляет — UClassProperty* SourceProperty = CastChecked<UClassProperty>(InField);
39 Записывает в MetaClass значение SourceProperty->MetaClass
```

<a id="sym-1245685"></a>

## FClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 43 · function

```
void FClassProperty::PostDuplicate(const FField & InField)
```

AST · строки 43–48

```
45 Объявляет — const FClassProperty& Source = static_cast<const FClassProperty&>(InField);
46 Записывает в MetaClass значение Source.MetaClass
47 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245686"></a>

## FClassProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 50 · function

```
void FClassProperty::Serialize(FArchive & Ar)
```

AST · строки 50–76

```
52 Вызывает Super::Serialize( Ar )
53 Операция — Ar << MetaClass
55 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
56   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
58     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
60       Вызывает PlaceholderClass->AddReferencingProperty(this)
65 Если ( !MetaClass )
70   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
71   Если ( TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()) )
73     Вызывает checkf(false, TEXT("Class property tried to serialize a missing class.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1245687"></a>

## FClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 79 · function

```
void FClassProperty::SetMetaClass(UClass * NewMetaClass)
```

AST · строки 79–91

```
81 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewMetaClass))
83   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
86 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
88   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
90 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1245688"></a>

## FClassProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 94 · function

```
void FClassProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 94–98

```
96 Вызывает Collector.AddReferencedObject( MetaClass )
97 Вызывает Super::AddReferencedObjects( Collector )
```

<a id="sym-1245689"></a>

## FClassProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 100 · function

```
const TCHAR * FClassProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 100–144

```
102 Объявляет — const TCHAR* Result = FObjectProperty::ImportText_Internal( Buffer, ContainerOrPropertyPtr, PropertyPointerType, Parent, PortFlags, ErrorText );
103 Если ( Result )
105   Объявляет — void* Data = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
106   Если (UClass* AssignedPropertyClass = dynamic_cast<UClass*>(GetObjectPropertyValue(Data)))
108     Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
109       Объявляет — FLinkerLoad* ObjectLinker = (Parent != nullptr) ? Parent->GetClass()->GetLinker() : GetLinker();
110       Объявляет — auto IsDeferringValueLoad = [](const UClass* Class)->bool { const ULinkerPlaceholderClass* Placeholder = Cast<ULinkerPlaceholderClass>(Class); return Placeholder && !Placeholder->IsMarkedResolved(); };
115       Объявляет — const bool bIsDeferringValueLoad = IsDeferringValueLoad(MetaClass) || ((!ObjectLinker || (ObjectLinker->LoadFlags & LOAD_DeferDependencyLoads) != 0) && IsDeferringValueLoad(AssignedPropertyClass));
117       Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
118         Вызывает check( bIsDeferringValueLoad || !(Cast<ULinkerPlaceholderClass>(MetaClass) || Cast<ULinkerPlaceholderClass>(AssignedPropertyClass)) )
121       Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
122         Объявляет — bool const bIsDeferringValueLoad = false;
126     Если ((!AssignedPropertyClass->IsChildOf(MetaClass)) && !bIsDeferringValueLoad)
129       Вызывает ErrorText->Logf(TEXT("Invalid object '%s' specified for property '%s'"), *AssignedPropertyClass->GetFullName(), *GetName())
130       Объявляет — UObject* NullObj = nullptr;
131       Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
133         Вызывает SetValue_InContainer(ContainerOrPropertyPtr, NullObj)
135       Иначе
137         Вызывает SetObjectPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), NullObj)
139       Записывает в Result значение NULL
143 Возвращает Result
```

<a id="sym-1245690"></a>

## FClassProperty::ImportText_Internal::__anon5f14484d0102

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 111 · function

```
bool FClassProperty::ImportText_Internal::__anon5f14484d0102(const UClass* Class)
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — []
112 Объявляет — const ULinkerPlaceholderClass* Placeholder = Cast<ULinkerPlaceholderClass>(Class);
113 Возвращает Placeholder && !Placeholder->IsMarkedResolved()
```

<a id="sym-1245691"></a>

## FClassProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 146 · function

```
FString FClassProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 146–161

```
148 Вызывает check(MetaClass)
149 Если (EnumHasAnyFlags(PropertyFlags, CPF_TObjectPtr))
151   Если (!EnumHasAnyFlags((EPropertyExportCPPFlags)CPPExportFlags, CPPF_NoTObjectPtr))
153     Возвращает FString::Printf(TEXT("TObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
156 Иначе
156   Если (EnumHasAnyFlags(PropertyFlags, CPF_UObjectWrapper))
158     Возвращает FString::Printf(TEXT("TSubclassOf<%s%s>"), MetaClass->GetPrefixCPP(), *MetaClass->GetName())
160 Возвращает FString::Printf(TEXT("%s%s*"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
```

<a id="sym-1245692"></a>

## FClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 163 · function

```
FString FClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 163–172

```
165 Если (PropertyFlags & CPF_TObjectPtr)
167   Записывает в ExtendedTypeText значение FString::Printf(TEXT("TObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
168   Возвращает TEXT("OBJECTPTR")
170 Записывает в ExtendedTypeText значение TEXT("UClass")
171 Возвращает TEXT("OBJECT")
```

<a id="sym-1245693"></a>

## FClassProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 174 · function

```
bool FClassProperty::SameType(const FProperty * Other) const
```

AST · строки 174–177

```
176 Возвращает Super::SameType(Other) && (MetaClass == ((FClassProperty*)Other)->MetaClass)
```

<a id="sym-1245694"></a>

## FClassProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 179 · function

```
bool FClassProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST с фрагментами · строки 179–203

```
181 Объявляет — TObjectPtr<UObject> ObjectA = GetObjectPtrPropertyValue(A);
182 Объявляет — TObjectPtr<UObject> ObjectB = B ? GetObjectPtrPropertyValue(B) : TObjectPtr<UObject>();
184 Ветка препроцессора — #if DO_CHECK && UE_WITH_REMOTE_OBJECT_HANDLE
186   Если (!(PortFlags & PPF_AvoidRemoteObjectMigration))
186     Операция — 
190 Вызывает checkf( (ObjectA == nullptr || ObjectA.IsA<UClass>()) && (ObjectB == nullptr || ObjectB.IsA<UClass>()), TEXT("FClassProperty::Identical - ObjectA: (Name: %s Path: %s Class: %s) ObjectB: (Name: %s Path: %s Class: %s)"), ObjectA ? *ObjectA->GetName() : TEXT("nullptr"), ObjectA ? *ObjectA->GetPathName() : TEXT("nullptr"), ObjectA ? *ObjectA->GetClass()->GetName() : TEXT("nullptr"), ObjectB ? *ObjectB->GetName() : TEXT("nullptr"), ObjectB ? *ObjectB->GetPathName() : TEXT("nullptr"), ObjectB ? *ObjectB->GetClass()->GetName() : TEXT("nullptr") )
202 Возвращает (ObjectA == ObjectB)
```

<a id="sym-1245695"></a>

## FClassProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyClass.cpp, строка 206 · function

```
void FClassProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 206–216

```
208 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
209 Если (MetaClass)
212   Объявляет — FNameBuilder ObjectPath;
213   Вызывает MetaClass->GetPathName(nullptr, ObjectPath)
214   Вызывает Builder.Update(ObjectPath.GetData(), ObjectPath.Len() * sizeof(ObjectPath.GetData()[0]))
```

<a id="sym-1245696"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 17 · function

```
IMPLEMENT_FIELD(FDelegateProperty)
```

Границы Ctags · строки 17–23

```
22 Пустое тело функции.
```

<a id="sym-1245697"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 25 · function

```
FDelegateProperty::FDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FDelegatePropertyParams & Prop)
```

AST · строки 25–29

```
26 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
28 Записывает в SignatureFunction значение Prop.SignatureFunctionFunc ? Prop.SignatureFunctionFunc(ETypeConstructPhase::Outer) : nullptr
```

<a id="sym-1245698"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 32 · function

```
FDelegateProperty::FDelegateProperty(UField * InField)
```

AST · строки 32–37

```
33 Инициализирует — : Super(InField)
35 Объявляет — UDelegateProperty* SourceProperty = CastChecked<UDelegateProperty>(InField);
36 Записывает в SignatureFunction значение SourceProperty->SignatureFunction
```

<a id="sym-1245699"></a>

## FDelegateProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 40 · function

```
void FDelegateProperty::PostDuplicate(const FField & InField)
```

AST · строки 40–45

```
42 Объявляет — const FDelegateProperty& Source = static_cast<const FDelegateProperty&>(InField);
43 Записывает в SignatureFunction значение Source.SignatureFunction
44 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245700"></a>

## FDelegateProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 47 · function

```
void FDelegateProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 47–68

```
49 Цикл — for( int32 i=0; i<ArrayDim; i++ )
51   Объявляет — FScriptDelegate& DestDelegate = ((FScriptDelegate*)Data)[i];
52   Объявляет — UObject* CurrentUObject = DestDelegate.GetUObject();
54   Если (CurrentUObject)
56     Объявляет — UObject *Template = NULL;
58     Если (DefaultData)
60       Объявляет — FScriptDelegate& DefaultDelegate = ((FScriptDelegate*)DefaultData)[i];
61       Записывает в Template значение DefaultDelegate.GetUObject()
64     Объявляет — UObject* NewUObject = InstanceGraph->InstancePropertyValue(Template, CurrentUObject, InOwner, EInstancePropertyValueFlags::AllowSelfReference | EInstancePropertyValueFlags::DoNotCreateNewInstance);
65     Вызывает DestDelegate.BindUFunction(NewUObject, DestDelegate.GetFunctionName())
```

<a id="sym-1245701"></a>

## FDelegateProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 70 · function

```
bool FDelegateProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 70–81

```
72 Объявляет — const FScriptDelegate* DA = (const FScriptDelegate*)NotNullGet(A);
73 Объявляет — const FScriptDelegate* DB = (const FScriptDelegate*)B;
75 Если (!DB)
77   Возвращает !DA->IsBound()
80 Возвращает *DA == *DB
```

<a id="sym-1245702"></a>

## FDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 84 · function

```
void FDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 84–87

```
86 Операция — Slot << *GetPropertyValuePtr(Value)
```

<a id="sym-1245703"></a>

## FDelegateProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 90 · function

```
bool FDelegateProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 90–94

```
93 Возвращает 1
```

<a id="sym-1245704"></a>

## FDelegateProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 97 · function

```
FString FDelegateProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 97–133

```
99 Вызывает check(SignatureFunction)
101 Объявляет — FString UnmangledFunctionName = SignatureFunction->GetName().LeftChop( FString( HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX ).Len() );
102 Объявляет — const bool bBlueprintCppBackend = (0 != (CPPExportFlags & EPropertyExportCPPFlags::CPPF_BlueprintCppBackend));
103 Объявляет — const bool bNative = SignatureFunction->IsNative();
104 Если (bBlueprintCppBackend && bNative)
106   Объявляет — UStruct* StructOwner = Cast<UStruct>(SignatureFunction->GetOuter());
107   Если (StructOwner)
109     Возвращает FString::Printf(TEXT("%s%s::F%s"), StructOwner->GetPrefixCPP(), *StructOwner->GetName(), *UnmangledFunctionName)
112 Иначе
114   Объявляет — const bool NonNativeClassOwner = (SignatureFunction->GetOwnerClass() && !SignatureFunction->GetOwnerClass()->HasAnyClassFlags(CLASS_Native));
115   Если (bBlueprintCppBackend && NonNativeClassOwner)
121     Записывает в UnmangledFunctionName значение UnicodeToCPPIdentifier(UnmangledFunctionName, false, TEXT(""))
123     Объявляет — const FString OwnerName = UnicodeToCPPIdentifier(SignatureFunction->GetOwnerClass()->GetName(), false, TEXT(""));
124     Объявляет — const FString NewUnmangledFunctionName = FString::Printf(TEXT("%s__%s"), *UnmangledFunctionName, *OwnerName);
125     Записывает в UnmangledFunctionName значение NewUnmangledFunctionName
127   Если (0 != (CPPExportFlags & EPropertyExportCPPFlags::CPPF_CustomTypeName))
129     Обновляет UnmangledFunctionName операцией += с TEXT("__SinglecastDelegate")
132 Возвращает FString("F") + UnmangledFunctionName
```

<a id="sym-1245705"></a>

## FDelegateProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 135 · function

```
void FDelegateProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 135–157

```
137 Объявляет — auto ExportDelegateAsText = [&ValueStr](FScriptDelegate* ScriptDelegate) { check(ScriptDelegate != NULL); bool bDelegateHasValue = ScriptDelegate->GetFunctionName() != NAME_None; ValueStr += FString::Printf(TEXT("%s.%s"), ScriptDelegate->GetUObject() != NULL ? *ScriptDelegate->GetUObject()->GetPathName() : TEXT("(null)"), *ScriptDelegate->GetFunctionName().ToString()); };
146 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
148   Объявляет — FScriptDelegate LocalScriptDelegate;
149   Вызывает GetValue_InContainer(PropertyValueOrContainer, &LocalScriptDelegate)
150   Вызывает ExportDelegateAsText(&LocalScriptDelegate)
152 Иначе
154   Объявляет — FScriptDelegate* ScriptDelegate = (FScriptDelegate*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType);
155   Вызывает ExportDelegateAsText(ScriptDelegate)
```

<a id="sym-1245706"></a>

## FDelegateProperty::ExportText_Internal::__anone0cc40320102

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 138 · function

```
FDelegateProperty::ExportText_Internal::__anone0cc40320102(FScriptDelegate* ScriptDelegate)
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [&ValueStr]
139 Вызывает check(ScriptDelegate != NULL)
140 Объявляет — bool bDelegateHasValue = ScriptDelegate->GetFunctionName() != NAME_None;
141 Обновляет ValueStr операцией += с FString::Printf(TEXT("%s.%s"), ScriptDelegate->GetUObject() != NULL ? *ScriptDelegate->GetUObject()->GetPathName() : TEXT("(null)"), *ScriptDelegate->GetFunctionName().ToString())
```

<a id="sym-1245707"></a>

## FDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 159 · function

```
const TCHAR * FDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 159–175

```
161 Объявляет — const TCHAR* Result = nullptr;
162 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
164   Объявляет — FScriptDelegate LocalScriptDelegate;
165   Записывает в Result значение DelegatePropertyTools::ImportDelegateFromText(*(FScriptDelegate*)&LocalScriptDelegate, SignatureFunction, Buffer, Parent, ErrorText)
166   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, LocalScriptDelegate)
168 Иначе
170   Объявляет — void* PropertyValue = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
171   Записывает в Result значение DelegatePropertyTools::ImportDelegateFromText(*(FScriptDelegate*)PropertyValue, SignatureFunction, Buffer, Parent, ErrorText)
174 Возвращает Result
```

<a id="sym-1245708"></a>

## FDelegateProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 177 · function

```
void FDelegateProperty::Serialize(FArchive & Ar)
```

AST · строки 177–191

```
179 Вызывает Super::Serialize( Ar )
180 Операция — Ar << SignatureFunction
182 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
183   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
185     Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
187       Вызывает PlaceholderFunc->AddReferencingProperty(this)
```

<a id="sym-1245709"></a>

## FDelegateProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 193 · function

```
void FDelegateProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST с фрагментами · строки 193–202

```
195 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
196   Если (SignatureFunction && !SignatureFunction->IsA<ULinkerPlaceholderFunction>())
196     Операция — 
199 Вызывает Collector.AddReferencedObject(SignatureFunction)
201 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1245710"></a>

## FDelegateProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 204 · function

```
bool FDelegateProperty::SameType(const FProperty * Other) const
```

AST · строки 204–207

```
206 Возвращает Super::SameType(Other) && (SignatureFunction == ((FDelegateProperty*)Other)->SignatureFunction)
```

<a id="sym-1245711"></a>

## FDelegateProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyDelegate.cpp, строка 210 · function

```
void FDelegateProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 210–221

```
212 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
213 Если (SignatureFunction)
218   Объявляет — const FIoHash& FunctionSchemaHash = SignatureFunction->GetSchemaHash(bSkipEditorOnly);
219   Вызывает Builder.Update(&FunctionSchemaHash, sizeof(FunctionSchemaHash))
```

<a id="sym-1245712"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyDouble.cpp, строка 12 · function

```
FDoubleProperty::FDoubleProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 12–16

```
13 Инициализирует — : Super(InOwner, InName)
15 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245713"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyDouble.cpp, строка 18 · function

```
FDoubleProperty::FDoubleProperty(FFieldVariant InOwner,const UECodeGen_Private::FDoublePropertyParams & Prop)
```

AST · строки 18–22

```
19 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
21 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245714"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyDouble.cpp, строка 25 · function

```
FDoubleProperty::FDoubleProperty(UField * InField)
```

AST · строки 25–29

```
26 Инициализирует — : Super(InField)
28 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245715"></a>

## FDoubleProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyDouble.cpp, строка 32 · function

```
bool FDoubleProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 32–35

```
34 Возвращает UE::PreciseFPEqual(*static_cast<const double*>(NotNullGet(A)), B ? *static_cast<const double*>(B) : 0.0)
```

<a id="sym-1245716"></a>

## FDoubleProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyDouble.cpp, строка 37 · function

```
uint32 FDoubleProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 37–40

```
39 Возвращает UE::PreciseFPHash(*static_cast<const double*>(Src))
```

<a id="sym-1245717"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyFloat.cpp, строка 12 · function

```
FFloatProperty::FFloatProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 12–16

```
13 Инициализирует — : Super(InOwner, InName)
15 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245718"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyFloat.cpp, строка 18 · function

```
FFloatProperty::FFloatProperty(FFieldVariant InOwner,const UECodeGen_Private::FFloatPropertyParams & Prop)
```

AST · строки 18–22

```
19 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
21 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1245719"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyFloat.cpp, строка 25 · function

```
FFloatProperty::FFloatProperty(UField * InField)
```

AST · строки 25–28

```
26 Инициализирует — : Super(InField)
27 Пустое тело функции.
```

<a id="sym-1245720"></a>

## FFloatProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyFloat.cpp, строка 31 · function

```
bool FFloatProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 31–34

```
33 Возвращает UE::PreciseFPEqual(*static_cast<const float*>(NotNullGet(A)), B ? *static_cast<const float*>(B) : 0.0f)
```

<a id="sym-1245721"></a>

## FFloatProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyFloat.cpp, строка 36 · function

```
uint32 FFloatProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 36–39

```
38 Возвращает UE::PreciseFPHash(*static_cast<const float*>(Src))
```

<a id="sym-1245722"></a>

## SkipWhitespace

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 24 · function

```
void SkipWhitespace(const TCHAR * & Str)
```

AST · строки 24–30

```
26 Цикл с условием — while(FChar::IsWhitespace(*Str))
28   Операция — Str++
```

<a id="sym-1245723"></a>

## AreInstancedObjectsIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 32 · function

```
bool AreInstancedObjectsIdentical(UObject * ObjectA,UObject * ObjectB,uint32 PortFlags)
```

AST · строки 32–90

```
34 Вызывает check(ObjectA && ObjectB)
35 Объявляет — bool Result = true;
38 Операция — struct FRecursionCheck { UObject* ObjectA; UObject* ObjectB; uint32 PortFlags; bool operator==(const FRecursionCheck& Other) const { return ObjectA == Other.ObjectA && ObjectB == Other.ObjectB && PortFlags == Other.PortFlags; } }
49 Объявляет — static thread_local TArray<FRecursionCheck> RecursionCheck;
50 Объявляет — FRecursionCheck Test;
51 Записывает в Test.ObjectA значение ObjectA
52 Записывает в Test.ObjectB значение ObjectB
53 Записывает в Test.PortFlags значение PortFlags
54 Если (!RecursionCheck.Contains(Test))
56   Вызывает RecursionCheck.Push(Test)
57   Цикл — for ( FProperty* Prop = ObjectA->GetClass()->PropertyLink; Prop && Result; Prop = Prop->PropertyLinkNext )
61     Объявляет — bool bConsiderProperty;
62     Если ( (PortFlags&PPF_Copy) == 0 )
64       Записывает в bConsiderProperty значение Prop->ShouldDuplicateValue()
66     Иначе
68       Записывает в bConsiderProperty значение (Prop->PropertyFlags&CPF_Edit) != 0
71     Если ( bConsiderProperty )
73       Цикл — for ( int32 i = 0; i < Prop->ArrayDim && Result; i++ )
75         Если ( !Prop->Identical_InContainer(ObjectA, ObjectB, i, PortFlags) )
77           Записывает в Result значение false
82   Если (Result)
85     Записывает в Result значение ObjectA->AreNativePropertiesIdenticalTo( ObjectB )
87   Вызывает RecursionCheck.Pop()
89 Возвращает Result
```

<a id="sym-1245724"></a>

## AreInstancedObjectsIdentical::FRecursionCheck::operator ==

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 44 · function

```
bool AreInstancedObjectsIdentical::FRecursionCheck::operator ==(const FRecursionCheck & Other) const
```

AST · строки 44–47

```
46 Возвращает ObjectA == Other.ObjectA && ObjectB == Other.ObjectB && PortFlags == Other.PortFlags
```

<a id="sym-1245725"></a>

## FDeltaIndexHelper::SerializeNext

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 92 · function

```
bool FDeltaIndexHelper::SerializeNext(FArchive & Ar,int32 & Index)
```

AST · строки 92–112

```
94 Вызывает NET_CHECKSUM(Ar)
95 Если (Ar.IsSaving())
97   Объявляет — uint32 Delta = Index - LastIndex;
98   Вызывает Ar.SerializeIntPacked(Delta)
99   Записывает в LastIndex значение Index
100   Записывает в LastIndexFull значение Index
102 Иначе
104   Объявляет — uint32 Delta = 0;
105   Вызывает Ar.SerializeIntPacked(Delta)
106   Записывает в Index значение (Delta == 0 ? INDEX_NONE : LastIndex + Delta)
107   Записывает в LastIndex значение Index
108   Записывает в LastIndexFull значение Index
111 Возвращает (Index != INDEX_NONE && !Ar.IsError())
```

<a id="sym-1245726"></a>

## FDeltaIndexHelper::SerializeNext

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 114 · function

```
void FDeltaIndexHelper::SerializeNext(FArchive & OutBunch,FArchive & OutFull,int32 Index)
```

AST · строки 114–127

```
116 Вызывает NET_CHECKSUM(OutBunch)
117 Вызывает NET_CHECKSUM(OutFull)
120 Объявляет — uint32 DeltaFull = Index - LastIndexFull;
121 Вызывает OutFull.SerializeIntPacked(DeltaFull)
122 Записывает в LastIndexFull значение Index
125 Объявляет — uint32 Delta = Index - LastIndex;
126 Вызывает OutBunch.SerializeIntPacked(Delta)
```

<a id="sym-1245727"></a>

## FDeltaIndexHelper::SerializeEarlyEnd

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 129 · function

```
void FDeltaIndexHelper::SerializeEarlyEnd(FArchive & Ar)
```

AST · строки 129–135

```
131 Вызывает NET_CHECKSUM(Ar)
133 Объявляет — uint32 End = 0;
134 Вызывает Ar.SerializeIntPacked(End)
```

<a id="sym-1245728"></a>

## DelegatePropertyTools::ImportDelegateFromText

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 137 · function

```
const TCHAR * DelegatePropertyTools::ImportDelegateFromText(FScriptDelegate & Delegate,const UFunction * SignatureFunction,const TCHAR * Buffer,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 137–288

```
139 Вызывает SkipWhitespace(Buffer)
141 Вызывает Delegate.Unbind()
144 Цикл с условием — while (*Buffer == TEXT('('))
146   Операция — ++Buffer
150 Объявляет — const TCHAR* DelegatePathEnd = FAsciiSet::FindFirstOrEnd(Buffer, ",)");
151 Объявляет — const TCHAR* NameEnd = FAsciiSet::FindLastOrEnd(Buffer, ".");
153 Если (NameEnd > DelegatePathEnd || *NameEnd != TEXT('.'))
156   Возвращает nullptr
159 Объявляет — FStringView ObjNameView(Buffer, UE_PTRDIFF_TO_INT32(NameEnd - Buffer));
160 Обновляет Buffer операцией += с ObjNameView.Len()
163 Объявляет — bool bIsNullClass = *Buffer == TCHAR(')') && ObjNameView == TEXT("null");
164 Если (bIsNullClass)
166   Операция — ++Buffer
170 Объявляет — FStringView FuncNameView;
171 Объявляет — UClass* Cls = nullptr;
172 Объявляет — UObject* Object = nullptr;
173 Если (*Buffer == TCHAR('.'))
175   Операция — ++Buffer
176   Объявляет — const TCHAR* FuncNameEnd = FAsciiSet::FindFirstOrEnd(Buffer, "),");
177   Записывает в FuncNameView значение FStringView(Buffer, UE_PTRDIFF_TO_INT32(FuncNameEnd - Buffer))
178   Обновляет Buffer операцией += с FuncNameView.Len()
180 Иначе
186   Если (Parent == nullptr)
188     Объявляет — FString DelegateString = Delegate.GetFunctionName().ToString();
189     Объявляет — FString SignatureFunctionString = GetNameSafe(SignatureFunction);
190     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Cannot import unqualified delegate name; no object to search. Delegate=%s SignatureFunction=%s"), *DelegateString, *SignatureFunctionString)
192     Возвращает nullptr
196   Если (!Parent->HasAnyFlags(RF_ClassDefaultObject) && Parent->GetOuter() && Parent->GetOuter()->HasAnyFlags(RF_ClassDefaultObject))
198     Записывает в Object значение Parent->GetOuter()
200   Иначе
202     Записывает в Object значение Parent
205   Записывает в Cls значение Object->GetClass()
206   Записывает в FuncNameView значение ObjNameView
209 Если (bIsNullClass)
211   Объявляет — FName ParsedName(FuncNameView);
212   Если (ParsedName == NAME_None)
215     Возвращает Buffer
218   Объявляет — FString DelegateString = Delegate.GetFunctionName().ToString();
219   Объявляет — FString SignatureFunctionString = GetNameSafe(SignatureFunction);
220   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Cannot import delegate with function name %.*s but null class. Delegate=%s SignatureFunction=%s"), FuncNameView.Len(), FuncNameView.GetData(), *DelegateString, *SignatureFunctionString)
222   Возвращает nullptr
225 Если (!Cls)
227   Записывает в Cls значение UClass::TryFindTypeSlow<UClass>(ObjNameView)
228   Если (Cls)
230     Записывает в Object значение Cls->GetDefaultObject()
232   Иначе
235     Объявляет — UObject* OuterToCheck = Parent;
236     Цикл с условием — while (Object == nullptr && OuterToCheck)
238       Записывает в Object значение StaticFindObject(UObject::StaticClass(), OuterToCheck, ObjNameView)
239       Записывает в OuterToCheck значение OuterToCheck->GetOuter()
242     Если (!Object)
244       Записывает в Object значение StaticFindFirstObject(UObject::StaticClass(), ObjNameView, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)
245       Если (!Object)
247         Вызывает ErrorText->Logf(ELogVerbosity::Warning,TEXT("Unable to find object %.*s for delegate"), ObjNameView.Len(), ObjNameView.GetData())
248         Возвращает nullptr
251     Записывает в Cls значение Object->GetClass()
256 Объявляет — UFunction* Func = FindUField<UFunction>( Cls, *FString(FuncNameView) );
257 Если (!Func)
259   Вызывает ErrorText->Logf(ELogVerbosity::Warning,TEXT("Unable to find function %.*s in object %.*s for delegate (found class: %s)"),FuncNameView.Len(),FuncNameView.GetData(),ObjNameView.Len(),ObjNameView.GetData(),*GetNameSafe(Cls))
260   Возвращает nullptr
264 Вызывает check(SignatureFunction != nullptr && "Invalid delegate property")
267 Если (Func->NumParms != SignatureFunction->NumParms)
269   Вызывает ErrorText->Logf(ELogVerbosity::Warning,TEXT("Function %s does not match number of params with delegate signature %s"),*Func->GetName(), *SignatureFunction->GetName())
270   Возвращает nullptr
273 Объявляет — int32 Count=0;
274 Цикл — for( TFieldIterator<FProperty> It1(Func),It2(SignatureFunction); Count<SignatureFunction->NumParms; ++It1,++It2,++Count )
276   Если ( It1->GetClass()!=It2->GetClass() || (It1->PropertyFlags&CPF_OutParm)!=(It2->PropertyFlags&CPF_OutParm) )
278     Вызывает ErrorText->Logf(ELogVerbosity::Warning,TEXT("Function %s does not match param types with delegate signature %s"), *Func->GetName(), *SignatureFunction->GetName())
279     Возвращает nullptr
285 Вызывает Delegate.BindUFunction(Object, Func->GetFName())
287 Возвращает Buffer
```

<a id="sym-1245729"></a>

## UE::FindObjectByTypePath

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 293 · function

```
UObject * UE::FindObjectByTypePath(UClass * Class,FPropertyTypeName TypePath)
```

AST · строки 293–325

```
295 Если (const FName Name = TypePath.GetName(); !Name.IsNone())
297   Объявляет — TStringBuilder<256> Path;
298   Если (int32 ParamCount = TypePath.GetParameterCount())
300     Операция — Path << TypePath.GetParameterName(0) << TEXT('.')
301     Цикл — for (int32 OuterIndex = 1; OuterIndex < ParamCount; ++OuterIndex)
303       Операция — Path << TypePath.GetParameterName(OuterIndex) << (OuterIndex == 1 ? TEXT(':') : TEXT('.'))
307   Объявляет — const int32 NameIndex = Path.Len();
308   Операция — Path << Name
310   Если (NameIndex)
312     Если (UObject* Object = StaticFindObject(Class, (UObject*)nullptr, *Path))
314       Возвращает Object
318   Если (UObject* Object = StaticFindFirstObject(Class, *Path + NameIndex, EFindFirstObjectOptions::NativeFirst))
320     Вызывает UE_CLOGFMT(NameIndex, LogProperty, Warning, "{Class} '{Path}' was found by its short name but not its path.", Class->GetFName(), Path)
321     Возвращает Object
324 Возвращает nullptr
```

<a id="sym-1245730"></a>

## UE::FindOriginalTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 328 · function

```
const FString * UE::FindOriginalTypeName(const UField * Field)
```

AST · строки 328–331

```
330 Возвращает Field ? Field->FindMetaData(NAME_OriginalType) : nullptr
```

<a id="sym-1245731"></a>

## UE::FindOriginalTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 333 · function

```
const FString * UE::FindOriginalTypeName(const FProperty * Property)
```

AST · строки 333–367

```
336 Если (const FString* OriginalType = Property->FindMetaData(NAME_OriginalType))
338   Возвращает OriginalType
342 Цикл — for (FField* OwnerField = Property->Owner.ToField(); OwnerField; OwnerField = OwnerField->Owner.ToField())
344   Если (const FString* OriginalType = OwnerField->FindMetaData(NAME_OriginalType))
346     Возвращает OriginalType
350 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
352   Возвращает FindOriginalTypeName(StructProperty->Struct)
354 Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
356   Возвращает FindOriginalTypeName(ClassProperty->PropertyClass)
358 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
360   Возвращает FindOriginalTypeName(EnumProperty->GetEnum())
362 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
364   Возвращает FindOriginalTypeName(ByteProperty->Enum)
366 Возвращает nullptr
```

<a id="sym-1245732"></a>

## UE::FindOriginalType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 369 · function

```
FPropertyTypeName UE::FindOriginalType(const UField * Field)
```

AST · строки 369–379

```
371 Если (const FString* OriginalType = FindOriginalTypeName(Field))
373   Если (UE::FPropertyTypeNameBuilder Type; Type.TryParse(*OriginalType))
375     Возвращает Type.Build()
378 Возвращает {}
```

<a id="sym-1245733"></a>

## UE::FindOriginalType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 381 · function

```
FPropertyTypeName UE::FindOriginalType(const FProperty * Property)
```

AST · строки 381–391

```
383 Если (const FString* OriginalType = FindOriginalTypeName(Property))
385   Если (UE::FPropertyTypeNameBuilder Type; Type.TryParse(*OriginalType))
387     Возвращает Type.Build()
390 Возвращает {}
```

<a id="sym-1245734"></a>

## UE::BuildCoreRedirectObjectName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 394 · function

```
FCoreRedirectObjectName UE::BuildCoreRedirectObjectName(FPropertyTypeName TypeName)
```

AST · строки 394–417

```
396 Объявляет — FName OuterName;
397 Если (const int32 OuterCount = TypeName.GetParameterCount() - 1; OuterCount <= 1)
399   Записывает в OuterName значение TypeName.GetParameterName(1)
401 Иначе
403   Объявляет — TStringBuilder<256> OuterChain;
404   Цикл — for (int32 OuterIndex = 0; OuterIndex < OuterCount; ++OuterIndex)
406     Операция — OuterChain << TypeName.GetParameterName(OuterIndex + 1) << (OuterIndex == 0 ? TEXT(':') : TEXT('.'))
408   Вызывает OuterChain.RemoveSuffix(1)
409   Записывает в OuterName значение FName(OuterChain)
412 Объявляет — const FName ObjectName = TypeName.GetName();
413 Объявляет — const FName PackageName = TypeName.GetParameterName(0);
414 Вызывает checkfSlow(PackageName.IsNone() || String::FindFirstChar(WriteToString<256>(PackageName), TEXT('/')) != INDEX_NONE, TEXT("PropertyTypeName with an outer name but not a package name is not supported yet."))
416 Возвращает FCoreRedirectObjectName(ObjectName, OuterName, PackageName)
```

<a id="sym-1245735"></a>

## UE::BuildPropertyName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 419 · function

```
void UE::BuildPropertyName(const FCoreRedirectObjectName & Redirect,FPropertyTypeNameBuilder & Builder)
```

AST · строки 419–439

```
421 Вызывает Builder.AddName(Redirect.ObjectName)
422 Если (!Redirect.PackageName.IsNone() || !Redirect.OuterName.IsNone())
424   Вызывает Builder.BeginParameters()
425   Если (!Redirect.PackageName.IsNone())
427     Вызывает Builder.AddName(Redirect.PackageName)
429   Если (!Redirect.OuterName.IsNone())
431     Объявляет — TStringBuilder<256> OuterChain(InPlace, Redirect.OuterName);
432     Вызывает String::ParseTokensMultiple(OuterChain, {TEXT('.'), TEXT(':')}, [&Builder](FStringView Token) { Builder.AddName(FName(Token)); })
437   Вызывает Builder.EndParameters()
```

<a id="sym-1245736"></a>

## UE::BuildPropertyName::__anon4a5982770102

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 433 · function

```
UE::BuildPropertyName::__anon4a5982770102(FStringView Token)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [&Builder]
434 Вызывает Builder.AddName(FName(Token))
```

<a id="sym-1245737"></a>

## UE::TFindRedirectForPropertyTraits::GetField

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 447 · function

```
const UField * UE::TFindRedirectForPropertyTraits::GetField(const FStructProperty * Property)
```

AST · строки 447–447

```
447 Возвращает Property->Struct
```

<a id="sym-1245738"></a>

## UE::TFindRedirectForPropertyTraits::GetFlags

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 448 · function

```
ECoreRedirectFlags UE::TFindRedirectForPropertyTraits::GetFlags()
```

AST · строки 448–448

```
448 Возвращает ECoreRedirectFlags::Type_Struct
```

<a id="sym-1245739"></a>

## UE::TFindRedirectForPropertyTraits::GetField

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 454 · function

```
const UField * UE::TFindRedirectForPropertyTraits::GetField(const FByteProperty * Property)
```

AST · строки 454–454

```
454 Возвращает Property->Enum
```

<a id="sym-1245740"></a>

## UE::TFindRedirectForPropertyTraits::GetFlags

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 455 · function

```
ECoreRedirectFlags UE::TFindRedirectForPropertyTraits::GetFlags()
```

AST · строки 455–455

```
455 Возвращает ECoreRedirectFlags::Type_Enum
```

<a id="sym-1245741"></a>

## UE::TFindRedirectForPropertyTraits::GetField

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 461 · function

```
const UField * UE::TFindRedirectForPropertyTraits::GetField(const FEnumProperty * Property)
```

Возвращает результат Property->GetEnum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает Property->GetEnum()
```

<a id="sym-1245742"></a>

## UE::TFindRedirectForPropertyTraits::GetFlags

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 462 · function

```
ECoreRedirectFlags UE::TFindRedirectForPropertyTraits::GetFlags()
```

AST · строки 462–462

```
462 Возвращает ECoreRedirectFlags::Type_Enum
```

<a id="sym-1245743"></a>

## UE::FindRedirectForProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 466 · function

```
bool UE::FindRedirectForProperty(FPropertyTypeName OldType,FPropertyTypeNameBuilder & NewType,const PropertyType * Property)
```

AST · строки 466–517

```
468 Операция — using FTraits = TFindRedirectForPropertyTraits<PropertyType>;
469 Объявляет — const UField* Field = Property ? FTraits::GetField(Property) : nullptr;
473 Объявляет — const FCoreRedirectObjectName OldNameRedirect = BuildCoreRedirectObjectName(OldType);
474 Если (Field && Field->GetFName() == OldNameRedirect.ObjectName)
476   Возвращает false
480 Объявляет — FCoreRedirectObjectName NewNameRedirect = FCoreRedirects::GetRedirectedName(FTraits::GetFlags(), OldNameRedirect, Field ? ECoreRedirectMatchFlags::AllowPartialMatch : ECoreRedirectMatchFlags::None);
482 Если (NewNameRedirect == OldNameRedirect)
484   Возвращает false
489 Если (Field)
491   Объявляет — FName FieldName = Field->GetFName();
493   Ветка препроцессора — #if WITH_EDITORONLY_DATA
495     Если (const FPropertyTypeName OriginalType = FindOriginalType(Property); !OriginalType.IsEmpty())
497       Записывает в FieldName значение OriginalType.GetName()
498       Если (FieldName == OldNameRedirect.ObjectName)
500         Возвращает false
505   Если (FieldName != NewNameRedirect.ObjectName)
507     Записывает в NewNameRedirect значение FCoreRedirects::GetRedirectedName(FTraits::GetFlags(), OldNameRedirect, ECoreRedirectMatchFlags::None)
508     Если (OldNameRedirect == NewNameRedirect)
510       Возвращает false
515 Вызывает BuildPropertyName(NewNameRedirect, NewType)
516 Возвращает true
```

<a id="sym-1245744"></a>

## UE::BuildNewNameForPropertyType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 519 · function

```
void UE::BuildNewNameForPropertyType(FPropertyTypeName OldTypeName,FPropertyTypeNameBuilder & NewTypeName,const FProperty * Property,bool & bHasRedirect)
```

AST · строки 519–604

```
521 Объявляет — const FName OldName = OldTypeName.GetName();
522 Вызывает NewTypeName.AddName(OldName)
524 Объявляет — const int32 OldParamCount = OldTypeName.GetParameterCount();
525 Если (OldParamCount == 0)
527   Завершает вызов без значения
530 Объявляет — int32 OldParamIndex = 0;
531 Вызывает NewTypeName.BeginParameters()
533 Если (const EName* OldEName = OldName.ToEName(); OldEName && OldName.GetNumber() == NAME_NO_NUMBER_INTERNAL)
535   Выбор ветви — switch (*OldEName)
537     Ветка NAME_StructProperty
539       Если (FindRedirectForProperty(OldTypeName.GetParameter(OldParamIndex), NewTypeName, CastField<FStructProperty>(Property)))
541         Операция — ++OldParamIndex
542         Записывает в bHasRedirect значение true
544       Выходит из ближайшего цикла или switch — break;
546     Ветка NAME_ByteProperty
548       Если (FindRedirectForProperty(OldTypeName.GetParameter(OldParamIndex), NewTypeName, CastField<FByteProperty>(Property)))
550         Операция — ++OldParamIndex
551         Записывает в bHasRedirect значение true
553       Выходит из ближайшего цикла или switch — break;
555     Ветка NAME_EnumProperty
557       Если (FindRedirectForProperty(OldTypeName.GetParameter(OldParamIndex), NewTypeName, CastField<FEnumProperty>(Property)))
559         Операция — ++OldParamIndex
560         Записывает в bHasRedirect значение true
562       Выходит из ближайшего цикла или switch — break;
564     Ветка NAME_ArrayProperty
566       Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
567       Объявляет — const FProperty* Inner = ArrayProperty ? ArrayProperty->Inner : nullptr;
568       Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex++), NewTypeName, Inner, bHasRedirect)
569       Выходит из ближайшего цикла или switch — break;
571     Ветка NAME_OptionalProperty
573       Объявляет — const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property);
574       Объявляет — const FProperty* Value = OptionalProperty ? OptionalProperty->GetValueProperty() : nullptr;
575       Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex++), NewTypeName, Value, bHasRedirect)
576       Выходит из ближайшего цикла или switch — break;
578     Ветка NAME_SetProperty
580       Объявляет — const FSetProperty* SetProperty = CastField<FSetProperty>(Property);
581       Объявляет — const FProperty* Element = SetProperty ? SetProperty->ElementProp : nullptr;
582       Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex++), NewTypeName, Element, bHasRedirect)
583       Выходит из ближайшего цикла или switch — break;
585     Ветка NAME_MapProperty
587       Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(Property);
588       Объявляет — const FProperty* Key = MapProperty ? MapProperty->KeyProp : nullptr;
589       Объявляет — const FProperty* Value = MapProperty ? MapProperty->ValueProp : nullptr;
590       Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex++), NewTypeName, Key, bHasRedirect)
591       Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex++), NewTypeName, Value, bHasRedirect)
592       Выходит из ближайшего цикла или switch — break;
594     Ветка default
595       Выходит из ближайшего цикла или switch — break;
599 Цикл — for (; OldParamIndex < OldParamCount; ++OldParamIndex)
601   Вызывает BuildNewNameForPropertyType(OldTypeName.GetParameter(OldParamIndex), NewTypeName, nullptr, bHasRedirect)
603 Вызывает NewTypeName.EndParameters()
```

<a id="sym-1245745"></a>

## UE::ApplyRedirectsToPropertyType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.cpp, строка 606 · function

```
FPropertyTypeName UE::ApplyRedirectsToPropertyType(FPropertyTypeName OldTypeName,const FProperty * Property)
```

AST · строки 606–612

```
608 Объявляет — bool bHasRedirect = false;
609 Объявляет — FPropertyTypeNameBuilder NewTypeName;
610 Вызывает BuildNewNameForPropertyType(OldTypeName, NewTypeName, Property, bHasRedirect)
611 Возвращает bHasRedirect ? NewTypeName.Build() : FPropertyTypeName()
```

<a id="sym-1245746"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEnum,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1245747"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogProperty,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1245748"></a>

## SkipWhitespace

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 35 · prototype

```
void SkipWhitespace(const TCHAR * & Str)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245722)

Комментарий исходника

```
Advances the character pointer past any spaces or tabs.

@param	Str		the buffer to remove whitespace from
```

<a id="sym-1245749"></a>

## AreInstancedObjectsIdentical

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 47 · prototype

```
bool AreInstancedObjectsIdentical(UObject * ObjectA,UObject * ObjectB,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245723)

Комментарий исходника

```
Determine whether the editable properties of CompA and CompB are identical. Used
to determine whether the instanced object has been modified in the editor.

@param	ObjectA		the first Instanced Object to compare
@param	ObjectB		the second Instanced Object to compare
@param	PortFlags	flags for modifying the criteria used for determining whether the components are identical

@return	true if the values of all of the editable properties of CompA match the values in CompB
```

<a id="sym-1245750"></a>

## FDeltaIndexHelper::FDeltaIndexHelper

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 55 · prototype

```
FDeltaIndexHelper::FDeltaIndexHelper()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1245751"></a>

## FDeltaIndexHelper::SerializeNext

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 58 · prototype

```
bool FDeltaIndexHelper::SerializeNext(FArchive & Ar,int32 & Index)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245725)

Комментарий исходника

```
Serialize Index as delta from previous index. Return false if we should stop
```

<a id="sym-1245752"></a>

## FDeltaIndexHelper::SerializeNext

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 61 · prototype

```
void FDeltaIndexHelper::SerializeNext(FArchive & OutBunch,FArchive & OutFull,int32 Index)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245726)

Комментарий исходника

```
Helper for NetSerializeItemDelta which has full/partial/old archives. Wont auto-advance LastIndex, must call Increment after this
```

<a id="sym-1245753"></a>

## FDeltaIndexHelper::Increment

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 64 · function

```
void FDeltaIndexHelper::Increment(int32 NewIndex)
```

Выполняет присваивание LastIndex из NewIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в LastIndex значение NewIndex
```

<a id="sym-1245754"></a>

## FDeltaIndexHelper::SerializeEarlyEnd

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 70 · prototype

```
void FDeltaIndexHelper::SerializeEarlyEnd(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245727)

Комментарий исходника

```
Serialize early end (0)
```

<a id="sym-1245755"></a>

## DelegatePropertyTools::ImportDelegateFromText

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 89 · prototype

```
const TCHAR * DelegatePropertyTools::ImportDelegateFromText(FScriptDelegate & Delegate,const UFunction * SignatureFunction,const TCHAR * Buffer,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245728)

Комментарий исходника

```
Imports a single-cast delegate as "object.function", or "function" (self is object) from a text buffer

@param	Delegate			The delegate to import data into
@param	SignatureFunction	The delegate property's signature function, used to validate parameters and such
@param	Buffer				The text buffer to import from
@param	Parent				The property object's parent object
@param	ErrorText			Output device for emitting errors and warnings

@return	The adjusted text buffer pointer on success, or NULL on failure
```

<a id="sym-1245756"></a>

## UE::FindObjectByTypePath

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 95 · prototype

```
UObject * UE::FindObjectByTypePath(UClass * Class,FPropertyTypeName TypePath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245729)

<a id="sym-1245757"></a>

## UE::FindObjectByTypePath

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 98 · function

```
T * UE::FindObjectByTypePath(FPropertyTypeName TypePath)
```

AST · строки 98–101

```
100 Возвращает (T*)FindObjectByTypePath(T::StaticClass(), TypePath)
```

<a id="sym-1245758"></a>

## UE::FindOriginalTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 105 · prototype

```
const FString * UE::FindOriginalTypeName(const UField * Field)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245730)

<a id="sym-1245759"></a>

## UE::FindOriginalTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 106 · prototype

```
const FString * UE::FindOriginalTypeName(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245731)

<a id="sym-1245760"></a>

## UE::FindOriginalType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 107 · prototype

```
FPropertyTypeName UE::FindOriginalType(const UField * Field)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245732)

<a id="sym-1245761"></a>

## UE::FindOriginalType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 108 · prototype

```
FPropertyTypeName UE::FindOriginalType(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245733)

<a id="sym-1245762"></a>

## UE::ApplyRedirectsToPropertyType

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 121 · prototype

```
FPropertyTypeName UE::ApplyRedirectsToPropertyType(FPropertyTypeName OldTypeName,const FProperty * Property=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245745)

Комментарий исходника

```
Applies core redirects to type names and paths within the property type.

Allows partial matches only when a property is given and matches the layout of the type name.
Example: StructProperty(OldName) will not have an OldName redirect applied if Property is an FIntProperty.

@param OldTypeName   The type name to apply core redirects to.
@param Property      Optional. The property that the type name might correspond to.
@return The new type name, if redirects were applied, otherwise an empty type name.
```

<a id="sym-1245763"></a>

## UE::FSerializedPropertyPathScope::FSerializedPropertyPathScope

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 129 · function

```
UE::FSerializedPropertyPathScope::FSerializedPropertyPathScope(FUObjectSerializeContext * InContext,const FPropertyPathNameSegment & InSegment)
```

AST · строки 129–138

```
131 Ветка препроцессора — #if WITH_EDITORONLY_DATA
132   Если (InContext->bTrackSerializedPropertyPath)
134     Записывает в Context значение InContext
135     Вызывает Context->SerializedPropertyPath.Push(InSegment)
```

<a id="sym-1245764"></a>

## UE::FSerializedPropertyPathScope::~FSerializedPropertyPathScope

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 140 · function

```
UE::FSerializedPropertyPathScope::~FSerializedPropertyPathScope()
```

AST · строки 140–148

```
142 Ветка препроцессора — #if WITH_EDITORONLY_DATA
143   Если (Context)
145     Вызывает Context->SerializedPropertyPath.Pop()
```

<a id="sym-1245765"></a>

## UE::FSerializedPropertyPathScope::FSerializedPropertyPathScope

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 150 · prototype

```
UE::FSerializedPropertyPathScope::FSerializedPropertyPathScope(const FSerializedPropertyPathScope &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1245766"></a>

## UE::FSerializedPropertyPathScope::operator =

Source/Runtime/CoreUObject/Private/UObject/PropertyHelper.h, строка 151 · prototype

```
FSerializedPropertyPathScope & UE::FSerializedPropertyPathScope::operator =(const FSerializedPropertyPathScope &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1245767"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyInt.cpp, строка 11 · function

```
FIntProperty::FIntProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1245768"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyInt.cpp, строка 16 · function

```
FIntProperty::FIntProperty(FFieldVariant InOwner,const UECodeGen_Private::FIntPropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1245769"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyInt.cpp, строка 22 · function

```
FIntProperty::FIntProperty(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1245770"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt16.cpp, строка 11 · function

```
FInt16Property::FInt16Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1245771"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt16.cpp, строка 16 · function

```
FInt16Property::FInt16Property(FFieldVariant InOwner,const UECodeGen_Private::FInt16PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1245772"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt16.cpp, строка 22 · function

```
FInt16Property::FInt16Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1245773"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt64.cpp, строка 11 · function

```
FInt64Property::FInt64Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1245774"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt64.cpp, строка 16 · function

```
FInt64Property::FInt64Property(FFieldVariant InOwner,const UECodeGen_Private::FInt64PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1245775"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt64.cpp, строка 22 · function

```
FInt64Property::FInt64Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1245776"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt8.cpp, строка 11 · function

```
FInt8Property::FInt8Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1245777"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt8.cpp, строка 16 · function

```
FInt8Property::FInt8Property(FFieldVariant InOwner,const UECodeGen_Private::FInt8PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1245778"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Private/UObject/PropertyInt8.cpp, строка 22 · function

```
FInt8Property::FInt8Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1245779"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 19 · function

```
IMPLEMENT_FIELD(FInterfaceProperty)
```

Границы Ctags · строки 19–25

```
24 Пустое тело функции.
```

<a id="sym-1245780"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 27 · function

```
FInterfaceProperty::FInterfaceProperty(FFieldVariant InOwner,const UECodeGen_Private::FInterfacePropertyParams & Prop)
```

AST · строки 27–32

```
28 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
30 Обновляет this->PropertyFlags операцией &= с (~CPF_InterfaceClearMask)
31 Записывает в this->InterfaceClass значение Prop.InterfaceClassFunc ? Prop.InterfaceClassFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1245781"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 35 · function

```
FInterfaceProperty::FInterfaceProperty(UField * InField)
```

AST · строки 35–40

```
36 Инициализирует — : Super(InField)
38 Объявляет — UInterfaceProperty* SourceProperty = CastChecked<UInterfaceProperty>(InField);
39 Записывает в InterfaceClass значение SourceProperty->InterfaceClass
```

<a id="sym-1245782"></a>

## FInterfaceProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 43 · function

```
void FInterfaceProperty::PostDuplicate(const FField & InField)
```

AST · строки 43–48

```
45 Объявляет — const FInterfaceProperty& Source = static_cast<const FInterfaceProperty&>(InField);
46 Записывает в InterfaceClass значение Source.InterfaceClass
47 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245783"></a>

## FInterfaceProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 56 · function

```
FString FInterfaceProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 56–70

```
58 Вызывает checkSlow(InterfaceClass)
60 Объявляет — UClass* ExportClass = InterfaceClass;
61 Цикл с условием — while ( ExportClass && !ExportClass->HasAnyClassFlags(CLASS_Native) )
63   Записывает в ExportClass значение ExportClass->GetSuperClass()
65 Вызывает check(ExportClass)
66 Вызывает check(ExportClass->HasAnyClassFlags(CLASS_Interface))
68 Записывает в ExtendedTypeText значение FString::Printf(TEXT("I%s"), *ExportClass->GetName())
69 Возвращает TEXT("TINTERFACE")
```

<a id="sym-1245784"></a>

## FInterfaceProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 78 · function

```
FString FInterfaceProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 78–99

```
80 Вызывает checkSlow(InterfaceClass)
82 Если ( ExtendedTypeText != NULL )
84   Объявляет — UClass* ExportClass = InterfaceClass;
85   Если (0 == (CPPF_BlueprintCppBackend & CPPExportFlags))
87     Цикл с условием — while (ExportClass && !ExportClass->HasAnyClassFlags(CLASS_Native))
89       Записывает в ExportClass значение ExportClass->GetSuperClass()
92   Вызывает check(ExportClass)
93   Вызывает check(ExportClass->HasAnyClassFlags(CLASS_Interface) || 0 != (CPPF_BlueprintCppBackend & CPPExportFlags))
95   Записывает в *ExtendedTypeText значение FString::Printf(TEXT("<I%s>"), *ExportClass->GetName())
98 Возвращает TEXT("TScriptInterface")
```

<a id="sym-1245785"></a>

## FInterfaceProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 101 · function

```
void FInterfaceProperty::LinkInternal(FArchive & Ar)
```

AST · строки 101–106

```
104 Обновляет PropertyFlags операцией &= с ~CPF_InterfaceClearMask
105 Вызывает Super::LinkInternal(Ar)
```

<a id="sym-1245786"></a>

## FInterfaceProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 108 · function

```
bool FInterfaceProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 108–119

```
110 Объявляет — FScriptInterface* InterfaceA = (FScriptInterface*)NotNullGet(A);
111 Объявляет — FScriptInterface* InterfaceB = (FScriptInterface*)B;
113 Если (!InterfaceB)
115   Возвращает InterfaceA->GetObject() == nullptr
118 Возвращает (InterfaceA->GetObject() == InterfaceB->GetObject() && InterfaceA->GetInterface() == InterfaceB->GetInterface())
```

<a id="sym-1245787"></a>

## FInterfaceProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 121 · function

```
void FInterfaceProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 121–138

```
123 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
124 Объявляет — FScriptInterface* InterfaceValue = (FScriptInterface*)NotNullGet(Value);
126 Операция — Slot << InterfaceValue->GetObjectRef()
127 Если (UnderlyingArchive.IsLoading() || UnderlyingArchive.IsTransacting() || UnderlyingArchive.IsObjectReferenceCollector())
129   Если ( InterfaceValue->GetObject() != NULL )
131     Вызывает InterfaceValue->SetInterface(InterfaceValue->GetObject()->GetInterfaceAddress(InterfaceClass))
133   Иначе
135     Вызывает InterfaceValue->SetInterface(NULL)
```

<a id="sym-1245788"></a>

## FInterfaceProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 140 · function

```
bool FInterfaceProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 140–162

```
142 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
144 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::InterfacePropertySerialization)
146   Объявляет — FScriptInterface* InterfaceValue = (FScriptInterface*)NotNullGet(Data);
147   Объявляет — bool Result = Map->SerializeObject(Ar, InterfaceClass, MutableView(InterfaceValue->GetObjectRef()));
148   Если (Ar.IsLoading())
150     Если (InterfaceValue->GetObject() != nullptr)
152       Вызывает InterfaceValue->SetInterface(InterfaceValue->GetObject()->GetInterfaceAddress(InterfaceClass))
154     Иначе
156       Вызывает InterfaceValue->SetInterface(nullptr)
159   Возвращает Result
161 Возвращает false
```

<a id="sym-1245789"></a>

## FInterfaceProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 164 · function

```
void FInterfaceProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 164–208

```
166 Объявляет — UObject* Temp = nullptr;
167 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
169   Объявляет — FScriptInterface InterfaceValue;
170   Вызывает GetValue_InContainer(PropertyValueOrContainer, &InterfaceValue)
171   Записывает в Temp значение InterfaceValue.GetObject()
173 Иначе
175   Объявляет — FScriptInterface* InterfaceValue = (FScriptInterface*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType);
176   Записывает в Temp значение InterfaceValue->GetObject()
179 Если ( Temp != NULL )
181   Объявляет — bool bExportFullyQualified = true;
185   Объявляет — UObject* StopOuter = NULL;
186   Если (PortFlags & PPF_ExportsNotFullyQualified)
188     Записывает в StopOuter значение (ExportRootScope || (Parent == NULL)) ? ExportRootScope : Parent->GetOutermost()
189     Записывает в bExportFullyQualified значение !Temp->IsIn(StopOuter)
193   Если (bExportFullyQualified)
195     Записывает в StopOuter значение NULL
196     Если ( (PortFlags&PPF_SimpleObjectText) != 0 && Parent != NULL )
198       Записывает в StopOuter значение Parent->GetOutermost()
202   Обновляет ValueStr операцией += с FString::Printf( TEXT("%s'%s'"), *Temp->GetClass()->GetName(), *Temp->GetPathName(StopOuter) )
204 Иначе
206   Обновляет ValueStr операцией += с TEXT("None")
```

<a id="sym-1245790"></a>

## FInterfaceProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 210 · function

```
const TCHAR * FInterfaceProperty::ImportText_Internal(const TCHAR * InBuffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 210–270

```
212 Объявляет — FScriptInterface* InterfaceValue = (FScriptInterface*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
213 Объявляет — TObjectPtr<UObject> ResolvedObject = InterfaceValue->GetObject();
215 Объявляет — auto SetInterfaceValue = [InterfaceValue, ContainerOrPropertyPtr, PropertyPointerType, this](UObject* NewObject, void* NewInterfaceAddress) { if (PropertyPointerType == EPropertyPointerType::Container && HasSetter()) { FScriptInterface LocalInterfaceValue; LocalInterfaceValue.SetObject(NewObject); LocalInterfaceValue.SetInterface(NewInterfaceAddress); SetValue_InContainer(ContainerOrPropertyPtr, LocalInterfaceValue); } else { InterfaceValue->SetObject(NewObject); if (NewObject) { // if NewObject was set to nullptr, SetObject will take care of clearing the interface address too InterfaceValue->SetInterface(NewInterfaceAddress); } } };
235 Объявляет — const TCHAR* Buffer = InBuffer;
236 Если (!FObjectPropertyBase::ParseObjectPropertyValue(this, Parent, UObject::StaticClass(), PortFlags, Buffer, ResolvedObject))
238   Вызывает SetInterfaceValue(ResolvedObject, InterfaceValue->GetInterface())
239   Возвращает nullptr
243 Если (ResolvedObject == nullptr)
247   Вызывает SetInterfaceValue(nullptr, nullptr)
248   Возвращает Buffer
251 Объявляет — void* NewInterfaceAddress = ResolvedObject->GetInterfaceAddress(InterfaceClass);
252 Если (NewInterfaceAddress == nullptr)
255   Если (ResolvedObject->GetClass()->ImplementsInterface(InterfaceClass))
257     Вызывает SetInterfaceValue(ResolvedObject, nullptr)
258     Возвращает Buffer
262   Вызывает ErrorText->Logf( TEXT("%s: specified object doesn't implement the required interface class '%s': %s"), *GetFullName(), *InterfaceClass->GetName(), InBuffer )
265   Возвращает nullptr
268 Вызывает SetInterfaceValue(ResolvedObject, NewInterfaceAddress)
269 Возвращает Buffer
```

<a id="sym-1245791"></a>

## FInterfaceProperty::ImportText_Internal::__anon51ce95080102

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 216 · function

```
FInterfaceProperty::ImportText_Internal::__anon51ce95080102(UObject* NewObject, void* NewInterfaceAddress)
```

Лямбда AST · строки 216–233

```
215 Захват лямбды — [InterfaceValue, ContainerOrPropertyPtr, PropertyPointerType, this]
217 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
219   Объявляет — FScriptInterface LocalInterfaceValue;
220   Вызывает LocalInterfaceValue.SetObject(NewObject)
221   Вызывает LocalInterfaceValue.SetInterface(NewInterfaceAddress)
222   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, LocalInterfaceValue)
224 Иначе
226   Вызывает InterfaceValue->SetObject(NewObject)
227   Если (NewObject)
230     Вызывает InterfaceValue->SetInterface(NewInterfaceAddress)
```

<a id="sym-1245792"></a>

## FInterfaceProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 272 · function

```
bool FInterfaceProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

AST · строки 272–275

```
274 Возвращает !!(InReferenceType & EPropertyObjectReferenceType::Strong)
```

<a id="sym-1245793"></a>

## FInterfaceProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 278 · function

```
void FInterfaceProperty::Serialize(FArchive & Ar)
```

AST · строки 278–305

```
280 Вызывает Super::Serialize( Ar )
282 Операция — Ar << InterfaceClass
284 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
285   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
287     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(InterfaceClass))
289       Вызывает PlaceholderClass->AddReferencingProperty(this)
294 Если ( !InterfaceClass )
299   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
300   Если ( TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()) )
302     Вызывает checkf(false, TEXT("Interface property tried to serialize a missing interface.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1245794"></a>

## FInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 309 · function

```
void FInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

AST · строки 309–321

```
311 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewInterfaceClass))
313   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
316 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(InterfaceClass))
318   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
320 Записывает в InterfaceClass значение NewInterfaceClass
```

<a id="sym-1245795"></a>

## FInterfaceProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 324 · function

```
bool FInterfaceProperty::SameType(const FProperty * Other) const
```

AST · строки 324–327

```
326 Возвращает Super::SameType(Other) && (InterfaceClass == ((FInterfaceProperty*)Other)->InterfaceClass)
```

<a id="sym-1245796"></a>

## FInterfaceProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 330 · function

```
void FInterfaceProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 330–340

```
332 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
333 Если (InterfaceClass)
336   Объявляет — FNameBuilder ObjectPath;
337   Вызывает InterfaceClass->GetPathName(nullptr, ObjectPath)
338   Вызывает Builder.Update(ObjectPath.GetData(), ObjectPath.Len() * sizeof(ObjectPath.GetData()[0]))
```

<a id="sym-1245797"></a>

## FInterfaceProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyInterface.cpp, строка 343 · function

```
void FInterfaceProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 343–347

```
345 Вызывает Collector.AddReferencedObject(InterfaceClass)
346 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1245798"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 12 · function

```
IMPLEMENT_FIELD(FLazyObjectProperty)
```

Границы Ctags · строки 12–17

```
16 Пустое тело функции.
```

<a id="sym-1245799"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 19 · function

```
FLazyObjectProperty::FLazyObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FLazyObjectPropertyParams & Prop)
```

AST · строки 19–22

```
20 Инициализирует — : Super(InOwner, Prop)
21 Пустое тело функции.
```

<a id="sym-1245800"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 25 · function

```
FLazyObjectProperty::FLazyObjectProperty(UField * InField)
```

AST · строки 25–28

```
26 Инициализирует — : Super(InField)
27 Пустое тело функции.
```

<a id="sym-1245801"></a>

## FLazyObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 31 · function

```
FString FLazyObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 31–35

```
33 Вызывает check(PropertyClass)
34 Возвращает FString::Printf(TEXT("TLazyObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
```

<a id="sym-1245802"></a>

## FLazyObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 37 · function

```
FString FLazyObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 37–41

```
39 Записывает в ExtendedTypeText значение FString::Printf(TEXT("TLazyObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
40 Возвращает TEXT("LAZYOBJECT")
```

<a id="sym-1245803"></a>

## FLazyObjectProperty::GetID

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 43 · function

```
FName FLazyObjectProperty::GetID() const
```

AST · строки 43–46

```
45 Возвращает NAME_LazyObjectProperty
```

<a id="sym-1245804"></a>

## FLazyObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 48 · function

```
void FLazyObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 48–72

```
50 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
55 Если ( !UnderlyingArchive.IsObjectReferenceCollector() || UnderlyingArchive.IsModifyingWeakAndStrongReferences() )
57   Объявляет — UObject* ObjectValue = GetObjectPropertyValue(Value);
59   Операция — Slot << *(FLazyObjectPtr*)NotNullGet(Value)
61   Если ((UnderlyingArchive.IsLoading() || UnderlyingArchive.IsModifyingWeakAndStrongReferences()) && ObjectValue != GetObjectPropertyValue(Value))
63     Вызывает CheckValidObject(Value, ObjectValue)
66 Иначе
70   Вызывает Slot.EnterStream()
```

<a id="sym-1245805"></a>

## FLazyObjectProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 74 · function

```
bool FLazyObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 74–107

```
76 Объявляет — FLazyObjectPtr ObjectA = *(FLazyObjectPtr*)NotNullGet(A);
77 Объявляет — FLazyObjectPtr ObjectB = B ? *((FLazyObjectPtr*)B) : FLazyObjectPtr();
81 Объявляет — const bool bDuplicatingForPIE = (PortFlags&PPF_DuplicateForPIE) != 0;
82 Объявляет — bool bResult = !bDuplicatingForPIE ? (ObjectA == ObjectB) : false;
88 Если (!bResult && ObjectA.IsValid() && ObjectB.IsValid() && ObjectA->GetClass() == ObjectB->GetClass())
90   Объявляет — bool bPerformDeepComparison = (PortFlags&PPF_DeepComparison) != 0;
91   Если ((PortFlags&PPF_DeepCompareInstances) && !bPerformDeepComparison)
93     Записывает в bPerformDeepComparison значение ObjectA->IsTemplate() != ObjectB->IsTemplate()
96   Если (!bResult && bPerformDeepComparison)
99     Если (ObjectA->GetFName() == ObjectB->GetFName() && ObjectA->GetClass()->GetDefaultSubobjectByName(ObjectA->GetFName()))
101       Вызывает checkSlow(ObjectA->IsDefaultSubobject() && ObjectB->IsDefaultSubobject() && ObjectA->GetClass()->GetDefaultSubobjectByName(ObjectA->GetFName()) == ObjectB->GetClass()->GetDefaultSubobjectByName(ObjectB->GetFName()))
102       Записывает в bResult значение AreInstancedObjectsIdentical(ObjectA.Get(), ObjectB.Get(), PortFlags)
106 Возвращает bResult
```

<a id="sym-1245806"></a>

## FLazyObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 109 · function

```
UObject * FLazyObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 109–112

```
111 Возвращает GetPropertyValue(PropertyValueAddress).Get()
```

<a id="sym-1245807"></a>

## FLazyObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 114 · function

```
TObjectPtr<UObject> FLazyObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 114–117

```
116 Возвращает TObjectPtr<UObject>(GetPropertyValue(PropertyValueAddress).Get())
```

<a id="sym-1245808"></a>

## FLazyObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 119 · function

```
UObject * FLazyObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 119–124

```
121 Объявляет — UObject* Result = nullptr;
122 Вызывает GetWrappedUObjectPtrValues<FLazyObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
123 Возвращает Result
```

<a id="sym-1245809"></a>

## FLazyObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 126 · function

```
TObjectPtr<UObject> FLazyObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 126–131

```
128 Объявляет — TObjectPtr<UObject> Result = nullptr;
129 Вызывает GetWrappedUObjectPtrValues<FLazyObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
130 Возвращает Result
```

<a id="sym-1245810"></a>

## FLazyObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 133 · function

```
void FLazyObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

AST · строки 133–136

```
135 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Value))
```

<a id="sym-1245811"></a>

## FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 138 · function

```
void FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

AST · строки 138–141

```
140 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Ptr))
```

<a id="sym-1245812"></a>

## FLazyObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 143 · function

```
void FLazyObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

AST · строки 143–146

```
145 Вызывает SetWrappedUObjectPtrValues<FLazyObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Value, ArrayIndex, 1)
```

<a id="sym-1245813"></a>

## FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 148 · function

```
void FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

AST · строки 148–151

```
150 Вызывает SetWrappedUObjectPtrValues<FLazyObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Ptr, ArrayIndex, 1)
```

<a id="sym-1245814"></a>

## FLazyObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 153 · function

```
bool FLazyObjectProperty::AllowCrossLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-1245815"></a>

## FLazyObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 158 · function

```
uint32 FLazyObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 158–161

```
160 Возвращает GetTypeHash(GetPropertyValue(Src))
```

<a id="sym-1245816"></a>

## FLazyObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 163 · function

```
void FLazyObjectProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

AST · строки 163–166

```
165 Записывает в *(FObjectPtr*)Dest значение ((const FLazyObjectPtr*)Src)->Get()
```

<a id="sym-1245817"></a>

## FLazyObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 168 · function

```
void FLazyObjectProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

AST · строки 168–171

```
170 Записывает в *(FLazyObjectPtr*)Dest значение *(UObject**)Src
```

<a id="sym-1245818"></a>

## FLazyObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 173 · function

```
void FLazyObjectProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

AST · строки 173–176

```
175 Вызывает GetWrappedUObjectPtrValues<FLazyObjectPtr>((UObject**)Dest, Src, EPropertyMemoryAccess::Direct, 0, ArrayDim)
```

<a id="sym-1245819"></a>

## FLazyObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 178 · function

```
void FLazyObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

AST · строки 178–181

```
180 Вызывает SetWrappedUObjectPtrValues<FLazyObjectPtr>(Dest, EPropertyMemoryAccess::Direct, (UObject**)Src, 0, ArrayDim)
```

<a id="sym-1245820"></a>

## FLazyObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 183 · function

```
void FLazyObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

AST · строки 183–186

```
185 Вызывает GetWrappedUObjectPtrValues<FLazyObjectPtr>((UObject**)OutValue, InContainer, EPropertyMemoryAccess::InContainer, 0, ArrayDim)
```

<a id="sym-1245821"></a>

## FLazyObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyLazyObjectPtr.cpp, строка 188 · function

```
void FLazyObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

AST · строки 188–191

```
190 Вызывает SetWrappedUObjectPtrValues<FLazyObjectPtr>(OutContainer, EPropertyMemoryAccess::InContainer, (UObject**)InValue, 0, ArrayDim)
```

<a id="sym-1245822"></a>

## UEMapProperty_Private::AnyEqual

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 26 · function

```
bool UEMapProperty_Private::AnyEqual(const FScriptMapHelper & MapHelper,const int32 LogicalIndex,int32 Num,const uint8 * PairToCompare,const uint32 PortFlags)
```

AST · строки 26–42

```
28 Объявляет — const FProperty* KeyProp = MapHelper.GetKeyProperty();
29 Объявляет — const FProperty* ValueProp = MapHelper.GetValueProperty();
30 Объявляет — const int32 ValueOffset = MapHelper.MapLayout.ValueOffset;
32 Объявляет — FScriptMapHelper::FIterator IteratorA(MapHelper, LogicalIndex);
33 Цикл — for (; IteratorA && Num; --Num, ++IteratorA)
35   Если (KeyProp->Identical(MapHelper.GetPairPtr(IteratorA), PairToCompare, PortFlags) && ValueProp->Identical(MapHelper.GetPairPtr(IteratorA) + ValueOffset, PairToCompare + ValueOffset, PortFlags))
37     Возвращает true
41 Возвращает false
```

<a id="sym-1245823"></a>

## UEMapProperty_Private::RangesContainSameAmountsOfVal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 44 · function

```
bool UEMapProperty_Private::RangesContainSameAmountsOfVal(const FScriptMapHelper & MapHelperA,const int32 LogicalIndexA,const FScriptMapHelper & MapHelperB,const int32 LogicalIndexB,int32 Num,const uint8 * PairToCompare,const uint32 PortFlags)
```

AST · строки 44–83

```
46 Объявляет — const FProperty* KeyProp = MapHelperA.GetKeyProperty();
47 Объявляет — const FProperty* ValueProp = MapHelperA.GetValueProperty();
50 Вызывает check(KeyProp == MapHelperB.GetKeyProperty())
51 Вызывает check(ValueProp == MapHelperB.GetValueProperty())
53 Объявляет — const int32 ValueOffset = MapHelperA.MapLayout.ValueOffset;
55 Объявляет — FScriptMapHelper::FIterator IteratorA(MapHelperA, LogicalIndexA);
56 Объявляет — FScriptMapHelper::FIterator IteratorB(MapHelperB, LogicalIndexB);
58 Объявляет — int32 CountA = 0;
59 Объявляет — int32 CountB = 0;
60 Цикл — for (;;)
62   Если (Num == 0)
64     Возвращает CountA == CountB
67   Объявляет — const uint8* PairA = MapHelperA.GetPairPtr(IteratorA);
68   Объявляет — const uint8* PairB = MapHelperB.GetPairPtr(IteratorB);
69   Если (PairA == PairToCompare || (KeyProp->Identical(PairA, PairToCompare, PortFlags) && ValueProp->Identical(PairA + ValueOffset, PairToCompare + ValueOffset, PortFlags)))
71     Операция — ++CountA
74   Если (PairB == PairToCompare || (KeyProp->Identical(PairB, PairToCompare, PortFlags) && ValueProp->Identical(PairB + ValueOffset, PairToCompare + ValueOffset, PortFlags)))
76     Операция — ++CountB
79   Операция — ++IteratorA
80   Операция — ++IteratorB
81   Операция — --Num
```

<a id="sym-1245824"></a>

## UEMapProperty_Private::IsPermutation

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 85 · function

```
bool UEMapProperty_Private::IsPermutation(const FScriptMapHelper & MapHelperA,const FScriptMapHelper & MapHelperB,const uint32 PortFlags)
```

AST · строки 85–148

```
87 Объявляет — const FProperty* KeyProp = MapHelperA.GetKeyProperty();
88 Объявляет — const FProperty* ValueProp = MapHelperA.GetValueProperty();
91 Вызывает check(KeyProp == MapHelperB.GetKeyProperty())
92 Вызывает check(ValueProp == MapHelperB.GetValueProperty())
94 Объявляет — int32 Num = MapHelperA.Num();
95 Если (Num != MapHelperB.Num())
97   Возвращает false
100 Объявляет — const int32 ValueOffset = MapHelperA.MapLayout.ValueOffset;
103 Объявляет — FScriptMapHelper::FIterator IteratorA(MapHelperA);
104 Объявляет — FScriptMapHelper::FIterator IteratorB(MapHelperB);
105 Цикл — for (;;)
107   Если (Num == 0)
109     Возвращает true
112   Объявляет — const uint8* PairA = MapHelperA.GetPairPtr(IteratorA);
113   Объявляет — const uint8* PairB = MapHelperB.GetPairPtr(IteratorB);
114   Если (!KeyProp->Identical(PairA, PairB, PortFlags))
116     Выходит из ближайшего цикла или switch — break;
119   Если (!ValueProp->Identical(PairA + ValueOffset, PairB + ValueOffset, PortFlags))
121     Выходит из ближайшего цикла или switch — break;
124   Операция — ++IteratorA
125   Операция — ++IteratorB
126   Операция — --Num
129 Объявляет — const int32 FirstIndexA = IteratorA.GetLogicalIndex();
130 Объявляет — const int32 FirstIndexB = IteratorB.GetLogicalIndex();
131 Объявляет — const int32 FirstNum = Num;
132 Цикл — for (;;)
134   Объявляет — const uint8* PairA = MapHelperA.GetPairPtr(IteratorA);
135   Если (!AnyEqual(MapHelperA, FirstIndexA, FirstNum - Num, PairA, PortFlags) && !RangesContainSameAmountsOfVal(MapHelperA, FirstIndexA, MapHelperB, FirstIndexB, FirstNum, PairA, PortFlags))
137     Возвращает false
140   Операция — --Num
141   Если (Num == 0)
143     Возвращает true
146   Операция — ++IteratorA
```

<a id="sym-1245825"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 151 · function

```
IMPLEMENT_FIELD(FMapProperty)
```

Границы Ctags · строки 151–161

```
157 Записывает в KeyProp значение nullptr
158 Записывает в ValueProp значение nullptr
160 Записывает в MapFlags значение InMapFlags
```

<a id="sym-1245826"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 163 · function

```
FMapProperty::FMapProperty(FFieldVariant InOwner,const UECodeGen_Private::FMapPropertyParams & Prop)
```

AST · строки 163–171

```
164 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
167 Записывает в KeyProp значение nullptr
168 Записывает в ValueProp значение nullptr
170 Записывает в MapFlags значение Prop.MapFlags
```

<a id="sym-1245827"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 174 · function

```
FMapProperty::FMapProperty(UField * InField)
```

AST · строки 174–194

```
175 Инициализирует — : Super(InField) , MapFlags(EMapPropertyFlags::None)
178 Объявляет — UMapProperty* SourceProperty = CastChecked<UMapProperty>(InField);
179 Записывает в MapLayout значение SourceProperty->MapLayout
181 Записывает в KeyProp значение CastField<FProperty>(SourceProperty->KeyProp->GetAssociatedFField())
182 Если (!KeyProp)
184   Записывает в KeyProp значение CastField<FProperty>(CreateFromUField(SourceProperty->KeyProp))
185   Вызывает SourceProperty->KeyProp->SetAssociatedFField(KeyProp)
188 Записывает в ValueProp значение CastField<FProperty>(SourceProperty->ValueProp->GetAssociatedFField())
189 Если (!ValueProp)
191   Записывает в ValueProp значение CastField<FProperty>(CreateFromUField(SourceProperty->ValueProp))
192   Вызывает SourceProperty->ValueProp->SetAssociatedFField(ValueProp)
```

<a id="sym-1245828"></a>

## FMapProperty::~FMapProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 197 · function

```
FMapProperty::~FMapProperty()
```

AST · строки 197–203

```
199 Операция — delete KeyProp
200 Записывает в KeyProp значение nullptr
201 Операция — delete ValueProp
202 Записывает в ValueProp значение nullptr
```

<a id="sym-1245829"></a>

## FMapProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 205 · function

```
void FMapProperty::PostDuplicate(const FField & InField)
```

AST · строки 205–212

```
207 Объявляет — const FMapProperty& Source = static_cast<const FMapProperty&>(InField);
208 Записывает в KeyProp значение CastFieldChecked<FProperty>(FField::Duplicate(Source.KeyProp, this))
209 Записывает в ValueProp значение CastFieldChecked<FProperty>(FField::Duplicate(Source.ValueProp, this))
210 Записывает в MapLayout значение Source.MapLayout
211 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245830"></a>

## FMapProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 214 · function

```
void FMapProperty::LinkInternal(FArchive & Ar)
```

AST · строки 214–231

```
216 Вызывает check(KeyProp && ValueProp)
218 Вызывает KeyProp ->Link(Ar)
219 Вызывает ValueProp->Link(Ar)
221 Объявляет — int32 KeySize = KeyProp ->GetSize();
222 Объявляет — int32 ValueSize = ValueProp->GetSize();
223 Объявляет — int32 KeyAlignment = KeyProp ->GetMinAlignment();
224 Объявляет — int32 ValueAlignment = ValueProp->GetMinAlignment();
226 Записывает в MapLayout значение FScriptMap::GetScriptLayout(KeySize, KeyAlignment, ValueSize, ValueAlignment)
228 Вызывает ValueProp->SetOffset_Internal(MapLayout.ValueOffset)
230 Вызывает Super::LinkInternal(Ar)
```

<a id="sym-1245831"></a>

## FMapProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 233 · function

```
bool FMapProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 233–254

```
235 Вызывает checkSlow(KeyProp)
236 Вызывает checkSlow(ValueProp)
238 Объявляет — FScriptMapHelper MapHelperA(this, A);
240 Объявляет — int32 ANum = MapHelperA.Num();
242 Если (!B)
244   Возвращает ANum == 0
247 Объявляет — FScriptMapHelper MapHelperB(this, B);
248 Если (ANum != MapHelperB.Num())
250   Возвращает false
253 Возвращает UEMapProperty_Private::IsPermutation(MapHelperA, MapHelperB, PortFlags)
```

<a id="sym-1245832"></a>

## FMapProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 256 · function

```
void FMapProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 256–267

```
258 Вызывает Super::GetPreloadDependencies(OutDeps)
259 Если (KeyProp)
261   Вызывает KeyProp->GetPreloadDependencies(OutDeps)
263 Если (ValueProp)
265   Вызывает ValueProp->GetPreloadDependencies(OutDeps)
```

<a id="sym-1245833"></a>

## FMapProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 269 · function

```
void FMapProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,const void * Defaults) const
```

AST с фрагментами · строки 269–939

```
271 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
272 Объявляет — const bool bUPS = UnderlyingArchive.UseUnversionedPropertySerialization();
273 Объявляет — bool bExperimentalOverridableLogic = HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic);
274 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
278 Объявляет — const bool bIsUsingCustomPropertyList = !!UnderlyingArchive.ArUseCustomPropertyList;
279 Записывает в UnderlyingArchive.ArUseCustomPropertyList значение false
280 Операция — ON_SCOPE_EXIT { UnderlyingArchive.ArUseCustomPropertyList = bIsUsingCustomPropertyList; }
286 Если (!UnderlyingArchive.DoIntraPropertyDelta() && !bExperimentalOverridableLogic)
288   Записывает в Defaults значение nullptr
292 Вызывает checkSlow(KeyProp)
293 Вызывает checkSlow(ValueProp)
295 Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
297 Объявляет — FScriptMapHelper MapHelper(this, Value);
300 Если (!bUPS)
303   Если (UnderlyingArchive.IsLoading() && FPropertyTagScope::GetCurrentPropertyTag())
305     Записывает в bExperimentalOverridableLogic значение FPropertyTagScope::GetCurrentPropertyTag()->bExperimentalOverridableLogic
308   Если (bExperimentalOverridableLogic)
310     Вызывает checkf(!UnderlyingArchive.ArUseCustomPropertyList, TEXT("Using custom property list is not supported by overridable serialization"))
312     Если (UnderlyingArchive.IsLoading())
314       Объявляет — int32 NumReplaced = 0;
315       Объявляет — FStructuredArchive::FArray ReplacedArray = Record.EnterArray(TEXT("Replaced"), NumReplaced);
316       Если (NumReplaced != INDEX_NONE)
318         Вызывает MapHelper.EmptyValues(NumReplaced)
319         Цикл — for (int32 i = 0; i < NumReplaced; i++)
321           Объявляет — FStructuredArchive::FRecord EntryRecord = ReplacedArray.EnterElement().EnterRecord();
322           Объявляет — int32 Index = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
323           Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(Index);
325           Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
326           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
327           Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), PairPtr)
330           Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
331           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
332           Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), PairPtr + MapLayout.ValueOffset)
335         Вызывает MapHelper.Rehash()
337       Иначе
339         Объявляет — FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties();
342         Вызывает checkf(!KeyProp->HasAnyPropertyFlags(CPF_PersistentInstance) || CastField<FClassProperty>(KeyProp) || !CastField<FObjectProperty>(KeyProp), TEXT("The key as an instanced sub object is NYI"))
344         Объявляет — uint8* TempKeyValueStorage = nullptr;
345         Операция — ON_SCOPE_EXIT { if (TempKeyValueStorage) { KeyProp->DestroyValue(TempKeyValueStorage); ValueProp->DestroyValue(TempKeyValueStorage + MapLayout.ValueOffset); FMemory::Free(TempKeyValueStorage); } }
355         Объявляет — int32 NumRemoved = 0;
356         Объявляет — FStructuredArchive::FArray RemovedArray = Record.EnterArray(TEXT("Removed"), NumRemoved);
357         Если (NumRemoved != 0)
359           Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
360           Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
361           Вызывает ValueProp->InitializeValue(TempKeyValueStorage + MapLayout.ValueOffset)
363           Цикл — for (int32 i = 0; i < NumRemoved; ++i)
366             Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
367             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
368             Вызывает KeyProp->SerializeItem(RemovedArray.EnterElement().EnterRecord().EnterField(TEXT("Key")), TempKeyValueStorage)
371             Объявляет — bool bPersistOverride = MapHelper.RemovePair(TempKeyValueStorage);
373             Ветка препроцессора — #if WITH_EDITORONLY_DATA
376               Если (!bPersistOverride)
378                 Обновляет bPersistOverride операцией |= с UE::IsSerializingUnknownData(UnderlyingArchive, this)
381             Если (bPersistOverride)
384               Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
387                 Объявляет — FOverriddenPropertyNodeID RemovedKeyID = FOverriddenPropertyNodeID::FromMapKey(KeyProp, TempKeyValueStorage);
388                 Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Remove, *MapOverriddenPropertyNode, RemovedKeyID)
394         Объявляет — int32 NumModified = 0;
395         Объявляет — FStructuredArchive::FArray ModifiedArray = Record.EnterArray(TEXT("Modified"), NumModified);
396         Если (NumModified != 0)
398           Если (!TempKeyValueStorage)
400             Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
401             Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
402             Вызывает ValueProp->InitializeValue(TempKeyValueStorage + MapLayout.ValueOffset)
404           Цикл — for (int32 i = 0; i < NumModified; ++i)
406             Объявляет — FStructuredArchive::FRecord EntryRecord = ModifiedArray.EnterElement().EnterRecord();
410             Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
411             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
412             Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), TempKeyValueStorage)
415             Объявляет — const int32 Index = MapHelper.FindMapPairIndexFromHash(TempKeyValueStorage);
416             Объявляет — uint8* ValuePtr = Index != INDEX_NONE ? MapHelper.GetValuePtr(Index) : TempKeyValueStorage + MapLayout.ValueOffset;
420             Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
421             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
422             Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePtr)
426             Если (Index != INDEX_NONE)
429               Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
432                 Объявляет — FOverriddenPropertyNodeID ModifiedKeyID = FOverriddenPropertyNodeID::FromMapKey(KeyProp, TempKeyValueStorage);
433                 Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Modified, *MapOverriddenPropertyNode, ModifiedKeyID)
440         Если (UnderlyingArchive.UEVer() >= EUnrealEngineObjectUE5Version::OS_SUB_OBJECT_SHADOW_SERIALIZATION)
442           Объявляет — int32 NumShadowed = 0;
443           Объявляет — FStructuredArchive::FArray ShadowedArray = Record.EnterArray(TEXT("Shadowed"), NumShadowed);
444           Если (NumShadowed != 0)
446             Если (!TempKeyValueStorage)
448               Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
449               Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
450               Вызывает ValueProp->InitializeValue(TempKeyValueStorage + MapLayout.ValueOffset)
452             Цикл — for (int32 i = 0; i < NumShadowed; ++i)
454               Объявляет — FStructuredArchive::FRecord EntryRecord = ShadowedArray.EnterElement().EnterRecord();
458               Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
459               Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
460               Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), TempKeyValueStorage)
464               Фрагмент с неоднозначным синтаксисом — void* ValuePtr =
465               Ветка препроцессора — #if WITH_EDITORONLY_DATA
466                 Операция — Context->bImpersonateProperties ? MapHelper.FindOrAdd(TempKeyValueStorage) : #endif // WITH_EDITORONLY_DATA TempKeyValueStorage + MapLayout.ValueOffset
472                 Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
473                 Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
474                 Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePtr)
480         Объявляет — int32 NumAdded = 0;
481         Объявляет — FStructuredArchive::FArray AddedArray = Record.EnterArray(TEXT("Added"), NumAdded);
482         Если (NumAdded != 0)
484           Если (!TempKeyValueStorage)
486             Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
487             Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
488             Вызывает ValueProp->InitializeValue(TempKeyValueStorage + MapLayout.ValueOffset)
491           Цикл — for (int32 i = 0; i < NumAdded; ++i)
493             Объявляет — FStructuredArchive::FRecord EntryRecord = AddedArray.EnterElement().EnterRecord();
497             Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
498             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
499             Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), TempKeyValueStorage)
502             Объявляет — void* ValuePtr = MapHelper.FindOrAdd(TempKeyValueStorage);
506             Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
507             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
508             Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePtr)
512             Если (FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties ? OverriddenProperties->RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation::Modified, UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr) : nullptr)
515               Объявляет — FOverriddenPropertyNodeID AddedKeyID = FOverriddenPropertyNodeID::FromMapKey(KeyProp, TempKeyValueStorage);
516               Вызывает OverriddenProperties->RestoreSubPropertyOperation(EOverriddenPropertyOperation::Add, *MapOverriddenPropertyNode, AddedKeyID)
522     Иначе
525       Объявляет — TArray<FScopedPropertyValue> RemovedKeys;
526       Объявляет — TArray<int32> AddedIndices;
527       Объявляет — TSet<int32> ModifiedIndices;
528       Объявляет — TSet<int32> ShadowedIndices;
530       Объявляет — bool bReplaceMap = false;
531       Если (!Defaults || !UnderlyingArchive.DoDelta() || UnderlyingArchive.IsTransacting())
533         Записывает в bReplaceMap значение true
535       Иначе
537         Объявляет — EOverriddenPropertyOperation MapOverrideOp = EOverriddenPropertyOperation::None;
538         Объявляет — FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties();
539         Если (OverriddenProperties)
541           Записывает в MapOverrideOp значение OverriddenProperties->GetOverriddenPropertyOperation(UnderlyingArchive.GetSerializedPropertyChain(), /*Property*/nullptr)
542           Записывает в bReplaceMap значение MapOverrideOp == EOverriddenPropertyOperation::Replace
544         Иначе
547           Записывает в bReplaceMap значение true
550         Если (!bReplaceMap)
552           Вызывает checkf(!KeyProp->HasAnyPropertyFlags(CPF_PersistentInstance) || CastField<FClassProperty>(KeyProp) || !CastField<FObjectProperty>(KeyProp), TEXT("The key as an instanced sub object is NYI"))
554           Если (FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject(this))
556             Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
558               Вызывает ShadowedIndices.Add(It.GetInternalIndex())
562           Если (OverriddenProperties)
564             Вызывает checkf(Defaults, TEXT("Expecting overridable serialization to have defaults to compare to"))
565             Объявляет — FScriptMapHelper DefaultsMapHelper(this, Defaults);
567             Если (const FOverriddenPropertyNode* MapOverriddenPropertyNode = OverriddenProperties->GetOverriddenPropertyNode(UnderlyingArchive.GetSerializedPropertyChain()))
570               Перебор — for (const FOverriddenPropertyNode& SubNode : MapOverriddenPropertyNode->GetSubPropertyNodes())
572                 Выбор ветви — switch (SubNode.GetOperation())
574                   Ветка EOverriddenPropertyOperation::Remove
576                     Если (FScopedPropertyValue Found = SubNode.GetNodeID().ToMapKey(DefaultsMapHelper))
578                       Вызывает RemovedKeys.Emplace(MoveTemp(Found))
580                     Выходит из ближайшего цикла или switch — break;
582                   Ветка EOverriddenPropertyOperation::Add
584                     Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
585                     Если (InternalIndex != INDEX_NONE)
587                       Вызывает AddedIndices.Add(InternalIndex)
588                       Вызывает ShadowedIndices.Remove(InternalIndex)
590                     Выходит из ближайшего цикла или switch — break;
592                   Ветка EOverriddenPropertyOperation::Modified
594                     Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
595                     Если (InternalIndex != INDEX_NONE)
597                       Вызывает ModifiedIndices.Add(InternalIndex)
598                       Вызывает ShadowedIndices.Remove(InternalIndex)
600                     Выходит из ближайшего цикла или switch — break;
602                   Ветка default
603                     Вызывает checkf(false, TEXT("Unsupported map operation"))
604                     Выходит из ближайшего цикла или switch — break;
612       Объявляет — auto SerializePair = [this, Context, &UnderlyingArchive](FStructuredArchive::FArray& Array, uint8* PairPtr) { FStructuredArchive::FRecord EntryRecord = Array.EnterElement().EnterRecord(); { UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key}); FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this); KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), PairPtr); } { UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value}); FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this); ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), PairPtr + MapLayout.ValueOffset); } };
627       Объявляет — int32 NumReplaced = bReplaceMap ? MapHelper.Num() : INDEX_NONE;
628       Объявляет — FStructuredArchive::FArray ReplacedArray = Record.EnterArray(TEXT("Replaced"), NumReplaced);
629       Если (bReplaceMap)
631         Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
633           Вызывает SerializePair(ReplacedArray, MapHelper.GetPairPtr(It.GetInternalIndex()))
636       Иначе
638         Вызывает checkf(Defaults, TEXT("Expecting overridable serialization to have defaults to compare to"))
639         Объявляет — FScriptMapHelper DefaultsMapHelper(this, Defaults);
641         Объявляет — int32 NumRemoved = bReplaceMap ? INDEX_NONE : RemovedKeys.Num();
642         Объявляет — FStructuredArchive::FArray RemovedArray = Record.EnterArray(TEXT("Removed"), NumRemoved);
643         Перебор — for (const FScopedPropertyValue& Key : RemovedKeys)
645           Объявляет — FStructuredArchive::FRecord EntryRecord = RemovedArray.EnterElement().EnterRecord();
646           Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
647           Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
648           Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), Key.GetData())
651         Объявляет — int32 NumModified = ModifiedIndices.Num();
652         Объявляет — FStructuredArchive::FArray ModifiedArray = Record.EnterArray(TEXT("Modified"), NumModified);
653         Перебор — for (int32 i : ModifiedIndices)
655           Вызывает SerializePair(ModifiedArray, MapHelper.GetPairPtr(i))
660         Объявляет — int32 NumShadowed = ShadowedIndices.Num();
661         Объявляет — FStructuredArchive::FArray ShadowedArray = Record.EnterArray(TEXT("Shadowed"), NumShadowed);
662         Перебор — for (int32 i : ShadowedIndices)
664           Вызывает SerializePair(ShadowedArray, MapHelper.GetPairPtr(i))
668         Объявляет — int32 NumAdded = AddedIndices.Num();
669         Объявляет — FStructuredArchive::FArray AddedArray = Record.EnterArray(TEXT("Added"), NumAdded);
670         Перебор — for (int32 i : AddedIndices)
672           Вызывает SerializePair(AddedArray, MapHelper.GetPairPtr(i))
677     Завершает вызов без значения
681 Если (UnderlyingArchive.IsLoading())
684   Объявляет — int32 NumKeysToRemove = 0;
685   Объявляет — FStructuredArchive::FArray KeysToRemoveArray = Record.EnterArray(TEXT("KeysToRemove"), NumKeysToRemove);
686   Объявляет — const bool bReplaceMap = NumKeysToRemove == INDEX_NONE;
688   Если (Defaults && !bReplaceMap)
690     Вызывает CopyValuesInternal(Value, Defaults, 1)
693   Фрагмент с неоднозначным синтаксисом — const bool bIsLoadingToUnknownPropertyTree =
694   Ветка препроцессора — #if WITH_EDITORONLY_DATA
695     Операция — FUObjectThreadContext::Get().GetSerializeContext()->bIsLoadingToUnknownPropertyTree
696     Ветка препроцессора — #else
697       Операция — false
699   Объявляет — uint8* TempKeyValueStorage = nullptr;
700   Объявляет — uint8* TempElementValueStorage = nullptr;
701   Операция — ON_SCOPE_EXIT { if (TempKeyValueStorage) { if (TempElementValueStorage) { ValueProp->DestroyValue(TempElementValueStorage); } KeyProp->DestroyValue(TempKeyValueStorage); FMemory::Free(TempKeyValueStorage); } }
713   Если (bIsLoadingToUnknownPropertyTree)
717     Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
718     Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
719     Записывает в TempElementValueStorage значение TempKeyValueStorage + MapLayout.ValueOffset
720     Вызывает ValueProp->InitializeValue(TempElementValueStorage)
723   Если (!Defaults || MapHelper.Num() == 0 || bReplaceMap)
725     Если (NumKeysToRemove && !bReplaceMap)
728       Если (!TempKeyValueStorage)
730         Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
731         Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
734       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
735       Цикл — for (; NumKeysToRemove; --NumKeysToRemove)
737         Вызывает KeyProp->SerializeItem(KeysToRemoveArray.EnterElement(), TempKeyValueStorage)
741     Объявляет — int32 NumEntries = 0;
742     Объявляет — FStructuredArchive::FArray EntriesArray = Record.EnterArray(TEXT("Entries"), NumEntries);
745     Вызывает MapHelper.EmptyValues(NumEntries)
746     Цикл — for (; NumEntries; --NumEntries)
748       Объявляет — FStructuredArchive::FRecord EntryRecord = EntriesArray.EnterElement().EnterRecord();
751       Объявляет — void* KeyPtr;
752       Объявляет — void* ValuePtr;
753       Если (bIsLoadingToUnknownPropertyTree)
755         Записывает в KeyPtr значение TempKeyValueStorage
756         Записывает в ValuePtr значение TempElementValueStorage
758       Иначе
760         Объявляет — int32 Index = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
761         Записывает в KeyPtr значение MapHelper.GetKeyPtr(Index)
762         Записывает в ValuePtr значение MapHelper.GetValuePtr(Index)
766       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
767       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
768       Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), KeyPtr)
771       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
772       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
773       Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePtr)
777     Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
781       Если (KeyProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
781         Операция — 
783     Если (!bIsLoadingToUnknownPropertyTree)
785       Вызывает MapHelper.Rehash()
788   Иначе
791     Если (NumKeysToRemove)
793       Если (!TempKeyValueStorage)
795         Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
796         Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
799       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
800       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
801       Цикл — for (; NumKeysToRemove; --NumKeysToRemove)
804         Вызывает KeyProp->SerializeItem(KeysToRemoveArray.EnterElement(), TempKeyValueStorage)
807         Если (uint8* PairPtr = MapHelper.FindMapPairPtrFromHash(TempKeyValueStorage))
809           Вызывает MapHelper.RemovePair(PairPtr)
814     Объявляет — int32 NumEntries = 0;
815     Объявляет — FStructuredArchive::FArray EntriesArray = Record.EnterArray(TEXT("Entries"), NumEntries);
818     Если (NumEntries != 0 && !TempKeyValueStorage)
820       Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
821       Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
825     Цикл — for (; NumEntries; --NumEntries)
827       Объявляет — FStructuredArchive::FRecord EntryRecord = EntriesArray.EnterElement().EnterRecord();
831       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
832       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
833       Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), TempKeyValueStorage)
836       Объявляет — void* ValuePtr = bIsLoadingToUnknownPropertyTree ? TempElementValueStorage : MapHelper.FindOrAdd(TempKeyValueStorage);
840       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
841       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
842       Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePtr)
847 Иначе
849   Объявляет — FScriptMapHelper DefaultsHelper(this, Defaults);
852   Объявляет — const bool bReplaceMap = FOverridableSerializationLogic::GetOverriddenProperties() != nullptr;
855   Объявляет — TSet<int32> Indices;
858   Если (Defaults && !bReplaceMap)
860     Цикл — for (FScriptMapHelper::FIterator Iterator(DefaultsHelper); Iterator; ++Iterator)
862       Объявляет — uint8* DefaultPairPtr = DefaultsHelper.GetPairPtr(Iterator);
863       Если (!MapHelper.FindMapPairPtrWithKey(DefaultPairPtr))
865         Вызывает Indices.Add(Iterator.GetInternalIndex())
871   Объявляет — int32 MissingKeysNum = bReplaceMap ? INDEX_NONE : Indices.Num();
872   Объявляет — FStructuredArchive::FArray KeysToRemoveArray = Record.EnterArray(TEXT("KeysToRemove"), MissingKeysNum);
874   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
875   Перебор — for (int32 Index : Indices)
877     Вызывает KeyProp->SerializeItem(KeysToRemoveArray.EnterElement(), DefaultsHelper.GetPairPtr(Index))
882   Если (Defaults && !bReplaceMap)
884     Вызывает Indices.Empty(Indices.Num())
885     Цикл — for (FScriptMapHelper::FIterator Iterator(MapHelper); Iterator; ++Iterator)
887       Объявляет — uint8* ValuePairPtr = MapHelper.GetPairPtr(Iterator);
888       Объявляет — uint8* DefaultPairPtr = DefaultsHelper.FindMapPairPtrWithKey(ValuePairPtr);
890       Если (!DefaultPairPtr || !ValueProp->Identical(ValuePairPtr + MapLayout.ValueOffset, DefaultPairPtr + MapLayout.ValueOffset))
892         Вызывает Indices.Add(Iterator.GetInternalIndex())
897     Объявляет — int32 Num = Indices.Num();
898     Объявляет — FStructuredArchive::FArray EntriesArray = Record.EnterArray(TEXT("Entries"), Num);
899     Перебор — for (int32 Index : Indices)
901       Объявляет — uint8* ValuePairPtr = MapHelper.GetPairPtrWithoutCheck(Index);
902       Объявляет — FStructuredArchive::FRecord EntryRecord = EntriesArray.EnterElement().EnterRecord();
905       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
906       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
907       Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), ValuePairPtr)
910       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
911       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
912       Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePairPtr + MapLayout.ValueOffset)
916   Иначе
918     Объявляет — int32 Num = MapHelper.Num();
919     Объявляет — FStructuredArchive::FArray EntriesArray = Record.EnterArray(TEXT("Entries"), Num);
921     Цикл — for (FScriptMapHelper::FIterator Iterator(MapHelper); Iterator; ++Iterator)
923       Объявляет — FStructuredArchive::FRecord EntryRecord = EntriesArray.EnterElement().EnterRecord();
925       Объявляет — uint8* ValuePairPtr = MapHelper.GetPairPtr(Iterator);
927       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
928       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
929       Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), ValuePairPtr)
932       Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
933       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
934       Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), ValuePairPtr + MapLayout.ValueOffset)
```

<a id="sym-1245834"></a>

## FMapProperty::SerializeItem::__anon98f3f8b50102

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 613 · function

```
FMapProperty::SerializeItem::__anon98f3f8b50102(FStructuredArchive::FArray& Array, uint8* PairPtr)
```

Лямбда AST · строки 613–625

```
612 Захват лямбды — [this, Context, &UnderlyingArchive]
614 Объявляет — FStructuredArchive::FRecord EntryRecord = Array.EnterElement().EnterRecord();
616 Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Key});
617 Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, KeyProp, this);
618 Вызывает KeyProp->SerializeItem(EntryRecord.EnterField(TEXT("Key")), PairPtr)
621 Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {UE::NAME_Value});
622 Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ValueProp, this);
623 Вызывает ValueProp->SerializeItem(EntryRecord.EnterField(TEXT("Value")), PairPtr + MapLayout.ValueOffset)
```

<a id="sym-1245835"></a>

## FMapProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 941 · function

```
bool FMapProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 941–945

```
943 Вызывает UE_LOGF( LogProperty, Error, "Replicated TMaps are not supported." )
944 Возвращает 1
```

<a id="sym-1245836"></a>

## FMapProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 947 · function

```
void FMapProperty::Serialize(FArchive & Ar)
```

AST · строки 947–953

```
949 Вызывает Super::Serialize( Ar )
951 Вызывает SerializeSingleField(Ar, KeyProp, this)
952 Вызывает SerializeSingleField(Ar, ValueProp, this)
```

<a id="sym-1245837"></a>

## FMapProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 955 · function

```
void FMapProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 955–966

```
957 Вызывает Super::AddReferencedObjects(Collector)
958 Если (KeyProp)
960   Вызывает KeyProp->AddReferencedObjects(Collector)
962 Если (ValueProp)
964   Вызывает ValueProp->AddReferencedObjects(Collector)
```

<a id="sym-1245838"></a>

## FMapProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 968 · function

```
FString FMapProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & KeyTypeText,const FString & InKeyExtendedTypeText,const FString & ValueTypeText,const FString & InValueExtendedTypeText) const
```

AST · строки 968–992

```
970 Если (ExtendedTypeText)
973   Объявляет — FString KeyExtendedTypeText = InKeyExtendedTypeText;
974   Если ((KeyExtendedTypeText.Len() && KeyExtendedTypeText.Right(1) == TEXT(">")) || (!KeyExtendedTypeText.Len() && KeyTypeText.Len() && KeyTypeText.Right(1) == TEXT(">")))
977     Обновляет KeyExtendedTypeText операцией += с TEXT(" ")
981   Объявляет — FString ValueExtendedTypeText = InValueExtendedTypeText;
982   Если ((ValueExtendedTypeText.Len() && ValueExtendedTypeText.Right(1) == TEXT(">")) || (!ValueExtendedTypeText.Len() && ValueTypeText.Len() && ValueTypeText.Right(1) == TEXT(">")))
985     Обновляет ValueExtendedTypeText операцией += с TEXT(" ")
988   Записывает в *ExtendedTypeText значение FString::Printf(TEXT("<%s%s,%s%s>"), *KeyTypeText, *KeyExtendedTypeText, *ValueTypeText, *ValueExtendedTypeText)
991 Возвращает TEXT("TMap")
```

<a id="sym-1245839"></a>

## FMapProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 994 · function

```
FString FMapProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 994–1009

```
996 Вызывает checkSlow(KeyProp)
997 Вызывает checkSlow(ValueProp)
999 Объявляет — FString KeyTypeText, KeyExtendedTypeText;
1000 Объявляет — FString ValueTypeText, ValueExtendedTypeText;
1002 Если (ExtendedTypeText)
1004   Записывает в KeyTypeText значение KeyProp->GetCPPType(&KeyExtendedTypeText, CPPExportFlags & ~CPPF_ArgumentOrReturnValue)
1005   Записывает в ValueTypeText значение ValueProp->GetCPPType(&ValueExtendedTypeText, CPPExportFlags & ~CPPF_ArgumentOrReturnValue)
1008 Возвращает GetCPPTypeCustom(ExtendedTypeText, CPPExportFlags, KeyTypeText, KeyExtendedTypeText, ValueTypeText, ValueExtendedTypeText)
```

<a id="sym-1245840"></a>

## FMapProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1011 · function

```
FString FMapProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 1011–1017

```
1013 Вызывает checkSlow(KeyProp)
1014 Вызывает checkSlow(ValueProp)
1015 Записывает в ExtendedTypeText значение FString::Printf(TEXT("%s,%s"), *KeyProp->GetCPPType(), *ValueProp->GetCPPType())
1016 Возвращает TEXT("TMAP")
```

<a id="sym-1245841"></a>

## FMapProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1019 · function

```
void FMapProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST с фрагментами · строки 1019–1156

```
1021 Вызывает checkSlow(KeyProp)
1022 Вызывает checkSlow(ValueProp)
1024 Объявляет — uint8* TempMapStorage = nullptr;
1025 Объявляет — void* PropertyValuePtr = nullptr;
1026 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
1029   Записывает в TempMapStorage значение (uint8*)AllocateAndInitializeValue()
1030   Записывает в PropertyValuePtr значение TempMapStorage
1031   Вызывает FProperty::GetValue_InContainer(ContainerOrPropertyPtr, PropertyValuePtr)
1033 Иначе
1035   Записывает в PropertyValuePtr значение PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType)
1038 Операция — ON_SCOPE_EXIT { DestroyAndFreeValue(TempMapStorage); }
1043 Объявляет — FScriptMapHelper MapHelper(this, PropertyValuePtr);
1045 Если (MapHelper.Num() == 0)
1047   Обновляет ValueStr операцией += с TEXT("()")
1048   Завершает вызов без значения
1051 Объявляет — const bool bExternalEditor = (0 != (PPF_ExternalEditor & PortFlags));
1053 Объявляет — uint8* StructDefaults = nullptr;
1054 Если (FStructProperty* StructValueProp = CastField<FStructProperty>(ValueProp))
1056   Вызывает checkSlow(StructValueProp->Struct)
1058   Если (!bExternalEditor)
1061     Записывает в StructDefaults значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
1062     Вызывает ValueProp->InitializeValue(StructDefaults + MapLayout.ValueOffset)
1065 Операция — ON_SCOPE_EXIT { if (StructDefaults) { ValueProp->DestroyValue(StructDefaults + MapLayout.ValueOffset); FMemory::Free(StructDefaults); } }
1074 Объявляет — FScriptMapHelper DefaultMapHelper(this, DefaultValue);
1076 Объявляет — uint8* PropData = MapHelper.GetPairPtrWithoutCheck(0);
1077 Если (PortFlags & PPF_BlueprintDebugView)
1079   Объявляет — int32 Index = 0;
1080   Объявляет — bool bFirst = true;
1081   Цикл — for (int32 Count = MapHelper.Num(); Count; PropData += MapLayout.SetLayout.Size, ++Index)
1083     Если (MapHelper.IsValidIndex(Index))
1085       Если (bFirst)
1087         Записывает в bFirst значение false
1089       Иначе
1091         Обновляет ValueStr операцией += с TCHAR('\n')
1094       Обновляет ValueStr операцией += с TEXT("[")
1095       Вызывает KeyProp->ExportText_Internal(ValueStr, PropData, EPropertyPointerType::Direct, nullptr, Parent, PortFlags | PPF_Delimited, ExportRootScope)
1096       Обновляет ValueStr операцией += с TEXT("] ")
1099       Объявляет — uint8* PropDefault = StructDefaults ? StructDefaults : DefaultValue ? DefaultMapHelper.FindMapPairPtrWithKey(PropData) : nullptr;
1101       Если (bExternalEditor)
1104         Записывает в PropDefault значение PropData
1107       Вызывает ValueProp->ExportText_Internal(ValueStr, PropData + MapLayout.ValueOffset, EPropertyPointerType::Direct, PropDefault + MapLayout.ValueOffset, Parent, PortFlags | PPF_Delimited, ExportRootScope)
1109       Операция — --Count
1113 Иначе
1115   Объявляет — int32 Index = 0;
1116   Объявляет — bool bFirst = true;
1117   Цикл — for (int32 Count = MapHelper.Num(); Count; PropData += MapLayout.SetLayout.Size, ++Index)
1119     Если (MapHelper.IsValidIndex(Index))
1121       Если (bFirst)
1123         Обновляет ValueStr операцией += с TCHAR('(')
1124         Записывает в bFirst значение false
1126       Иначе
1128         Обновляет ValueStr операцией += с TCHAR(',')
1131       Обновляет ValueStr операцией += с TEXT("(")
1133       Вызывает KeyProp->ExportText_Internal(ValueStr, PropData, EPropertyPointerType::Direct, nullptr, Parent, PortFlags | PPF_Delimited, ExportRootScope)
1135       Обновляет ValueStr операцией += с TEXT(", ")
1138       Объявляет — uint8* PropDefault = StructDefaults ? StructDefaults : DefaultValue ? DefaultMapHelper.FindMapPairPtrWithKey(PropData) : nullptr;
1140       Если (bExternalEditor)
1143         Записывает в PropDefault значение PropData
1146       Вызывает ValueProp->ExportText_Internal(ValueStr, PropData + MapLayout.ValueOffset, EPropertyPointerType::Direct, PropDefault + MapLayout.ValueOffset, Parent, PortFlags | PPF_Delimited, ExportRootScope)
1148       Обновляет ValueStr операцией += с TEXT(")")
1150       Операция — --Count
1154   Обновляет ValueStr операцией += с TEXT(")")
```

<a id="sym-1245842"></a>

## FMapProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1158 · function

```
const TCHAR * FMapProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST с фрагментами · строки 1158–1288

```
1160 Вызывает checkSlow(KeyProp)
1161 Вызывает checkSlow(ValueProp)
1163 Объявляет — FScriptMapHelper MapHelper(this, PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType));
1164 Объявляет — uint8* TempMapStorage = nullptr;
1166 Операция — ON_SCOPE_EXIT { if (TempMapStorage) { // TempMap is used by property setter so if it was allocated call the setter now FProperty::SetValue_InContainer(ContainerOrPropertyPtr, TempMapStorage); // Destroy and free the temp map used by property setter DestroyAndFreeValue(TempMapStorage); } }
1178 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
1181   Записывает в TempMapStorage значение (uint8*)AllocateAndInitializeValue()
1183   Записывает в MapHelper значение FScriptMapHelper(this, TempMapStorage)
1186 Вызывает MapHelper.EmptyValues()
1190 Если (*Buffer++ != TCHAR('('))
1192   Возвращает nullptr
1195 Вызывает SkipWhitespace(Buffer)
1196 Если (*Buffer == TCHAR(')'))
1198   Возвращает Buffer + 1
1201 Объявляет — uint8* TempPairStorage = (uint8*)FMemory::Malloc(MapLayout.ValueOffset + ValueProp->GetElementSize());
1203 Объявляет — bool bSuccess = false;
1204 Операция — ON_SCOPE_EXIT { FMemory::Free(TempPairStorage)
1210 Если (!bSuccess)
1212   Вызывает MapHelper.EmptyValues()
```

<a id="sym-1245843"></a>

## FMapProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1290 · function

```
void FMapProperty::AddCppProperty(FProperty * Property)
```

AST · строки 1290–1307

```
1292 Вызывает check(Property)
1294 Если (!KeyProp)
1297   Вызывает check(!KeyProp)
1298   Вызывает ensureAlwaysMsgf(Property->HasAllPropertyFlags(CPF_HasGetValueTypeHash), TEXT("Attempting to create Map Property with unhashable key type: %s - Provide a GetTypeHash function!"), *Property->GetName())
1299   Записывает в KeyProp значение Property
1301 Иначе
1304   Вызывает check(!ValueProp)
1305   Записывает в ValueProp значение Property
```

<a id="sym-1245844"></a>

## FMapProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1309 · function

```
void FMapProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST · строки 1309–1348

```
1311 Вызывает check(Count == 1)
1313 Если (Dest == Src)
1315   Завершает вызов без значения
1318 Объявляет — FScriptMapHelper SrcMapHelper (this, Src);
1319 Объявляет — FScriptMapHelper DestMapHelper(this, Dest);
1321 Объявляет — int32 Num = SrcMapHelper.Num();
1322 Вызывает DestMapHelper.EmptyValues(Num)
1324 Если (Num == 0)
1326   Завершает вызов без значения
1329 Вызывает checkf(SrcMapHelper.GetMaxIndex() >= Num, TEXT("Corrupt source map: Num = %d, MaxIndex = %d"), Num, SrcMapHelper.GetMaxIndex())
1331 Цикл — for (int32 SrcIndex = 0; Num; ++SrcIndex)
1333   Если (SrcMapHelper.IsValidIndex(SrcIndex))
1335     Объявляет — int32 DestIndex = DestMapHelper.AddDefaultValue_Invalid_NeedsRehash();
1337     Объявляет — uint8* SrcData = SrcMapHelper .GetPairPtrWithoutCheck(SrcIndex);
1338     Объявляет — uint8* DestData = DestMapHelper.GetPairPtrWithoutCheck(DestIndex);
1340     Вызывает KeyProp ->CopyCompleteValue_InContainer(DestData, SrcData)
1341     Вызывает ValueProp->CopyCompleteValue_InContainer(DestData, SrcData)
1343     Операция — --Num
1347 Вызывает DestMapHelper.Rehash()
```

<a id="sym-1245845"></a>

## FMapProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1350 · function

```
void FMapProperty::ClearValueInternal(void * Data) const
```

AST · строки 1350–1354

```
1352 Объявляет — FScriptMapHelper MapHelper(this, Data);
1353 Вызывает MapHelper.EmptyValues()
```

<a id="sym-1245846"></a>

## FMapProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1356 · function

```
void FMapProperty::DestroyValueInternal(void * Data) const
```

AST · строки 1356–1363

```
1358 Объявляет — FScriptMapHelper MapHelper(this, Data);
1359 Вызывает MapHelper.EmptyValues()
1362 Вызывает ((FScriptMap*)Data)->~FScriptMap()
```

<a id="sym-1245847"></a>

## FMapProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1365 · function

```
bool FMapProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 1365–1370

```
1367 Вызывает check(KeyProp)
1368 Вызывает check(ValueProp)
1369 Возвращает KeyProp->ContainsFinishDestroy(EncounteredStructProps) || ValueProp->ContainsFinishDestroy(EncounteredStructProps)
```

<a id="sym-1245848"></a>

## FMapProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1372 · function

```
void FMapProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 1372–1402

```
1374 Если (!Data)
1376   Завершает вызов без значения
1379 Вызывает check(KeyProp)
1380 Вызывает check(ValueProp)
1382 Объявляет — const bool bMayHaveFinishDestroyKey = (KeyProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)) == 0;
1383 Объявляет — const bool bMayHaveFinishDestroyValue = (ValueProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)) == 0;
1385 Если (bMayHaveFinishDestroyKey || bMayHaveFinishDestroyValue)
1388   Объявляет — FScriptMapHelper MapHelper(this, Data);
1389   Цикл — for (FScriptMapHelper::FIterator It(MapHelper.CreateIterator()); It; ++It)
1391     Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(It);
1392     Если (bMayHaveFinishDestroyKey)
1394       Вызывает KeyProp->FinishDestroy(PairPtr)
1396     Если (bMayHaveFinishDestroyValue)
1398       Вызывает ValueProp->FinishDestroy(PairPtr + MapLayout.ValueOffset)
```

<a id="sym-1245849"></a>

## FMapProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1412 · function

```
void FMapProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 1412–1472

```
1414 Если (!Data)
1416   Завершает вызов без значения
1419 Объявляет — const bool bUsesDynamicInstancing = InOwner->GetClass()->ShouldUseDynamicSubobjectInstancing();
1420 Объявляет — const bool bInstancedKey = KeyProp ->ContainsInstancedObjectProperty() || bUsesDynamicInstancing;
1421 Объявляет — const bool bInstancedValue = ValueProp->ContainsInstancedObjectProperty() || bUsesDynamicInstancing;
1423 Если (!bInstancedKey && !bInstancedValue)
1425   Завершает вызов без значения
1428 Объявляет — FScriptMapHelper MapHelper(this, Data);
1430 Если (DefaultData)
1432   Объявляет — FScriptMapHelper DefaultMapHelper(this, DefaultData);
1433   Цикл — for (FScriptMapHelper::FIterator It(MapHelper.CreateIterator()); It; ++It)
1435     Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(It);
1436     Объявляет — const uint8* DefaultPairPtr = DefaultMapHelper.FindMapPairPtrWithKey(PairPtr, /*IndexHint*/ It.GetLogicalIndex());
1438     Если (bInstancedKey)
1440       Вызывает KeyProp->InstanceSubobjects(PairPtr, DefaultPairPtr, InOwner, InstanceGraph)
1443     Если (bInstancedValue)
1445       Вызывает ValueProp->InstanceSubobjects(PairPtr + MapLayout.ValueOffset, DefaultPairPtr ? DefaultPairPtr + MapLayout.ValueOffset : nullptr, InOwner, InstanceGraph)
1449 Иначе
1451   Цикл — for (FScriptMapHelper::FIterator It(MapHelper.CreateIterator()); It; ++It)
1453     Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(It);
1455     Если (bInstancedKey)
1457       Вызывает KeyProp->InstanceSubobjects(PairPtr, nullptr, InOwner, InstanceGraph)
1460     Если (bInstancedValue)
1462       Вызывает ValueProp->InstanceSubobjects(PairPtr + MapLayout.ValueOffset, nullptr, InOwner, InstanceGraph)
1468 Если (bInstancedKey)
1470   Вызывает MapHelper.Rehash()
```

<a id="sym-1245850"></a>

## FMapProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1474 · function

```
bool FMapProperty::SameType(const FProperty * Other) const
```

AST · строки 1474–1478

```
1476 Объявляет — FMapProperty* MapProp = (FMapProperty*)Other;
1477 Возвращает Super::SameType(Other) && KeyProp && ValueProp && KeyProp->SameType(MapProp->KeyProp) && ValueProp->SameType(MapProp->ValueProp)
```

<a id="sym-1245851"></a>

## FMapProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1480 · function

```
EConvertFromTypeResult FMapProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST с фрагментами · строки 1480–1750

```
1483 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1485 Вызывает checkSlow(KeyProp)
1486 Вызывает checkSlow(ValueProp)
1488 Если (FStructProperty* KeyPropAsStruct = CastField<FStructProperty>(KeyProp))
1490   Если (!KeyPropAsStruct->Struct || (KeyPropAsStruct->Struct->GetCppStructOps() && !KeyPropAsStruct->Struct->GetCppStructOps()->HasGetTypeHash()))
1494     Вызывает ensureMsgf(false, TEXT("Map Property %s has an unhashable key type %s and will lose its saved data. Package: %s"), *Tag.Name.ToString(), *KeyPropAsStruct->Struct->GetFName().ToString(), *UnderlyingArchive.GetArchiveName())
1497     Объявляет — FScriptMapHelper ScriptMapHelper(this, ContainerPtrToValuePtr<void>(Data));
1498     Вызывает ScriptMapHelper.EmptyValues()
1500     Возвращает EConvertFromTypeResult::CannotConvert
1504 Если (Tag.Type != NAME_MapProperty)
1506   Возвращает EConvertFromTypeResult::UseSerializeItem
1509 Объявляет — const UE::FPropertyTypeName KeyType = Tag.GetType().GetParameter(0);
1510 Объявляет — const UE::FPropertyTypeName ValueType = Tag.GetType().GetParameter(1);
1511 Объявляет — const FName KeyTypeName = KeyType.GetName();
1512 Объявляет — const FName ValueTypeName = ValueType.GetName();
1513 Объявляет — bool bCanSerializeKey;
1514 Объявляет — bool bCanSerializeValue;
1516 Объявляет — const FPackageFileVersion Version = UnderlyingArchive.UEVer();
1517 Если (Version >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
1519   Записывает в bCanSerializeKey значение KeyProp->CanSerializeFromTypeName(KeyType)
1520   Записывает в bCanSerializeValue значение ValueProp->CanSerializeFromTypeName(ValueType)
1521   Если (bCanSerializeKey && bCanSerializeValue)
1523     Возвращает EConvertFromTypeResult::UseSerializeItem
1526 Иначе
1528   Объявляет — const auto IsPotentiallyUnsafeByteProperty = []( const FProperty* P ) { #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS if(const FByteProperty* ByteProperty = CastField<FByteProperty>(P)) { // byte properties with enums are unambiguously enum properties // but if no enum was declared we cannot know if it's a pure // byte property or an enum property that lost its enum: // disaster recovery is possible, but better to just resave the asset // post PROPERTY_TAG_COMPLETE_TYPE_NAME: return ByteProperty->Enum == nullptr; } #endif // UE_INTERNAL_UNIVERSAL_PLACEHOLDERS return false; };
1543   Записывает в bCanSerializeKey значение (KeyTypeName == KeyProp->GetID())
1544   Если (bCanSerializeKey && IsPotentiallyUnsafeByteProperty(KeyProp))
1546     Возвращает EConvertFromTypeResult::CannotConvert
1548   Записывает в bCanSerializeValue значение (ValueTypeName == ValueProp->GetID())
1549   Если (bCanSerializeValue && IsPotentiallyUnsafeByteProperty(ValueProp))
1551     Возвращает EConvertFromTypeResult::CannotConvert
1553   Если ((bCanSerializeKey || KeyTypeName.IsNone()) && (bCanSerializeValue || ValueTypeName.IsNone()))
1555     Возвращает EConvertFromTypeResult::UseSerializeItem
1559 Если (Tag.bExperimentalOverridableLogic)
1561   Возвращает EConvertFromTypeResult::CannotConvert
1564 Объявляет — const auto SerializeOrConvert = [Context = FUObjectThreadContext::Get().GetSerializeContext()](bool bCanSerialize, FProperty* Inner, const FPropertyTag& InnerTag, FName InnerName, FStructuredArchive::FSlot InnerSlot, uint8* InnerData, const UStruct* InnerDefaultsStruct) -> bool { UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {InnerName}); if (!bCanSerialize) { switch (Inner->ConvertFromType(InnerTag, InnerSlot, InnerData, InnerDefaultsStruct, nullptr)) { case EConvertFromTypeResult::Converted: case EConvertFromTypeResult::Serialized: return true; case EConvertFromTypeResult::CannotConvert: return false; case EConvertFromTypeResult::UseSerializeItem: if (InnerTag.Type != Inner->GetID()) { return false; } // Fall through to default SerializeItem break; default: checkNoEntry(); return false; } } uint8* DestAddress = Inner->ContainerPtrToValuePtr<uint8>(InnerData, InnerTag.ArrayIndex); Inner->SerializeItem(InnerSlot, DestAddress); return true; };
1595 Объявляет — FScriptMapHelper MapHelper(this, ContainerPtrToValuePtr<void>(Data));
1597 Объявляет — uint8* TempKeyValueStorage = nullptr;
1598 Операция — ON_SCOPE_EXIT { if (TempKeyValueStorage) { KeyProp->DestroyValue(TempKeyValueStorage); FMemory::Free(TempKeyValueStorage); } }
1607 Объявляет — FPropertyTag KeyPropertyTag;
1608 Вызывает KeyPropertyTag.SetProperty(KeyProp)
1609 Вызывает KeyPropertyTag.SetType(KeyType)
1610 Записывает в KeyPropertyTag.Name значение Tag.Name
1611 Записывает в KeyPropertyTag.ArrayIndex значение 0
1613 Объявляет — FPropertyTag ValuePropertyTag;
1614 Вызывает ValuePropertyTag.SetProperty(ValueProp)
1615 Вызывает ValuePropertyTag.SetType(ValueType)
1616 Записывает в ValuePropertyTag.Name значение Tag.Name
1617 Записывает в ValuePropertyTag.ArrayIndex значение 0
1619 Объявляет — bool bConversionSucceeded = true;
1621 Объявляет — FStructuredArchive::FRecord ValueRecord = Slot.EnterRecord();
1626 Объявляет — int32 NumKeysToRemove = 0;
1627 Объявляет — FStructuredArchive::FArray KeysToRemoveArray = ValueRecord.EnterArray(TEXT("KeysToRemove"), NumKeysToRemove);
1628 Объявляет — const bool bReplaceMap = NumKeysToRemove == INDEX_NONE;
1630 Если (NumKeysToRemove && !bReplaceMap)
1632   Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
1633   Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
1635   Если (SerializeOrConvert(bCanSerializeKey, KeyProp, KeyPropertyTag, UE::NAME_Key, KeysToRemoveArray.EnterElement(), TempKeyValueStorage, DefaultsStruct))
1638     Объявляет — int32 Found = MapHelper.FindMapIndexWithKey(TempKeyValueStorage);
1639     Если (Found != INDEX_NONE)
1641       Вызывает MapHelper.RemoveAt(Found)
1645     Цикл — for (int32 I = 1; I < NumKeysToRemove; ++I)
1647       Вызывает verify(SerializeOrConvert(bCanSerializeKey, KeyProp, KeyPropertyTag, UE::NAME_Key, KeysToRemoveArray.EnterElement(), TempKeyValueStorage, DefaultsStruct))
1648       Записывает в Found значение MapHelper.FindMapIndexWithKey(TempKeyValueStorage)
1649       Если (Found != INDEX_NONE)
1651         Вызывает MapHelper.RemoveAt(Found)
1655   Иначе
1657     Записывает в bConversionSucceeded значение false
1661 Объявляет — int32 Num = 0;
1662 Объявляет — FStructuredArchive::FArray EntriesArray = ValueRecord.EnterArray(TEXT("Entries"), Num);
1664 Если (bConversionSucceeded)
1666   Если (bReplaceMap)
1668     Вызывает MapHelper.EmptyValues(Num)
1671   Если (Num != 0)
1673     Если (TempKeyValueStorage == nullptr)
1675       Записывает в TempKeyValueStorage значение (uint8*)FMemory::Malloc(MapLayout.SetLayout.Size)
1676       Вызывает KeyProp->InitializeValue(TempKeyValueStorage)
1679     Объявляет — FStructuredArchive::FRecord FirstPropertyRecord = EntriesArray.EnterElement().EnterRecord();
1681     Если (SerializeOrConvert(bCanSerializeKey, KeyProp, KeyPropertyTag, UE::NAME_Key, FirstPropertyRecord.EnterField(TEXT("Key")), TempKeyValueStorage, DefaultsStruct))
1684       Объявляет — bool bKeyAlreadyPresent = true;
1685       Объявляет — int32 NextPairIndex = MapHelper.FindMapIndexWithKey(TempKeyValueStorage);
1686       Если (NextPairIndex == INDEX_NONE)
1688         Записывает в bKeyAlreadyPresent значение false
1689         Записывает в NextPairIndex значение MapHelper.AddDefaultValue_Invalid_NeedsRehash()
1692       Объявляет — uint8* NextPairPtr = MapHelper.GetPairPtrWithoutCheck(NextPairIndex);
1694       Вызывает KeyProp->CopyCompleteValue_InContainer(NextPairPtr, TempKeyValueStorage)
1697       Если (SerializeOrConvert(bCanSerializeValue, ValueProp, ValuePropertyTag, UE::NAME_Value, FirstPropertyRecord.EnterField(TEXT("Value")), NextPairPtr, DefaultsStruct))
1700         Цикл — for (int32 I = 1; I < Num; ++I)
1702           Объявляет — FStructuredArchive::FRecord PropertyRecord = EntriesArray.EnterElement().EnterRecord();
1704           Вызывает verify(SerializeOrConvert(bCanSerializeKey, KeyProp, KeyPropertyTag, UE::NAME_Key, PropertyRecord.EnterField(TEXT("Key")), TempKeyValueStorage, DefaultsStruct))
1705           Записывает в NextPairIndex значение MapHelper.FindMapIndexWithKey(TempKeyValueStorage)
1706           Если (NextPairIndex == INDEX_NONE)
1708             Записывает в NextPairIndex значение MapHelper.AddDefaultValue_Invalid_NeedsRehash()
1711           Записывает в NextPairPtr значение MapHelper.GetPairPtrWithoutCheck(NextPairIndex)
1713           Вызывает KeyProp->CopyCompleteValue_InContainer(NextPairPtr, TempKeyValueStorage)
1714           Вызывает verify(SerializeOrConvert(bCanSerializeValue, ValueProp, ValuePropertyTag, UE::NAME_Value, PropertyRecord.EnterField(TEXT("Value")), NextPairPtr, DefaultsStruct))
1717       Иначе
1719         Если (!bKeyAlreadyPresent)
1721           Вызывает MapHelper.EmptyValues()
1724         Записывает в bConversionSucceeded значение false
1727     Иначе
1729       Записывает в bConversionSucceeded значение false
1732     Вызывает MapHelper.Rehash()
1737 Если (!bConversionSucceeded)
1739   Вызывает UE_LOGF(LogClass, Warning, "Map Element Type mismatch in %ls - Previous (%ls to %ls) Current (%ls to %ls) for package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(KeyPropertyTag.GetType()), *WriteToString<32>(ValuePropertyTag.GetType()), *WriteToString<32>(UE::FPropertyTypeName(KeyProp)), *WriteToString<32>(UE::FPropertyTypeName(ValueProp)), *UnderlyingArchive.GetArchiveName())
1749 Возвращает bConversionSucceeded ? EConvertFromTypeResult::Converted : EConvertFromTypeResult::CannotConvert
```

<a id="sym-1245852"></a>

## FMapProperty::ConvertFromType::__anon98f3f8b50202

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1529 · function

```
FMapProperty::ConvertFromType::__anon98f3f8b50202( const FProperty* P )
```

Лямбда AST · строки 1529–1542

```
1528 Захват лямбды — []
1530 Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
1531   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(P))
1538     Возвращает ByteProperty->Enum == nullptr
1541 Возвращает false
```

<a id="sym-1245853"></a>

## FMapProperty::ConvertFromType::__anon98f3f8b50302

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1565 · function

```
bool FMapProperty::ConvertFromType::__anon98f3f8b50302(bool bCanSerialize, FProperty* Inner, const FPropertyTag& InnerTag, FName InnerName, FStructuredArchive::FSlot InnerSlot, uint8* InnerData, const UStruct* InnerDefaultsStruct)
```

Лямбда AST · строки 1565–1593

```
1564 Захват лямбды — [Context = FUObjectThreadContext::Get().GetSerializeContext()]
1566 Объявляет — UE::FSerializedPropertyPathScope SerializedPropertyPath(Context, {InnerName});
1568 Если (!bCanSerialize)
1570   Выбор ветви — switch (Inner->ConvertFromType(InnerTag, InnerSlot, InnerData, InnerDefaultsStruct, nullptr))
1572     Ветка EConvertFromTypeResult::Converted
1573     Ветка EConvertFromTypeResult::Serialized
1574       Возвращает true
1575     Ветка EConvertFromTypeResult::CannotConvert
1576       Возвращает false
1577     Ветка EConvertFromTypeResult::UseSerializeItem
1578       Если (InnerTag.Type != Inner->GetID())
1580         Возвращает false
1583       Выходит из ближайшего цикла или switch — break;
1584     Ветка default
1585       Вызывает checkNoEntry()
1586       Возвращает false
1590 Объявляет — uint8* DestAddress = Inner->ContainerPtrToValuePtr<uint8>(InnerData, InnerTag.ArrayIndex);
1591 Вызывает Inner->SerializeItem(InnerSlot, DestAddress)
1592 Возвращает true
```

<a id="sym-1245854"></a>

## FMapProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1753 · function

```
void FMapProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 1753–1764

```
1755 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
1756 Если (KeyProp)
1758   Вызывает KeyProp->AppendSchemaHash(Builder, bSkipEditorOnly)
1760 Если (ValueProp)
1762   Вызывает ValueProp->AppendSchemaHash(Builder, bSkipEditorOnly)
```

<a id="sym-1245855"></a>

## FScriptMapHelper::Rehash

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1767 · function

```
void FScriptMapHelper::Rehash()
```

AST · строки 1767–1776

```
1769 Вызывает WithScriptMap([this](auto* Map) { // Moved out-of-line to maybe fix a weird link error Map->Rehash(MapLayout, [this](const void* Src) { return KeyProp->GetValueTypeHash(Src); }); })
```

<a id="sym-1245856"></a>

## FScriptMapHelper::Rehash::__anon98f3f8b50402

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1770 · function

```
FScriptMapHelper::Rehash::__anon98f3f8b50402(auto* Map)
```

Лямбда AST · строки 1770–1775

```
1769 Захват лямбды — [this]
1772 Вызывает Map->Rehash(MapLayout, [this](const void* Src) { return KeyProp->GetValueTypeHash(Src); })
```

<a id="sym-1245857"></a>

## FScriptMapHelper::Rehash::__anon98f3f8b50402::__anon98f3f8b50502

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1772 · function

```
FScriptMapHelper::Rehash::__anon98f3f8b50402::__anon98f3f8b50502(const void* Src)
```

Лямбда AST · строки 1772–1774

```
1772 Захват лямбды — [this]
1773 Возвращает KeyProp->GetValueTypeHash(Src)
```

<a id="sym-1245858"></a>

## FMapProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1778 · function

```
FField * FMapProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 1778–1789

```
1780 Если (KeyProp && KeyProp->GetFName() == InName)
1782   Возвращает KeyProp
1784 Иначе
1784   Если (ValueProp && ValueProp->GetFName() == InName)
1786     Возвращает ValueProp
1788 Возвращает nullptr
```

<a id="sym-1245859"></a>

## FMapProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1791 · function

```
void FMapProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 1791–1803

```
1793 Если (KeyProp)
1795   Вызывает OutFields.Add(KeyProp)
1796   Вызывает KeyProp->GetInnerFields(OutFields)
1798 Если (ValueProp)
1800   Вызывает OutFields.Add(ValueProp)
1801   Вызывает ValueProp->GetInnerFields(OutFields)
```

<a id="sym-1245860"></a>

## FMapProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1805 · function

```
void * FMapProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,const int32 LogicalIndex) const
```

AST · строки 1805–1821

```
1807 Вызывает checkf(Inner == KeyProp || Inner == ValueProp, TEXT("Inner property must be either KeyProp or ValueProp"))
1809 Объявляет — FScriptMapHelper MapHelper(this, InValueAddress);
1810 Объявляет — const int32 InternalIndex = MapHelper.FindInternalIndex(LogicalIndex);
1811 Если (InternalIndex != INDEX_NONE)
1813   Если (Inner == KeyProp)
1815     Возвращает MapHelper.GetKeyPtr(InternalIndex)
1818   Возвращает MapHelper.GetValuePtr(InternalIndex)
1820 Возвращает nullptr
```

<a id="sym-1245861"></a>

## FMapProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1823 · function

```
bool FMapProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

AST · строки 1823–1835

```
1825 Если (Super::UseBinaryOrNativeSerialization(Ar))
1827   Возвращает true
1830 Объявляет — const FProperty* LocalKeyProp = KeyProp;
1831 Объявляет — const FProperty* LocalValueProp = ValueProp;
1832 Вызывает check(LocalKeyProp)
1833 Вызывает check(LocalValueProp)
1834 Возвращает LocalKeyProp->UseBinaryOrNativeSerialization(Ar) || LocalValueProp->UseBinaryOrNativeSerialization(Ar)
```

<a id="sym-1245862"></a>

## FMapProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1837 · function

```
bool FMapProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 1837–1859

```
1839 Если (!Super::LoadTypeName(Type, Tag))
1841   Возвращает false
1844 Объявляет — const UE::FPropertyTypeName KeyType = Type.GetParameter(0);
1845 Объявляет — const UE::FPropertyTypeName ValueType = Type.GetParameter(1);
1846 Объявляет — FField* KeyField = FField::TryConstruct(KeyType.GetName(), this, GetFName());
1847 Объявляет — FField* ValueField = FField::TryConstruct(ValueType.GetName(), this, GetFName());
1848 Объявляет — FProperty* KeyProperty = CastField<FProperty>(KeyField);
1849 Объявляет — FProperty* ValueProperty = CastField<FProperty>(ValueField);
1850 Если (KeyProperty && ValueProperty && KeyProperty->LoadTypeName(KeyType, Tag) && ValueProperty->LoadTypeName(ValueType, Tag))
1852   Записывает в KeyProp значение KeyProperty
1853   Записывает в ValueProp значение ValueProperty
1854   Возвращает true
1856 Операция — delete KeyField
1857 Операция — delete ValueField
1858 Возвращает false
```

<a id="sym-1245863"></a>

## FMapProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1861 · function

```
void FMapProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 1861–1873

```
1863 Вызывает Super::SaveTypeName(Type)
1865 Объявляет — const FProperty* LocalKeyProp = KeyProp;
1866 Объявляет — const FProperty* LocalValueProp = ValueProp;
1867 Вызывает check(LocalKeyProp)
1868 Вызывает check(LocalValueProp)
1869 Вызывает Type.BeginParameters()
1870 Вызывает LocalKeyProp->SaveTypeName(Type)
1871 Вызывает LocalValueProp->SaveTypeName(Type)
1872 Вызывает Type.EndParameters()
```

<a id="sym-1245864"></a>

## FMapProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1875 · function

```
bool FMapProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 1875–1887

```
1877 Если (!Super::CanSerializeFromTypeName(Type))
1879   Возвращает false
1882 Объявляет — const FProperty* LocalKeyProp = KeyProp;
1883 Объявляет — const FProperty* LocalValueProp = ValueProp;
1884 Вызывает check(LocalKeyProp)
1885 Вызывает check(LocalValueProp)
1886 Возвращает LocalKeyProp->CanSerializeFromTypeName(Type.GetParameter(0)) && LocalValueProp->CanSerializeFromTypeName(Type.GetParameter(1))
```

<a id="sym-1245865"></a>

## FMapProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1889 · function

```
EPropertyVisitorControlFlow FMapProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1889–1938

```
1891 Объявляет — FScriptMapHelper MapHelper(this, Context.Data.PropertyData);
1894 Записывает в Context.Path.Top().bContainsInnerProperties значение MapHelper.Num() > 0
1896 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
1898 Если (RetVal == EPropertyVisitorControlFlow::StepInto)
1900   Вызывает checkf(KeyProp && ValueProp, TEXT("Expecting a valid inner property type"))
1902   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
1906     Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(KeyProp, It.GetLogicalIndex(), EPropertyVisitorInfoType::MapKey));
1907     Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(MapHelper.GetKeyPtr(It));
1909     Записывает в RetVal значение KeyProp->Visit(SubContext, InFunc)
1910     Если (RetVal == EPropertyVisitorControlFlow::Stop)
1912       Возвращает EPropertyVisitorControlFlow::Stop
1914     Если (RetVal == EPropertyVisitorControlFlow::StepOut)
1916       Возвращает EPropertyVisitorControlFlow::StepOver
1922     Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(ValueProp, It.GetLogicalIndex(), EPropertyVisitorInfoType::MapValue));
1923     Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(MapHelper.GetValuePtr(It));
1925     Записывает в RetVal значение ValueProp->Visit(SubContext, InFunc)
1926     Если (RetVal == EPropertyVisitorControlFlow::Stop)
1928       Возвращает EPropertyVisitorControlFlow::Stop
1930     Если (RetVal == EPropertyVisitorControlFlow::StepOut)
1932       Возвращает EPropertyVisitorControlFlow::StepOver
1937 Возвращает RetVal
```

<a id="sym-1245866"></a>

## FMapProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1940 · function

```
void * FMapProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 1940–1948

```
1942 Если ((Info.PropertyInfo == EPropertyVisitorInfoType::MapKey && Info.Property == KeyProp) || (Info.PropertyInfo == EPropertyVisitorInfoType::MapValue && Info.Property == ValueProp))
1944   Возвращает GetValueAddressAtIndex_Direct(Info.Property, Data, Info.Index)
1947 Возвращает nullptr
```

<a id="sym-1245867"></a>

## FMapProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1950 · function

```
bool FMapProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1950–1953

```
1952 Возвращает true
```

<a id="sym-1245868"></a>

## FMapProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1955 · function

```
void FMapProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление Super::InitializeIntrusiveUnsetOptionalValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 1955–1959

```
1958 Вызывает Super::InitializeIntrusiveUnsetOptionalValue(Data)
```

<a id="sym-1245869"></a>

## FMapProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1961 · function

```
bool FMapProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

Возвращает результат Super::IsIntrusiveOptionalValueSet с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1961–1965

```
1964 Возвращает Super::IsIntrusiveOptionalValueSet(Data)
```

<a id="sym-1245870"></a>

## FMapProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyMap.cpp, строка 1967 · function

```
void FMapProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 1967–1978

```
1970 Если (IsIntrusiveOptionalValueSet(Data))
1972   Объявляет — FScriptMapHelper MapHelper(this, Data);
1973   Вызывает MapHelper.EmptyValues()
1976   Вызывает Super::ClearIntrusiveOptionalValue(Data)
```

<a id="sym-1245871"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 14 · function

```
FMulticastDelegateProperty::FMulticastDelegateProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 14–18

```
15 Инициализирует — : Super(InOwner, InName) , SignatureFunction(nullptr)
17 Пустое тело функции.
```

<a id="sym-1245872"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 20 · function

```
FMulticastDelegateProperty::FMulticastDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FMulticastDelegatePropertyParams & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 20–24

```
21 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop, AdditionalPropertyFlags)
23 Записывает в SignatureFunction значение Prop.SignatureFunctionFunc ? Prop.SignatureFunctionFunc(ETypeConstructPhase::Outer) : nullptr
```

<a id="sym-1245873"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 27 · function

```
FMulticastDelegateProperty::FMulticastDelegateProperty(UField * InField)
```

AST · строки 27–32

```
28 Инициализирует — : Super(InField)
30 Объявляет — UMulticastDelegateProperty* SourceProperty = CastChecked<UMulticastDelegateProperty>(InField);
31 Записывает в SignatureFunction значение SourceProperty->SignatureFunction
```

<a id="sym-1245874"></a>

## FMulticastDelegateProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 35 · function

```
void FMulticastDelegateProperty::PostDuplicate(const FField & InField)
```

AST · строки 35–40

```
37 Объявляет — const FMulticastDelegateProperty& Source = static_cast<const FMulticastDelegateProperty&>(InField);
38 Записывает в SignatureFunction значение Source.SignatureFunction
39 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245875"></a>

## FMulticastDelegateProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 45 · function

```
void FMulticastDelegateProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 45–119

```
47 Вызывает check(Data)
48 Если (DefaultData)
50   Цикл — for( int32 i=0; i<ArrayDim; i++ )
54     Объявляет — FMulticastScriptDelegate& Delegate = GetMulticastScriptDelegate((uint8*)Data, i);
55     Объявляет — FMulticastScriptDelegate& DefaultDelegate = GetMulticastScriptDelegate((uint8*)DefaultData, i);
57     Если (&Delegate == &EmptyDelegate || &DefaultDelegate == &EmptyDelegate)
59       Переходит к следующей итерации — continue;
62     Объявляет — FMulticastScriptDelegate::FWriteAccessScope DelegateWriteScope = Delegate.GetWriteAccessScope();
63     Объявляет — FMulticastScriptDelegate::FReadAccessScope DefaultDelegateReadScope = DefaultDelegate.GetReadAccessScope();
65     Объявляет — FMulticastScriptDelegate::InvocationListType::TIterator CurInvocation(Delegate.InvocationList);
66     Объявляет — FMulticastScriptDelegate::InvocationListType::TIterator DefaultInvocation(DefaultDelegate.InvocationList);
67     Цикл — for(; CurInvocation && DefaultInvocation; ++CurInvocation, ++DefaultInvocation )
69       Объявляет — FMulticastScriptDelegate::UnicastDelegateType& DestDelegateInvocation = *CurInvocation;
70       Объявляет — UObject* CurrentUObject = DestDelegateInvocation.GetUObject();
72       Если (CurrentUObject)
74         Объявляет — FMulticastScriptDelegate::UnicastDelegateType& DefaultDelegateInvocation = *DefaultInvocation;
75         Объявляет — UObject *Template = DefaultDelegateInvocation.GetUObject();
76         Объявляет — UObject* NewUObject = InstanceGraph->InstancePropertyValue(Template, CurrentUObject, InOwner, EInstancePropertyValueFlags::AllowSelfReference | EInstancePropertyValueFlags::DoNotCreateNewInstance);
77         Вызывает DestDelegateInvocation.BindUFunction(NewUObject, DestDelegateInvocation.GetFunctionName())
81     Цикл — for(; CurInvocation; ++CurInvocation )
83       Объявляет — FMulticastScriptDelegate::UnicastDelegateType& DestDelegateInvocation = *CurInvocation;
84       Объявляет — UObject* CurrentUObject = DestDelegateInvocation.GetUObject();
86       Если (CurrentUObject)
88         Объявляет — UObject* NewUObject = InstanceGraph->InstancePropertyValue(NULL, CurrentUObject, InOwner, EInstancePropertyValueFlags::AllowSelfReference | EInstancePropertyValueFlags::DoNotCreateNewInstance);
89         Вызывает DestDelegateInvocation.BindUFunction(NewUObject, DestDelegateInvocation.GetFunctionName())
94 Иначе
96   Цикл — for( int32 i=0; i<ArrayDim; i++ )
98     Объявляет — FMulticastScriptDelegate& Delegate = GetMulticastScriptDelegate((uint8*)Data, i);
99     Если (&Delegate == &EmptyDelegate)
101       Переходит к следующей итерации — continue;
104     Объявляет — FMulticastScriptDelegate::FWriteAccessScope DelegateWriteScope = Delegate.GetWriteAccessScope();
106     Цикл — for (FMulticastScriptDelegate::InvocationListType::TIterator CurInvocation(Delegate.InvocationList); CurInvocation; ++CurInvocation)
108       Объявляет — FMulticastScriptDelegate::UnicastDelegateType& DestDelegateInvocation = *CurInvocation;
109       Объявляет — UObject* CurrentUObject = DestDelegateInvocation.GetUObject();
111       Если (CurrentUObject)
113         Объявляет — UObject* NewUObject = InstanceGraph->InstancePropertyValue(NULL, CurrentUObject, InOwner, EInstancePropertyValueFlags::AllowSelfReference | EInstancePropertyValueFlags::DoNotCreateNewInstance);
114         Вызывает DestDelegateInvocation.BindUFunction(NewUObject, DestDelegateInvocation.GetFunctionName())
```

<a id="sym-1245876"></a>

## FMulticastDelegateProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 121 · function

```
bool FMulticastDelegateProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST с фрагментами · строки 121–177

```
123 Если (!B)
125   Возвращает A == B
128 Объявляет — const FMulticastScriptDelegate& DelegateA = GetMulticastScriptDelegate(A, 0);
129 Объявляет — const FMulticastScriptDelegate& DelegateB = GetMulticastScriptDelegate(B, 0);
131 Если (&DelegateA == &DelegateB)
133   Возвращает true
136 Объявляет — FMulticastScriptDelegate::FReadAccessScope DelegateA_ReadScope = DelegateA.GetReadAccessScope();
137 Объявляет — FMulticastScriptDelegate::FReadAccessScope DelegateB_ReadScope = DelegateB.GetReadAccessScope();
140 Объявляет — const int32 ListASize = DelegateA.InvocationList.Num();
141 Если (ListASize != DelegateB.InvocationList.Num())
143   Возвращает false
146 Цикл — for (int32 CurInvocationIndex = 0; CurInvocationIndex != ListASize; ++CurInvocationIndex)
148   Объявляет — const FMulticastScriptDelegate::UnicastDelegateType& BindingA = DelegateA.InvocationList[CurInvocationIndex];
149   Объявляет — const FMulticastScriptDelegate::UnicastDelegateType& BindingB = DelegateB.InvocationList[CurInvocationIndex];
151   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
152     Если ((PortFlags & PPF_AvoidRemoteObjectMigration) != 0)
155       Если (BindingA.GetRemoteId() != BindingB.GetRemoteId())
157         Возвращает false
160     Фрагмент с неоднозначным синтаксисом — else
163   Если (BindingA.GetFunctionName() != BindingB.GetFunctionName())
165     Возвращает false
170   Если (BindingA.GetUObject() != BindingB.GetUObject())
172     Возвращает false
176 Возвращает true
```

<a id="sym-1245877"></a>

## FMulticastDelegateProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 179 · function

```
bool FMulticastDelegateProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 179–183

```
182 Возвращает 1
```

<a id="sym-1245878"></a>

## FMulticastDelegateProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 186 · function

```
FString FMulticastDelegateProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 186–228

```
190 Если (!SignatureFunction)
192   Возвращает FString("{multicast delegate type}")
195 Объявляет — FString UnmangledFunctionName = SignatureFunction->GetName().LeftChop( FString( HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX ).Len() );
196 Объявляет — const UClass* OwnerClass = SignatureFunction->GetOwnerClass();
198 Объявляет — const bool bBlueprintCppBackend = (0 != (CPPExportFlags & EPropertyExportCPPFlags::CPPF_BlueprintCppBackend));
199 Объявляет — const bool bNative = SignatureFunction->IsNative();
200 Если (bBlueprintCppBackend && bNative)
202   Объявляет — UStruct* StructOwner = Cast<UStruct>(SignatureFunction->GetOuter());
203   Если (StructOwner)
205     Возвращает FString::Printf(TEXT("%s%s::F%s"), StructOwner->GetPrefixCPP(), *StructOwner->GetName(), *UnmangledFunctionName)
208 Иначе
210   Если ((0 != (CPPExportFlags & EPropertyExportCPPFlags::CPPF_BlueprintCppBackend)) && OwnerClass && !OwnerClass->HasAnyClassFlags(CLASS_Native))
216     Записывает в UnmangledFunctionName значение UnicodeToCPPIdentifier(UnmangledFunctionName, false, TEXT(""))
218     Объявляет — const FString OwnerName = UnicodeToCPPIdentifier(OwnerClass->GetName(), false, TEXT(""));
219     Объявляет — const FString NewUnmangledFunctionName = FString::Printf(TEXT("%s__%s"), *UnmangledFunctionName, *OwnerName);
220     Записывает в UnmangledFunctionName значение NewUnmangledFunctionName
222   Если (0 != (CPPExportFlags & EPropertyExportCPPFlags::CPPF_CustomTypeName))
224     Обновляет UnmangledFunctionName операцией += с TEXT("__MulticastDelegate")
227 Возвращает FString("F") + UnmangledFunctionName
```

<a id="sym-1245879"></a>

## FMulticastDelegateProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 231 · function

```
void FMulticastDelegateProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 231–273

```
233 Объявляет — FMulticastScriptDelegate DelegateInContainer;
234 Объявляет — FMulticastScriptDelegate* Delegate;
235 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
237   Вызывает GetValue_InContainer(PropertyValueOrContainer, &DelegateInContainer)
238   Записывает в Delegate значение &GetMulticastScriptDelegate(&DelegateInContainer, 0)
240 Иначе
242   Записывает в Delegate значение &GetMulticastScriptDelegate(PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType), 0)
246 Обновляет ValueStr операцией += с TEXT( "(" )
248 Если (Delegate && Delegate != &EmptyDelegate)
250   Объявляет — FMulticastScriptDelegate::FReadAccessScope DelegateReadScope = Delegate->GetReadAccessScope();
252   Объявляет — bool bIsFirstFunction = true;
253   Цикл — for (FMulticastScriptDelegate::InvocationListType::TConstIterator CurInvocation(Delegate->InvocationList); CurInvocation; ++CurInvocation)
255     Если (CurInvocation->IsBound())
257       Если (!bIsFirstFunction)
259         Обновляет ValueStr операцией += с TEXT(",")
261       Записывает в bIsFirstFunction значение false
263       Объявляет — bool bDelegateHasValue = CurInvocation->GetFunctionName() != NAME_None;
264       Обновляет ValueStr операцией += с FString::Printf(TEXT("%s.%s"), CurInvocation->GetUObject() != NULL ? *CurInvocation->GetUObject()->GetPathName() : TEXT("(null)"), *CurInvocation->GetFunctionName().ToString())
272 Обновляет ValueStr операцией += с TEXT( ")" )
```

<a id="sym-1245880"></a>

## FMulticastDelegateProperty::ImportDelegateFromText

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 275 · function

```
const TCHAR * FMulticastDelegateProperty::ImportDelegateFromText(FMulticastScriptDelegate & MulticastDelegate,const TCHAR * Buffer,UObject * Parent,FOutputDevice * ErrorText) const
```

AST · строки 275–323

```
280 Если ( *Buffer != TCHAR( '(' ) )
282   Возвращает NULL
286 Вызывает MulticastDelegate.Clear()
289 Операция — ++Buffer
290 Вызывает SkipWhitespace(Buffer)
293 Если (*Buffer == TCHAR(')'))
295   Возвращает Buffer
298 Тело цикла — do
301   Объявляет — FScriptDelegate ImportedDelegate;
302   Записывает в Buffer значение DelegatePropertyTools::ImportDelegateFromText( ImportedDelegate, SignatureFunction, Buffer, Parent, ErrorText )
303   Если ( Buffer == NULL )
305     Возвращает NULL
309   Вызывает MulticastDelegate.AddUnique( ImportedDelegate )
311   Вызывает SkipWhitespace(Buffer)
298 Условие продолжения — ( *Buffer == TCHAR(',') && Buffer++ )
317 Если ( *( Buffer++ ) != TCHAR(')') )
319   Возвращает NULL
322 Возвращает MulticastDelegate.IsBound() ? Buffer : NULL
```

<a id="sym-1245881"></a>

## FMulticastDelegateProperty::ImportText_Add

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 326 · function

```
const TCHAR * FMulticastDelegateProperty::ImportText_Add(const TCHAR * Buffer,void * PropertyValue,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText) const
```

AST · строки 326–347

```
328 Если ( !ValidateImportFlags(PortFlags,ErrorText) )
330   Возвращает NULL
334 Объявляет — FScriptDelegate ImportedDelegate;
335 Записывает в Buffer значение DelegatePropertyTools::ImportDelegateFromText( ImportedDelegate, SignatureFunction, Buffer, Parent, ErrorText )
336 Если ( Buffer == NULL )
338   Возвращает NULL
342 Вызывает AddDelegate(MoveTemp(ImportedDelegate), Parent, PropertyValue)
344 Вызывает SkipWhitespace(Buffer)
346 Возвращает Buffer
```

<a id="sym-1245882"></a>

## FMulticastDelegateProperty::ImportText_Remove

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 350 · function

```
const TCHAR * FMulticastDelegateProperty::ImportText_Remove(const TCHAR * Buffer,void * PropertyValue,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText) const
```

AST · строки 350–371

```
352 Если ( !ValidateImportFlags(PortFlags,ErrorText) )
354   Возвращает NULL
358 Объявляет — FScriptDelegate ImportedDelegate;
359 Записывает в Buffer значение DelegatePropertyTools::ImportDelegateFromText( ImportedDelegate, SignatureFunction, Buffer, Parent, ErrorText )
360 Если ( Buffer == NULL )
362   Возвращает NULL
366 Вызывает RemoveDelegate(ImportedDelegate, Parent, PropertyValue)
368 Вызывает SkipWhitespace(Buffer)
370 Возвращает Buffer
```

<a id="sym-1245883"></a>

## FMulticastDelegateProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 374 · function

```
void FMulticastDelegateProperty::Serialize(FArchive & Ar)
```

AST · строки 374–388

```
376 Вызывает Super::Serialize( Ar )
377 Операция — Ar << SignatureFunction
379 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
380   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
382     Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
384       Вызывает PlaceholderFunc->AddReferencingProperty(this)
```

<a id="sym-1245884"></a>

## FMulticastDelegateProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 390 · function

```
bool FMulticastDelegateProperty::SameType(const FProperty * Other) const
```

AST · строки 390–393

```
392 Возвращает Super::SameType(Other) && (SignatureFunction == ((FMulticastDelegateProperty*)Other)->SignatureFunction)
```

<a id="sym-1245885"></a>

## FMulticastDelegateProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 395 · function

```
EConvertFromTypeResult FMulticastDelegateProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 395–407

```
398 Если (Tag.Type == NAME_MulticastDelegateProperty || Tag.Type == FMulticastInlineDelegateProperty::StaticClass()->GetFName() || Tag.Type == FMulticastSparseDelegateProperty::StaticClass()->GetFName())
400   Объявляет — uint8* DestAddress = ContainerPtrToValuePtr<uint8>(Data, Tag.ArrayIndex);
401   Вызывает SerializeItem(Slot, DestAddress, nullptr)
403   Возвращает EConvertFromTypeResult::Converted
406 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1245886"></a>

## FMulticastDelegateProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 409 · function

```
void FMulticastDelegateProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST с фрагментами · строки 409–418

```
411 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
412   Если (SignatureFunction && !SignatureFunction->IsA<ULinkerPlaceholderFunction>())
412     Операция — 
415 Вызывает Collector.AddReferencedObject(SignatureFunction)
417 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1245887"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 421 · function

```
IMPLEMENT_FIELD(FMulticastDelegateProperty)
```

Границы Ctags · строки 421–426

```
425 Пустое тело функции.
```

<a id="sym-1245888"></a>

## FMulticastInlineDelegateProperty::GetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 428 · function

```
const FMulticastScriptDelegate * FMulticastInlineDelegateProperty::GetMulticastDelegate(const void * PropertyValue) const
```

AST · строки 428–431

```
430 Возвращает (const FMulticastScriptDelegate*)PropertyValue
```

<a id="sym-1245889"></a>

## FMulticastInlineDelegateProperty::SetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 433 · function

```
void FMulticastInlineDelegateProperty::SetMulticastDelegate(void * PropertyValue,FMulticastScriptDelegate ScriptDelegate) const
```

AST · строки 433–436

```
435 Записывает в *(FMulticastScriptDelegate*)PropertyValue значение MoveTemp(ScriptDelegate)
```

<a id="sym-1245890"></a>

## FMulticastInlineDelegateProperty::GetMulticastScriptDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 438 · function

```
FMulticastScriptDelegate & FMulticastInlineDelegateProperty::GetMulticastScriptDelegate(const void * PropertyValue,int32 Index) const
```

Границы Ctags · строки 438–441

```
440 Возвращает (PropertyValue ? *((FMulticastScriptDelegate*)PropertyValue + Index) : EmptyDelegate)
```

<a id="sym-1245891"></a>

## FMulticastInlineDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 443 · function

```
void FMulticastInlineDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 443–449

```
445 Объявляет — FArchiveUObjectFromStructuredArchive Adapter(Slot);
446 Объявляет — FArchive& Ar = Adapter.GetArchive();
447 Операция — Ar << *GetPropertyValuePtr(Value)
448 Вызывает Adapter.Close()
```

<a id="sym-1245892"></a>

## FMulticastInlineDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 451 · function

```
const TCHAR * FMulticastInlineDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 451–469

```
453 Объявляет — const TCHAR* Result = nullptr;
454 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
456   Объявляет — FMulticastScriptDelegate MulticastDelegate;
457   Записывает в Result значение ImportDelegateFromText(MulticastDelegate, Buffer, Parent, ErrorText)
458   Если (Result)
460     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, MulticastDelegate)
463 Иначе
465   Объявляет — FMulticastScriptDelegate& MulticastDelegate = *(FMulticastScriptDelegate*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
466   Записывает в Result значение ImportDelegateFromText(MulticastDelegate, Buffer, Parent, ErrorText)
468 Возвращает Result
```

<a id="sym-1245893"></a>

## ResolveDelegateReference

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 471 · function

```
void ResolveDelegateReference(const FMulticastInlineDelegateProperty * InlineProperty,UObject * & Parent,void * & PropertyValue)
```

AST · строки 471–479

```
473 Если (PropertyValue == nullptr)
475   Вызывает checkf(Parent, TEXT("Must specify at least one of Parent or PropertyValue"))
476   Записывает в PropertyValue значение InlineProperty->GetPropertyValuePtr_InContainer(Parent)
```

<a id="sym-1245894"></a>

## FMulticastInlineDelegateProperty::AddDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 481 · function

```
void FMulticastInlineDelegateProperty::AddDelegate(FScriptDelegate ScriptDelegate,UObject * Parent,void * PropertyValue) const
```

AST · строки 481–489

```
483 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
485 Объявляет — FMulticastScriptDelegate& MulticastDelegate = (*(FMulticastScriptDelegate*)PropertyValue);
488 Вызывает MulticastDelegate.AddUnique(MoveTemp(ScriptDelegate))
```

<a id="sym-1245895"></a>

## FMulticastInlineDelegateProperty::RemoveDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 491 · function

```
void FMulticastInlineDelegateProperty::RemoveDelegate(const FScriptDelegate & ScriptDelegate,UObject * Parent,void * PropertyValue) const
```

AST · строки 491–499

```
493 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
495 Объявляет — FMulticastScriptDelegate& MulticastDelegate = (*(FMulticastScriptDelegate*)PropertyValue);
498 Вызывает MulticastDelegate.Remove(ScriptDelegate)
```

<a id="sym-1245896"></a>

## FMulticastInlineDelegateProperty::ClearDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 501 · function

```
void FMulticastInlineDelegateProperty::ClearDelegate(UObject * Parent,void * PropertyValue) const
```

AST · строки 501–507

```
503 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
505 Объявляет — FMulticastScriptDelegate& MulticastDelegate = (*(FMulticastScriptDelegate*)PropertyValue);
506 Вызывает MulticastDelegate.Clear()
```

<a id="sym-1245897"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 509 · function

```
IMPLEMENT_FIELD(FMulticastInlineDelegateProperty)
```

Границы Ctags · строки 509–514

```
513 Пустое тело функции.
```

<a id="sym-1245898"></a>

## FMulticastSparseDelegateProperty::GetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 516 · function

```
const FMulticastScriptDelegate * FMulticastSparseDelegateProperty::GetMulticastDelegate(const void * PropertyValue) const
```

AST · строки 516–527

```
518 Объявляет — const FSparseDelegate* SparseDelegate = (const FSparseDelegate*)PropertyValue;
519 Если (SparseDelegate->IsBound())
521   Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
522   Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(*SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
523   Возвращает FSparseDelegateStorage::GetMulticastDelegate(OwningObject, SparseDelegateFunc->DelegateName)
526 Возвращает nullptr
```

<a id="sym-1245899"></a>

## FMulticastSparseDelegateProperty::SetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 529 · function

```
void FMulticastSparseDelegateProperty::SetMulticastDelegate(void * PropertyValue,FMulticastScriptDelegate ScriptDelegate) const
```

AST · строки 529–546

```
531 Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)PropertyValue;
533 Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
534 Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
536 Если (ScriptDelegate.IsBound())
538   Вызывает FSparseDelegateStorage::SetMulticastDelegate(OwningObject, SparseDelegateFunc->DelegateName, MoveTemp(ScriptDelegate))
539   Записывает в SparseDelegate.bIsBound значение true
541 Иначе
541   Если (SparseDelegate.bIsBound)
543     Вызывает FSparseDelegateStorage::Clear(OwningObject, SparseDelegateFunc->DelegateName)
544     Записывает в SparseDelegate.bIsBound значение false
```

<a id="sym-1245900"></a>

## FMulticastSparseDelegateProperty::GetMulticastScriptDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 549 · function

```
FMulticastScriptDelegate & FMulticastSparseDelegateProperty::GetMulticastScriptDelegate(const void * PropertyValue,int32 Index) const
```

Границы Ctags · строки 549–565

```
551 Если (FSparseDelegate* SparseDelegate = (FSparseDelegate*)PropertyValue)
553   Обновляет SparseDelegate операцией += с Index
554   Если (SparseDelegate->IsBound())
556     Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
557     Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(*SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
558     Если (FMulticastScriptDelegate* Delegate = FSparseDelegateStorage::GetMulticastDelegate(OwningObject, SparseDelegateFunc->DelegateName))
560       Возвращает *Delegate
564 Возвращает EmptyDelegate
```

<a id="sym-1245901"></a>

## FMulticastSparseDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 567 · function

```
void FMulticastSparseDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 567–572

```
569 Объявляет — FArchiveUObjectFromStructuredArchive Adapter(Slot);
570 Вызывает SerializeItemInternal(Adapter.GetArchive(), Value, Defaults)
571 Вызывает Adapter.Close()
```

<a id="sym-1245902"></a>

## FMulticastSparseDelegateProperty::SerializeItemInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 574 · function

```
void FMulticastSparseDelegateProperty::SerializeItemInternal(FArchive & Ar,void * Value,void const * Defaults) const
```

AST · строки 574–620

```
576 Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)Value;
578 Если (Ar.IsLoading())
580   Объявляет — FMulticastScriptDelegate Delegate;
581   Операция — Ar << Delegate
583   Если (Delegate.IsBound())
585     Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
586     Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
587     Вызывает FSparseDelegateStorage::SetMulticastDelegate(OwningObject, SparseDelegateFunc->DelegateName, MoveTemp(Delegate))
588     Записывает в SparseDelegate.bIsBound значение true
590   Иначе
590     Если (SparseDelegate.bIsBound)
592       Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
593       Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
594       Вызывает FSparseDelegateStorage::Clear(OwningObject, SparseDelegateFunc->DelegateName)
595       Записывает в SparseDelegate.bIsBound значение false
598 Иначе
600   Если (SparseDelegate.IsBound())
602     Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
603     Объявляет — UObject* OwningObject = FSparseDelegateStorage::ResolveSparseOwner(SparseDelegate, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName);
604     Если (FMulticastScriptDelegate* Delegate = FSparseDelegateStorage::GetMulticastDelegate(OwningObject, SparseDelegateFunc->DelegateName))
606       Операция — Ar << *Delegate
608     Иначе
610       Объявляет — FMulticastScriptDelegate DummyDelegate;
611       Операция — Ar << DummyDelegate
614   Иначе
616     Объявляет — FMulticastScriptDelegate DummyDelegate;
617     Операция — Ar << DummyDelegate
```

<a id="sym-1245903"></a>

## FMulticastSparseDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 622 · function

```
const TCHAR * FMulticastSparseDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 622–652

```
624 Объявляет — FMulticastScriptDelegate Delegate;
625 Объявляет — const TCHAR* Result = ImportDelegateFromText(Delegate, Buffer, Parent, ErrorText);
627 Если (Result)
629   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
631     Вызывает FProperty::SetValue_InContainer(ContainerOrPropertyPtr, &Delegate)
633   Иначе
635     Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
636     Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
638     Если (Delegate.IsBound())
640       Вызывает FSparseDelegateStorage::SetMulticastDelegate(Parent, SparseDelegateFunc->DelegateName, MoveTemp(Delegate))
641       Записывает в SparseDelegate.bIsBound значение true
643     Иначе
645       Вызывает FSparseDelegateStorage::Clear(Parent, SparseDelegateFunc->DelegateName)
646       Записывает в SparseDelegate.bIsBound значение false
651 Возвращает Result
```

<a id="sym-1245904"></a>

## ResolveDelegateReference

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 654 · function

```
void ResolveDelegateReference(const FMulticastSparseDelegateProperty * SparseProperty,UObject * & Parent,void * & PropertyValue)
```

AST · строки 654–671

```
656 Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SparseProperty->SignatureFunction);
658 Если (Parent == nullptr)
660   Вызывает checkf(PropertyValue, TEXT("Must specify at least one of Parent or PropertyValue"))
661   Записывает в Parent значение FSparseDelegateStorage::ResolveSparseOwner(*(FSparseDelegate*)PropertyValue, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName)
663 Иначе
663   Если (PropertyValue)
665     Вызывает checkSlow(Parent == FSparseDelegateStorage::ResolveSparseOwner(*(FSparseDelegate*)PropertyValue, SparseDelegateFunc->OwningClassName, SparseDelegateFunc->DelegateName))
667   Иначе
669     Записывает в PropertyValue значение SparseProperty->GetPropertyValuePtr_InContainer(Parent)
```

<a id="sym-1245905"></a>

## FMulticastSparseDelegateProperty::AddDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 673 · function

```
void FMulticastSparseDelegateProperty::AddDelegate(FScriptDelegate ScriptDelegate,UObject * Parent,void * PropertyValue) const
```

AST · строки 673–679

```
675 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
676 Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
677 Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)PropertyValue;
678 Вызывает SparseDelegate.__Internal_AddUnique(Parent, SparseDelegateFunc->DelegateName, MoveTemp(ScriptDelegate))
```

<a id="sym-1245906"></a>

## FMulticastSparseDelegateProperty::RemoveDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 681 · function

```
void FMulticastSparseDelegateProperty::RemoveDelegate(const FScriptDelegate & ScriptDelegate,UObject * Parent,void * PropertyValue) const
```

AST · строки 681–687

```
683 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
684 Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
685 Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)PropertyValue;
686 Вызывает SparseDelegate.__Internal_Remove(Parent, SparseDelegateFunc->DelegateName, ScriptDelegate)
```

<a id="sym-1245907"></a>

## FMulticastSparseDelegateProperty::ClearDelegate

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 689 · function

```
void FMulticastSparseDelegateProperty::ClearDelegate(UObject * Parent,void * PropertyValue) const
```

AST · строки 689–695

```
691 Вызывает ResolveDelegateReference(this, Parent, PropertyValue)
692 Объявляет — USparseDelegateFunction* SparseDelegateFunc = CastChecked<USparseDelegateFunction>(SignatureFunction);
693 Объявляет — FSparseDelegate& SparseDelegate = *(FSparseDelegate*)PropertyValue;
694 Вызывает SparseDelegate.__Internal_Clear(Parent, SparseDelegateFunc->DelegateName)
```

<a id="sym-1245908"></a>

## FMulticastSparseDelegateProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyMulticastDelegate.cpp, строка 697 · function

```
bool FMulticastSparseDelegateProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 697–706

```
699 Если (!Super::LoadTypeName(Type, Tag))
701   Возвращает false
705 Возвращает false
```

<a id="sym-1245909"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 12 · function

```
IMPLEMENT_FIELD(FNameProperty)
```

Границы Ctags · строки 12–17

```
16 Пустое тело функции.
```

<a id="sym-1245910"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 19 · function

```
FNameProperty::FNameProperty(FFieldVariant InOwner,const UECodeGen_Private::FNamePropertyParams & Prop)
```

AST · строки 19–22

```
20 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
21 Пустое тело функции.
```

<a id="sym-1245911"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 25 · function

```
FNameProperty::FNameProperty(UField * InField)
```

AST · строки 25–28

```
26 Инициализирует — : Super(InField)
27 Пустое тело функции.
```

<a id="sym-1245912"></a>

## FNameProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 31 · function

```
void FNameProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 31–54

```
33 Объявляет — FName Temp;
34 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
36   Вызывает GetValue_InContainer(PropertyValueOrContainer, &Temp)
38 Иначе
40   Записывает в Temp значение *(FName*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
42 Если ( !(PortFlags & PPF_Delimited) )
44   Обновляет ValueStr операцией += с Temp.ToString()
46 Иначе
46   Если ( Temp != NAME_None )
48     Обновляет ValueStr операцией += с FString::Printf( TEXT("\"%s\""), *Temp.ToString().ReplaceCharWithEscapedChar() )
50   Иначе
52     Обновляет ValueStr операцией += с TEXT("\"\"")
```

<a id="sym-1245913"></a>

## FNameProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 55 · function

```
const TCHAR * FNameProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 55–86

```
57 Объявляет — FName ImportedName;
58 Если (!(PortFlags & PPF_Delimited))
60   Записывает в ImportedName значение FName(Buffer)
63   Обновляет Buffer операцией += с FCString::Strlen(Buffer)
65 Иначе
67   Объявляет — TStringBuilder<256> Token;
68   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, /* out */ Token, true)
69   Если (!Buffer)
71     Возвращает nullptr
74   Записывает в ImportedName значение FName(Token)
76 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
78   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, ImportedName)
80 Иначе
82   Записывает в *(FName*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) значение ImportedName
85 Возвращает Buffer
```

<a id="sym-1245914"></a>

## FNameProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 88 · function

```
EConvertFromTypeResult FNameProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 88–109

```
90 Если (Tag.Type == NAME_StrProperty)
92   Объявляет — FString str;
93   Операция — Slot << str
94   Вызывает SetPropertyValue_InContainer(Data, FName(*str), Tag.ArrayIndex)
95   Возвращает EConvertFromTypeResult::Converted
99 Если (Tag.Type == NAME_TextProperty)
101   Объявляет — FText Text;
102   Операция — Slot << Text
103   Объявляет — const FName Name = FName(*Text.ToString());
104   Вызывает SetPropertyValue_InContainer(Data, Name, Tag.ArrayIndex)
105   Возвращает EConvertFromTypeResult::Converted
108 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1245915"></a>

## FNameProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyName.cpp, строка 111 · function

```
uint32 FNameProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 111–114

```
113 Возвращает GetTypeHash(*(const FName*)Src)
```

<a id="sym-1245916"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 6 · function

```
FNumericProperty IMPLEMENT_FIELD(FInt8Property)
```

Границы Ctags · строки 6–19

```
18 Пустое тело функции.
```

<a id="sym-1245917"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 21 · function

```
FNumericProperty::FNumericProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop,EPropertyFlags AdditionalPropertyFlags)
```

AST · строки 21–24

```
22 Инициализирует — : Super(InOwner, Prop, AdditionalPropertyFlags)
23 Пустое тело функции.
```

<a id="sym-1245918"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 27 · function

```
FNumericProperty::FNumericProperty(UField * InField)
```

AST · строки 27–30

```
28 Инициализирует — : Super(InField)
29 Пустое тело функции.
```

<a id="sym-1245919"></a>

## FNumericProperty::ReadEnumAsInt64

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 33 · function

```
int64 FNumericProperty::ReadEnumAsInt64(FStructuredArchive::FSlot Slot,const UStruct * DefaultsStruct,const FPropertyTag & Tag)
```

AST · строки 33–80

```
36 Объявляет — FName EnumName;
37 Операция — Slot << EnumName
39 Объявляет — FName EnumTypeName = Tag.GetType().GetParameterName(0);
41 Объявляет — UEnum* Enum = nullptr;
42 Если (DefaultsStruct)
44   Записывает в Enum значение FindUField<UEnum>(DefaultsStruct->IsA<UClass>() ? (UClass*)DefaultsStruct : DefaultsStruct->GetTypedOuter<UClass>(), EnumTypeName)
46 Если (!Enum)
49   Записывает в Enum значение FindFirstObject<UEnum>(*WriteToString<128>(EnumTypeName), EFindFirstObjectOptions::NativeFirst)
52 Если (!Enum)
54   Вызывает UE_LOGF(LogClass, Warning, "Failed to find enum '%ls' when converting property '%ls' during property loading - setting to 0", *EnumTypeName.ToString(), *Tag.Name.ToString())
55   Возвращает 0
58 Вызывает Slot.GetUnderlyingArchive().Preload(Enum)
61 Объявляет — int64 Result = Enum->GetValueOrBitfieldFromString(EnumName.ToString());
62 Если (!Enum->IsValidEnumValueOrBitfield(Result))
64   Объявляет — int64 ReplacementValue = Enum->HasAnyEnumFlags(EEnumFlags::Flags) ? 0 : Enum->GetMaxEnumValue();
66   Вызывает UE_LOGF( LogClass, Warning, "Failed to find valid enum value '%ls' for enum type '%ls' when converting property '%ls' during property loading - setting to '%ls'", *EnumName.ToString(), *Enum->GetName(), *Tag.Name.ToString(), *Enum->GetNameByValue(ReplacementValue).ToString() )
76   Возвращает ReplacementValue
79 Возвращает Result
```

<a id="sym-1245920"></a>

## FNumericProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 82 · function

```
const TCHAR * FNumericProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 82–162

```
84 Если ( Buffer != NULL )
86   Объявляет — const TCHAR* Start = Buffer;
87   Если (IsInteger())
89     Если (FChar::IsAlpha(*Buffer))
91       Объявляет — int64 EnumValue = UEnum::ParseEnum(Buffer);
92       Если (EnumValue != INDEX_NONE)
94         Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
96           Вызывает SetValue_InContainer(ContainerOrPropertyPtr, &EnumValue)
98         Иначе
100           Вызывает SetIntPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), EnumValue)
102         Возвращает Buffer
104       Иначе
106         Возвращает NULL
109     Иначе
111       Если ( !FCString::Strnicmp(Start,TEXT("0x"),2) )
113         Обновляет Buffer операцией += с 2
114         Цикл с условием — while ( Buffer && (FParse::HexDigit(*Buffer) != 0 || *Buffer == TCHAR('0')) )
116           Операция — Buffer++
119       Иначе
121         Цикл с условием — while ( Buffer && (*Buffer == TCHAR('-') || *Buffer == TCHAR('+')) )
123           Операция — Buffer++
126         Цикл с условием — while ( Buffer && FChar::IsDigit(*Buffer) )
128           Операция — Buffer++
132       Если (Start == Buffer)
135         Возвращает NULL
139   Иначе
141     Вызывает check(IsFloatingPoint())
143     Цикл с условием — while( *Buffer == TCHAR('+') || *Buffer == TCHAR('-') || *Buffer == TCHAR('.') || (*Buffer >= TCHAR('0') && *Buffer <= TCHAR('9')) )
145       Операция — Buffer++
147     Если ( *Buffer == TCHAR('f') || *Buffer == TCHAR('F') )
149       Операция — Buffer++
152   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
154     Вызывает SetNumericPropertyValueFromString_InContainer(ContainerOrPropertyPtr, Start)
156   Иначе
158     Вызывает SetNumericPropertyValueFromString(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), Start)
161 Возвращает Buffer
```

<a id="sym-1245921"></a>

## FNumericProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 164 · function

```
void FNumericProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 164–174

```
166 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
168   Обновляет ValueStr операцией += с GetNumericPropertyValueToString_InContainer(PropertyValueOrContainer)
170 Иначе
172   Обновляет ValueStr операцией += с GetNumericPropertyValueToString(PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType))
```

<a id="sym-1245922"></a>

## FNumericProperty::IsFloatingPoint

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 176 · function

```
bool FNumericProperty::IsFloatingPoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–179

```
178 Возвращает false
```

<a id="sym-1245923"></a>

## FNumericProperty::IsInteger

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 181 · function

```
bool FNumericProperty::IsInteger() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–184

```
183 Возвращает true
```

<a id="sym-1245924"></a>

## FNumericProperty::GetIntPropertyEnum

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 186 · function

```
UEnum * FNumericProperty::GetIntPropertyEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 186–189

```
188 Возвращает nullptr
```

<a id="sym-1245925"></a>

## FNumericProperty::SetIntPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 196 · function

```
void FNumericProperty::SetIntPropertyValue(void * Data,uint64 Value) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает check(0)
```

<a id="sym-1245926"></a>

## FNumericProperty::SetIntPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 206 · function

```
void FNumericProperty::SetIntPropertyValue(void * Data,int64 Value) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает check(0)
```

<a id="sym-1245927"></a>

## FNumericProperty::SetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 216 · function

```
void FNumericProperty::SetFloatingPointPropertyValue(void * Data,double Value) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает check(0)
```

<a id="sym-1245928"></a>

## FNumericProperty::SetNumericPropertyValueFromString

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 227 · function

```
void FNumericProperty::SetNumericPropertyValueFromString(void * Data,TCHAR const * Value) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает check(0)
```

<a id="sym-1245929"></a>

## FNumericProperty::SetNumericPropertyValueFromString_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 231 · function

```
void FNumericProperty::SetNumericPropertyValueFromString_InContainer(void * Container,TCHAR const * Value) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает check(0)
```

<a id="sym-1245930"></a>

## FNumericProperty::GetSignedIntPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 240 · function

```
int64 FNumericProperty::GetSignedIntPropertyValue(void const * Data) const
```

AST · строки 240–244

```
242 Вызывает check(0)
243 Возвращает 0
```

<a id="sym-1245931"></a>

## FNumericProperty::GetSignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 245 · function

```
int64 FNumericProperty::GetSignedIntPropertyValue_InContainer(void const * Container) const
```

AST · строки 245–249

```
247 Вызывает check(0)
248 Возвращает 0
```

<a id="sym-1245932"></a>

## FNumericProperty::GetUnsignedIntPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 256 · function

```
uint64 FNumericProperty::GetUnsignedIntPropertyValue(void const * Data) const
```

AST · строки 256–260

```
258 Вызывает check(0)
259 Возвращает 0
```

<a id="sym-1245933"></a>

## FNumericProperty::GetUnsignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 261 · function

```
uint64 FNumericProperty::GetUnsignedIntPropertyValue_InContainer(void const * Data) const
```

AST · строки 261–265

```
263 Вызывает check(0)
264 Возвращает 0
```

<a id="sym-1245934"></a>

## FNumericProperty::GetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 272 · function

```
double FNumericProperty::GetFloatingPointPropertyValue(void const * Data) const
```

AST · строки 272–276

```
274 Вызывает check(0)
275 Возвращает 0.0
```

<a id="sym-1245935"></a>

## FNumericProperty::GetNumericPropertyValueToString

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 284 · function

```
FString FNumericProperty::GetNumericPropertyValueToString(void const * Data) const
```

AST · строки 284–288

```
286 Вызывает check(0)
287 Возвращает FString()
```

<a id="sym-1245936"></a>

## FNumericProperty::GetNumericPropertyValueToString_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyNumeric.cpp, строка 290 · function

```
FString FNumericProperty::GetNumericPropertyValueToString_InContainer(void const * Container) const
```

AST · строки 290–294

```
292 Вызывает check(0)
293 Возвращает FString()
```

<a id="sym-1245937"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 21 · function

```
IMPLEMENT_FIELD(FObjectProperty)
```

Границы Ctags · строки 21–26

```
25 Пустое тело функции.
```

<a id="sym-1245938"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 28 · function

```
FObjectProperty::FObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParams & Prop)
```

AST · строки 28–31

```
29 Инициализирует — : Super(InOwner, Prop)
30 Пустое тело функции.
```

<a id="sym-1245939"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 34 · function

```
FObjectProperty::FObjectProperty(UField * InField)
```

AST · строки 34–37

```
35 Инициализирует — : TFObjectPropertyBase(InField)
36 Пустое тело функции.
```

<a id="sym-1245940"></a>

## FObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 40 · function

```
FString FObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 40–48

```
42 Вызывает check(PropertyClass)
43 Если (HasAnyPropertyFlags(CPF_TObjectPtr) && !(CPPExportFlags & CPPF_NoTObjectPtr))
45   Возвращает FString::Printf(TEXT("TObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
47 Возвращает FString::Printf(TEXT("%s%s*"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
```

<a id="sym-1245941"></a>

## FObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 50 · function

```
FString FObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 50–59

```
52 Если (HasAnyPropertyFlags(CPF_TObjectPtr))
54   Записывает в ExtendedTypeText значение FString::Printf(TEXT("TObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
55   Возвращает TEXT("OBJECTPTR")
57 Записывает в ExtendedTypeText значение FString::Printf(TEXT("%s%s"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
58 Возвращает TEXT("OBJECT")
```

<a id="sym-1245942"></a>

## FObjectProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 61 · function

```
EConvertFromTypeResult FObjectProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST с фрагментами · строки 61–152

```
63 Объявляет — using namespace UE::CoreUObject::Private;
64 Объявляет — static FName NAME_AssetObjectProperty = "AssetObjectProperty";
66 Если (Tag.Type == NAME_SoftObjectProperty || Tag.Type == NAME_AssetObjectProperty)
69   Объявляет — FSoftObjectPtr PreviousValue;
70   Операция — Slot << PreviousValue
71   Объявляет — ECookLoadType CookLoadType = this->IsEditorOnlyProperty() ? ECookLoadType::EditorOnly : ECookLoadType::UsedInGame;
73   Объявляет — UObject* PreviousValueObj = nullptr;
75   Объявляет — bool bLazyResolve = false;
78   Объявляет — ELoaderType LoaderType = GetLoaderType();
79   Если (!IsInGameThread())
81     Записывает в PreviousValueObj значение PreviousValue.Get()
83     Если (!PreviousValueObj && !PreviousValue.IsNull())
85       Если (LoaderType != ELoaderType::ZenLoader)
87         Вызывает UE_LOGF(LogClass, Error, "Failed to convert soft path %ls to unloaded object as this is not supported during async loading with the currently active loader '%ls'. Load and resave %ls in the editor to fix!", *PreviousValue.ToString(), LexToString(LoaderType), *Slot.GetUnderlyingArchive().GetArchiveName())
89       Ветка препроцессора — #if WITH_EDITOR && UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
91         Вложенное определение — else if (IsInParallelLoadingThread())
111       Операция — else { FCookLoadScope CookLoadScope(CookLoadType)
114       Записывает в PreviousValueObj значение PreviousValue.LoadSynchronous()
118 Иначе
120   Объявляет — FCookLoadScope CookLoadScope(CookLoadType);
121   Записывает в PreviousValueObj значение PreviousValue.LoadSynchronous()
125 Вызывает SetPropertyValue_InContainer(Data, PreviousValueObj, Tag.ArrayIndex)
127 Если (!bLazyResolve)
130   Вызывает CheckValidObject(GetPropertyValuePtr_InContainer(Data, Tag.ArrayIndex), PreviousValueObj, Defaults)
133 Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1245943"></a>

## FObjectProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 153 · function

```
bool FObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 153–194

```
157 Если ((PortFlags & PPF_DuplicateForPIE) != 0)
159   Возвращает false
162 Объявляет — const TObjectPtr<UObject> NullValue = nullptr;
163 Объявляет — const TObjectPtr<UObject>& ObjectA = GetPropertyValue(A);
164 Объявляет — const TObjectPtr<UObject>& ObjectB = B ? GetPropertyValue(B) : NullValue;
166 Если (ObjectA == ObjectB)
168   Возвращает true
171 Если (!ObjectA || !ObjectB)
173   Возвращает false
179 Если ((PortFlags & (PPF_DeepCompareInstances | PPF_DeepComparison)) != 0)
181   Объявляет — bool bPerformDeepComparison = true;
182   Если ((PortFlags & PPF_DeepCompareDSOsOnly) != 0)
184     Объявляет — UClass* ClassA = ObjectA.GetClass();
185     Объявляет — UObject* DSO = ClassA ? ClassA->GetDefaultSubobjectByName(ObjectA.GetFName()) : nullptr;
186     Записывает в bPerformDeepComparison значение DSO != nullptr
188   Если (bPerformDeepComparison && ObjectA.GetClass() == ObjectB.GetClass() && ObjectA.GetFName() == ObjectB.GetFName())
190     Возвращает FObjectPropertyBase::StaticIdentical(ObjectA.Get(), ObjectB.Get(), PortFlags)
193 Возвращает false
```

<a id="sym-1245944"></a>

## FObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 196 · function

```
bool FObjectProperty::AllowCrossLevel() const
```

Возвращает результат HasAnyPropertyFlags с аргументами CPF_InstancedReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает HasAnyPropertyFlags(CPF_InstancedReference)
```

<a id="sym-1245945"></a>

## FObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 201 · function

```
void FObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST с фрагментами · строки 201–286

```
203 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
204 Объявляет — TObjectPtr<UObject>* ObjectPtr = GetPropertyValuePtr(Value);
205 Если (UnderlyingArchive.IsObjectReferenceCollector())
207   Объявляет — TObjectPtr<UObject> CurrentValue = *ObjectPtr;
208   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
209     Если (HasAnyPropertyFlags(CPF_TObjectPtr))
211       Объявляет — FObjectPtr* Ptr = (FObjectPtr*)ObjectPtr;
212       Операция — Slot << *Ptr
214     Фрагмент с неоднозначным синтаксисом — else
218   Операция — Slot << (*ObjectPtr)
220   Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
221     Если (!UnderlyingArchive.IsSaving() && !UnderlyingArchive.HasAnyPortFlags(PPF_AvoidRemoteObjectMigration))
223       Вызывает CheckValidObject(Value, CurrentValue, Defaults)
227 Иначе
229   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
230     Если (HasAnyPropertyFlags(CPF_TObjectPtr) || UnderlyingArchive.HasAnyPortFlags(PPF_AvoidRemoteObjectMigration))
232       Объявляет — FObjectHandle OriginalHandle = ObjectPtr->GetHandle();
233       Операция — Slot << *ObjectPtr
235       Объявляет — FObjectHandle CurrentHandle = ObjectPtr->GetHandle();
236       Если ((OriginalHandle != CurrentHandle) && IsObjectHandleResolved(CurrentHandle))
238         Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
239           Если (ObjectPtr->IsA<ULinkerPlaceholderExportObject>())
242             Объявляет — ULinkerPlaceholderExportObject* PlaceholderVal = static_cast<ULinkerPlaceholderExportObject*>(UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(CurrentHandle));
243             Вызывает PlaceholderVal->AddReferencingPropertyValue(this, Value)
245           Иначе
245             Если (ObjectPtr->IsA<ULinkerPlaceholderClass>())
248               Объявляет — ULinkerPlaceholderClass* PlaceholderClass = static_cast<ULinkerPlaceholderClass*>(UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(CurrentHandle));
249               Вызывает PlaceholderClass->AddReferencingPropertyValue(this, Value)
264         Если (!UnderlyingArchive.IsSaving())
266           Объявляет — TObjectPtr<UObject> CurrentValue(*ObjectPtr);
267           Вызывает CheckValidObject(Value, CurrentValue, Defaults)
271     Фрагмент с неоднозначным синтаксисом — else
274   Объявляет — TObjectPtr<UObject> ObjectValuePtr = GetObjectPtrPropertyValue(Value);
275   Вызывает check(ObjectValuePtr.IsResolved())
276   Объявляет — UObject* ObjectValue = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(ObjectValuePtr.GetHandle());
278   Операция — Slot << ObjectValue
280   Объявляет — TObjectPtr<UObject> CurrentValuePtr = GetObjectPtrPropertyValue(Value);
281   Вызывает check(CurrentValuePtr.IsResolved())
282   Объявляет — UObject* CurrentValue = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(CurrentValuePtr.GetHandle());
283   Вызывает PostSerializeObjectItem(UnderlyingArchive, Value, CurrentValue, ObjectValue, EObjectPropertyOptions::None, Defaults)
```

<a id="sym-1245946"></a>

## FObjectProperty::PostSerializeObjectItem

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 288 · function

```
void FObjectProperty::PostSerializeObjectItem(FArchive & SerializingArchive,void * Value,UObject * CurrentValue,UObject * ObjectValue,EObjectPropertyOptions Options,const void * Defaults) const
```

AST · строки 288–389

```
291 Объявляет — auto IsSerializingInstanceDataObject = []() { #if WITH_EDITORONLY_DATA const FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext(); return SerializeContext ? SerializeContext->bImpersonateProperties : false; #else return false; #endif };
302 Если (!(Options & EObjectPropertyOptions::AllowNullValuesOnNonNullableProperty) && !ObjectValue && HasAnyPropertyFlags(CPF_NonNullable) && !SerializingArchive.IsSerializingDefaults() && // null values when Serializing CDOs are allowed, they will be fixed up later !SerializingArchive.IsSaving() && // Constructing new objects when saving may confuse package saving code (new import/export created after import/export collection pass) !SerializingArchive.IsTransacting() && // Don't create new objects when loading from the transaction buffer !SerializingArchive.IsCountingMemory() && !IsSerializingInstanceDataObject())
310   Объявляет — UObject* DefaultValue = nullptr;
312   Объявляет — using UE::CoreUObject::Private::ENonNullableBehavior;
313   Объявляет — using UE::CoreUObject::Private::GetNonNullableBehavior;
315   Объявляет — ENonNullableBehavior NonNullableBehavior = GetNonNullableBehavior();
316   Объявляет — FString DefaultValueFailureReason;
317   Если (NonNullableBehavior == ENonNullableBehavior::CreateDefaultObjectIfPossible)
319     Записывает в DefaultValue значение ConstructDefaultObjectValueIfNecessary(CurrentValue, &DefaultValueFailureReason, Defaults)
320     Если (!DefaultValueFailureReason.IsEmpty())
322       Вызывает DefaultValueFailureReason.InsertAt(0, TEXT(" as "))
326   Если (DefaultValue)
328     Вызывает UE_LOGF(LogProperty, Warning, "Failed to serialize value for non-nullable property %ls (previously: %ls). Reference will be defaulted to %ls.", *GetFullName(), *GetFullNameSafe(CurrentValue), *GetFullNameSafe(DefaultValue) )
335   Иначе
335     Если (NonNullableBehavior == ENonNullableBehavior::LogWarning)
337       Вызывает UE_LOGF(LogProperty, Warning, "Failed to serialize value for non-nullable property %ls (previously: %ls). Reference will be nulled%ls - will cause a runtime error if accessed.", *GetFullName(), *GetFullNameSafe(CurrentValue), *DefaultValueFailureReason )
344     Иначе
346       Вызывает UE_LOGF(LogProperty, Error, "Failed to serialize value for non-nullable property %ls (previously: %ls). Reference will be nulled%ls - will cause a runtime error if accessed.", *GetFullName(), *GetFullNameSafe(CurrentValue), *DefaultValueFailureReason )
354   Вызывает SetObjectPropertyValueUnchecked(Value, DefaultValue)
355   Записывает в ObjectValue значение DefaultValue
358 Если (ObjectValue != CurrentValue)
360   Вызывает SetObjectPropertyValue(Value, ObjectValue)
362   Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
363     Если (ULinkerPlaceholderExportObject* PlaceholderVal = Cast<ULinkerPlaceholderExportObject>(ObjectValue))
365       Вызывает PlaceholderVal->AddReferencingPropertyValue(this, Value)
367     Иначе
367       Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(ObjectValue))
369         Вызывает PlaceholderClass->AddReferencingPropertyValue(this, Value)
384   Если (!SerializingArchive.IsSaving() && !UE::IsSavingPackage(nullptr))
386     Вызывает CheckValidObject(Value, ObjectValue, Defaults)
```

<a id="sym-1245947"></a>

## FObjectProperty::PostSerializeObjectItem::__anondd63c10e0102

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 292 · function

```
FObjectProperty::PostSerializeObjectItem::__anondd63c10e0102()
```

Лямбда AST · строки 292–299

```
291 Захват лямбды — []
293 Ветка препроцессора — #if WITH_EDITORONLY_DATA
294   Объявляет — const FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
295   Возвращает SerializeContext ? SerializeContext->bImpersonateProperties : false
296   Ветка препроцессора — #else
297     Возвращает false
```

<a id="sym-1245948"></a>

## FObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 392 · function

```
bool FObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 392–410

```
394 Объявляет — const bool bUseRemoteObjectReference = Map && Map->IsUsingRemoteObjectReferences() && HasAnyPropertyFlags(CPF_TObjectPtr);
395 Если (bUseRemoteObjectReference)
397   Объявляет — TObjectPtr<UObject>* ObjectPtr = GetPropertyValuePtr(Data);
399   Объявляет — FRemoteObjectReference RemoteReference(*ObjectPtr);
400   Объявляет — bool bResult = false;
401   Вызывает RemoteReference.NetSerialize(Ar, Map, bResult)
403   Если (Ar.IsLoading())
405     Записывает в *ObjectPtr значение TObjectPtr<UObject>(RemoteReference.ToObjectPtr())
407   Возвращает bResult
409 Возвращает Super::NetSerializeItem(Ar, Map, Data, MetaData)
```

<a id="sym-1245949"></a>

## FObjectProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 413 · function

```
const TCHAR * FObjectProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST с фрагментами · строки 413–441

```
415 Объявляет — const TCHAR* Result = TFObjectPropertyBase<TObjectPtr<UObject>>::ImportText_Internal(Buffer, ContainerOrPropertyPtr, PropertyPointerType, OwnerObject, PortFlags, ErrorText);
416 Если (Result)
418   Объявляет — void* Data = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
419   Объявляет — TObjectPtr<UObject> ObjectValue = GetObjectPtrPropertyValue(Data);
420   Вызывает CheckValidObject(Data, ObjectValue)
422   Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
423     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(ObjectValue))
427       Объявляет — FScopedPlaceholderContainerTracker ImportingObjTracker(OwnerObject);
429       Вызывает PlaceholderClass->AddReferencingPropertyValue(this, Data)
431     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
432       Операция — else { // as far as we know, ULinkerPlaceholderClass is the only type we have to handle through ImportText() check(!FBlueprintSupport::IsDeferredDependencyPlaceholder(ObjectValue)); }
440 Возвращает Result
```

<a id="sym-1245950"></a>

## FObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 443 · function

```
uint32 FObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 443–446

```
445 Возвращает GetTypeHash(GetPropertyValue(Src))
```

<a id="sym-1245951"></a>

## FObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 448 · function

```
UObject * FObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 448–451

```
450 Возвращает GetPropertyValue(PropertyValueAddress).Get()
```

<a id="sym-1245952"></a>

## FObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 453 · function

```
TObjectPtr<UObject> FObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

Возвращает результат GetPropertyValue с аргументами PropertyValueAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает GetPropertyValue(PropertyValueAddress)
```

<a id="sym-1245953"></a>

## FObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 458 · function

```
UObject * FObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 458–463

```
460 Объявляет — UObject* Result = nullptr;
461 Вызывает GetWrappedUObjectPtrValues<FObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
462 Возвращает Result
```

<a id="sym-1245954"></a>

## FObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 465 · function

```
TObjectPtr<UObject> FObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 465–470

```
467 Объявляет — TObjectPtr<UObject> Result = nullptr;
468 Вызывает GetWrappedUObjectPtrValues<FObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
469 Возвращает Result
```

<a id="sym-1245955"></a>

## FObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 472 · function

```
void FObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

Передаёт управление SetPropertyValue с аргументами PropertyValueAddress, Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает SetPropertyValue(PropertyValueAddress, Ptr)
```

<a id="sym-1245956"></a>

## FObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 477 · function

```
void FObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

Передаёт управление SetPropertyValue с аргументами PropertyValueAddress, Value. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает SetPropertyValue(PropertyValueAddress, Value)
```

<a id="sym-1245957"></a>

## FObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 482 · function

```
void FObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

AST · строки 482–485

```
484 Вызывает SetWrappedUObjectPtrValues<FObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Ptr, ArrayIndex, 1)
```

<a id="sym-1245958"></a>

## FObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 487 · function

```
void FObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

AST · строки 487–490

```
489 Вызывает SetWrappedUObjectPtrValues<FObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Value, ArrayIndex, 1)
```

<a id="sym-1245959"></a>

## FObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 492 · function

```
void FObjectProperty::CopySingleValueToScriptVM(void * Dest,const void * Src) const
```

AST · строки 492–495

```
494 Записывает в *(FObjectPtr*)Dest значение ((const FObjectPtr*)Src)->Get()
```

<a id="sym-1245960"></a>

## FObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 497 · function

```
void FObjectProperty::CopySingleValueFromScriptVM(void * Dest,const void * Src) const
```

AST · строки 497–500

```
499 Записывает в *(FObjectPtr*)Dest значение *(UObject**)Src
```

<a id="sym-1245961"></a>

## FObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 502 · function

```
void FObjectProperty::CopyCompleteValueToScriptVM(void * Dest,const void * Src) const
```

AST · строки 502–505

```
504 Вызывает GetWrappedUObjectPtrValues<FObjectPtr>((UObject**)Dest, Src, EPropertyMemoryAccess::Direct, 0, ArrayDim)
```

<a id="sym-1245962"></a>

## FObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 507 · function

```
void FObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,const void * Src) const
```

AST · строки 507–510

```
509 Вызывает SetWrappedUObjectPtrValues<FObjectPtr>(Dest, EPropertyMemoryAccess::Direct, (UObject**)Src, 0, ArrayDim)
```

<a id="sym-1245963"></a>

## FObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 512 · function

```
void FObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

AST · строки 512–515

```
514 Вызывает GetWrappedUObjectPtrValues<FObjectPtr>((UObject**)OutValue, InContainer, EPropertyMemoryAccess::InContainer, 0, ArrayDim)
```

<a id="sym-1245964"></a>

## FObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 517 · function

```
void FObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

AST · строки 517–520

```
519 Вызывает SetWrappedUObjectPtrValues<FObjectPtr>(OutContainer, EPropertyMemoryAccess::InContainer, (UObject**)InValue, 0, ArrayDim)
```

<a id="sym-1245965"></a>

## FObjectProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyObject.cpp, строка 522 · function

```
void FObjectProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST с фрагментами · строки 522–541

```
524 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
525   Если (HasAllPropertyFlags(CPF_TObjectPtr))
527     Цикл — for (int32 Index = 0; Index < Count; Index++)
529       Записывает в GetPropertyValuePtr(Dest)[Index] значение GetPropertyValuePtr(Src)[Index]
532   Фрагмент с неоднозначным синтаксисом — else
535 Цикл — for (int32 Index = 0; Index < Count; Index++)
537   Записывает в GetPropertyValuePtr(Dest)[Index] значение GetPropertyValuePtr(Src)[Index].Get()
```

<a id="sym-1245966"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOptionalProperty,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1245967"></a>

## FLegacyFOptionPropertyCustomVersion::FLegacyFOptionPropertyCustomVersion

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 34 · function

```
FLegacyFOptionPropertyCustomVersion::FLegacyFOptionPropertyCustomVersion()
```

AST · строки 34–37

```
35 Инициализирует — : GUID{0x68C409FC, 0x70954986, 0x8963ACD2, 0xC4865183} , Registration(GUID, RemoveIsValueNonNullablePointerHack, TEXT("FPropertyOption"))
37 Пустое тело функции.
```

<a id="sym-1245968"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 42 · function

```
FOptionalProperty::FOptionalProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 42–45

```
43 Инициализирует — : Super(InOwner, InName)
44 Пустое тело функции.
```

<a id="sym-1245969"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 47 · function

```
FOptionalProperty::FOptionalProperty(FFieldVariant InOwner,const UECodeGen_Private::FGenericPropertyParams & Prop)
```

AST · строки 47–50

```
48 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
49 Пустое тело функции.
```

<a id="sym-1245970"></a>

## FOptionalProperty::~FOptionalProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 52 · function

```
FOptionalProperty::~FOptionalProperty()
```

AST · строки 52–59

```
54 Если (ValueProperty)
56   Операция — delete ValueProperty
57   Записывает в ValueProperty значение nullptr
```

<a id="sym-1245971"></a>

## FOptionalProperty::SetValueProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 61 · function

```
void FOptionalProperty::SetValueProperty(FProperty * InValueProperty)
```

AST · строки 61–66

```
63 Вызывает check(!ValueProperty)
64 Вызывает check(InValueProperty)
65 Записывает в ValueProperty значение InValueProperty
```

<a id="sym-1245972"></a>

## FOptionalProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 68 · function

```
bool FOptionalProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–72

```
71 Возвращает false
```

<a id="sym-1245973"></a>

## FOptionalProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 74 · function

```
bool FOptionalProperty::SameType(const FProperty * Other) const
```

AST · строки 74–77

```
76 Возвращает Super::SameType(Other) && ValueProperty && ValueProperty->SameType(CastFieldChecked<FOptionalProperty>(Other)->ValueProperty)
```

<a id="sym-1245974"></a>

## FOptionalProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 79 · function

```
void FOptionalProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 79–86

```
81 Вызывает Super::AddReferencedObjects(Collector)
82 Если (ValueProperty)
84   Вызывает ValueProperty->AddReferencedObjects(Collector)
```

<a id="sym-1245975"></a>

## FOptionalProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 88 · function

```
void FOptionalProperty::Serialize(FArchive & Ar)
```

AST · строки 88–93

```
90 Вызывает Super::Serialize(Ar)
91 Вызывает SerializeSingleField(Ar, ValueProperty, this)
92 Вызывает checkSlow(ValueProperty)
```

<a id="sym-1245976"></a>

## FOptionalProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 95 · function

```
void FOptionalProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 95–100

```
97 Вызывает Super::GetPreloadDependencies(OutDeps)
98 Вызывает checkSlow(ValueProperty)
99 Вызывает ValueProperty->GetPreloadDependencies(OutDeps)
```

<a id="sym-1245977"></a>

## FOptionalProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 102 · function

```
void FOptionalProperty::PostDuplicate(const FField & InField)
```

AST · строки 102–107

```
104 Объявляет — const FOptionalProperty& Source = static_cast<const FOptionalProperty&>(InField);
105 Записывает в ValueProperty значение CastFieldChecked<FProperty>(FField::Duplicate(Source.ValueProperty, this))
106 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1245978"></a>

## FOptionalProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 109 · function

```
FField * FOptionalProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 109–117

```
111 Вызывает checkSlow(ValueProperty)
112 Если (ValueProperty->GetFName() == InName)
114   Возвращает ValueProperty
116 Возвращает nullptr
```

<a id="sym-1245979"></a>

## FOptionalProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 119 · function

```
void FOptionalProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 119–124

```
121 Вызывает checkSlow(ValueProperty)
122 Вызывает OutFields.Add(ValueProperty)
123 Вызывает ValueProperty->GetInnerFields(OutFields)
```

<a id="sym-1245980"></a>

## FOptionalProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 126 · function

```
void FOptionalProperty::AddCppProperty(FProperty * Property)
```

Передаёт управление SetValueProperty с аргументами Property. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает SetValueProperty(Property)
```

<a id="sym-1245981"></a>

## FOptionalProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 131 · function

```
FString FOptionalProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 131–141

```
133 Вызывает checkSlow(ValueProperty)
134 Если (ExtendedTypeText != nullptr)
136   Объявляет — FString ValueExtendedTypeText;
137   Объявляет — FString ValueTypeText = ValueProperty->GetCPPType(&ValueExtendedTypeText, CPPExportFlags & ~CPPF_ArgumentOrReturnValue);
138   Записывает в *ExtendedTypeText значение FString::Printf(TEXT("<%s%s>"), *ValueTypeText, *ValueExtendedTypeText)
140 Возвращает TEXT("TOptional")
```

<a id="sym-1245982"></a>

## FOptionalProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 143 · function

```
FString FOptionalProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 143–148

```
145 Вызывает checkSlow(ValueProperty)
146 Записывает в ExtendedTypeText значение ValueProperty->GetCPPType()
147 Возвращает TEXT("TOPTIONAL")
```

<a id="sym-1245983"></a>

## FOptionalProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 150 · function

```
void FOptionalProperty::LinkInternal(FArchive & Ar)
```

AST · строки 150–170

```
152 Вызывает checkSlow(ValueProperty)
153 Вызывает ValueProperty->Link(Ar)
156 Вызывает SetElementSize(CalcSize())
159 Если (!ValueProperty->HasIntrusiveUnsetOptionalState())
161   Обновляет PropertyFlags операцией |= с CPF_ZeroConstructor
165 Обновляет PropertyFlags операцией |= с (ValueProperty->PropertyFlags & (CPF_NoDestructor|CPF_IsPlainOldData|CPF_HasGetValueTypeHash))
166 Если (ValueProperty->ContainsInstancedObjectProperty())
168   Обновляет PropertyFlags операцией |= с CPF_ContainsInstancedReference
```

<a id="sym-1245984"></a>

## FOptionalProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 172 · function

```
bool FOptionalProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 172–193

```
174 Вызывает checkSlow(ValueProperty)
176 Если (B == nullptr)
178   Возвращает !IsSet(A)
181 Объявляет — const bool bIsSetA = IsSet(A);
182 Объявляет — const bool bIsSetB = IsSet(B);
183 Если (bIsSetA != bIsSetB)
185   Возвращает false
187 Иначе
187   Если (!bIsSetA)
189     Возвращает true
192 Возвращает ValueProperty->Identical(GetValuePointerForRead(A), GetValuePointerForRead(B), PortFlags)
```

<a id="sym-1245985"></a>

## FOptionalProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 195 · function

```
void FOptionalProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Data,void const * Defaults) const
```

AST с фрагментами · строки 195–307

```
197 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
198 Объявляет — const bool bIsLoading = UnderlyingArchive.IsLoading();
200 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
203 Объявляет — TOptional<FStructuredArchiveSlot> MaybeValueSlot = Record.TryEnterField(TEXT("Value"), IsSet(Data));
204 Если (MaybeValueSlot.IsSet())
206   Объявляет — FStructuredArchive::FSlot ValueSlot = MaybeValueSlot.GetValue();
208   Объявляет — const void* ValueDefaults = Defaults ? GetValuePointerForReadIfSet(Defaults) : nullptr;
210   Если (Slot.GetArchiveState().UseUnversionedPropertySerialization() || UnderlyingArchive.UEVer() >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
214     Объявляет — void* ValueData = bIsLoading ? MarkSetAndGetInitializedValuePointerToReplace(Data) : GetValuePointerForReadOrReplace(Data);
217     Вызывает GetValueProperty()->SerializeItem(ValueSlot, ValueData, ValueDefaults)
219   Иначе
219     Если (bIsLoading)
221       Объявляет — FPropertyTag ValueTag;
224       Записывает в ValueTag.ArrayIndex значение 0
227       Операция — ValueSlot << ValueTag
229       Если (UE::FPropertyTypeName NewTypeName = ApplyRedirectsToPropertyType(ValueTag.GetType(), ValueProperty); !NewTypeName.IsEmpty())
231         Вызывает ValueTag.SetType(NewTypeName)
235       Объявляет — void* ValueData = MarkSetAndGetInitializedValuePointerToReplace(Data);
237       Объявляет — const int64 ValueStartOffset = UnderlyingArchive.Tell();
238       Объявляет — bool bSuccessfullyDeserialized = false;
239       Выбор ветви — switch (GetValueProperty()->ConvertFromType(ValueTag, ValueSlot, static_cast<uint8*>(ValueData), GetOwnerStruct(), static_cast<const uint8*>(ValueDefaults)))
241         Ветка EConvertFromTypeResult::Converted
242         Ветка EConvertFromTypeResult::Serialized
243           Записывает в bSuccessfullyDeserialized значение true
244           Выходит из ближайшего цикла или switch — break;
245         Ветка EConvertFromTypeResult::UseSerializeItem
246           Если (ValueTag.Type == GetValueProperty()->GetID())
248             Вызывает ValueTag.SerializeTaggedProperty(ValueSlot, GetValueProperty(), (uint8*)ValueData, (const uint8*)ValueDefaults)
249             Записывает в bSuccessfullyDeserialized значение !UnderlyingArchive.IsCriticalError()
251           Выходит из ближайшего цикла или switch — break;
252         Ветка EConvertFromTypeResult::CannotConvert
253           Выходит из ближайшего цикла или switch — break;
254         Ветка default
255           Вызывает check(false)
258       Если (!bSuccessfullyDeserialized)
260         Вызывает UnderlyingArchive.Seek(ValueStartOffset + ValueTag.Size)
263         Вызывает MarkUnset(Data)
265       Иначе
267         Объявляет — const int64 NumLoadedBytes = UnderlyingArchive.Tell() - ValueStartOffset;
268         Вызывает checkf( ValueTag.Size == NumLoadedBytes, TEXT("Value tagged with ID %s was saved as %i bytes, but loading it as a %s loaded %" INT64_FMT " bytes."), *ValueTag.Type.ToString(), ValueTag.Size, *GetValueProperty()->GetClass()->GetFName().ToString(), NumLoadedBytes)
277     Иначе
279       Объявляет — void* ValueData = GetValuePointerForReadOrReplace(Data);
282       Объявляет — FPropertyTag ValueTag(GetValueProperty(), 0, static_cast<uint8*>(ValueData));
283       Операция — ValueSlot << ValueTag
286       Объявляет — int64 ValueStartOffset = UnderlyingArchive.Tell();
287       Вызывает ValueTag.SerializeTaggedProperty(ValueSlot, GetValueProperty(), static_cast<uint8*>(ValueData), static_cast<const uint8*>(ValueDefaults))
290       Объявляет — const int64 ValueEndOffset = UnderlyingArchive.Tell();
291       Записывает в ValueTag.Size значение IntCastChecked<int32>(ValueEndOffset - ValueStartOffset)
292       Если (ValueTag.Size > 0 && !UnderlyingArchive.IsTextFormat())
296         Вызывает UnderlyingArchive.Seek(ValueTag.SizeOffset)
297         Операция — UnderlyingArchive << ValueTag.Size
298         Вызывает UnderlyingArchive.Seek(ValueEndOffset)
302 Иначе
302   Если (bIsLoading)
305     Вызывает MarkUnset(Data)
```

<a id="sym-1245986"></a>

## FOptionalProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 309 · function

```
bool FOptionalProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 309–333

```
311 Объявляет — bool bSuccess = true;
312 Объявляет — bool bIsLoading = Ar.IsLoading();
314 Объявляет — uint8 IsSetValue = IsSet(Data);
315 Вызывает Ar.SerializeBits(&IsSetValue, 1)
317 Если (IsSetValue > 0)
319   Объявляет — void* ValueData = bIsLoading ? MarkSetAndGetInitializedValuePointerToReplace(Data) : GetValuePointerForReadOrReplace(Data);
324   Записывает в bSuccess значение ValueProperty->NetSerializeItem(Ar, Map, ValueData, MetaData)
327 Если (bIsLoading && (!bSuccess || !IsSetValue))
329   Вызывает MarkUnset(Data)
332 Возвращает bSuccess
```

<a id="sym-1245987"></a>

## FOptionalProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 335 · function

```
bool FOptionalProperty::SupportsNetSharedSerialization() const
```

Возвращает результат ValueProperty->SupportsNetSharedSerialization без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает ValueProperty->SupportsNetSharedSerialization()
```

<a id="sym-1245988"></a>

## FOptionalProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 340 · function

```
void FOptionalProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 340–359

```
342 Вызывает checkSlow(ValueProperty)
343 Объявляет — void* OptionalValuePointer = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
345 Обновляет ValueStr операцией += с TEXT("(")
346 Если (const void* ValuePointer = GetValuePointerForReadIfSet(OptionalValuePointer))
348   Вызывает ValueProperty->ExportTextItem_Direct(ValueStr, ValuePointer, DefaultValue ? GetValuePointerForReadIfSet(DefaultValue) : nullptr, Parent, PortFlags, ExportRootScope)
352   Если (ValueStr == TEXT("("))
354     Записывает в ValueStr значение InitString
355     Завершает вызов без значения
358 Обновляет ValueStr операцией += с TEXT(")")
```

<a id="sym-1245989"></a>

## FOptionalProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 361 · function

```
const TCHAR * FOptionalProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 361–412

```
363 Вызывает checkSlow(ValueProperty)
364 Объявляет — void* Data = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
366 Если (!Buffer)
368   Возвращает nullptr
372 Если (FString(Buffer) == InitString)
375   Вызывает MarkUnset(Data)
376   Вызывает MarkSetAndGetInitializedValuePointerToReplace(Data)
377   Возвращает Buffer
380 Если (*Buffer++ != TCHAR('('))
382   Возвращает nullptr
385 Вызывает SkipWhitespace(Buffer)
388 Если (*Buffer != TCHAR(')'))
391   Объявляет — void* ValuePointer = MarkSetAndGetInitializedValuePointerToReplace(Data);
392   Записывает в Buffer значение ValueProperty->ImportText_Direct(Buffer, ValuePointer, Parent, PortFlags, ErrorText)
393   Если (!Buffer)
395     Вызывает MarkUnset(Data)
396     Возвращает nullptr
399 Иначе
401   Вызывает MarkUnset(Data)
404 Вызывает SkipWhitespace(Buffer)
406 Если (*Buffer++ != TCHAR(')'))
408   Возвращает nullptr
411 Возвращает Buffer
```

<a id="sym-1245990"></a>

## FOptionalProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 414 · function

```
void FOptionalProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST · строки 414–429

```
416 Объявляет — int32 Size = GetSize();
417 Цикл — for (int32 Index = 0; Index < Count; ++Index, (uint8*&)Dest += Size, (const uint8*&)Src += Size)
419   Если (const void* SrcValue = GetValuePointerForReadIfSet(Src))
421     Объявляет — void* DestValue = MarkSetAndGetInitializedValuePointerToReplace(Dest);
422     Вызывает ValueProperty->CopySingleValue(DestValue, SrcValue)
424   Иначе
426     Вызывает MarkUnset(Dest)
```

<a id="sym-1245991"></a>

## FOptionalProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 431 · function

```
void FOptionalProperty::ClearValueInternal(void * Data) const
```

Передаёт управление MarkUnset с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает MarkUnset(Data)
```

<a id="sym-1245992"></a>

## FOptionalProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 436 · function

```
void FOptionalProperty::InitializeValueInternal(void * Data) const
```

AST · строки 436–446

```
438 Если (ValueProperty->HasIntrusiveUnsetOptionalState())
440   Вызывает ValueProperty->InitializeIntrusiveUnsetOptionalValue(Data)
442 Иначе
444   Записывает в *GetIsSetPointer(Data) значение false
```

<a id="sym-1245993"></a>

## FOptionalProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 448 · function

```
void FOptionalProperty::DestroyValueInternal(void * Data) const
```

AST · строки 448–455

```
450 Вызывает MarkUnset(Data)
451 Если (ValueProperty->HasIntrusiveUnsetOptionalState())
453   Вызывает ValueProperty->DestroyValue(Data)
```

<a id="sym-1245994"></a>

## FOptionalProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 457 · function

```
bool FOptionalProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 457–461

```
459 Вызывает check(ValueProperty)
460 Возвращает ValueProperty->ContainsFinishDestroy(EncounteredStructProps)
```

<a id="sym-1245995"></a>

## FOptionalProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 463 · function

```
void FOptionalProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 463–470

```
465 Вызывает check(ValueProperty)
466 Если (void* Value = GetValuePointerForReplaceIfSet(Data))
468   Вызывает ValueProperty->FinishDestroy(Value)
```

<a id="sym-1245996"></a>

## FOptionalProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 472 · function

```
void FOptionalProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,struct FObjectInstancingGraph * InstanceGraph)
```

AST · строки 472–480

```
474 Если (Data && IsSet(Data) && (ValueProperty->ContainsInstancedObjectProperty() || InOwner->GetClass()->ShouldUseDynamicSubobjectInstancing()))
478   Вызывает ValueProperty->InstanceSubobjects(Data, DefaultData ? GetValuePointerForReadIfSet(DefaultData) : nullptr, InOwner, InstanceGraph)
```

<a id="sym-1245997"></a>

## FOptionalProperty::GetMinAlignment

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 482 · function

```
int32 FOptionalProperty::GetMinAlignment() const
```

Возвращает результат ValueProperty->GetMinAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает ValueProperty->GetMinAlignment()
```

<a id="sym-1245998"></a>

## FOptionalProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 487 · function

```
EConvertFromTypeResult FOptionalProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * ContainerData,const UStruct * DefaultsStruct,const uint8 * DefaultsContainer)
```

AST · строки 487–626

```
489 Если (Slot.GetArchiveState().UEVer() >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
491   Если (CanSerializeFromTypeName(Tag.GetType()))
493     Возвращает EConvertFromTypeResult::UseSerializeItem
496   Объявляет — FPropertyTag ValueTag = Tag;
497   Объявляет — TOptional<FStructuredArchive::FSlot> MaybeValueSlot;
498   Если (Tag.Type == NAME_OptionalProperty)
500     Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
501     Записывает в MaybeValueSlot значение Record.TryEnterField(TEXT("Value"), /*bEnterForSaving*/ false)
502     Если (!MaybeValueSlot)
504       Вызывает MarkUnset(ContainerPtrToValuePtr<void>(ContainerData))
505       Возвращает EConvertFromTypeResult::Converted
507     Вызывает ValueTag.SetProperty(GetValueProperty())
508     Вызывает ValueTag.SetType(Tag.GetType().GetParameter(0))
511     Если (ValueTag.Type == NAME_BoolProperty)
513       Операция — *MaybeValueSlot << ValueTag.BoolVal
517   Объявляет — FStructuredArchive::FSlot ValueSlot = MaybeValueSlot.Get(Slot);
518   Объявляет — uint8* ValueData = (uint8*)MarkSetAndGetInitializedValuePointerToReplace(ContainerPtrToValuePtr<void>(ContainerData));
519   Выбор ветви — switch (GetValueProperty()->ConvertFromType(ValueTag, ValueSlot, ValueData, nullptr, nullptr))
521     Ветка EConvertFromTypeResult::Converted
522       Возвращает EConvertFromTypeResult::Converted
523     Ветка EConvertFromTypeResult::Serialized
524       Возвращает EConvertFromTypeResult::Serialized
525     Ветка EConvertFromTypeResult::CannotConvert
526       Возвращает EConvertFromTypeResult::CannotConvert
527     Ветка EConvertFromTypeResult::UseSerializeItem
528       Если (ValueTag.Type == GetValueProperty()->GetID())
530         Вызывает GetValueProperty()->SerializeItem(ValueSlot, ValueData)
531         Возвращает EConvertFromTypeResult::Serialized
533       Возвращает EConvertFromTypeResult::CannotConvert
534     Ветка default
535       Вызывает checkNoEntry()
536       Возвращает EConvertFromTypeResult::CannotConvert
540 Объявляет — static const FName NAME_OptionProperty("OptionProperty");
541 Если (Tag.Type != NAME_OptionProperty)
543   Возвращает EConvertFromTypeResult::UseSerializeItem
545 Объявляет — const int32 FPropertyOptionVersion = Slot.GetArchiveState().CustomVer(LegacyFOptionPropertyCustomVersion.GUID);
547 Вызывает checkSlow(ValueProperty)
549 Объявляет — void* Data = ContainerPtrToValuePtr<void>(ContainerData, Tag.ArrayIndex);
550 Объявляет — const void* Defaults = DefaultsStruct ? ContainerPtrToValuePtrForDefaults<void>(DefaultsStruct, DefaultsContainer, Tag.ArrayIndex) : nullptr;
552 Объявляет — bool bIsValueNonNullablePointer = ValueProperty->HasAllPropertyFlags(CPF_NonNullable);
553 Если (FPropertyOptionVersion < FLegacyFOptionPropertyCustomVersion::RemoveIsValueNonNullablePointerHack)
555   Записывает в bIsValueNonNullablePointer значение ValueProperty->IsA<FClassProperty>() ? false : ValueProperty->IsA<FObjectProperty>() ? true : (ValueProperty->GetPropertyFlags() & CPF_NonNullable) != 0
561 Если (bIsValueNonNullablePointer && FPropertyOptionVersion < FLegacyFOptionPropertyCustomVersion::AlwaysSavingIsSetForFObjectProperty)
570   Вызывает checkf(!Slot.GetArchiveState().IsObjectReferenceCollector(), TEXT("Reference collector archive (%s) serializing with an old FLegacyFOptionPropertyCustomVersion (%d)"), *Slot.GetArchiveState().GetArchiveName(), FPropertyOptionVersion)
575   Вызывает checkf(ValueProperty && (ValueProperty->GetClass() == FObjectProperty::StaticClass() || ValueProperty->GetClass() == FClassProperty::StaticClass()), TEXT("Unexpected value property type when deserializing optional non-nullable property %s: %s"), *GetFullName(), ValueProperty ? *ValueProperty->GetClass()->GetName() : TEXT("None"))
579   Объявляет — FObjectProperty* ObjectValueProperty = CastFieldChecked<FObjectProperty>(ValueProperty);
582   Объявляет — TObjectPtr<UObject> ObjectValuePtr = ObjectValueProperty->GetObjectPtrPropertyValue(Data);
583   Вызывает check(ObjectValuePtr.IsResolved())
584   Объявляет — UObject* ObjectValue = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(ObjectValuePtr.GetHandle());
586   Операция — Slot << ObjectValue
588   Объявляет — TObjectPtr<UObject> CurrentValuePtr = ObjectValueProperty->GetObjectPtrPropertyValue(Data);
589   Вызывает check(CurrentValuePtr.IsResolved())
590   Объявляет — UObject* CurrentValue = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(CurrentValuePtr.GetHandle());
592   Вызывает ObjectValueProperty->PostSerializeObjectItem(Slot.GetUnderlyingArchive(), Data, CurrentValue, ObjectValue, EObjectPropertyOptions::AllowNullValuesOnNonNullableProperty)
596 Иначе
596   Если (FPropertyOptionVersion < FLegacyFOptionPropertyCustomVersion::ConditionalSerializeValue)
599     Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
600     Объявляет — bool bLoadedIsSet = false;
601     Операция — Stream.EnterElement() << bLoadedIsSet
602     Объявляет — void* ValueData = MarkSetAndGetInitializedValuePointerToReplace(Data);
603     Вызывает ValueProperty->SerializeItem(Stream.EnterElement(), ValueData, Defaults ? GetValuePointerForReadIfSet(Defaults) : nullptr)
604     Если (!bLoadedIsSet)
606       Вызывает MarkUnset(Data)
609   Иначе
611     Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
612     Объявляет — bool bIsSetValue = IsSet(Data);
613     Операция — Stream.EnterElement() << bIsSetValue
615     Если (bIsSetValue)
617       Объявляет — void* ValuePointer = MarkSetAndGetInitializedValuePointerToReplace(Data);
618       Вызывает ValueProperty->SerializeItem(Stream.EnterElement(), ValuePointer, Defaults ? GetValuePointerForReadIfSet(Defaults) : nullptr)
620     Иначе
622       Вызывает MarkUnset(Data)
625 Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1245999"></a>

## FOptionalProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 628 · function

```
uint32 FOptionalProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 628–639

```
631 Если (const void* ValuePointer = GetValuePointerForReadIfSet(Src))
633   Возвращает ValueProperty->GetValueTypeHash(ValuePointer)
635 Иначе
637   Возвращает 0
```

<a id="sym-1246000"></a>

## FOptionalProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 641 · function

```
bool FOptionalProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

AST · строки 641–651

```
643 Если (Super::UseBinaryOrNativeSerialization(Ar))
645   Возвращает true
648 Объявляет — const FProperty* LocalValueProperty = ValueProperty;
649 Вызывает check(LocalValueProperty)
650 Возвращает LocalValueProperty->UseBinaryOrNativeSerialization(Ar)
```

