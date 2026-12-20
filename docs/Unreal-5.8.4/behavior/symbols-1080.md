# Записи 1079001–1080000

[По модулям](README.md) · [Предыдущий том](symbols-1079.md) · [Следующий том](symbols-1081.md)

<a id="sym-1079001"></a>

## FPropertyEditor::InsertItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 449 · function

```
void FPropertyEditor::InsertItem()
```

AST · строки 449–453

```
452 Вызывает PropertyUtilities->EnqueueDeferredAction( FSimpleDelegate::CreateSP( this, &FPropertyEditor::OnInsertItem ) )
```

<a id="sym-1079002"></a>

## FPropertyEditor::OnInsertItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 455 · function

```
void FPropertyEditor::OnInsertItem()
```

AST · строки 455–470

```
457 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
458 Вызывает check(ArrayHandle.IsValid())
460 Объявляет — int32 Index = PropertyNode->GetArrayIndex();
463 Вызывает ArrayHandle->Insert(Index)
466 Если (PropertyNode->IsFavorite() || (PropertyNode->GetParentNode() != nullptr && PropertyNode->GetParentNode()->IsFavorite()))
468   Вызывает ForceRefresh()
```

<a id="sym-1079003"></a>

## FPropertyEditor::DeleteItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 472 · function

```
void FPropertyEditor::DeleteItem()
```

AST · строки 472–476

```
475 Вызывает PropertyUtilities->EnqueueDeferredAction( FSimpleDelegate::CreateSP( this, &FPropertyEditor::OnDeleteItem ) )
```

<a id="sym-1079004"></a>

## FPropertyEditor::OnDeleteItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 478 · function

```
void FPropertyEditor::OnDeleteItem()
```

AST · строки 478–506

```
480 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
481 Объявляет — TSharedPtr<IPropertyHandleSet> SetHandle = PropertyHandle->GetParentHandle()->AsSet();
482 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->GetParentHandle()->AsMap();
484 Вызывает check(ArrayHandle.IsValid() || SetHandle.IsValid() || MapHandle.IsValid())
486 Объявляет — int32 Index = PropertyNode->GetArrayIndex();
488 Если (ArrayHandle.IsValid())
490   Вызывает ArrayHandle->DeleteItem(Index)
492 Иначе
492   Если (SetHandle.IsValid())
494     Вызывает SetHandle->DeleteItem(Index)
496   Иначе
496     Если (MapHandle.IsValid())
498       Вызывает MapHandle->DeleteItem(Index)
502 Если (PropertyNode->IsFavorite() || (PropertyNode->GetParentNode() != nullptr && PropertyNode->GetParentNode()->IsFavorite()))
504   Вызывает ForceRefresh()
```

<a id="sym-1079005"></a>

## FPropertyEditor::DuplicateItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 508 · function

```
void FPropertyEditor::DuplicateItem()
```

AST · строки 508–512

```
511 Вызывает PropertyUtilities->EnqueueDeferredAction( FSimpleDelegate::CreateSP( this, &FPropertyEditor::OnDuplicateItem ) )
```

<a id="sym-1079006"></a>

## FPropertyEditor::OnDuplicateItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 514 · function

```
void FPropertyEditor::OnDuplicateItem()
```

AST · строки 514–528

```
516 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->GetParentHandle()->AsArray();
517 Вызывает check(ArrayHandle.IsValid())
519 Объявляет — int32 Index = PropertyNode->GetArrayIndex();
521 Вызывает ArrayHandle->DuplicateItem(Index)
524 Если (PropertyNode->IsFavorite() || (PropertyNode->GetParentNode() != nullptr && PropertyNode->GetParentNode()->IsFavorite()))
526   Вызывает ForceRefresh()
```

<a id="sym-1079007"></a>

## FPropertyEditor::BrowseTo

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 530 · function

```
void FPropertyEditor::BrowseTo()
```

Передаёт управление OnBrowseTo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает OnBrowseTo()
```

<a id="sym-1079008"></a>

## FPropertyEditor::OnBrowseTo

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 535 · function

```
void FPropertyEditor::OnBrowseTo()
```

Передаёт управление SyncToObjectsInNode с аргументами  PropertyNode . Сам вызов записан как отдельная инструкция.

AST · строки 535–539

```
538 Вызывает SyncToObjectsInNode( PropertyNode )
```

<a id="sym-1079009"></a>

## FPropertyEditor::EmptyArray

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 541 · function

```
void FPropertyEditor::EmptyArray()
```

AST · строки 541–545

```
544 Вызывает PropertyUtilities->EnqueueDeferredAction( FSimpleDelegate::CreateSP( this, &FPropertyEditor::OnEmptyArray ) )
```

<a id="sym-1079010"></a>

## FPropertyEditor::OnEmptyArray

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 547 · function

```
void FPropertyEditor::OnEmptyArray()
```

AST · строки 547–573

```
549 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
550 Объявляет — TSharedPtr<IPropertyHandleSet> SetHandle = PropertyHandle->AsSet();
551 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->AsMap();
553 Вызывает check(ArrayHandle.IsValid() || SetHandle.IsValid() || MapHandle.IsValid())
555 Если (ArrayHandle.IsValid())
557   Вызывает ArrayHandle->EmptyArray()
559 Иначе
559   Если (SetHandle.IsValid())
561     Вызывает SetHandle->Empty()
563   Иначе
563     Если (MapHandle.IsValid())
565       Вызывает MapHandle->Empty()
569 Если (PropertyNode->IsFavorite())
571   Вызывает ForceRefresh()
```

<a id="sym-1079011"></a>

## FPropertyEditor::DoesPassFilterRestrictions

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 575 · function

```
bool FPropertyEditor::DoesPassFilterRestrictions() const
```

AST · строки 575–578

```
577 Возвращает PropertyNode->HasNodeFlags( EPropertyNodeFlags::IsSeenDueToFiltering ) != 0
```

<a id="sym-1079012"></a>

## FPropertyEditor::IsEditConst

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 580 · function

```
bool FPropertyEditor::IsEditConst(const bool bIncludeEditCondition) const
```

Возвращает результат PropertyNode->IsEditConst с аргументами bIncludeEditCondition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает PropertyNode->IsEditConst(bIncludeEditCondition)
```

<a id="sym-1079013"></a>

## FPropertyEditor::SupportsEditConditionToggle

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 585 · function

```
bool FPropertyEditor::SupportsEditConditionToggle() const
```

Возвращает результат PropertyNode->SupportsEditConditionToggle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает PropertyNode->SupportsEditConditionToggle()
```

<a id="sym-1079014"></a>

## FPropertyEditor::HasEditCondition

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 590 · function

```
bool FPropertyEditor::HasEditCondition() const
```

Возвращает результат PropertyNode->HasEditCondition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает PropertyNode->HasEditCondition()
```

<a id="sym-1079015"></a>

## FPropertyEditor::IsEditConditionMet

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 595 · function

```
bool FPropertyEditor::IsEditConditionMet() const
```

Возвращает результат PropertyNode->IsEditConditionMet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает PropertyNode->IsEditConditionMet()
```

<a id="sym-1079016"></a>

## FPropertyEditor::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 600 · function

```
bool FPropertyEditor::IsOnlyVisibleWhenEditConditionMet() const
```

Возвращает результат PropertyNode->IsOnlyVisibleWhenEditConditionMet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает PropertyNode->IsOnlyVisibleWhenEditConditionMet()
```

<a id="sym-1079017"></a>

## FPropertyEditor::ToggleEditConditionState

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 605 · function

```
void FPropertyEditor::ToggleEditConditionState()
```

AST · строки 605–646

```
607 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("SetEditConditionState", "Set {0} edit condition state "), PropertyNode->GetDisplayName()));
609 Вызывает PropertyNode->NotifyPreChange( PropertyNode->GetProperty(), PropertyUtilities->GetNotifyHook() )
611 Вызывает PropertyNode->ToggleEditConditionState()
613 Объявляет — TArray<UObject*> InstanceObjects;
615 Объявляет — const FPropertyNode* Cur = &PropertyNode.Get();
616 Объявляет — const FComplexPropertyNode* Found = nullptr;
618 Объявляет — TArray<TMap<FString, int32>> ArrayIndicesPerObject;
619 Цикл с условием — while( InstanceObjects.Num() == 0 )
621   Записывает в Found значение Cur->AsComplexNode()
622   Если ( Found )
624     Вызывает ArrayIndicesPerObject.AddDefaulted(Found->GetInstancesNum())
625     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Found->GetInstancesNum(); ++ObjectIndex)
627       Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[ObjectIndex], &PropertyNode.Get())
628       Если (TWeakObjectPtr<UObject> Object = Found->GetInstanceAsUObject(ObjectIndex); Object.IsValid())
630         Вызывает InstanceObjects.Add(Object.Get())
634   Записывает в Cur значение Cur->GetParentNode()
635   Если ( !Cur )
638     Выходит из ближайшего цикла или switch — break;
642 Объявляет — FPropertyChangedEvent ChangeEvent(PropertyNode->GetProperty(), EPropertyChangeType::ToggleEditable, InstanceObjects);
643 Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
644 Вызывает PropertyNode->NotifyPostChange( ChangeEvent, PropertyUtilities->GetNotifyHook() )
645 Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
```

<a id="sym-1079018"></a>

## FPropertyEditor::OnGetClassesForAssetPicker

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 648 · function

```
void FPropertyEditor::OnGetClassesForAssetPicker(TArray<const UClass * > & OutClasses)
```

AST · строки 648–658

```
650 Объявляет — FProperty* NodeProperty = GetPropertyNode()->GetProperty();
652 Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>( NodeProperty );
655 Объявляет — UClass* AllowedClass = ObjProp ? ToRawPtr(ObjProp->PropertyClass) : ToRawPtr(UObject::StaticClass());
657 Вызывает OutClasses.Add( AllowedClass )
```

<a id="sym-1079019"></a>

## FPropertyEditor::OnAssetSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 660 · function

```
void FPropertyEditor::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 660–664

```
663 Вызывает GetPropertyHandle()->SetValueFromFormattedString( AssetData.IsValid() ? AssetData.GetAsset()->GetPathName() : TEXT("None") )
```

<a id="sym-1079020"></a>

## FPropertyEditor::OnActorSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 666 · function

```
void FPropertyEditor::OnActorSelected(AActor * InActor)
```

Передаёт управление OnAssetSelected с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 666–670

```
669 Вызывает OnAssetSelected(InActor)
```

<a id="sym-1079021"></a>

## FPropertyEditor::OnGetActorFiltersForSceneOutliner

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 672 · function

```
void FPropertyEditor::OnGetActorFiltersForSceneOutliner(TSharedPtr<FSceneOutlinerFilters> & OutFilters)
```

AST · строки 672–691

```
674 Операция — struct Local { static bool IsFilteredActor( const AActor* Actor, TSharedRef<FPropertyEditor> PropertyEditor ) { const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode(); FProperty* NodeProperty = PropertyNode->GetProperty(); FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>( NodeProperty ); // This class and its children are the classes that we can show objects for UClass* AllowedClass = ObjProp ? ToRawPtr(ObjProp->PropertyClass) : ToRawPtr(AActor::StaticClass()); return Actor->IsA( AllowedClass ); } }
690 Вызывает OutFilters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateStatic( &Local::IsFilteredActor, AsShared() ) )
```

<a id="sym-1079022"></a>

## FPropertyEditor::OnGetActorFiltersForSceneOutliner::Local::IsFilteredActor

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 676 · function

```
bool FPropertyEditor::OnGetActorFiltersForSceneOutliner::Local::IsFilteredActor(const AActor * Actor,TSharedRef<FPropertyEditor> PropertyEditor)
```

AST · строки 676–687

```
678 Объявляет — const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode();
679 Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
681 Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>( NodeProperty );
684 Объявляет — UClass* AllowedClass = ObjProp ? ToRawPtr(ObjProp->PropertyClass) : ToRawPtr(AActor::StaticClass());
686 Возвращает Actor->IsA( AllowedClass )
```

<a id="sym-1079023"></a>

## FPropertyEditor::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 693 · function

```
bool FPropertyEditor::IsPropertyEditingEnabled() const
```

AST · строки 693–696

```
695 Возвращает PropertyUtilities->IsPropertyEditingEnabled() && (!PropertyNode->HasEditCondition() || PropertyNode->IsEditConditionMet())
```

<a id="sym-1079024"></a>

## FPropertyEditor::ForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 698 · function

```
void FPropertyEditor::ForceRefresh()
```

Передаёт управление PropertyUtilities->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-1079025"></a>

## FPropertyEditor::RequestRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 703 · function

```
void FPropertyEditor::RequestRefresh()
```

Передаёт управление PropertyUtilities->RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-1079026"></a>

## FPropertyEditor::GetPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 708 · function

```
TSharedRef<FPropertyNode> FPropertyEditor::GetPropertyNode() const
```

AST · строки 708–711

```
710 Возвращает PropertyNode
```

<a id="sym-1079027"></a>

## FPropertyEditor::GetProperty

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 713 · function

```
const FProperty * FPropertyEditor::GetProperty() const
```

Возвращает результат PropertyNode->GetProperty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает PropertyNode->GetProperty()
```

<a id="sym-1079028"></a>

## FPropertyEditor::GetPropertyHandle

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 718 · function

```
TSharedRef<IPropertyHandle> FPropertyEditor::GetPropertyHandle() const
```

Возвращает результат PropertyHandle.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает PropertyHandle.ToSharedRef()
```

<a id="sym-1079029"></a>

## FPropertyEditor::SyncToObjectsInNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 723 · function

```
void FPropertyEditor::SyncToObjectsInNode(const TWeakPtr<FPropertyNode> & WeakPropertyNode)
```

AST · строки 723–843

```
725 Ветка препроцессора — #if WITH_EDITOR
727   Если ( !GUnrealEd )
729     Завершает вызов без значения
732   Объявляет — TSharedPtr< FPropertyNode > PropertyNode = WeakPropertyNode.Pin();
733   Вызывает check(PropertyNode.IsValid())
734   Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
736   Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>( NodeProperty );
737   Объявляет — FInterfaceProperty* IntProp = CastField<FInterfaceProperty>( NodeProperty );
739   Объявляет — UClass* PropertyClass = UObject::StaticClass();
740   Если ( ObjectProperty )
742     Записывает в PropertyClass значение ObjectProperty->PropertyClass
744   Иначе
744     Если ( IntProp )
747       Записывает в PropertyClass значение UObject::StaticClass()
751   Объявляет — FReadAddressList ReadAddresses;
752   Вызывает PropertyNode->GetReadAddress( !!PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false )
756   Вызывает check( ReadAddresses.Num() > 0 )
759   Объявляет — TArray<FString> ObjectNames;
760   Вызывает ObjectNames.Empty( ReadAddresses.Num() )
763   Цикл — for ( int32 AddrIndex = 0 ; AddrIndex < ReadAddresses.Num() ; ++AddrIndex )
765     Операция — new( ObjectNames ) FString()
766     Объявляет — uint8* Address = ReadAddresses.GetAddress(AddrIndex);
767     Если ( Address )
769       Вызывает NodeProperty->ExportText_Direct(ObjectNames[AddrIndex], Address, Address, NULL, PPF_None )
775   Объявляет — TArray<UObject*> Objects;
776   Цикл — for ( int32 ObjectIndex = 0 ; ObjectIndex < ObjectNames.Num() ; ++ObjectIndex )
778     Объявляет — UObject* Object = nullptr;
779     Если ( ObjectNames[ObjectIndex].Contains( TEXT(".")) )
781       Записывает в Object значение StaticFindObject(PropertyClass, nullptr, *ObjectNames[ObjectIndex])
782       Если (!Object)
784         Записывает в Object значение StaticLoadObject(PropertyClass, nullptr, *ObjectNames[ObjectIndex])
787     Иначе
789       Записывает в Object значение StaticFindFirstObject(PropertyClass, *ObjectNames[ObjectIndex], EFindFirstObjectOptions::EnsureIfAmbiguous)
792     Если ( Object )
796       Если (UClass* ObjectAsClass = Cast<UClass>(Object))
798         Если (ObjectAsClass->ClassGeneratedBy != NULL)
800           Записывает в Object значение ObjectAsClass->ClassGeneratedBy
804       Вызывает Objects.Add( Object )
809   Если ( Objects.Num() == 1 && Objects[0]->IsA<AActor>() )
811     Объявляет — AActor* Actor = CastChecked<AActor>(Objects[0]);
813     Если (Actor->GetLevel())
815       Объявляет — TArray<AActor*> Actors;
816       Вызывает Actors.Add(Actor)
818       Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true)
819       Вызывает GEditor->SelectActor(Actor, /*InSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
822       Вызывает GEditor->MoveViewportCamerasToActor(Actors, /*bActiveViewportOnly=*/false)
825   Иначе
825     Если ( Objects.Num() > 0 )
827       Объявляет — const FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
828       Если (KeyState.IsAltDown( ))
830         Перебор — for (UObject *Obj : Objects)
832           Вызывает GEditor->EditObject(Obj)
835       Иначе
837         Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1079030"></a>

## FPropertyEditor::Create

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 17 · prototype

```
TSharedRef<FPropertyEditor> FPropertyEditor::Create(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<IPropertyUtilities> & InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078973)

<a id="sym-1079031"></a>

## FPropertyEditor::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 20 · prototype

```
FString FPropertyEditor::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078979)

Комментарий исходника

```
@return The String containing the value of the property
```

<a id="sym-1079032"></a>

## FPropertyEditor::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 23 · prototype

```
FString FPropertyEditor::GetValueAsDisplayString() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078980)

Комментарий исходника

```
@return The String containing the value of the property, possibly using an alternate form more suitable for display in the UI
```

<a id="sym-1079033"></a>

## FPropertyEditor::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 26 · prototype

```
FText FPropertyEditor::GetValueAsText() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078981)

Комментарий исходника

```
@return The String containing the value of the property as Text
```

<a id="sym-1079034"></a>

## FPropertyEditor::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 29 · prototype

```
FText FPropertyEditor::GetValueAsDisplayText() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078982)

Комментарий исходника

```
@return The String containing the value of the property as Text, possibly using an alternate form more suitable for display in the UI
```

<a id="sym-1079035"></a>

## FPropertyEditor::PropertyIsA

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 31 · prototype

```
bool FPropertyEditor::PropertyIsA(const FFieldClass * InClass) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078983)

<a id="sym-1079036"></a>

## FPropertyEditor::IsFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 33 · prototype

```
bool FPropertyEditor::IsFavorite() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078984)

<a id="sym-1079037"></a>

## FPropertyEditor::IsChildOfFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 35 · prototype

```
bool FPropertyEditor::IsChildOfFavorite() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078985)

<a id="sym-1079038"></a>

## FPropertyEditor::ToggleFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 37 · prototype

```
void FPropertyEditor::ToggleFavorite()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078986)

<a id="sym-1079039"></a>

## FPropertyEditor::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 39 · prototype

```
bool FPropertyEditor::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079023)

<a id="sym-1079040"></a>

## FPropertyEditor::ForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 41 · prototype

```
void FPropertyEditor::ForceRefresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079024)

<a id="sym-1079041"></a>

## FPropertyEditor::RequestRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 43 · prototype

```
void FPropertyEditor::RequestRefresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079025)

<a id="sym-1079042"></a>

## FPropertyEditor::IsEditConst

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 47 · prototype

```
bool FPropertyEditor::IsEditConst(const bool bIncludeEditCondition=true) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079012)

Комментарий исходника

```
@return Whether the property is editconst. If bIncludeEditCondition is false,
this will return true if the property is ever editable (as though it always passes any specified EditCondition).
```

<a id="sym-1079043"></a>

## FPropertyEditor::SupportsEditConditionToggle

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 50 · prototype

```
bool FPropertyEditor::SupportsEditConditionToggle() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079013)

Комментарий исходника

```
@return Whether this property should have an edit condition toggle.
```

<a id="sym-1079044"></a>

## FPropertyEditor::ToggleEditConditionState

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 53 · prototype

```
void FPropertyEditor::ToggleEditConditionState()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079017)

Комментарий исходника

```
Toggle the current state of the edit condition if this SupportsEditConditionToggle()
```

<a id="sym-1079045"></a>

## FPropertyEditor::HasEditCondition

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 56 · prototype

```
bool FPropertyEditor::HasEditCondition() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079014)

Комментарий исходника

```
@return Whether the property has a condition which must be met before allowing editing of it's value
```

<a id="sym-1079046"></a>

## FPropertyEditor::IsEditConditionMet

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 59 · prototype

```
bool FPropertyEditor::IsEditConditionMet() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079015)

Комментарий исходника

```
@return Whether the condition has been met to allow editing of this property's value
```

<a id="sym-1079047"></a>

## FPropertyEditor::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 62 · prototype

```
bool FPropertyEditor::IsOnlyVisibleWhenEditConditionMet() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079016)

Комментарий исходника

```
@return Whether this property derives its visibility from its edit condition
```

<a id="sym-1079048"></a>

## FPropertyEditor::GetToolTipText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 65 · prototype

```
FText FPropertyEditor::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078976)

Комментарий исходника

```
@return The tooltip for this property editor
```

<a id="sym-1079049"></a>

## FPropertyEditor::GetDocumentationLink

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 68 · prototype

```
FString FPropertyEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078977)

Комментарий исходника

```
@return The documentation link for this property
```

<a id="sym-1079050"></a>

## FPropertyEditor::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 71 · prototype

```
FString FPropertyEditor::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078978)

Комментарий исходника

```
@return The documentation excerpt name to use from this properties documentation link
```

<a id="sym-1079051"></a>

## FPropertyEditor::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 74 · prototype

```
FText FPropertyEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078975)

Комментарий исходника

```
@return The display name to be used for the property
```

<a id="sym-1079052"></a>

## FPropertyEditor::DoesPassFilterRestrictions

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 77 · prototype

```
bool FPropertyEditor::DoesPassFilterRestrictions() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079011)

Комментарий исходника

```
@return Whether the property passes the current filter restrictions. If no there are no filter restrictions false will be returned.
```

<a id="sym-1079053"></a>

## FPropertyEditor::UseSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 79 · prototype

```
void FPropertyEditor::UseSelected()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078987)

<a id="sym-1079054"></a>

## FPropertyEditor::AddItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 80 · prototype

```
void FPropertyEditor::AddItem()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078989)

<a id="sym-1079055"></a>

## FPropertyEditor::AddGivenItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 81 · prototype

```
void FPropertyEditor::AddGivenItem(const FString & InGivenItem)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078990)

<a id="sym-1079056"></a>

## FPropertyEditor::ClearItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 82 · prototype

```
void FPropertyEditor::ClearItem()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078997)

<a id="sym-1079057"></a>

## FPropertyEditor::InsertItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 83 · prototype

```
void FPropertyEditor::InsertItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079001)

<a id="sym-1079058"></a>

## FPropertyEditor::DeleteItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 84 · prototype

```
void FPropertyEditor::DeleteItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079003)

<a id="sym-1079059"></a>

## FPropertyEditor::DuplicateItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 85 · prototype

```
void FPropertyEditor::DuplicateItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079005)

<a id="sym-1079060"></a>

## FPropertyEditor::MakeNewBlueprint

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 86 · prototype

```
void FPropertyEditor::MakeNewBlueprint()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078999)

<a id="sym-1079061"></a>

## FPropertyEditor::BrowseTo

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 87 · prototype

```
void FPropertyEditor::BrowseTo()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079007)

<a id="sym-1079062"></a>

## FPropertyEditor::EmptyArray

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 88 · prototype

```
void FPropertyEditor::EmptyArray()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079009)

<a id="sym-1079063"></a>

## FPropertyEditor::OnGetClassesForAssetPicker

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 89 · prototype

```
void FPropertyEditor::OnGetClassesForAssetPicker(TArray<const UClass * > & OutClasses)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079018)

<a id="sym-1079064"></a>

## FPropertyEditor::OnAssetSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 90 · prototype

```
void FPropertyEditor::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079019)

<a id="sym-1079065"></a>

## FPropertyEditor::OnActorSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 91 · prototype

```
void FPropertyEditor::OnActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079020)

<a id="sym-1079066"></a>

## FPropertyEditor::OnGetActorFiltersForSceneOutliner

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 92 · prototype

```
void FPropertyEditor::OnGetActorFiltersForSceneOutliner(TSharedPtr<FSceneOutlinerFilters> & OutFilters)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079021)

<a id="sym-1079067"></a>

## FPropertyEditor::EditConfigHierarchy

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 93 · prototype

```
void FPropertyEditor::EditConfigHierarchy()
```

[Разбор связанной реализации](symbols-1079.md#sym-1079000)

<a id="sym-1079068"></a>

## FPropertyEditor::SetOptionalItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 99 · prototype

```
void FPropertyEditor::SetOptionalItem(FProperty * NewProperty,const UClass * NewObjectClass)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078993)

Комментарий исходника

```
If this is an editor of an optional, set that optional to the passed in value.
If nullptr is passed in, the optional is set and default-initialized.
```

<a id="sym-1079069"></a>

## FPropertyEditor::ClearOptionalItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 102 · prototype

```
void FPropertyEditor::ClearOptionalItem()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078994)

Комментарий исходника

```
If this is an editor of an optional, unset that optional.
```

<a id="sym-1079070"></a>

## FPropertyEditor::GetPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 105 · prototype

```
TSharedRef<FPropertyNode> FPropertyEditor::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079026)

Комментарий исходника

```
In an ideal world we wouldn't expose these
```

<a id="sym-1079071"></a>

## FPropertyEditor::GetProperty

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 106 · prototype

```
const FProperty * FPropertyEditor::GetProperty() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079027)

<a id="sym-1079072"></a>

## FPropertyEditor::GetPropertyHandle

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 107 · prototype

```
TSharedRef<IPropertyHandle> FPropertyEditor::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079028)

<a id="sym-1079073"></a>

## FPropertyEditor::SyncToObjectsInNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 109 · prototype

```
void FPropertyEditor::SyncToObjectsInNode(const TWeakPtr<FPropertyNode> & WeakPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079029)

<a id="sym-1079074"></a>

## FPropertyEditor::FPropertyEditor

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 113 · prototype

```
FPropertyEditor::FPropertyEditor(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<IPropertyUtilities> & InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078974)

<a id="sym-1079075"></a>

## FPropertyEditor::OnUseSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 115 · prototype

```
void FPropertyEditor::OnUseSelected()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078988)

<a id="sym-1079076"></a>

## FPropertyEditor::OnAddItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 116 · prototype

```
void FPropertyEditor::OnAddItem()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078991)

<a id="sym-1079077"></a>

## FPropertyEditor::OnAddGivenItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 117 · prototype

```
void FPropertyEditor::OnAddGivenItem(const FString InGivenItem)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078992)

<a id="sym-1079078"></a>

## FPropertyEditor::OnClearItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 118 · prototype

```
void FPropertyEditor::OnClearItem()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078998)

<a id="sym-1079079"></a>

## FPropertyEditor::OnInsertItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 119 · prototype

```
void FPropertyEditor::OnInsertItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079002)

<a id="sym-1079080"></a>

## FPropertyEditor::OnDeleteItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 120 · prototype

```
void FPropertyEditor::OnDeleteItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079004)

<a id="sym-1079081"></a>

## FPropertyEditor::OnDuplicateItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 121 · prototype

```
void FPropertyEditor::OnDuplicateItem()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079006)

<a id="sym-1079082"></a>

## FPropertyEditor::OnBrowseTo

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 122 · prototype

```
void FPropertyEditor::OnBrowseTo()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079008)

<a id="sym-1079083"></a>

## FPropertyEditor::OnEmptyArray

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 123 · prototype

```
void FPropertyEditor::OnEmptyArray()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079010)

<a id="sym-1079084"></a>

## FPropertyEditor::OnSetOptionalValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 124 · prototype

```
void FPropertyEditor::OnSetOptionalValue(FProperty * NewProperty,const UClass * NewObjectClass)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078995)

<a id="sym-1079085"></a>

## FPropertyEditor::OnClearOptionalValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.h, строка 125 · prototype

```
void FPropertyEditor::OnClearOptionalValue()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078996)

<a id="sym-1079086"></a>

## UObjectDataSource::UObjectDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 12 · function

```
UObjectDataSource::UObjectDataSource(const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 12–15

```
13 Инициализирует — : Object( InObject )
14 Пустое тело функции.
```

<a id="sym-1079087"></a>

## UObjectDataSource::~UObjectDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 17 · prototype

```
UObjectDataSource::~UObjectDataSource()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079088"></a>

## UObjectDataSource::AsUObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 19 · function

```
TWeakObjectPtr<UObject> UObjectDataSource::AsUObject() const
```

AST · строки 19–19

```
19 Возвращает Object
```

<a id="sym-1079089"></a>

## UObjectDataSource::AsPropertyPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 20 · function

```
TSharedPtr<FPropertyPath> UObjectDataSource::AsPropertyPath() const
```

AST · строки 20–20

```
20 Возвращает NULL
```

<a id="sym-1079090"></a>

## UObjectDataSource::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 22 · function

```
bool UObjectDataSource::IsValid() const
```

Возвращает результат Object.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Object.IsValid()
```

<a id="sym-1079091"></a>

## PropertyPathDataSource::PropertyPathDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 33 · function

```
PropertyPathDataSource::PropertyPathDataSource(const TSharedRef<FPropertyPath> & InPath)
```

AST · строки 33–36

```
34 Инициализирует — : Path( InPath )
35 Пустое тело функции.
```

<a id="sym-1079092"></a>

## PropertyPathDataSource::~PropertyPathDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 38 · prototype

```
PropertyPathDataSource::~PropertyPathDataSource()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079093"></a>

## PropertyPathDataSource::AsUObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 40 · function

```
TWeakObjectPtr<UObject> PropertyPathDataSource::AsUObject() const
```

AST · строки 40–40

```
40 Возвращает NULL
```

<a id="sym-1079094"></a>

## PropertyPathDataSource::AsPropertyPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 41 · function

```
TSharedPtr<FPropertyPath> PropertyPathDataSource::AsPropertyPath() const
```

AST · строки 41–41

```
41 Возвращает Path
```

<a id="sym-1079095"></a>

## PropertyPathDataSource::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 43 · function

```
bool PropertyPathDataSource::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1079096"></a>

## NoDataSource::~NoDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 54 · prototype

```
NoDataSource::~NoDataSource()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079097"></a>

## NoDataSource::AsUObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 56 · function

```
TWeakObjectPtr<UObject> NoDataSource::AsUObject() const
```

AST · строки 56–56

```
56 Возвращает NULL
```

<a id="sym-1079098"></a>

## NoDataSource::AsPropertyPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 57 · function

```
TSharedPtr<FPropertyPath> NoDataSource::AsPropertyPath() const
```

AST · строки 57–57

```
57 Возвращает NULL
```

<a id="sym-1079099"></a>

## NoDataSource::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/DataSource.h, строка 59 · function

```
bool NoDataSource::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-1079100"></a>

## FPropertyTable::FPropertyTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 19 · function

```
FPropertyTable::FPropertyTable()
```

AST · строки 19–39

```
20 Инициализирует — : SourceObjects() , Columns() , Rows() , CurrentRow( NULL ) , CurrentCell( NULL ) , CurrentColumn( NULL ) , RootPath( FPropertyPath::CreateEmpty() ) , SelectionUnit( EPropertyTableSelectionUnit::Cell ) , SelectionMode( ESelectionMode::Multi ) , ShowRowHeader( true ) , ShowObjectName( true ) , ItemHeight( 20 ) , PrimarySortMode( EColumnSortMode::None ) , SecondarySortMode( EColumnSortMode::None ) , AllowUserToChangeRoot( true ) , bRefreshRequested( false ) , Orientation( EPropertyTableOrientation::AlignPropertiesInColumns ) , EditConditionParser( new FEditConditionParser )
38 Пустое тело функции.
```

<a id="sym-1079101"></a>

## FPropertyTable::~FPropertyTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 41 · function

```
FPropertyTable::~FPropertyTable()
```

AST · строки 41–47

```
43 Если (ObjectsReplacedHandle.IsValid())
45   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(ObjectsReplacedHandle)
```

<a id="sym-1079102"></a>

## FPropertyTable::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 49 · function

```
void FPropertyTable::Tick()
```

AST · строки 49–75

```
52 Цикл — for( int32 ActionIndex = 0; ActionIndex < DeferredActions.Num(); ++ActionIndex )
54   Вызывает DeferredActions[ActionIndex].ExecuteIfBound()
57 Вызывает DeferredActions.Empty()
59 Цикл — for( int32 ColumnIdx = 0; ColumnIdx < Columns.Num(); ColumnIdx++ )
61   Вызывает Columns[ColumnIdx]->Tick()
64 Если ( bRefreshRequested )
66   Записывает в bRefreshRequested значение false
67   Вызывает PurgeInvalidObjectNodes()
68   Вызывает UpdateRows()
70   Если ( Orientation == EPropertyTableOrientation::AlignPropertiesInRows )
72     Вызывает UpdateColumns()
```

<a id="sym-1079103"></a>

## FPropertyTable::ForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 77 · function

```
void FPropertyTable::ForceRefresh()
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает RequestRefresh()
```

<a id="sym-1079104"></a>

## FPropertyTable::RequestRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 82 · function

```
void FPropertyTable::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bRefreshRequested значение true
```

<a id="sym-1079105"></a>

## FPropertyTable::RequestForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 87 · function

```
void FPropertyTable::RequestForceRefresh()
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–91

```
90 Вызывает RequestRefresh()
```

<a id="sym-1079106"></a>

## FPropertyTable::GetNotifyHook

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 93 · function

```
class:FNotifyHook * FPropertyTable::GetNotifyHook() const
```

AST · строки 93–97

```
95 Возвращает NULL
```

<a id="sym-1079107"></a>

## FPropertyTable::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 99 · function

```
bool FPropertyTable::AreFavoritesEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–102

```
101 Возвращает false
```

<a id="sym-1079108"></a>

## FPropertyTable::ToggleFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 104 · function

```
void FPropertyTable::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1079109"></a>

## FPropertyTable::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 108 · function

```
void FPropertyTable::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

AST · строки 108–111

```
109 Пустое тело функции.
```

<a id="sym-1079110"></a>

## FPropertyTable::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 113 · function

```
void FPropertyTable::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

Передаёт управление DeferredActions.Add с аргументами  DeferredAction . Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает DeferredActions.Add( DeferredAction )
```

<a id="sym-1079111"></a>

## FPropertyTable::GetThumbnailPool

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 118 · function

```
TSharedPtr<class FAssetThumbnailPool> FPropertyTable::GetThumbnailPool() const
```

AST · строки 118–121

```
120 Возвращает NULL
```

<a id="sym-1079112"></a>

## FPropertyTable::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 123 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyTable::GetClassViewerFilters() const
```

Границы Ctags · строки 123–128

```
126 Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NotImplemented;
127 Возвращает NotImplemented
```

<a id="sym-1079113"></a>

## FPropertyTable::GetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 130 · function

```
bool FPropertyTable::GetIsUserAllowedToChangeRoot()
```

AST · строки 130–133

```
132 Возвращает AllowUserToChangeRoot
```

<a id="sym-1079114"></a>

## FPropertyTable::SetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 135 · function

```
void FPropertyTable::SetIsUserAllowedToChangeRoot(bool InAllowUserToChangeRoot)
```

Выполняет присваивание AllowUserToChangeRoot из InAllowUserToChangeRoot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в AllowUserToChangeRoot значение InAllowUserToChangeRoot
```

<a id="sym-1079115"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 140 · function

```
void FPropertyTable::AddColumn(const TWeakObjectPtr<UObject> & Object)
```

AST · строки 140–143

```
142 Вызывает AddColumn( CreateColumn( Object ) )
```

<a id="sym-1079116"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 145 · function

```
void FPropertyTable::AddColumn(const TWeakFieldPtr<FProperty> & Property)
```

AST · строки 145–148

```
147 Вызывает AddColumn( CreateColumn( Property ) )
```

<a id="sym-1079117"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 150 · function

```
void FPropertyTable::AddColumn(const TSharedRef<FPropertyPath> & PropertyPath)
```

AST · строки 150–153

```
152 Вызывает AddColumn( CreateColumn( PropertyPath ) )
```

<a id="sym-1079118"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 155 · function

```
void FPropertyTable::AddColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

AST · строки 155–159

```
157 Вызывает Columns.AddUnique( Column )
158 Вызывает ColumnsChanged.Broadcast()
```

<a id="sym-1079119"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 161 · function

```
void FPropertyTable::AddRow(const TWeakObjectPtr<UObject> & Object)
```

AST · строки 161–164

```
163 Вызывает AddRow( CreateRow( Object ) )
```

<a id="sym-1079120"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 166 · function

```
void FPropertyTable::AddRow(const TWeakFieldPtr<FProperty> & Property)
```

AST · строки 166–169

```
168 Вызывает AddRow( CreateRow( Property ) )
```

<a id="sym-1079121"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 171 · function

```
void FPropertyTable::AddRow(const TSharedRef<FPropertyPath> & PropertyPath)
```

AST · строки 171–174

```
173 Вызывает AddRow( CreateRow( PropertyPath ) )
```

<a id="sym-1079122"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 176 · function

```
void FPropertyTable::AddRow(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 176–180

```
178 Вызывает Rows.AddUnique( Row )
179 Вызывает RowsChanged.Broadcast()
```

<a id="sym-1079123"></a>

## FPropertyTable::RemoveColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 182 · function

```
void FPropertyTable::RemoveColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

AST · строки 182–201

```
185 Объявляет — TSet<TSharedRef<IPropertyTableCell>> NewSelectedCells;
186 Перебор — for(const TSharedRef<IPropertyTableCell>& CurrentSelectedCell : SelectedCells)
188   Если (CurrentSelectedCell->GetColumn() != Column)
190     Вызывает NewSelectedCells.Add(CurrentSelectedCell)
194 Вызывает Columns.Remove( Column )
195 Вызывает ColumnsChanged.Broadcast()
197 Если (NewSelectedCells.Num() != SelectedCells.Num())
199   Вызывает SetSelectedCells(NewSelectedCells)
```

<a id="sym-1079124"></a>

## FPropertyTable::RemoveRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 203 · function

```
void FPropertyTable::RemoveRow(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 203–239

```
206 Если ( !Row->HasChildren() && !Row->GetDataSource()->AsPropertyPath().IsValid() )
208   Объявляет — const TWeakObjectPtr< UObject > Object = Row->GetDataSource()->AsUObject();
209   Вызывает SourceObjectPropertyNodes.Remove( Object )
211   Если ( !Object.IsValid() )
213     Вызывает PurgeInvalidObjectNodes()
218 Объявляет — TSet<TSharedRef<IPropertyTableCell>> NewSelectedCells;
219 Перебор — for(const TSharedRef<IPropertyTableCell>& CurrentSelectedCell : SelectedCells)
221   Если (CurrentSelectedCell->GetRow() != Row)
223     Вызывает NewSelectedCells.Add(CurrentSelectedCell)
227 Вызывает Rows.Remove( Row )
228 Вызывает RowsChanged.Broadcast()
230 Перебор — for( const TSharedRef< IPropertyTableColumn >& Column : Columns )
232   Вызывает Column->RemoveCellsForRow( Row )
235 Если (NewSelectedCells.Num() != SelectedCells.Num())
237   Вызывает SetSelectedCells(NewSelectedCells)
```

<a id="sym-1079125"></a>

## FPropertyTable::ResetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 241 · function

```
void FPropertyTable::ResetTable()
```

AST · строки 241–255

```
243 Вызывает Rows.Reset()
244 Вызывает Columns.Reset()
245 Вызывает SourceObjectPropertyNodes.Reset()
246 Вызывает SelectedColumns.Reset()
247 Вызывает SelectedRows.Reset()
248 Вызывает SelectedCells.Reset()
249 Записывает в StartingCellSelectionRange значение nullptr
250 Записывает в EndingCellSelectionRange значение nullptr
251 Записывает в CurrentRow значение nullptr
252 Записывает в CurrentCell значение nullptr
253 Записывает в CurrentColumn значение nullptr
254 Записывает в LastClickedCell значение nullptr
```

<a id="sym-1079126"></a>

## FPropertyTable::PurgeInvalidObjectNodes

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 257 · function

```
void FPropertyTable::PurgeInvalidObjectNodes()
```

AST · строки 257–276

```
259 Объявляет — TArray< TSharedRef< FObjectPropertyNode > > ValidNodes;
260 Цикл — for( auto NodeIter = SourceObjectPropertyNodes.CreateIterator(); NodeIter; ++NodeIter )
262   Объявляет — const TWeakObjectPtr< UObject > Object = NodeIter.Key();
264   Если ( Object.IsValid() )
266     Вызывает ValidNodes.Add( NodeIter.Value() )
270 Вызывает SourceObjectPropertyNodes.Empty()
271 Цикл — for( auto NodeIter = ValidNodes.CreateIterator(); NodeIter; ++NodeIter )
273   Объявляет — const TSharedRef< FObjectPropertyNode >& CurrentNode = *NodeIter;
274   Вызывает SourceObjectPropertyNodes.Add( CurrentNode->GetUObject( 0 ), CurrentNode )
```

<a id="sym-1079127"></a>

## FPropertyTable::SetRootPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 278 · function

```
void FPropertyTable::SetRootPath(const TSharedPtr<FPropertyPath> & Path)
```

AST · строки 278–293

```
280 Если ( Path.IsValid() )
282   Записывает в RootPath значение Path.ToSharedRef()
284 Иначе
286   Записывает в RootPath значение FPropertyPath::CreateEmpty()
289 Вызывает RootPathChanged.Broadcast()
291 Вызывает UpdateRows()
292 Вызывает UpdateColumns()
```

<a id="sym-1079128"></a>

## FPropertyTable::GetPossibleExtensionsForPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 295 · function

```
TArray<FPropertyInfo> FPropertyTable::GetPossibleExtensionsForPath(const TSharedRef<FPropertyPath> & Path) const
```

AST · строки 295–330

```
297 Объявляет — TArray< FPropertyInfo > ValidExtensions;
299 Цикл — for( auto ObjectNodeIter = SourceObjectPropertyNodes.CreateConstIterator(); ObjectNodeIter; ++ObjectNodeIter )
301   Объявляет — TArray< FPropertyInfo > Extensions = FPropertyNode::GetPossibleExtensionsForPath( Path, ObjectNodeIter.Value() );
303   Цикл — for( auto ExtensionIter = Extensions.CreateIterator(); ExtensionIter; ++ExtensionIter )
305     Объявляет — const FPropertyInfo& Info = *ExtensionIter;
307     Если ( Info.ArrayIndex == INDEX_NONE && Info.Property.IsValid() && ( Info.Property->IsA( FStructProperty::StaticClass() ) || Info.Property->IsA( FArrayProperty::StaticClass() ) ) )
311       Объявляет — bool AlreadyExists = false;
312       Цикл — for( auto ValidExtensionIter = ValidExtensions.CreateConstIterator(); ValidExtensionIter; ++ValidExtensionIter )
314         Если ( *ValidExtensionIter == Info )
316           Записывает в AlreadyExists значение true
317           Выходит из ближайшего цикла или switch — break;
321       Если ( !AlreadyExists )
323         Вызывает ValidExtensions.Add( Info )
329 Возвращает ValidExtensions
```

<a id="sym-1079129"></a>

## FPropertyTable::SetOrientation

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 332 · function

```
void FPropertyTable::SetOrientation(EPropertyTableOrientation::Type InOrientation)
```

AST · строки 332–338

```
334 Записывает в Orientation значение InOrientation
336 Вызывает UpdateColumns()
337 Вызывает UpdateRows()
```

<a id="sym-1079130"></a>

## FPropertyTable::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 340 · function

```
bool FPropertyTable::CanSelectCells() const
```

AST · строки 340–343

```
342 Возвращает ( SelectionUnit & EPropertyTableSelectionUnit::Cell ) != 0
```

<a id="sym-1079131"></a>

## FPropertyTable::CanSelectRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 345 · function

```
bool FPropertyTable::CanSelectRows() const
```

AST · строки 345–348

```
347 Возвращает ( SelectionUnit & EPropertyTableSelectionUnit::Row ) != 0
```

<a id="sym-1079132"></a>

## FPropertyTable::SetSelectionMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 350 · function

```
void FPropertyTable::SetSelectionMode(const ESelectionMode::Type Mode)
```

AST · строки 350–364

```
352 Записывает в SelectionMode значение Mode
354 Если ( !CanSelectCells() )
356   Вызывает SetCurrentCell( NULL )
357   Вызывает SetCurrentColumn( NULL )
360 Если ( !CanSelectRows() )
362   Вызывает SetCurrentRow( NULL )
```

<a id="sym-1079133"></a>

## FPropertyTable::GetColumnSortPriority

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 366 · function

```
EColumnSortPriority::Type FPropertyTable::GetColumnSortPriority(const TSharedRef<class IPropertyTableColumn> Column) const
```

AST · строки 366–378

```
368 Если (Column == PrimarySortedByColumn.Pin())
370   Возвращает EColumnSortPriority::Primary
372 Иначе
372   Если (Column == SecondarySortedByColumn.Pin())
374     Возвращает EColumnSortPriority::Secondary
377 Возвращает EColumnSortPriority::None
```

<a id="sym-1079134"></a>

## FPropertyTable::GetColumnSortMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 380 · function

```
EColumnSortMode::Type FPropertyTable::GetColumnSortMode(const TSharedRef<class IPropertyTableColumn> Column) const
```

AST · строки 380–392

```
382 Если ( Column == PrimarySortedByColumn.Pin() )
384   Возвращает PrimarySortMode
386 Иначе
386   Если (Column == SecondarySortedByColumn.Pin())
388     Возвращает SecondarySortMode
391 Возвращает EColumnSortMode::None
```

<a id="sym-1079135"></a>

## FPropertyTable::SortByColumnWithId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 394 · function

```
void FPropertyTable::SortByColumnWithId(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 394–405

```
396 Цикл — for( auto ColumnIter = Columns.CreateIterator(); ColumnIter; ++ColumnIter )
398   Объявляет — const TSharedRef< IPropertyTableColumn > Column = *ColumnIter;
399   Если ( Column->GetId() == ColumnId )
401     Вызывает SortByColumn( Column, SortMode, SortPriority )
402     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1079136"></a>

## FPropertyTable::SortByColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 407 · function

```
void FPropertyTable::SortByColumn(const TSharedRef<class IPropertyTableColumn> & Column,EColumnSortMode::Type SortMode,const EColumnSortPriority::Type SortPriority)
```

AST · строки 407–447

```
409 Если ( !Column->CanSortBy() )
415   Завершает вызов без значения
418 Если (SortPriority == EColumnSortPriority::Primary)
420   Записывает в PrimarySortedByColumn значение Column
421   Записывает в PrimarySortMode значение SortMode
423 Иначе
425   Записывает в SecondarySortedByColumn значение Column
426   Записывает в SecondarySortMode значение SortMode
430 Если (PrimarySortedByColumn == SecondarySortedByColumn)
432   Записывает в SecondarySortedByColumn значение nullptr
433   Записывает в SecondarySortMode значение EColumnSortMode::None
436 Если (SortMode == EColumnSortMode::None )
438   Завершает вызов без значения
441 Если (ensure(PrimarySortedByColumn.IsValid()))
443   Вызывает PrimarySortedByColumn.Pin()->Sort(Rows, PrimarySortMode, SecondarySortedByColumn.Pin(), SecondarySortMode)
446 Вызывает RowsChanged.Broadcast()
```

<a id="sym-1079137"></a>

## SetCellValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 449 · function

```
void SetCellValue(const TSharedRef<IPropertyTableCell> & Cell,FString Value)
```

AST · строки 449–474

```
451 Если ( Cell->IsReadOnly() )
453   Завершает вызов без значения
457 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Cell->GetNode();
458 Если (PropertyNode.IsValid())
460   Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
461   Если (NodeProperty->IsA(FNameProperty::StaticClass()))
464     Записывает в Value значение Value.TrimQuotes().Replace(LINE_TERMINATOR, TEXT(""))
468 Объявляет — FString CurrentValue = Cell->GetValueAsString();
469 Если ( CurrentValue != Value )
472   Вызывает Cell->SetValueFromString( Value )
```

<a id="sym-1079138"></a>

## FPropertyTable::PasteTextAtCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 476 · function

```
void FPropertyTable::PasteTextAtCell(const FString & Text,const TSharedRef<IPropertyTableCell> & Cell)
```

AST · строки 476–565

```
478 Если ( !SelectedCells.Contains( Cell ) )
480   Завершает вызов без значения
483 Объявляет — int32 CurrentRowIdx = 0;
484 Объявляет — int32 CurrentColumnIdx = 0;
485 Объявляет — TSharedPtr< IPropertyTableCell > FirstCellInRow = Cell;
486 Объявляет — TSharedPtr< IPropertyTableCell > TargetCell = Cell;
489 Объявляет — TArray<FString> RowStrings;
490 Вызывает Text.ParseIntoArray(RowStrings,LINE_TERMINATOR, false)
491 Если (RowStrings.Num() == 0)
494   Вызывает RowStrings.Emplace(TEXT(""))
498 Объявляет — TArray<FString> CellStrings;
499 Вызывает RowStrings[CurrentRowIdx++].ParseIntoArray(CellStrings, TEXT("\t"), false)
500 Если (CellStrings.Num() == 0)
503   Вызывает CellStrings.Emplace(TEXT(""))
507 Объявляет — int32 NumPasteOperationsBeforeWarning = GetDefault<UEditorPerProjectUserSettings>()->PropertyMatrix_NumberOfPasteOperationsBeforeWarning;
509 Объявляет — const bool bShowCancelButton = false;
510 Объявляет — const bool bShowProgressDialog = SelectedCells.Num() > NumPasteOperationsBeforeWarning;
511 Вызывает GWarn->BeginSlowTask(LOCTEXT("UpdatingPropertiesSlowTaskLabel", "Updating properties..."), bShowProgressDialog, bShowCancelButton)
513 Если ( RowStrings.Num() == 1 && CellStrings.Num() == 1 )
515   Объявляет — int32 CurrentCellIndex = 0;
516   Цикл — for( auto CellIter = SelectedCells.CreateIterator(); CellIter; ++CellIter )
518     Вызывает SetCellValue( *CellIter, CellStrings[0] )
520     Если ( bShowProgressDialog )
522       Вызывает GWarn->UpdateProgress(CurrentCellIndex, SelectedCells.Num())
523       Операция — CurrentCellIndex++
527 Иначе
530   Цикл с условием — while ( TargetCell.IsValid() && CurrentColumnIdx < CellStrings.Num() )
532     Вызывает SetCellValue( TargetCell.ToSharedRef(), CellStrings[CurrentColumnIdx++] )
535     Записывает в TargetCell значение GetNextCellInRow(TargetCell.ToSharedRef())
537     Если ( ( !TargetCell.IsValid() || CurrentColumnIdx == CellStrings.Num() ) && CurrentRowIdx < RowStrings.Num() )
540       Записывает в TargetCell значение GetNextCellInColumn(FirstCellInRow.ToSharedRef())
542       Если ( TargetCell.IsValid() )
545         Записывает в CurrentColumnIdx значение 0
546         Записывает в FirstCellInRow значение TargetCell
547         Вызывает RowStrings[CurrentRowIdx++].ParseIntoArray(CellStrings, TEXT("\t"), false)
548         Если (CellStrings.Num() == 0)
551           Вызывает CellStrings.Emplace(TEXT(""))
554         Если ( bShowProgressDialog )
556           Вызывает GWarn->UpdateProgress(CurrentRowIdx, RowStrings.Num())
563 Вызывает GWarn->EndSlowTask()
```

<a id="sym-1079139"></a>

## FPropertyTable::ScanForColumnWithSelectableCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 567 · function

```
TSharedPtr<IPropertyTableColumn> FPropertyTable::ScanForColumnWithSelectableCells(const int32 StartIndex,const int32 Step) const
```

AST · строки 567–581

```
569 Объявляет — TSharedPtr< IPropertyTableColumn > Column;
570 Цикл — for (int ColumnIndex = StartIndex; ColumnIndex >= 0 && ColumnIndex < Columns.Num() && ( !Column.IsValid() || !Column->CanSelectCells() ); ColumnIndex += Step )
572   Записывает в Column значение Columns[ ColumnIndex ]
575 Если ( !Column.IsValid() || !Column->CanSelectCells() )
577   Возвращает NULL
580 Возвращает Column
```

<a id="sym-1079140"></a>

## FPropertyTable::ScanForRowWithCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 583 · function

```
TSharedPtr<IPropertyTableRow> FPropertyTable::ScanForRowWithCells(const int32 StartIndex,const int32 Step) const
```

AST · строки 583–597

```
585 Объявляет — TSharedPtr< IPropertyTableRow > Row;
586 Цикл — for (int RowIndex = StartIndex; RowIndex >= 0 && RowIndex < Rows.Num() && ( !Row.IsValid() || !Row->HasCells() ); RowIndex += Step )
588   Записывает в Row значение Rows[ RowIndex ]
591 Если ( !Row.IsValid() || !Row->HasCells() )
593   Возвращает NULL
596 Возвращает Row
```

<a id="sym-1079141"></a>

## FPropertyTable::GetFirstCellInSelection

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 599 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInSelection()
```

AST · строки 599–602

```
601 Возвращает StartingCellSelectionRange
```

<a id="sym-1079142"></a>

## FPropertyTable::GetLastCellInSelection

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 604 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInSelection()
```

AST · строки 604–607

```
606 Возвращает EndingCellSelectionRange
```

<a id="sym-1079143"></a>

## FPropertyTable::GetNextCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 609 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetNextCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

AST · строки 609–628

```
611 Объявляет — const int32 FoundIndex = Columns.Find( Cell->GetColumn() );
613 Если ( FoundIndex == INDEX_NONE )
615   Возвращает NULL
618 Объявляет — const int32 StartIndex = FoundIndex + 1;
619 Объявляет — const int32 Step = 1;
620 Объявляет — TSharedPtr< IPropertyTableColumn > NextColumn = ScanForColumnWithSelectableCells( StartIndex, Step );
622 Если ( !NextColumn.IsValid() )
624   Возвращает NULL
627 Возвращает NextColumn->GetCell( Cell->GetRow() )
```

<a id="sym-1079144"></a>

## FPropertyTable::GetPreviousCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 630 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetPreviousCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

AST · строки 630–649

```
632 Объявляет — const int32 FoundIndex = Columns.Find( Cell->GetColumn() );
634 Если ( FoundIndex == INDEX_NONE )
636   Возвращает NULL
639 Объявляет — const int32 StartIndex = FoundIndex - 1;
640 Объявляет — const int32 Step = -1;
641 Объявляет — TSharedPtr< IPropertyTableColumn > PreviousColumn = ScanForColumnWithSelectableCells( StartIndex, Step );
643 Если ( !PreviousColumn.IsValid() )
645   Возвращает NULL
648 Возвращает PreviousColumn->GetCell( Cell->GetRow() )
```

<a id="sym-1079145"></a>

## FPropertyTable::GetNextCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 651 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetNextCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

AST · строки 651–670

```
653 Объявляет — const int32 FoundIndex = Rows.Find( Cell->GetRow() );
655 Если ( FoundIndex == INDEX_NONE )
657   Возвращает NULL
660 Объявляет — const int32 StartIndex = FoundIndex + 1;
661 Объявляет — const int32 Step = 1;
662 Объявляет — TSharedPtr< IPropertyTableRow > NextRow = ScanForRowWithCells( StartIndex, Step );
664 Если ( !NextRow.IsValid() )
666   Возвращает NULL
669 Возвращает Cell->GetColumn()->GetCell( NextRow.ToSharedRef() )
```

<a id="sym-1079146"></a>

## FPropertyTable::GetPreviousCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 672 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetPreviousCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

AST · строки 672–691

```
674 Объявляет — const int32 FoundIndex = Rows.Find( Cell->GetRow() );
676 Если ( FoundIndex == INDEX_NONE )
678   Возвращает NULL
681 Объявляет — const int32 StartIndex = FoundIndex - 1;
682 Объявляет — const int32 Step = -1;
683 Объявляет — TSharedPtr< IPropertyTableRow > NextRow = ScanForRowWithCells( StartIndex, Step );
685 Если ( !NextRow.IsValid() )
687   Возвращает NULL
690 Возвращает Cell->GetColumn()->GetCell( NextRow.ToSharedRef() )
```

<a id="sym-1079147"></a>

## FPropertyTable::GetFirstCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 693 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 693–705

```
695 Объявляет — const int32 StartIndex = 0;
696 Объявляет — const int32 Step = 1;
697 Объявляет — TSharedPtr< IPropertyTableColumn > FirstColumn = ScanForColumnWithSelectableCells( StartIndex, Step );
699 Если ( !FirstColumn.IsValid() )
701   Возвращает NULL
704 Возвращает FirstColumn->GetCell( Row )
```

<a id="sym-1079148"></a>

## FPropertyTable::GetLastCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 707 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 707–719

```
709 Объявляет — const int32 StartIndex = Columns.Num() - 1;
710 Объявляет — const int32 Step = -1;
711 Объявляет — TSharedPtr< IPropertyTableColumn > LastColumn = ScanForColumnWithSelectableCells( StartIndex, Step );
713 Если ( !LastColumn.IsValid() )
715   Возвращает NULL
718 Возвращает LastColumn->GetCell( Row )
```

<a id="sym-1079149"></a>

## FPropertyTable::GetFirstCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 721 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

AST · строки 721–733

```
723 Объявляет — const int32 StartIndex = 0;
724 Объявляет — const int32 Step = 1;
725 Объявляет — TSharedPtr< IPropertyTableRow > FirstRow = ScanForRowWithCells( StartIndex, Step );
727 Если ( !FirstRow.IsValid() )
729   Возвращает NULL
732 Возвращает Column->GetCell( FirstRow.ToSharedRef() )
```

<a id="sym-1079150"></a>

## FPropertyTable::GetLastCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 735 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

AST · строки 735–747

```
737 Объявляет — const int32 StartIndex = Rows.Num() - 1;
738 Объявляет — const int32 Step = -1;
739 Объявляет — TSharedPtr< IPropertyTableRow > LastRow = ScanForRowWithCells( StartIndex, Step );
741 Если ( !LastRow.IsValid() )
743   Возвращает NULL
746 Возвращает Column->GetCell( LastRow.ToSharedRef() )
```

<a id="sym-1079151"></a>

## FPropertyTable::GetFirstCellInTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 749 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInTable()
```

AST · строки 749–769

```
751 Объявляет — const int32 StartIndex = 0;
752 Объявляет — const int32 Step = 1;
754 Объявляет — TSharedPtr< IPropertyTableRow > FirstRow = ScanForRowWithCells( StartIndex, Step );
756 Если ( !FirstRow.IsValid() )
758   Возвращает NULL
761 Объявляет — TSharedPtr< IPropertyTableColumn > FirstColumn = ScanForColumnWithSelectableCells( StartIndex, Step );
763 Если ( !FirstColumn.IsValid() )
765   Возвращает NULL
768 Возвращает FirstColumn->GetCell( FirstRow.ToSharedRef() )
```

<a id="sym-1079152"></a>

## FPropertyTable::GetLastCellInTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 771 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInTable()
```

AST · строки 771–792

```
773 Объявляет — const int32 Step = -1;
775 Объявляет — const int32 RowStartIndex = Rows.Num() - 1;
776 Объявляет — TSharedPtr< IPropertyTableRow > LastRow = ScanForRowWithCells( RowStartIndex, Step );
778 Если ( !LastRow.IsValid() )
780   Возвращает NULL
783 Объявляет — const int32 ColumnStartIndex = Columns.Num() - 1;
784 Объявляет — TSharedPtr< IPropertyTableColumn > LastColumn = ScanForColumnWithSelectableCells( ColumnStartIndex, Step );
786 Если ( !LastColumn.IsValid() )
788   Возвращает NULL
791 Возвращает LastColumn->GetCell( LastRow.ToSharedRef() )
```

<a id="sym-1079153"></a>

## FPropertyTable::SetCurrentCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 794 · function

```
void FPropertyTable::SetCurrentCell(const TSharedPtr<class IPropertyTableCell> & Cell)
```

AST · строки 794–837

```
796 Если ( CurrentCell == Cell || !CanSelectCells() )
798   Завершает вызов без значения
801 Если ( CurrentCell.IsValid() )
803   Вызывает CurrentCell->ExitEditMode()
806 Если ( Cell.IsValid() )
808   Записывает в CurrentRow значение Cell->GetRow()
809   Записывает в CurrentColumn значение Cell->GetColumn()
812 Записывает в CurrentCell значение Cell
814 Объявляет — bool NotifySelectionChanged = false;
815 Если ( CurrentRow.IsValid() && ( !SelectedRows.Contains( CurrentRow.ToSharedRef() ) || ( CurrentCell.IsValid() && !SelectedCells.Contains( CurrentCell.ToSharedRef() ) ) ) )
817   Вызывает SelectedRows.Empty()
818   Вызывает SelectedRows.Add( CurrentRow.ToSharedRef() )
819   Записывает в NotifySelectionChanged значение true
822 Если ( CurrentCell.IsValid() && !SelectedCells.Contains( CurrentCell.ToSharedRef() ) )
824   Вызывает SelectedCells.Empty()
825   Вызывает SelectedCells.Add( CurrentCell.ToSharedRef() )
827   Записывает в StartingCellSelectionRange значение CurrentCell
828   Записывает в EndingCellSelectionRange значение CurrentCell
830   Записывает в NotifySelectionChanged значение true
833 Если ( NotifySelectionChanged )
835   Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079154"></a>

## FPropertyTable::SetCurrentColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 839 · function

```
void FPropertyTable::SetCurrentColumn(const TSharedPtr<class IPropertyTableColumn> & Column)
```

AST · строки 839–853

```
841 Если ( CurrentColumn == Column || !CanSelectCells() )
843   Завершает вызов без значения
846 Записывает в CurrentColumn значение Column
848 Если ( CurrentCell.IsValid() && CurrentCell->GetColumn() != Column )
850   Вызывает CurrentCell->ExitEditMode()
851   Записывает в CurrentCell значение NULL
```

<a id="sym-1079155"></a>

## FPropertyTable::SetCurrentRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 855 · function

```
void FPropertyTable::SetCurrentRow(const TSharedPtr<class IPropertyTableRow> & Row)
```

AST · строки 855–876

```
857 Если ( CurrentRow == Row || !CanSelectRows() )
859   Завершает вызов без значения
862 Записывает в CurrentRow значение Row
864 Если ( !CurrentRow.IsValid() || ( CurrentCell.IsValid() && CurrentCell->GetRow() != CurrentRow ) )
866   Вызывает CurrentCell->ExitEditMode()
867   Записывает в CurrentCell значение NULL
870 Если ( CurrentRow.IsValid() && !SelectedRows.Contains( CurrentRow.ToSharedRef() ) )
872   Вызывает SelectedRows.Empty()
873   Вызывает SelectedRows.Add( CurrentRow.ToSharedRef() )
874   Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079156"></a>

## FPropertyTable::SetSelectedRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 878 · function

```
void FPropertyTable::SetSelectedRows(const TSet<TSharedRef<IPropertyTableRow>> & InSelectedRows)
```

AST · строки 878–927

```
880 Вызывает SelectedColumns.Empty()
881 Вызывает SelectedRows.Empty()
883 Если ( !CanSelectRows() )
885   Завершает вызов без значения
888 Вызывает SelectedRows.Append( InSelectedRows )
890 Объявляет — TSet< TSharedRef< IPropertyTableCell > > PreviouslySelectedCells( SelectedCells );
892 Объявляет — bool RemovedCells = false;
893 Цикл — for( auto CellIter = PreviouslySelectedCells.CreateConstIterator(); CellIter; ++CellIter )
895   Объявляет — const TSharedRef< IPropertyTableCell > Cell = *CellIter;
896   Если ( !SelectedRows.Contains( Cell->GetRow() ) )
898     Вызывает SelectedCells.Remove( Cell )
899     Вызывает SelectedColumns.Add( Cell->GetColumn() )
900     Записывает в RemovedCells значение true
904 Если ( RemovedCells )
906   Записывает в StartingCellSelectionRange значение NULL
907   Записывает в EndingCellSelectionRange значение NULL
910 Если ( CurrentRow.IsValid() && !SelectedRows.Contains( CurrentRow.ToSharedRef() ) )
912   Записывает в CurrentRow значение NULL
915 Если ( CurrentColumn.IsValid() && !SelectedColumns.Contains( CurrentColumn.ToSharedRef() ) )
917   Записывает в CurrentColumn значение NULL
920 Если ( CurrentCell.IsValid() && !SelectedCells.Contains( CurrentCell.ToSharedRef() ) )
922   Вызывает CurrentCell->ExitEditMode()
923   Записывает в CurrentCell значение NULL
926 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079157"></a>

## FPropertyTable::SetSelectedCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 929 · function

```
void FPropertyTable::SetSelectedCells(const TSet<TSharedRef<class IPropertyTableCell>> & InSelectedCells)
```

AST · строки 929–979

```
931 Вызывает SelectedCells.Empty()
933 Если ( !CanSelectCells() )
935   Завершает вызов без значения
938 Вызывает SelectedCells.Append( InSelectedCells )
940 Вызывает SelectedColumns.Empty()
941 Вызывает SelectedRows.Empty()
942 Объявляет — TSharedPtr< IPropertyTableCell > LastCellInSet;
944 Цикл — for( auto CellIter = SelectedCells.CreateConstIterator(); CellIter; ++CellIter )
946   Записывает в LastCellInSet значение *CellIter
947   Вызывает SelectedRows.Add( LastCellInSet->GetRow() )
948   Вызывает SelectedColumns.Add( LastCellInSet->GetColumn() )
951 Если ( CurrentRow.IsValid() && !SelectedRows.Contains( CurrentRow.ToSharedRef() ) )
953   Записывает в CurrentRow значение NULL
956 Если ( CurrentColumn.IsValid() && !SelectedColumns.Contains( CurrentColumn.ToSharedRef() ) )
958   Записывает в CurrentColumn значение NULL
961 Если ( LastCellInSet.IsValid() && SelectedCells.Num() == 1 )
963   Записывает в StartingCellSelectionRange значение LastCellInSet
964   Записывает в EndingCellSelectionRange значение LastCellInSet
966 Иначе
968   Записывает в StartingCellSelectionRange значение NULL
969   Записывает в EndingCellSelectionRange значение NULL
972 Если ( CurrentCell.IsValid() && !SelectedCells.Contains( CurrentCell.ToSharedRef() ) )
974   Вызывает CurrentCell->ExitEditMode()
975   Записывает в CurrentCell значение NULL
978 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079158"></a>

## FPropertyTable::SelectCellRange

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 981 · function

```
void FPropertyTable::SelectCellRange(const TSharedRef<class IPropertyTableCell> & StartingCell,const TSharedRef<class IPropertyTableCell> & EndingCell)
```

AST · строки 981–1028

```
983 Вызывает SelectedColumns.Empty()
984 Вызывает SelectedRows.Empty()
985 Вызывает SelectedCells.Empty()
987 Объявляет — const int32 StartingCellRowIndex = Rows.Find( StartingCell->GetRow() );
988 Объявляет — const int32 EndingCellRowIndex = Rows.Find( EndingCell->GetRow() );
990 Цикл — for (int RowIndex = StartingCellRowIndex; RowIndex < Rows.Num() && RowIndex <= EndingCellRowIndex; RowIndex++)
992   Вызывает SelectedRows.Add( Rows[ RowIndex ] )
995 Объявляет — const int32 StartingCellColumnIndex = Columns.Find( StartingCell->GetColumn() );
996 Объявляет — const int32 EndingCellColumnIndex = Columns.Find( EndingCell->GetColumn() );
998 Цикл — for (int ColumnsIndex = StartingCellColumnIndex; ColumnsIndex < Columns.Num() && ColumnsIndex <= EndingCellColumnIndex; ColumnsIndex++)
1000   Вызывает SelectedColumns.Add( Columns[ ColumnsIndex ] )
1002   Цикл — for( auto RowIter = SelectedRows.CreateConstIterator(); RowIter; ++RowIter )
1004     Вызывает SelectedCells.Add( Columns[ ColumnsIndex ]->GetCell( *RowIter ) )
1008 Если ( CurrentRow.IsValid() && !SelectedRows.Contains( CurrentRow.ToSharedRef() ) )
1010   Записывает в CurrentRow значение NULL
1013 Если ( CurrentColumn.IsValid() && !SelectedColumns.Contains( CurrentColumn.ToSharedRef() ) )
1015   Записывает в CurrentColumn значение NULL
1018 Записывает в StartingCellSelectionRange значение StartingCell
1019 Записывает в EndingCellSelectionRange значение EndingCell
1021 Если ( CurrentCell.IsValid() && !SelectedCells.Contains( CurrentCell.ToSharedRef() ) )
1023   Вызывает CurrentCell->ExitEditMode()
1024   Записывает в CurrentCell значение NULL
1027 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079159"></a>

## FPropertyTable::GetSelectedTableObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1030 · function

```
void FPropertyTable::GetSelectedTableObjects(TArray<TWeakObjectPtr<UObject>> & OutSelectedObjects) const
```

AST · строки 1030–1042

```
1032 Цикл — for( auto RowIter = SelectedRows.CreateConstIterator(); RowIter; ++RowIter )
1034   Объявляет — const TSharedRef< IPropertyTableRow > Row = *RowIter;
1035   Объявляет — const TWeakObjectPtr< UObject > Object = Row->GetDataSource()->AsUObject();
1037   Если ( Object.IsValid() )
1039     Вызывает OutSelectedObjects.Add( Object )
```

<a id="sym-1079160"></a>

## FPropertyTable::SetObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1044 · function

```
void FPropertyTable::SetObjects(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 1044–1057

```
1046 Вызывает SourceObjects.Empty()
1047 Вызывает SourceObjects.Append( Objects )
1049 Вызывает UpdateColumns()
1050 Вызывает UpdateRows()
1053 Если (!ObjectsReplacedHandle.IsValid())
1055   Записывает в ObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FPropertyTable::OnObjectsReplaced)
```

<a id="sym-1079161"></a>

## FPropertyTable::SetObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1059 · function

```
void FPropertyTable::SetObjects(const TArray<UObject * > & Objects)
```

AST · строки 1059–1069

```
1061 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjects;
1063 Перебор — for(UObject* Object : Objects)
1065   Вызывает WeakObjects.Add(Object)
1068 Вызывает SetObjects(WeakObjects)
```

<a id="sym-1079162"></a>

## FPropertyTable::OnObjectsReplaced

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1071 · function

```
void FPropertyTable::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1071–1101

```
1073 Объявляет — bool bChangedAny = false;
1076 Цикл — for (int32 i = 0; i < SourceObjects.Num(); i++)
1078   Объявляет — UObject* SourceObject = SourceObjects[i].Get(true);
1079   Объявляет — UObject* ReplacedObject = ReplacementMap.FindRef(SourceObject);
1081   Если (ReplacedObject && ReplacedObject != SourceObject)
1083     Вызывает SourceObjectPropertyNodes.Remove(SourceObject)
1084     Записывает в SourceObjects[i] значение ReplacedObject
1086     Записывает в bChangedAny значение true
1090 Если (bChangedAny)
1093   Вызывает ResetTable()
1095   Вызывает UpdateRows()
1096   Вызывает UpdateColumns()
1099   Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1079163"></a>

## FPropertyTable::SetShowRowHeader

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1103 · function

```
void FPropertyTable::SetShowRowHeader(const bool InShowRowHeader)
```

AST · строки 1103–1107

```
1105 Записывает в ShowRowHeader значение InShowRowHeader
1106 Вызывает UpdateColumns()
```

<a id="sym-1079164"></a>

## FPropertyTable::SetShowObjectName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1109 · function

```
void FPropertyTable::SetShowObjectName(const bool InShowObjectName)
```

AST · строки 1109–1113

```
1111 Записывает в ShowObjectName значение InShowObjectName
1112 Вызывает UpdateColumns()
```

<a id="sym-1079165"></a>

## FPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1115 · function

```
TSharedRef<FObjectPropertyNode> FPropertyTable::GetObjectPropertyNode(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableRow> & Row)
```

AST · строки 1115–1128

```
1117 Объявляет — TWeakObjectPtr< UObject > Object;
1118 Если ( Orientation == EPropertyTableOrientation::AlignPropertiesInColumns )
1120   Записывает в Object значение Row->GetDataSource()->AsUObject()
1122 Иначе
1124   Записывает в Object значение Column->GetDataSource()->AsUObject()
1127 Возвращает GetObjectPropertyNode( Object )
```

<a id="sym-1079166"></a>

## FPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1130 · function

```
TSharedRef<FObjectPropertyNode> FPropertyTable::GetObjectPropertyNode(const TWeakObjectPtr<UObject> & Object)
```

AST · строки 1130–1149

```
1132 Объявляет — TSharedRef< FObjectPropertyNode >* ObjectNodePtr = SourceObjectPropertyNodes.Find( Object );
1134 Если ( ObjectNodePtr != NULL )
1136   Возвращает *ObjectNodePtr
1139 Объявляет — TSharedRef< FObjectPropertyNode > ObjectPropertyNode( new FObjectPropertyNode() );
1140 Вызывает ObjectPropertyNode->AddObject( Object.Get() )
1142 Объявляет — FPropertyNodeInitParams InitParams;
1143 Записывает в InitParams.bCreateCategoryNodes значение false
1144 Вызывает ObjectPropertyNode->InitNode( InitParams )
1146 Вызывает SourceObjectPropertyNodes.Add( Object, ObjectPropertyNode )
1148 Возвращает ObjectPropertyNode
```

<a id="sym-1079167"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1151 · function

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TWeakObjectPtr<UObject> & Object)
```

AST · строки 1151–1154

```
1153 Возвращает MakeShareable( new FPropertyTableColumn( SharedThis( this ), Object ) )
```

<a id="sym-1079168"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1156 · function

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TWeakFieldPtr<FProperty> & Property)
```

AST · строки 1156–1159

```
1158 Возвращает MakeShareable( new FPropertyTableColumn( SharedThis( this ), FPropertyPath::Create( Property ) ) )
```

<a id="sym-1079169"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1161 · function

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TSharedRef<FPropertyPath> & PropertyPath)
```

AST · строки 1161–1164

```
1163 Возвращает MakeShareable( new FPropertyTableColumn( SharedThis( this ), PropertyPath ) )
```

<a id="sym-1079170"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1166 · function

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TWeakObjectPtr<UObject> & Object)
```

AST · строки 1166–1169

```
1168 Возвращает MakeShareable( new FPropertyTableRow( SharedThis( this ), Object ) )
```

<a id="sym-1079171"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1171 · function

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TWeakFieldPtr<FProperty> & Property)
```

AST · строки 1171–1174

```
1173 Возвращает MakeShareable( new FPropertyTableRow( SharedThis( this ), FPropertyPath::Create( Property ) ) )
```

<a id="sym-1079172"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1176 · function

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TSharedRef<FPropertyPath> & PropertyPath)
```

AST · строки 1176–1179

```
1178 Возвращает MakeShareable( new FPropertyTableRow( SharedThis( this ), PropertyPath ) )
```

<a id="sym-1079173"></a>

## FPropertyTable::UpdateRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1181 · function

```
void FPropertyTable::UpdateRows()
```

AST · строки 1181–1272

```
1183 Если ( Orientation == EPropertyTableOrientation::AlignPropertiesInColumns )
1185   Объявляет — TMultiMap< UObject*, TSharedRef< IPropertyTableRow > > RowsMap;
1187   Цикл — for (int RowIdx = 0; RowIdx < Rows.Num(); ++RowIdx)
1189     Вызывает RowsMap.Add(Rows[RowIdx]->GetDataSource()->AsUObject().Get(), Rows[RowIdx])
1192   Вызывает Rows.Empty()
1193   Цикл — for( auto ObjectIter = SourceObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1195     Объявляет — const TWeakObjectPtr< UObject >& Object = *ObjectIter;
1197     Если ( Object.IsValid() )
1199       Объявляет — const TSharedRef< FObjectPropertyNode > ObjectNode = GetObjectPropertyNode( Object );
1200       Объявляет — const TSharedPtr< FPropertyNode > PropertyNode = FPropertyNode::FindPropertyNodeByPath( RootPath, ObjectNode );
1203       Если ( PropertyNode.IsValid() )
1205         Объявляет — FProperty* Property = PropertyNode->GetProperty();
1207         Если ( Property != NULL && Property->IsA( FArrayProperty::StaticClass() ) )
1209           Цикл — for (int ChildIdx = 0; ChildIdx < PropertyNode->GetNumChildNodes(); ChildIdx++)
1211             Объявляет — TSharedPtr< FPropertyNode > ChildNode = PropertyNode->GetChildNode( ChildIdx );
1213             Объявляет — FPropertyInfo Extension;
1214             Записывает в Extension.Property значение ChildNode->GetProperty()
1215             Записывает в Extension.ArrayIndex значение ChildNode->GetArrayIndex()
1216             Объявляет — TSharedRef< FPropertyPath > Path = FPropertyPath::CreateEmpty()->ExtendPath( Extension );
1217             Объявляет — TArray< TSharedRef< IPropertyTableRow > > MapResults;
1218             Объявляет — bool Found = false;
1220             Вызывает RowsMap.MultiFind(Object.Get(), MapResults)
1222             Цикл — for (int MapIdx = 0; MapIdx < MapResults.Num(); ++MapIdx)
1224               Если (FPropertyPath::AreEqual(Path, MapResults[MapIdx]->GetPartialPath()))
1226                 Записывает в Found значение true
1227                 Вызывает Rows.Add(MapResults[MapIdx])
1228                 Выходит из ближайшего цикла или switch — break;
1232             Если (!Found)
1234               Вызывает Rows.Add( MakeShareable( new FPropertyTableRow( SharedThis( this ), Object, Path ) ) )
1238         Иначе
1240           Объявляет — TArray< TSharedRef< IPropertyTableRow > > MapResults;
1241           Объявляет — bool Found = false;
1243           Вызывает RowsMap.MultiFind(Object.Get(), MapResults)
1245           Цикл — for (int MapIdx = 0; MapIdx < MapResults.Num(); ++MapIdx)
1247             Если (MapResults[MapIdx]->GetPartialPath()->GetNumProperties() == 0)
1249               Записывает в Found значение true
1250               Вызывает Rows.Add(MapResults[MapIdx])
1251               Выходит из ближайшего цикла или switch — break;
1255           Если (!Found)
1257             Вызывает Rows.Add( MakeShareable( new FPropertyTableRow( SharedThis( this ), Object ) ) )
1265 Объявляет — const TSharedPtr< IPropertyTableColumn > Column = PrimarySortedByColumn.Pin();
1266 Если ( Column.IsValid() && PrimarySortMode != EColumnSortMode::None )
1268   Вызывает Column->Sort( Rows, PrimarySortMode, SecondarySortedByColumn.Pin(), SecondarySortMode)
1271 Вызывает RowsChanged.Broadcast()
```

<a id="sym-1079174"></a>

## FPropertyTable::UpdateColumns

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.cpp, строка 1274 · function

```
void FPropertyTable::UpdateColumns()
```

AST · строки 1274–1446

```
1276 Если ( Orientation == EPropertyTableOrientation::AlignPropertiesInColumns)
1278   Объявляет — TMultiMap< const FProperty*, TSharedRef< IPropertyTableColumn > > ColumnsMap;
1279   Цикл — for (int ColumnIdx = 0; ColumnIdx < Columns.Num(); ++ColumnIdx)
1281     Объявляет — TSharedRef< IDataSource > DataSource = Columns[ColumnIdx]->GetDataSource();
1282     Объявляет — TSharedPtr< FPropertyPath > PropertyPath = DataSource->AsPropertyPath();
1283     Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
1285       Вызывает ColumnsMap.Add(PropertyPath->GetRootProperty().Property.Get(), Columns[ColumnIdx])
1289   Вызывает Columns.Empty()
1291   Если ( ShowRowHeader )
1293     Объявляет — TSharedRef< IPropertyTableColumn > NewColumn = MakeShareable( new FPropertyTableRowHeaderColumn( SharedThis( this ) ) );
1294     Вызывает Columns.Add( NewColumn )
1297   Если ( ShowObjectName )
1299     Объявляет — TSharedRef< IPropertyTableColumn > NewColumn = MakeShareable( new FPropertyTableObjectNameColumn( SharedThis( this ) ) );
1300     Вызывает NewColumn->SetFrozen( true )
1301     Вызывает Columns.Add( NewColumn )
1304   Объявляет — TArray< TWeakObjectPtr< UStruct > > UniqueTypes;
1305   Объявляет — TArray< int > TypeCounter;
1307   Цикл — for( auto ObjectIter = SourceObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1309     Объявляет — auto Object = *ObjectIter;
1311     Если ( !Object.IsValid() )
1313       Переходит к следующей итерации — continue;
1316     Объявляет — const TSharedRef< FObjectPropertyNode > RootObjectNode = GetObjectPropertyNode( Object );
1318     Объявляет — TWeakObjectPtr< UStruct > Type;
1319     Если ( RootPath->GetNumProperties() == 0 )
1321       Записывает в Type значение RootObjectNode->GetObjectBaseClass()
1323     Иначе
1325       Объявляет — const TSharedPtr< FPropertyNode > PropertyNode = FPropertyNode::FindPropertyNodeByPath( RootPath, RootObjectNode );
1327       Если ( !PropertyNode.IsValid() )
1329         Переходит к следующей итерации — continue;
1332       Объявляет — const TWeakFieldPtr< FProperty > Property = PropertyNode->GetProperty();
1334       Если ( !Property.IsValid() || !Property->IsA( FStructProperty::StaticClass() ) )
1336         Переходит к следующей итерации — continue;
1339       Объявляет — FStructProperty* StructProperty = CastField< FStructProperty >( Property.Get() );
1340       Записывает в Type значение StructProperty->Struct
1343     Если ( !Type.IsValid() )
1345       Переходит к следующей итерации — continue;
1348     Объявляет — int FoundIndex = -1;
1349     Если ( UniqueTypes.Find( Type, /*OUT*/FoundIndex ) )
1351       Записывает в TypeCounter[ FoundIndex ] значение TypeCounter[ FoundIndex ] + 1
1352       Переходит к следующей итерации — continue;
1355     Вызывает UniqueTypes.Add( Type )
1356     Вызывает TypeCounter.Add( 1 )
1359   Если ( UniqueTypes.Num() > 0 )
1361     Объявляет — int HighestCountIndex = 0;
1362     Объявляет — int HighestCount = 0;
1363     Цикл — for (int Index = 0; Index < TypeCounter.Num(); Index++)
1365       Если ( TypeCounter[Index] > HighestCount )
1367         Записывает в HighestCountIndex значение Index
1368         Записывает в HighestCount значение TypeCounter[Index]
1372     Объявляет — TWeakObjectPtr< UStruct > PrimaryType = UniqueTypes[ HighestCountIndex ];
1374     Цикл — for (TFieldIterator<FProperty> PropertyIter( PrimaryType.Get(), EFieldIteratorFlags::IncludeSuper); PropertyIter; ++PropertyIter)
1376       Объявляет — TWeakFieldPtr< FProperty > Property = *PropertyIter;
1379       Если ( PropertyIter->HasAllPropertyFlags(CPF_NativeAccessSpecifierPublic | CPF_AssetRegistrySearchable) && FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(PrimaryType.Get(), Property->GetFName()))
1381         Объявляет — TArray< TSharedRef< IPropertyTableColumn > > MapResults;
1383         Вызывает ColumnsMap.MultiFind(Property.Get(), MapResults)
1384         Если (MapResults.Num() > 0)
1386           Цикл — for (int MapIdx = 0; MapIdx < MapResults.Num(); ++MapIdx)
1388             Вызывает Columns.Add(MapResults[MapIdx])
1391         Иначе
1393           Объявляет — TSharedRef< IPropertyTableColumn > NewColumn = CreateColumn( Property );
1394           Вызывает Columns.Add( NewColumn )
1400 Иначе
1402   Вызывает Columns.Empty()
1404   Если ( SourceObjects.Num() > 0 )
1406     Объявляет — UClass* ObjectClass = SourceObjects[0]->GetClass();
1407     Объявляет — TSharedRef< IPropertyTableColumn > HeadingColumn = MakeShareable( new FPropertyTablePropertyNameColumn( SharedThis( this ) ) );
1409     Вызывает Columns.Add( HeadingColumn )
1411     Цикл — for( auto ObjectIter = SourceObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1413       Объявляет — auto Object = *ObjectIter;
1415       Если ( Object.IsValid() )
1417         Объявляет — const TSharedRef< FObjectPropertyNode > ObjectNode = GetObjectPropertyNode( Object );
1418         Объявляет — const TSharedPtr< FPropertyNode > PropertyNode = FPropertyNode::FindPropertyNodeByPath( RootPath, ObjectNode );
1420         Объявляет — FProperty* Property = PropertyNode->GetProperty();
1421         Если ( Property != NULL && Property->IsA( FArrayProperty::StaticClass() ) )
1423           Цикл — for (int ChildIdx = 0; ChildIdx < PropertyNode->GetNumChildNodes(); ChildIdx++)
1425             Объявляет — TSharedPtr< FPropertyNode > ChildNode = PropertyNode->GetChildNode( ChildIdx );
1426             Объявляет — FPropertyInfo Extension;
1427             Записывает в Extension.Property значение ChildNode->GetProperty()
1428             Записывает в Extension.ArrayIndex значение ChildNode->GetArrayIndex()
1429             Объявляет — TSharedRef< FPropertyPath > Path = FPropertyPath::CreateEmpty()->ExtendPath( Extension );
1430             Объявляет — TSharedRef< IPropertyTableColumn > NewColumn = MakeShareable( new FPropertyTableColumn( SharedThis( this ), Object, Path ) );
1431             Вызывает Columns.Add( NewColumn )
1434         Иначе
1434           Если ( Property != NULL )
1436             Объявляет — TSharedRef< IPropertyTableColumn > NewColumn = MakeShareable( new FPropertyTableColumn( SharedThis( this ), Object ) );
1437             Вызывает Columns.Add( NewColumn )
1445 Вызывает ColumnsChanged.Broadcast()
```

<a id="sym-1079175"></a>

## FPropertyTable::FPropertyTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 17 · prototype

```
FPropertyTable::FPropertyTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079100)

<a id="sym-1079176"></a>

## FPropertyTable::~FPropertyTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 18 · prototype

```
FPropertyTable::~FPropertyTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079101)

<a id="sym-1079177"></a>

## FPropertyTable::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 20 · prototype

```
void FPropertyTable::Tick()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079102)

<a id="sym-1079178"></a>

## FPropertyTable::ForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 22 · prototype

```
void FPropertyTable::ForceRefresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079103)

<a id="sym-1079179"></a>

## FPropertyTable::RequestRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 23 · prototype

```
void FPropertyTable::RequestRefresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079104)

<a id="sym-1079180"></a>

## FPropertyTable::RequestForceRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 24 · prototype

```
void FPropertyTable::RequestForceRefresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079105)

<a id="sym-1079181"></a>

## FPropertyTable::GetNotifyHook

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 26 · prototype

```
class:FNotifyHook * FPropertyTable::GetNotifyHook() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079106)

<a id="sym-1079182"></a>

## FPropertyTable::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 27 · prototype

```
bool FPropertyTable::AreFavoritesEnabled() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079107)

<a id="sym-1079183"></a>

## FPropertyTable::ToggleFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 28 · prototype

```
void FPropertyTable::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079108)

<a id="sym-1079184"></a>

## FPropertyTable::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 29 · prototype

```
void FPropertyTable::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079109)

<a id="sym-1079185"></a>

## FPropertyTable::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 30 · prototype

```
void FPropertyTable::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079110)

<a id="sym-1079186"></a>

## FPropertyTable::GetThumbnailPool

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 31 · prototype

```
TSharedPtr<class FAssetThumbnailPool> FPropertyTable::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079111)

<a id="sym-1079187"></a>

## FPropertyTable::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 32 · function

```
void FPropertyTable::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1079188"></a>

## FPropertyTable::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 33 · function

```
void FPropertyTable::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1079189"></a>

## FPropertyTable::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 34 · prototype

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyTable::GetClassViewerFilters() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079112)

<a id="sym-1079190"></a>

## FPropertyTable::GetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 36 · prototype

```
bool FPropertyTable::GetIsUserAllowedToChangeRoot()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079113)

<a id="sym-1079191"></a>

## FPropertyTable::SetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 37 · prototype

```
void FPropertyTable::SetIsUserAllowedToChangeRoot(bool InAllowUserToChangeRoot)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079114)

<a id="sym-1079192"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 39 · prototype

```
void FPropertyTable::AddColumn(const TWeakObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079115)

<a id="sym-1079193"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 40 · prototype

```
void FPropertyTable::AddColumn(const TWeakFieldPtr<FProperty> & Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079116)

<a id="sym-1079194"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 41 · prototype

```
void FPropertyTable::AddColumn(const TSharedRef<FPropertyPath> & PropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079117)

<a id="sym-1079195"></a>

## FPropertyTable::AddColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 42 · prototype

```
void FPropertyTable::AddColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079118)

<a id="sym-1079196"></a>

## FPropertyTable::RemoveColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 43 · prototype

```
void FPropertyTable::RemoveColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079123)

<a id="sym-1079197"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 45 · prototype

```
void FPropertyTable::AddRow(const TWeakObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079119)

<a id="sym-1079198"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 46 · prototype

```
void FPropertyTable::AddRow(const TWeakFieldPtr<FProperty> & Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079120)

<a id="sym-1079199"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 47 · prototype

```
void FPropertyTable::AddRow(const TSharedRef<FPropertyPath> & PropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079121)

<a id="sym-1079200"></a>

## FPropertyTable::AddRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 48 · prototype

```
void FPropertyTable::AddRow(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079122)

<a id="sym-1079201"></a>

## FPropertyTable::RemoveRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 49 · prototype

```
void FPropertyTable::RemoveRow(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079124)

<a id="sym-1079202"></a>

## FPropertyTable::GetOrientation

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 51 · function

```
const EPropertyTableOrientation::Type FPropertyTable::GetOrientation() const
```

AST · строки 51–51

```
51 Возвращает Orientation
```

<a id="sym-1079203"></a>

## FPropertyTable::SetOrientation

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 52 · prototype

```
void FPropertyTable::SetOrientation(EPropertyTableOrientation::Type InOrientation)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079129)

<a id="sym-1079204"></a>

## FPropertyTable::SetRootPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 54 · prototype

```
void FPropertyTable::SetRootPath(const TSharedPtr<FPropertyPath> & Path)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079127)

<a id="sym-1079205"></a>

## FPropertyTable::GetRootPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 55 · function

```
TSharedRef<FPropertyPath> FPropertyTable::GetRootPath() const
```

AST · строки 55–55

```
55 Возвращает RootPath
```

<a id="sym-1079206"></a>

## FPropertyTable::GetPossibleExtensionsForPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 56 · prototype

```
TArray<FPropertyInfo> FPropertyTable::GetPossibleExtensionsForPath(const TSharedRef<FPropertyPath> & Path) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079128)

<a id="sym-1079207"></a>

## FPropertyTable::GetSelectedTableObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 58 · prototype

```
void FPropertyTable::GetSelectedTableObjects(TArray<TWeakObjectPtr<UObject>> & OutSelectedObjects) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079159)

<a id="sym-1079208"></a>

## FPropertyTable::GetSelectedObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 60 · function

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyTable::GetSelectedObjects() const
```

Границы Ctags · строки 60–60

```
60 Возвращает SourceObjects
```

<a id="sym-1079209"></a>

## FPropertyTable::SetObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 61 · prototype

```
void FPropertyTable::SetObjects(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079160)

<a id="sym-1079210"></a>

## FPropertyTable::SetObjects

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 62 · prototype

```
void FPropertyTable::SetObjects(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079161)

<a id="sym-1079211"></a>

## FPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 64 · prototype

```
TSharedRef<class FObjectPropertyNode> FPropertyTable::GetObjectPropertyNode(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079165)

<a id="sym-1079212"></a>

## FPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 65 · prototype

```
TSharedRef<class FObjectPropertyNode> FPropertyTable::GetObjectPropertyNode(const TWeakObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079166)

<a id="sym-1079213"></a>

## FPropertyTable::GetShowRowHeader

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 67 · function

```
bool FPropertyTable::GetShowRowHeader() const
```

AST · строки 67–67

```
67 Возвращает ShowRowHeader
```

<a id="sym-1079214"></a>

## FPropertyTable::SetShowRowHeader

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 68 · prototype

```
void FPropertyTable::SetShowRowHeader(const bool InShowRowHeader)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079163)

<a id="sym-1079215"></a>

## FPropertyTable::GetShowObjectName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 70 · function

```
bool FPropertyTable::GetShowObjectName() const
```

AST · строки 70–70

```
70 Возвращает ShowObjectName
```

<a id="sym-1079216"></a>

## FPropertyTable::SetShowObjectName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 71 · prototype

```
void FPropertyTable::SetShowObjectName(const bool ShowObjectName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079164)

<a id="sym-1079217"></a>

## FPropertyTable::GetColumns

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 73 · function

```
const TArray<TSharedRef<class IPropertyTableColumn>> & FPropertyTable::GetColumns()
```

Границы Ctags · строки 73–73

```
73 Возвращает Columns
```

<a id="sym-1079218"></a>

## FPropertyTable::GetRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 74 · function

```
TArray<TSharedRef<class IPropertyTableRow>> & FPropertyTable::GetRows()
```

Границы Ctags · строки 74–74

```
74 Возвращает Rows
```

<a id="sym-1079219"></a>

## FPropertyTable::GetSelectedRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 76 · function

```
const TSet<TSharedRef<class IPropertyTableRow>> & FPropertyTable::GetSelectedRows()
```

Границы Ctags · строки 76–76

```
76 Возвращает SelectedRows
```

<a id="sym-1079220"></a>

## FPropertyTable::SetSelectedRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 77 · prototype

```
void FPropertyTable::SetSelectedRows(const TSet<TSharedRef<IPropertyTableRow>> & InSelectedRows)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079156)

<a id="sym-1079221"></a>

## FPropertyTable::GetSelectedCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 79 · function

```
const TSet<TSharedRef<class IPropertyTableCell>> & FPropertyTable::GetSelectedCells()
```

Границы Ctags · строки 79–79

```
79 Возвращает SelectedCells
```

<a id="sym-1079222"></a>

## FPropertyTable::SetSelectedCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 80 · prototype

```
void FPropertyTable::SetSelectedCells(const TSet<TSharedRef<class IPropertyTableCell>> & InSelectedCells)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079157)

<a id="sym-1079223"></a>

## FPropertyTable::SelectCellRange

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 82 · prototype

```
void FPropertyTable::SelectCellRange(const TSharedRef<class IPropertyTableCell> & StartingCell,const TSharedRef<class IPropertyTableCell> & EndingCell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079158)

<a id="sym-1079224"></a>

## FPropertyTable::GetItemHeight

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 84 · function

```
float FPropertyTable::GetItemHeight() const
```

AST · строки 84–84

```
84 Возвращает ItemHeight
```

<a id="sym-1079225"></a>

## FPropertyTable::SetItemHeight

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 85 · function

```
void FPropertyTable::SetItemHeight(float NewItemHeight)
```

Выполняет присваивание ItemHeight из NewItemHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в ItemHeight значение NewItemHeight
```

<a id="sym-1079226"></a>

## FPropertyTable::GetLastClickedCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 87 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastClickedCell() const
```

AST · строки 87–87

```
87 Возвращает LastClickedCell
```

<a id="sym-1079227"></a>

## FPropertyTable::SetLastClickedCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 88 · function

```
void FPropertyTable::SetLastClickedCell(const TSharedPtr<class IPropertyTableCell> & Cell)
```

Выполняет присваивание LastClickedCell из Cell. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в LastClickedCell значение Cell
```

<a id="sym-1079228"></a>

## FPropertyTable::GetCurrentCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 90 · function

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetCurrentCell() const
```

AST · строки 90–90

```
90 Возвращает CurrentCell
```

<a id="sym-1079229"></a>

## FPropertyTable::SetCurrentCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 91 · prototype

```
void FPropertyTable::SetCurrentCell(const TSharedPtr<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079153)

<a id="sym-1079230"></a>

## FPropertyTable::GetCurrentColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 93 · function

```
TSharedPtr<class IPropertyTableColumn> FPropertyTable::GetCurrentColumn() const
```

AST · строки 93–93

```
93 Возвращает CurrentColumn
```

<a id="sym-1079231"></a>

## FPropertyTable::SetCurrentColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 94 · prototype

```
void FPropertyTable::SetCurrentColumn(const TSharedPtr<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079154)

<a id="sym-1079232"></a>

## FPropertyTable::GetCurrentRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 96 · function

```
TSharedPtr<class IPropertyTableRow> FPropertyTable::GetCurrentRow() const
```

AST · строки 96–96

```
96 Возвращает CurrentRow
```

<a id="sym-1079233"></a>

## FPropertyTable::SetCurrentRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 97 · prototype

```
void FPropertyTable::SetCurrentRow(const TSharedPtr<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079155)

<a id="sym-1079234"></a>

## FPropertyTable::GetFirstCellInSelection

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 99 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInSelection()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079141)

<a id="sym-1079235"></a>

## FPropertyTable::GetLastCellInSelection

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 100 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInSelection()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079142)

<a id="sym-1079236"></a>

## FPropertyTable::GetNextCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 102 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetNextCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079143)

<a id="sym-1079237"></a>

## FPropertyTable::GetPreviousCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 103 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetPreviousCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079144)

<a id="sym-1079238"></a>

## FPropertyTable::GetNextCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 105 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetNextCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079145)

<a id="sym-1079239"></a>

## FPropertyTable::GetPreviousCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 106 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetPreviousCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079146)

<a id="sym-1079240"></a>

## FPropertyTable::GetFirstCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 108 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079147)

<a id="sym-1079241"></a>

## FPropertyTable::GetLastCellInRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 109 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079148)

<a id="sym-1079242"></a>

## FPropertyTable::GetFirstCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 111 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079149)

<a id="sym-1079243"></a>

## FPropertyTable::GetLastCellInColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 112 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079150)

<a id="sym-1079244"></a>

## FPropertyTable::GetFirstCellInTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 114 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetFirstCellInTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079151)

<a id="sym-1079245"></a>

## FPropertyTable::GetLastCellInTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 115 · prototype

```
TSharedPtr<class IPropertyTableCell> FPropertyTable::GetLastCellInTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079152)

<a id="sym-1079246"></a>

## FPropertyTable::GetSelectionUnit

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 117 · function

```
EPropertyTableSelectionUnit::Type FPropertyTable::GetSelectionUnit() const
```

AST · строки 117–117

```
117 Возвращает SelectionUnit
```

<a id="sym-1079247"></a>

## FPropertyTable::SetSelectionUnit

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 118 · function

```
void FPropertyTable::SetSelectionUnit(const EPropertyTableSelectionUnit::Type Unit)
```

Выполняет присваивание SelectionUnit из Unit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в SelectionUnit значение Unit
```

<a id="sym-1079248"></a>

## FPropertyTable::GetSelectionMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 120 · function

```
ESelectionMode::Type FPropertyTable::GetSelectionMode() const
```

AST · строки 120–120

```
120 Возвращает SelectionMode
```

<a id="sym-1079249"></a>

## FPropertyTable::SetSelectionMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 121 · prototype

```
void FPropertyTable::SetSelectionMode(const ESelectionMode::Type Mode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079132)

<a id="sym-1079250"></a>

## FPropertyTable::GetColumnSortPriority

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 123 · prototype

```
EColumnSortPriority::Type FPropertyTable::GetColumnSortPriority(const TSharedRef<class IPropertyTableColumn> Column) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079133)

<a id="sym-1079251"></a>

## FPropertyTable::GetColumnSortMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 124 · prototype

```
EColumnSortMode::Type FPropertyTable::GetColumnSortMode(const TSharedRef<class IPropertyTableColumn> Column) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079134)

<a id="sym-1079252"></a>

## FPropertyTable::SortByColumnWithId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 125 · prototype

```
void FPropertyTable::SortByColumnWithId(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079135)

<a id="sym-1079253"></a>

## FPropertyTable::SortByColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 126 · prototype

```
void FPropertyTable::SortByColumn(const TSharedRef<class IPropertyTableColumn> & Column,EColumnSortMode::Type SortMode,const EColumnSortPriority::Type SortPriority)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079136)

<a id="sym-1079254"></a>

## FPropertyTable::PasteTextAtCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 128 · prototype

```
void FPropertyTable::PasteTextAtCell(const FString & Text,const TSharedRef<class IPropertyTableCell> & Cell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079138)

<a id="sym-1079255"></a>

## FPropertyTable::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 130 · prototype

```
FPropertyTable::DECLARE_DERIVED_EVENT(FPropertyTable,IPropertyTable::FSelectionChanged,FSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079256"></a>

## FPropertyTable::OnSelectionChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 131 · function

```
FSelectionChanged * FPropertyTable::OnSelectionChanged()
```

Применяет унарный оператор & к SelectionChanged и возвращает результат.

AST · строки 131–131

```
131 Возвращает &SelectionChanged
```

<a id="sym-1079257"></a>

## FPropertyTable::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 133 · prototype

```
FPropertyTable::DECLARE_DERIVED_EVENT(FPropertyTable,IPropertyTable::FColumnsChanged,FColumnsChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079258"></a>

## FPropertyTable::OnColumnsChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 134 · function

```
FColumnsChanged * FPropertyTable::OnColumnsChanged()
```

Применяет унарный оператор & к ColumnsChanged и возвращает результат.

AST · строки 134–134

```
134 Возвращает &ColumnsChanged
```

<a id="sym-1079259"></a>

## FPropertyTable::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 136 · prototype

```
FPropertyTable::DECLARE_DERIVED_EVENT(FPropertyTable,IPropertyTable::FRowsChanged,FRowsChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079260"></a>

## FPropertyTable::OnRowsChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 137 · function

```
FRowsChanged * FPropertyTable::OnRowsChanged()
```

Применяет унарный оператор & к RowsChanged и возвращает результат.

AST · строки 137–137

```
137 Возвращает &RowsChanged
```

<a id="sym-1079261"></a>

## FPropertyTable::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 139 · prototype

```
FPropertyTable::DECLARE_DERIVED_EVENT(FPropertyTable,IPropertyTable::FRootPathChanged,FRootPathChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079262"></a>

## FPropertyTable::OnRootPathChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 140 · function

```
FRootPathChanged * FPropertyTable::OnRootPathChanged()
```

Применяет унарный оператор & к RootPathChanged и возвращает результат.

AST · строки 140–140

```
140 Возвращает &RootPathChanged
```

<a id="sym-1079263"></a>

## FPropertyTable::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 142 · function

```
bool FPropertyTable::IsPropertyEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-1079264"></a>

## FPropertyTable::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 144 · function

```
bool FPropertyTable::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–147

```
146 Возвращает false
```

<a id="sym-1079265"></a>

## FPropertyTable::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 149 · function

```
bool FPropertyTable::HasClassDefaultObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–152

```
151 Возвращает false
```

<a id="sym-1079266"></a>

## FPropertyTable::UpdateColumns

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 155 · prototype

```
void FPropertyTable::UpdateColumns()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079174)

<a id="sym-1079267"></a>

## FPropertyTable::UpdateRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 156 · prototype

```
void FPropertyTable::UpdateRows()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079173)

<a id="sym-1079268"></a>

## FPropertyTable::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 158 · prototype

```
bool FPropertyTable::CanSelectCells() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079130)

<a id="sym-1079269"></a>

## FPropertyTable::CanSelectRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 159 · prototype

```
bool FPropertyTable::CanSelectRows() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079131)

<a id="sym-1079270"></a>

## FPropertyTable::ScanForColumnWithSelectableCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 161 · prototype

```
TSharedPtr<IPropertyTableColumn> FPropertyTable::ScanForColumnWithSelectableCells(const int32 StartIndex,const int32 Step) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079139)

<a id="sym-1079271"></a>

## FPropertyTable::ScanForRowWithCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 162 · prototype

```
TSharedPtr<IPropertyTableRow> FPropertyTable::ScanForRowWithCells(const int32 StartIndex,const int32 Step) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079140)

<a id="sym-1079272"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 164 · prototype

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TWeakObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079170)

<a id="sym-1079273"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 165 · prototype

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TWeakFieldPtr<FProperty> & Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079171)

<a id="sym-1079274"></a>

## FPropertyTable::CreateRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 166 · prototype

```
TSharedRef<IPropertyTableRow> FPropertyTable::CreateRow(const TSharedRef<FPropertyPath> & PropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079172)

<a id="sym-1079275"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 168 · prototype

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TWeakObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079167)

<a id="sym-1079276"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 169 · prototype

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TWeakFieldPtr<FProperty> & Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079168)

<a id="sym-1079277"></a>

## FPropertyTable::CreateColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 170 · prototype

```
TSharedRef<IPropertyTableColumn> FPropertyTable::CreateColumn(const TSharedRef<FPropertyPath> & PropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079169)

<a id="sym-1079278"></a>

## FPropertyTable::PurgeInvalidObjectNodes

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 172 · prototype

```
void FPropertyTable::PurgeInvalidObjectNodes()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079126)

<a id="sym-1079279"></a>

## FPropertyTable::ResetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 174 · prototype

```
void FPropertyTable::ResetTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079125)

<a id="sym-1079280"></a>

## FPropertyTable::OnObjectsReplaced

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTable.h, строка 176 · prototype

```
void FPropertyTable::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079162)

<a id="sym-1079281"></a>

## FPropertyTableCell::FPropertyTableCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 16 · function

```
FPropertyTableCell::FPropertyTableCell(const TSharedRef<class IPropertyTableColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

AST · строки 16–29

```
17 Инициализирует — : bIsBound( false ) , bInEditMode( false ) , bIsPropertyAllowed(true) , EnteredEditModeEvent() , ExitedEditModeEvent() , Column( InColumn ) , Row( InRow ) , PropertyNode( NULL ) , ObjectNode( NULL ) , PropertyEditor( NULL )
28 Вызывает Refresh()
```

<a id="sym-1079282"></a>

## FPropertyTableCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 31 · function

```
void FPropertyTableCell::Refresh()
```

AST · строки 31–109

```
33 Объявляет — const TSharedRef< IPropertyTableColumn > ColumnRef = Column.Pin().ToSharedRef();
34 Объявляет — const TSharedRef< IPropertyTableRow > RowRef = Row.Pin().ToSharedRef();
36 Записывает в bIsBound значение false
37 Записывает в ObjectNode значение GetTable()->GetObjectPropertyNode( ColumnRef, RowRef )
39 Если ( !ObjectNode.IsValid() )
41   Завершает вызов без значения
44 Объявляет — TSharedRef< IDataSource > ColumnBoundData = ColumnRef->GetDataSource();
45 Объявляет — TSharedRef< IDataSource > RowBoundData = RowRef->GetDataSource();
47 Если ( !ColumnBoundData->IsValid() || !RowBoundData->IsValid() )
49   Завершает вызов без значения
52 Объявляет — TSharedPtr< FPropertyPath > PropertyPath;
53 Объявляет — TWeakObjectPtr< UObject > Item;
55 Записывает в Item значение ColumnBoundData->AsUObject()
56 Если ( !Item.IsValid() )
58   Записывает в Item значение RowBoundData->AsUObject()
61 Если ( !Item.IsValid() )
64   Завершает вызов без значения
67 Записывает в PropertyPath значение ColumnBoundData->AsPropertyPath()
68 Если ( !PropertyPath.IsValid() )
70   Записывает в PropertyPath значение RowBoundData->AsPropertyPath()
73 Если ( !PropertyPath.IsValid() )
76   Завершает вызов без значения
79 Записывает в PropertyNode значение FPropertyNode::FindPropertyNodeByPath( GetTable()->GetRootPath(), ObjectNode.ToSharedRef() )
81 Если ( !PropertyNode.IsValid() )
83   Завершает вызов без значения
86 Записывает в PropertyNode значение FPropertyNode::FindPropertyNodeByPath( RowRef->GetPartialPath(), PropertyNode.ToSharedRef() )
88 Если ( !PropertyNode.IsValid() )
90   Завершает вызов без значения
93 Записывает в PropertyNode значение FPropertyNode::FindPropertyNodeByPath( ColumnRef->GetPartialPath(), PropertyNode.ToSharedRef() )
95 Если ( !PropertyNode.IsValid() )
97   Завершает вызов без значения
100 Записывает в PropertyNode значение FPropertyNode::FindPropertyNodeByPath( PropertyPath, PropertyNode.ToSharedRef() )
102 Если ( PropertyNode.IsValid() )
104   Записывает в bIsBound значение true
105   Записывает в PropertyEditor значение FPropertyEditor::Create( PropertyNode.ToSharedRef(), GetTable() )
108 Записывает в bIsPropertyAllowed значение DoesPropertyPassPermissionList()
```

<a id="sym-1079283"></a>

## FPropertyTableCell::IsReadOnly

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 111 · function

```
bool FPropertyTableCell::IsReadOnly() const
```

AST · строки 111–114

```
113 Возвращает !bIsPropertyAllowed || !IsBound() || PropertyEditor->IsEditConst() || ( PropertyEditor->HasEditCondition() && !PropertyEditor->IsEditConditionMet() )
```

<a id="sym-1079284"></a>

## FPropertyTableCell::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 116 · function

```
bool FPropertyTableCell::IsValid() const
```

AST · строки 116–119

```
118 Возвращает (!IsBound() || (PropertyEditor->GetPropertyHandle()->GetProperty() != NULL))
```

<a id="sym-1079285"></a>

## FPropertyTableCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 121 · function

```
FString FPropertyTableCell::GetValueAsString() const
```

AST · строки 121–124

```
123 Возвращает IsBound() ? PropertyEditor->GetValueAsString() : FString()
```

<a id="sym-1079286"></a>

## FPropertyTableCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 126 · function

```
FText FPropertyTableCell::GetValueAsText() const
```

AST · строки 126–129

```
128 Возвращает IsBound() ? PropertyEditor->GetValueAsText() : FText::GetEmpty()
```

<a id="sym-1079287"></a>

## FPropertyTableCell::SetValueFromString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 131 · function

```
void FPropertyTableCell::SetValueFromString(const FString & InString)
```

AST · строки 131–140

```
133 Если ( IsReadOnly() )
135   Завершает вызов без значения
138 Объявляет — TSharedRef< IPropertyHandle > Handle = PropertyEditor->GetPropertyHandle();
139 Вызывает Handle->SetValueFromFormattedString(InString, EPropertyValueSetFlags::InstanceObjects)
```

<a id="sym-1079288"></a>

## FPropertyTableCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 142 · function

```
TWeakObjectPtr<UObject> FPropertyTableCell::GetObject() const
```

AST · строки 142–150

```
144 Если ( !ObjectNode.IsValid() )
146   Возвращает NULL
149 Возвращает ObjectNode->GetUObject( 0 )
```

<a id="sym-1079289"></a>

## FPropertyTableCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 152 · function

```
TSharedRef<class IPropertyTable> FPropertyTableCell::GetTable() const
```

AST · строки 152–155

```
154 Возвращает Column.Pin()->GetTable()
```

<a id="sym-1079290"></a>

## FPropertyTableCell::GetPropertyHandle

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 157 · function

```
TSharedPtr<class IPropertyHandle> FPropertyTableCell::GetPropertyHandle() const
```

AST · строки 157–164

```
159 Если ( IsBound() )
161   Возвращает PropertyEditor->GetPropertyHandle()
163 Возвращает NULL
```

<a id="sym-1079291"></a>

## FPropertyTableCell::DoesPropertyPassPermissionList

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 166 · function

```
bool FPropertyTableCell::DoesPropertyPassPermissionList()
```

AST · строки 166–196

```
169 Если (FPropertyEditorPermissionList::Get().IsEnabled())
172   Объявляет — UObject* Object = GetObject().Get();
173   Объявляет — TSharedPtr< class FPropertyNode > Node = GetNode();
175   Если (Object && Node)
178     Объявляет — const FProperty* Property = Node->GetProperty();
179     Объявляет — const UClass* ObjClass = Cast<UClass>(Object);
180     Если (ObjClass == nullptr)
182       Записывает в ObjClass значение Object->GetClass()
185     Если (ObjClass && Property)
187       Если (!FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(ObjClass, Property->GetFName()))
189         Возвращает false
195 Возвращает true
```

<a id="sym-1079292"></a>

## FPropertyTableCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 198 · function

```
void FPropertyTableCell::EnterEditMode()
```

AST · строки 198–214

```
202 Если (!bIsPropertyAllowed)
204   Завершает вызов без значения
207 Если ( !bInEditMode )
209   Объявляет — TSharedRef< IPropertyTable > Table = GetTable();
210   Вызывает Table->SetCurrentCell( SharedThis( this ) )
211   Записывает в bInEditMode значение true
212   Вызывает EnteredEditModeEvent.Broadcast()
```

<a id="sym-1079293"></a>

## FPropertyTableCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.cpp, строка 216 · function

```
void FPropertyTableCell::ExitEditMode()
```

AST · строки 216–223

```
218 Если ( bInEditMode )
220   Записывает в bInEditMode значение false
221   Вызывает ExitedEditModeEvent.Broadcast()
```

<a id="sym-1079294"></a>

## FPropertyTableCell::FPropertyTableCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 20 · prototype

```
FPropertyTableCell::FPropertyTableCell(const TSharedRef<class IPropertyTableColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079281)

<a id="sym-1079295"></a>

## FPropertyTableCell::~FPropertyTableCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 22 · prototype

```
FPropertyTableCell::~FPropertyTableCell()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079296"></a>

## FPropertyTableCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 24 · prototype

```
void FPropertyTableCell::Refresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079282)

<a id="sym-1079297"></a>

## FPropertyTableCell::IsReadOnly

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 26 · prototype

```
bool FPropertyTableCell::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079283)

<a id="sym-1079298"></a>

## FPropertyTableCell::IsBound

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 27 · function

```
bool FPropertyTableCell::IsBound() const
```

AST · строки 27–27

```
27 Возвращает bIsBound
```

<a id="sym-1079299"></a>

## FPropertyTableCell::InEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 28 · function

```
bool FPropertyTableCell::InEditMode() const
```

AST · строки 28–28

```
28 Возвращает bInEditMode
```

<a id="sym-1079300"></a>

## FPropertyTableCell::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 29 · prototype

```
bool FPropertyTableCell::IsValid() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079284)

<a id="sym-1079301"></a>

## FPropertyTableCell::PassesPermissionList

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 30 · function

```
bool FPropertyTableCell::PassesPermissionList() const
```

AST · строки 30–30

```
30 Возвращает bIsPropertyAllowed
```

<a id="sym-1079302"></a>

## FPropertyTableCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 32 · prototype

```
FString FPropertyTableCell::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079285)

<a id="sym-1079303"></a>

## FPropertyTableCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 33 · prototype

```
FText FPropertyTableCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079286)

<a id="sym-1079304"></a>

## FPropertyTableCell::SetValueFromString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 34 · prototype

```
void FPropertyTableCell::SetValueFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079287)

<a id="sym-1079305"></a>

## FPropertyTableCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 36 · prototype

```
TWeakObjectPtr<UObject> FPropertyTableCell::GetObject() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079288)

<a id="sym-1079306"></a>

## FPropertyTableCell::GetNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 37 · function

```
TSharedPtr<class FPropertyNode> FPropertyTableCell::GetNode() const
```

AST · строки 37–37

```
37 Возвращает PropertyNode
```

<a id="sym-1079307"></a>

## FPropertyTableCell::GetColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 38 · function

```
TSharedRef<class IPropertyTableColumn> FPropertyTableCell::GetColumn() const
```

AST · строки 38–38

```
38 Возвращает Column.Pin().ToSharedRef()
```

<a id="sym-1079308"></a>

## FPropertyTableCell::GetRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 39 · function

```
TSharedRef<class IPropertyTableRow> FPropertyTableCell::GetRow() const
```

AST · строки 39–39

```
39 Возвращает Row.Pin().ToSharedRef()
```

<a id="sym-1079309"></a>

## FPropertyTableCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 40 · prototype

```
TSharedRef<class IPropertyTable> FPropertyTableCell::GetTable() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079289)

<a id="sym-1079310"></a>

## FPropertyTableCell::GetPropertyHandle

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 41 · prototype

```
TSharedPtr<class IPropertyHandle> FPropertyTableCell::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079290)

<a id="sym-1079311"></a>

## FPropertyTableCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 43 · prototype

```
void FPropertyTableCell::EnterEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079292)

<a id="sym-1079312"></a>

## FPropertyTableCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 44 · prototype

```
void FPropertyTableCell::ExitEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079293)

<a id="sym-1079313"></a>

## FPropertyTableCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 46 · prototype

```
FPropertyTableCell::DECLARE_DERIVED_EVENT(FPropertyTableCell,IPropertyTableCell::FEnteredEditModeEvent,FEnteredEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079314"></a>

## FPropertyTableCell::OnEnteredEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 47 · function

```
FEnteredEditModeEvent & FPropertyTableCell::OnEnteredEditMode()
```

Границы Ctags · строки 47–47

```
47 Возвращает EnteredEditModeEvent
```

<a id="sym-1079315"></a>

## FPropertyTableCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 49 · prototype

```
FPropertyTableCell::DECLARE_DERIVED_EVENT(FPropertyTableCell,IPropertyTableCell::FExitedEditModeEvent,FExitedEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079316"></a>

## FPropertyTableCell::OnExitedEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 50 · function

```
FExitedEditModeEvent & FPropertyTableCell::OnExitedEditMode()
```

Границы Ctags · строки 50–50

```
50 Возвращает ExitedEditModeEvent
```

<a id="sym-1079317"></a>

## FPropertyTableCell::DoesPropertyPassPermissionList

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableCell.h, строка 54 · prototype

```
bool FPropertyTableCell::DoesPropertyPassPermissionList()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079291)

Комментарий исходника

```
Check if the property for this cell passes the permission list for the object we are viewing
```

<a id="sym-1079318"></a>

## FCompareRowByColumnBase::Compare

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 16 · prototype

```
int32 FCompareRowByColumnBase::Compare(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1079319"></a>

## FCompareRowByColumnBase::~FCompareRowByColumnBase

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 17 · function

```
FCompareRowByColumnBase::~FCompareRowByColumnBase()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1079320"></a>

## FCompareRowPrimaryAndSecondary::FCompareRowPrimaryAndSecondary

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 22 · function

```
FCompareRowPrimaryAndSecondary::FCompareRowPrimaryAndSecondary(FCompareRowByColumnBase * InPrimarySort,FCompareRowByColumnBase * InSecondarySort)
```

AST · строки 22–25

```
23 Инициализирует — : PrimarySort(InPrimarySort) , SecondarySort(InSecondarySort)
25 Пустое тело функции.
```

<a id="sym-1079321"></a>

## FCompareRowPrimaryAndSecondary::operator ()

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 27 · function

```
bool FCompareRowPrimaryAndSecondary::operator ()(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 27–38

```
29 Объявляет — const int32 PrimaryResult = PrimarySort->Compare(Lhs, Rhs);
30 Если (PrimaryResult != 0 || !SecondarySort)
32   Возвращает PrimaryResult < 0
34 Иначе
36   Возвращает SecondarySort->Compare(Lhs, Rhs) < 0
```

<a id="sym-1079322"></a>

## FCompareRowByColumnAscending::FCompareRowByColumnAscending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 51 · function

```
FCompareRowByColumnAscending::FCompareRowByColumnAscending(const TSharedRef<IPropertyTableColumn> & InColumn,const FPropertyType * InFProperty)
```

AST · строки 51–56

```
52 Инициализирует — : Property( InFProperty ) , Column( InColumn )
54 Пустое тело функции.
```

<a id="sym-1079323"></a>

## FCompareRowByColumnAscending::Compare

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 58 · function

```
int32 FCompareRowByColumnAscending::Compare(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 58–88

```
60 Объявляет — const TSharedRef< IPropertyTableCell > LhsCell = Column->GetCell( Lhs );
61 Объявляет — const TSharedRef< IPropertyTableCell > RhsCell = Column->GetCell( Rhs );
63 Объявляет — const TSharedPtr< FPropertyNode > LhsPropertyNode = LhsCell->GetNode();
64 Если ( !LhsPropertyNode.IsValid() )
66   Возвращает 1
69 Объявляет — const TSharedPtr< FPropertyNode > RhsPropertyNode = RhsCell->GetNode();
70 Если ( !RhsPropertyNode.IsValid() )
72   Возвращает -1
75 Объявляет — const TSharedPtr< IPropertyHandle > LhsPropertyHandle = PropertyEditorHelpers::GetPropertyHandle( LhsPropertyNode.ToSharedRef(), NULL, NULL );
76 Если ( !LhsPropertyHandle.IsValid() )
78   Возвращает 1
81 Объявляет — const TSharedPtr< IPropertyHandle > RhsPropertyHandle = PropertyEditorHelpers::GetPropertyHandle( RhsPropertyNode.ToSharedRef(), NULL, NULL );
82 Если ( !RhsPropertyHandle.IsValid() )
84   Возвращает -1
87 Возвращает ComparePropertyValue( LhsPropertyHandle, RhsPropertyHandle )
```

<a id="sym-1079324"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 92 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 92–110

```
94 Объявляет — typename FPropertyType::TCppType LhsValue;
95 Вызывает LhsPropertyHandle->GetValue( LhsValue )
97 Объявляет — typename FPropertyType::TCppType RhsValue;
98 Вызывает RhsPropertyHandle->GetValue( RhsValue )
100 Если (LhsValue < RhsValue)
102   Возвращает -1
104 Иначе
104   Если (LhsValue > RhsValue)
106     Возвращает 1
109 Возвращает 0
```

<a id="sym-1079325"></a>

## FCompareRowByColumnDescending::FCompareRowByColumnDescending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 122 · function

```
FCompareRowByColumnDescending::FCompareRowByColumnDescending(const TSharedRef<IPropertyTableColumn> & InColumn,const FPropertyType * InFProperty)
```

AST · строки 122–126

```
123 Инициализирует — : Comparer( InColumn, InFProperty )
124 Пустое тело функции.
```

<a id="sym-1079326"></a>

## FCompareRowByColumnDescending::Compare

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 128 · function

```
int32 FCompareRowByColumnDescending::Compare(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

Возвращает результат Comparer.Compare с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Comparer.Compare(Rhs, Lhs)
```

<a id="sym-1079327"></a>

## FCompareRowByColumnUsingExportTextLexicographic::FCompareRowByColumnUsingExportTextLexicographic

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 142 · function

```
FCompareRowByColumnUsingExportTextLexicographic::FCompareRowByColumnUsingExportTextLexicographic(const TSharedRef<IPropertyTableColumn> & InColumn,const FProperty * InFProperty,bool InAscendingOrder)
```

AST · строки 142–148

```
143 Инициализирует — : Property( InFProperty ) , Column( InColumn ) , bAscending( InAscendingOrder )
146 Пустое тело функции.
```

<a id="sym-1079328"></a>

## FCompareRowByColumnUsingExportTextLexicographic::Compare

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 150 · function

```
int32 FCompareRowByColumnUsingExportTextLexicographic::Compare(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 150–180

```
152 Объявляет — const TSharedRef< IPropertyTableCell > LhsCell = Column->GetCell( Lhs );
153 Объявляет — const TSharedRef< IPropertyTableCell > RhsCell = Column->GetCell( Rhs );
155 Объявляет — const TSharedPtr< FPropertyNode > LhsPropertyNode = LhsCell->GetNode();
156 Если ( !LhsPropertyNode.IsValid() )
158   Возвращает 1
161 Объявляет — const TSharedPtr< FPropertyNode > RhsPropertyNode = RhsCell->GetNode();
162 Если ( !RhsPropertyNode.IsValid() )
164   Возвращает -1
167 Объявляет — const TSharedPtr< IPropertyHandle > LhsPropertyHandle = PropertyEditorHelpers::GetPropertyHandle( LhsPropertyNode.ToSharedRef(), NULL, NULL );
168 Если ( !LhsPropertyHandle.IsValid() )
170   Возвращает 1
173 Объявляет — const TSharedPtr< IPropertyHandle > RhsPropertyHandle = PropertyEditorHelpers::GetPropertyHandle( RhsPropertyNode.ToSharedRef(), NULL, NULL );
174 Если ( !RhsPropertyHandle.IsValid() )
176   Возвращает -1
179 Возвращает ComparePropertyValue( LhsPropertyHandle, RhsPropertyHandle )
```

<a id="sym-1079329"></a>

## FCompareRowByColumnUsingExportTextLexicographic::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 184 · function

```
int32 FCompareRowByColumnUsingExportTextLexicographic::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 184–202

```
186 Объявляет — FString LhsValue;
187 Вызывает LhsPropertyHandle->GetValueAsDisplayString( LhsValue )
189 Объявляет — FString RhsValue;
190 Вызывает RhsPropertyHandle->GetValueAsDisplayString( RhsValue )
192 Если (LhsValue < RhsValue)
194   Возвращает bAscending ? -1 : 1
196 Иначе
196   Если (LhsValue > RhsValue)
198     Возвращает bAscending ? 1: -1
201 Возвращает 0
```

<a id="sym-1079330"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 214 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 214–251

```
219 Объявляет — uint8 LhsValue;
220 Вызывает LhsPropertyHandle->GetValue( LhsValue )
222 Объявляет — uint8 RhsValue;
223 Вызывает RhsPropertyHandle->GetValue( RhsValue )
226 Объявляет — UEnum* PropertyEnum = Property->GetEnum();
229 Объявляет — int32 LhsIndex = PropertyEnum->GetIndexByValue(LhsValue);
230 Объявляет — int32 RhsIndex = PropertyEnum->GetIndexByValue(RhsValue);
231 Объявляет — bool bLhsEnumValid = LhsIndex != INDEX_NONE;
232 Объявляет — bool bRhsEnumValid = RhsIndex != INDEX_NONE;
233 Если (bLhsEnumValid && bRhsEnumValid)
235   Объявляет — FName LhsEnumName(PropertyEnum->GetNameByIndex(LhsIndex));
236   Объявляет — FName RhsEnumName(PropertyEnum->GetNameByIndex(RhsIndex));
237   Возвращает LhsEnumName.Compare(RhsEnumName)
239 Иначе
239   Если (bLhsEnumValid)
241     Возвращает -1
243   Иначе
243     Если (bRhsEnumValid)
245       Возвращает 1
247     Иначе
249       Возвращает RhsValue - LhsValue
```

<a id="sym-1079331"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 255 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 255–296

```
258 Объявляет — uint8 LhsValue;
259 Вызывает LhsPropertyHandle->GetValue( LhsValue )
261 Объявляет — uint8 RhsValue;
262 Вызывает RhsPropertyHandle->GetValue( RhsValue )
265 Объявляет — UEnum* PropertyEnum = Property->GetIntPropertyEnum();
266 Если (PropertyEnum == nullptr)
268   Возвращает LhsValue < RhsValue
270 Иначе
272   Объявляет — int32 LhsIndex = PropertyEnum->GetIndexByValue(LhsValue);
273   Объявляет — int32 RhsIndex = PropertyEnum->GetIndexByValue(RhsValue);
275   Объявляет — bool bLhsEnumValid = LhsIndex != INDEX_NONE;
276   Объявляет — bool bRhsEnumValid = RhsIndex != INDEX_NONE;
277   Если (bLhsEnumValid && bRhsEnumValid)
279     Объявляет — FName LhsEnumName(PropertyEnum->GetNameByIndex(LhsIndex));
280     Объявляет — FName RhsEnumName(PropertyEnum->GetNameByIndex(RhsIndex));
281     Возвращает LhsEnumName.Compare(RhsEnumName)
283   Иначе
283     Если (bLhsEnumValid)
285       Возвращает true
287     Иначе
287       Если (bRhsEnumValid)
289         Возвращает false
291       Иначе
293         Возвращает RhsValue - LhsValue
```

<a id="sym-1079332"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 299 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 299–308

```
301 Объявляет — FName LhsValue;
302 Вызывает LhsPropertyHandle->GetValue( LhsValue )
304 Объявляет — FName RhsValue;
305 Вызывает RhsPropertyHandle->GetValue( RhsValue )
307 Возвращает LhsValue.Compare(RhsValue)
```

<a id="sym-1079333"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 311 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 311–330

```
313 Объявляет — UObject* LhsValue;
314 Вызывает LhsPropertyHandle->GetValue( LhsValue )
316 Если ( LhsValue == NULL )
318   Возвращает 1
321 Объявляет — UObject* RhsValue;
322 Вызывает RhsPropertyHandle->GetValue( RhsValue )
324 Если ( RhsValue == NULL )
326   Возвращает -1
329 Возвращает FCString::Stricmp(*LhsValue->GetName(), *RhsValue->GetName())
```

<a id="sym-1079334"></a>

## FCompareRowByColumnAscending::ComparePropertyValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 333 · function

```
int32 FCompareRowByColumnAscending::ComparePropertyValue(const TSharedPtr<IPropertyHandle> & LhsPropertyHandle,const TSharedPtr<IPropertyHandle> & RhsPropertyHandle) const
```

AST · строки 333–373

```
335 Если ( !FPropertyTableColumn::IsSupportedStructProperty(LhsPropertyHandle->GetProperty() ) )
337   Возвращает 1
340 Если ( !FPropertyTableColumn::IsSupportedStructProperty(RhsPropertyHandle->GetProperty() ) )
342   Возвращает -1
346 Объявляет — FVector LhsVector;
347 Объявляет — FVector RhsVector;
349 Если ( LhsPropertyHandle->GetValue(LhsVector) != FPropertyAccess::Fail && RhsPropertyHandle->GetValue(RhsVector) != FPropertyAccess::Fail )
351   Возвращает static_cast<int32>(RhsVector.SizeSquared() - LhsVector.SizeSquared())
354 Объявляет — FVector2D LhsVector2D;
355 Объявляет — FVector2D RhsVector2D;
357 Если ( LhsPropertyHandle->GetValue(LhsVector2D) != FPropertyAccess::Fail && RhsPropertyHandle->GetValue(RhsVector2D) != FPropertyAccess::Fail )
359   Возвращает static_cast<int32>(RhsVector2D.SizeSquared() - LhsVector2D.SizeSquared())
362 Объявляет — FVector4 LhsVector4;
363 Объявляет — FVector4 RhsVector4;
365 Если ( LhsPropertyHandle->GetValue(LhsVector4) != FPropertyAccess::Fail && RhsPropertyHandle->GetValue(RhsVector4) != FPropertyAccess::Fail )
367   Возвращает static_cast<int32>(RhsVector4.SizeSquared() - LhsVector4.SizeSquared())
371 Вызывает ensureMsgf(false, TEXT("A supported struct property does not have a defined implementation for sorting a property column."))
372 Возвращает 0
```

<a id="sym-1079335"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 376 · function

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 376–390

```
377 Инициализирует — : Cells() , DataSource( MakeShared<UObjectDataSource>(InObject.Get() ) ) , Table( InTable ) , Id( NAME_None ) , DisplayName() , Width( 1.0f ) , bIsHidden( false ) , bIsFrozen( false ) , PartialPath( FPropertyPath::CreateEmpty() ) , SizeMode(EPropertyTableColumnSizeMode::Fill)
388 Вызывает GenerateColumnId()
389 Вызывает GenerateColumnDisplayName()
```

<a id="sym-1079336"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 392 · function

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath)
```

AST · строки 392–406

```
393 Инициализирует — : Cells() , DataSource( MakeShareable( new PropertyPathDataSource( InPropertyPath ) ) ) , Table( InTable ) , Id( NAME_None ) , DisplayName() , Width( 1.0f ) , bIsHidden( false ) , bIsFrozen( false ) , PartialPath( FPropertyPath::CreateEmpty() ) , SizeMode(EPropertyTableColumnSizeMode::Fill)
404 Вызывает GenerateColumnId()
405 Вызывает GenerateColumnDisplayName()
```

<a id="sym-1079337"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 408 · function

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<class IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

AST · строки 408–421

```
409 Инициализирует — : Cells() , DataSource( MakeShareable( new UObjectDataSource( InObject.Get() ) ) ) , Table( InTable ) , Id( NAME_None ) , DisplayName() , Width( 1.0f ) , bIsHidden( false ) , bIsFrozen( false ) , PartialPath( InPartialPropertyPath ) , SizeMode(EPropertyTableColumnSizeMode::Fill)
420 Вызывает GenerateColumnId()
```

<a id="sym-1079338"></a>

## FPropertyTableColumn::GenerateColumnId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 424 · function

```
void FPropertyTableColumn::GenerateColumnId()
```

AST · строки 424–446

```
426 Объявляет — TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
427 Объявляет — TSharedPtr< FPropertyPath > PropertyPath = DataSource->AsPropertyPath();
430 Если ( PartialPath->GetNumProperties() > 0 )
432   Записывает в Id значение FName( *PartialPath->ToString())
434 Иначе
434   Если ( Object.IsValid() )
436     Записывает в Id значение Object->GetFName()
438   Иначе
438     Если ( PropertyPath.IsValid() )
440       Записывает в Id значение FName( *PropertyPath->ToString() )
442     Иначе
444       Записывает в Id значение NAME_None
```

<a id="sym-1079339"></a>

## FPropertyTableColumn::GenerateColumnDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 448 · function

```
void FPropertyTableColumn::GenerateColumnDisplayName()
```

AST · строки 448–527

```
450 Объявляет — TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
451 Объявляет — TSharedPtr< FPropertyPath > PropertyPath = DataSource->AsPropertyPath();
453 Если ( Object.IsValid() )
455   Записывает в DisplayName значение FText::FromString(Object->GetFName().ToString())
457 Иначе
457   Если ( PropertyPath.IsValid() )
460     Объявляет — FString NewName;
461     Объявляет — bool FirstAddition = true;
462     Объявляет — const FPropertyInfo* PreviousPropInfo = NULL;
463     Цикл — for (int PropertyIndex = 0; PropertyIndex < PropertyPath->GetNumProperties(); PropertyIndex++)
465       Объявляет — const FPropertyInfo& PropInfo = PropertyPath->GetPropertyInfo( PropertyIndex );
467       Если ( !(PropInfo.Property->IsA( FArrayProperty::StaticClass() ) && PropertyIndex != PropertyPath->GetNumProperties() - 1 ) )
469         Если ( !FirstAddition )
471           Обновляет NewName операцией += с TEXT( "->" )
474         Объявляет — FString PropertyName = PropInfo.Property->GetDisplayNameText().ToString();
476         Если ( PropertyName.IsEmpty() )
478           Записывает в PropertyName значение PropInfo.Property->GetName()
480           Объявляет — const bool bIsBoolProperty = CastField<const FBoolProperty>( PropInfo.Property.Get() ) != NULL;
482           Если ( PreviousPropInfo != NULL )
484             Объявляет — const FStructProperty* ParentStructProperty = CastField<const FStructProperty>( PreviousPropInfo->Property.Get() );
485             Если ( ParentStructProperty && ParentStructProperty->Struct->GetFName() == NAME_Rotator )
487               Если ( PropInfo.Property->GetFName() == "Roll" )
489                 Записывает в PropertyName значение TEXT("X")
491               Иначе
491                 Если ( PropInfo.Property->GetFName() == "Pitch" )
493                   Записывает в PropertyName значение TEXT("Y")
495                 Иначе
495                   Если ( PropInfo.Property->GetFName() == "Yaw" )
497                     Записывает в PropertyName значение TEXT("Z")
499                   Иначе
501                     Вызывает check(0)
506           Записывает в PropertyName значение FName::NameToDisplayString( PropertyName, bIsBoolProperty )
509         Обновляет NewName операцией += с PropertyName
511         Если ( PropInfo.ArrayIndex != INDEX_NONE )
513           Обновляет NewName операцией += с FString::Printf( TEXT( "[%d]" ), PropInfo.ArrayIndex )
516         Записывает в PreviousPropInfo значение &PropInfo
517         Записывает в FirstAddition значение false
521     Записывает в DisplayName значение FText::FromString(*NewName)
523   Иначе
525     Записывает в DisplayName значение LOCTEXT( "InvalidColumnName", "Invalid Property" )
```

<a id="sym-1079340"></a>

## FPropertyTableColumn::GetId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 529 · function

```
FName FPropertyTableColumn::GetId() const
```

AST · строки 529–532

```
531 Возвращает Id
```

<a id="sym-1079341"></a>

## FPropertyTableColumn::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 534 · function

```
FText FPropertyTableColumn::GetDisplayName() const
```

AST · строки 534–537

```
536 Возвращает DisplayName
```

<a id="sym-1079342"></a>

## FPropertyTableColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 539 · function

```
TSharedRef<IPropertyTableCell> FPropertyTableColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 539–553

```
542 Объявляет — TSharedRef< IPropertyTableCell >* CellPtr = Cells.Find( Row );
544 Если ( CellPtr != NULL )
546   Возвращает *CellPtr
549 Объявляет — TSharedRef< IPropertyTableCell > Cell = MakeShareable( new FPropertyTableCell( SharedThis( this ), Row ) );
550 Вызывает Cells.Add( Row, Cell )
552 Возвращает Cell
```

<a id="sym-1079343"></a>

## FPropertyTableColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 555 · function

```
void FPropertyTableColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Передаёт управление Cells.Remove с аргументами  Row . Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает Cells.Remove( Row )
```

<a id="sym-1079344"></a>

## FPropertyTableColumn::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 560 · function

```
TSharedRef<class IPropertyTable> FPropertyTableColumn::GetTable() const
```

AST · строки 560–563

```
562 Возвращает Table.Pin().ToSharedRef()
```

<a id="sym-1079345"></a>

## FPropertyTableColumn::CanSortBy

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 565 · function

```
bool FPropertyTableColumn::CanSortBy() const
```

AST · строки 565–577

```
567 Объявляет — TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
568 Объявляет — const FProperty* Property = nullptr;
570 Объявляет — TSharedPtr< FPropertyPath > Path = DataSource->AsPropertyPath();
571 Если ( Path.IsValid() )
573   Записывает в Property значение Path->GetLeafMostProperty().Property.Get()
576 Возвращает ( Property != nullptr )
```

<a id="sym-1079346"></a>

## FPropertyTableColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 579 · function

```
TSharedPtr<FCompareRowByColumnBase> FPropertyTableColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

AST · строки 579–726

```
581 Если (Property->IsA(FEnumProperty::StaticClass()))
583   Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
585   Если (SortMode == EColumnSortMode::Ascending)
587     Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FEnumProperty>(SharedThis(this), EnumProperty))
589   Иначе
591     Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FEnumProperty>(SharedThis(this), EnumProperty))
594 Иначе
594   Если (Property->IsA(FByteProperty::StaticClass()))
596     Объявляет — const FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
598     Если (SortMode == EColumnSortMode::Ascending)
600       Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FByteProperty>(SharedThis(this), ByteProperty))
602     Иначе
604       Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FByteProperty>(SharedThis(this), ByteProperty))
607   Иначе
607     Если (Property->IsA(FIntProperty::StaticClass()))
609       Объявляет — const FIntProperty* IntProperty = CastField<FIntProperty>(Property);
611       Если (SortMode == EColumnSortMode::Ascending)
613         Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FIntProperty>(SharedThis(this), IntProperty))
615       Иначе
617         Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FIntProperty>(SharedThis(this), IntProperty))
620     Иначе
620       Если (Property->IsA(FBoolProperty::StaticClass()))
622         Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
624         Если (SortMode == EColumnSortMode::Ascending)
626           Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FBoolProperty>(SharedThis(this), BoolProperty))
628         Иначе
630           Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FBoolProperty >(SharedThis(this), BoolProperty))
633       Иначе
633         Если (Property->IsA(FFloatProperty::StaticClass()))
635           Объявляет — const FFloatProperty* FloatProperty(CastField< FFloatProperty >(Property));
637           Если (SortMode == EColumnSortMode::Ascending)
639             Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FFloatProperty>(SharedThis(this), FloatProperty))
641           Иначе
643             Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FFloatProperty>(SharedThis(this), FloatProperty))
646         Иначе
646           Если (Property->IsA(FDoubleProperty::StaticClass()))
648             Объявляет — const FDoubleProperty* DoubleProperty(CastField< FDoubleProperty >(Property));
650             Если (SortMode == EColumnSortMode::Ascending)
652               Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FDoubleProperty>(SharedThis(this), DoubleProperty))
654             Иначе
656               Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FDoubleProperty>(SharedThis(this), DoubleProperty))
659           Иначе
659             Если (Property->IsA(FNameProperty::StaticClass()))
661               Объявляет — const FNameProperty* NameProperty = CastField<FNameProperty>(Property);
663               Если (SortMode == EColumnSortMode::Ascending)
665                 Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FNameProperty>(SharedThis(this), NameProperty))
667               Иначе
669                 Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FNameProperty>(SharedThis(this), NameProperty))
672             Иначе
672               Если (Property->IsA(FStrProperty::StaticClass()))
674                 Объявляет — const FStrProperty* StrProperty = CastField<FStrProperty>(Property);
676                 Если (SortMode == EColumnSortMode::Ascending)
678                   Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FStrProperty>(SharedThis(this), StrProperty))
680                 Иначе
682                   Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FStrProperty>(SharedThis(this), StrProperty))
685               Иначе
685                 Если (Property->IsA(FObjectPropertyBase::StaticClass()) && !Property->HasAnyPropertyFlags(CPF_InstancedReference))
687                   Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property);
689                   Если (SortMode == EColumnSortMode::Ascending)
691                     Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FObjectPropertyBase>(SharedThis(this), ObjectProperty))
693                   Иначе
695                     Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FObjectPropertyBase>(SharedThis(this), ObjectProperty))
698                 Иначе
698                   Если (IsSupportedStructProperty(Property))
700                     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
702                     Если (SortMode == EColumnSortMode::Ascending)
704                       Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnAscending<FStructProperty>(SharedThis(this), StructProperty))
706                     Иначе
708                       Возвращает MakeShareable<FCompareRowByColumnBase>(new FCompareRowByColumnDescending<FStructProperty>(SharedThis(this), StructProperty))
722                   Иначе
724                     Возвращает MakeShareable<FCompareRowByColumnUsingExportTextLexicographic>(new FCompareRowByColumnUsingExportTextLexicographic(SharedThis(this), Property, (SortMode == EColumnSortMode::Ascending)))
```

<a id="sym-1079347"></a>

## FPropertyTableColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 728 · function

```
void FPropertyTableColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

AST · строки 728–773

```
730 Если (PrimarySortMode == EColumnSortMode::None )
732   Завершает вызов без значения
735 Объявляет — UObject* PrimaryObject = DataSource->AsUObject().Get();
736 Объявляет — const FProperty* PrimaryProperty = nullptr;
737 Объявляет — TSharedPtr< FPropertyPath > PrimaryPath = DataSource->AsPropertyPath();
738 Если (PrimaryPath.IsValid())
740   Записывает в PrimaryProperty значение PrimaryPath->GetLeafMostProperty().Property.Get()
743 Объявляет — UObject* SecondaryObject = nullptr;
744 Объявляет — const FProperty* SecondaryProperty = nullptr;
745 Если (SecondarySortColumn.IsValid())
747   Записывает в SecondaryObject значение SecondarySortColumn->GetDataSource()->AsUObject().Get()
748   Записывает в SecondaryProperty значение nullptr
749   Объявляет — TSharedPtr< FPropertyPath > SecondaryPath = SecondarySortColumn->GetDataSource()->AsPropertyPath();
750   Если (SecondaryPath.IsValid())
752     Записывает в SecondaryProperty значение SecondaryPath->GetLeafMostProperty().Property.Get()
757 Если (!PrimaryProperty)
759   Завершает вызов без значения
763 Объявляет — TSharedPtr<FCompareRowByColumnBase> SecondarySorter = nullptr;
764 Если (SecondaryProperty && SecondarySortMode != EColumnSortMode::None)
766   Записывает в SecondarySorter значение SecondarySortColumn->GetPropertySorter(SecondaryProperty, SecondarySortMode)
770 Объявляет — TSharedPtr<FCompareRowByColumnBase> PrimarySorter = GetPropertySorter(PrimaryProperty, PrimarySortMode);
771 Вызывает Rows.Sort(FCompareRowPrimaryAndSecondary(PrimarySorter.Get(), SecondarySorter.Get()))
```

<a id="sym-1079348"></a>

## FPropertyTableColumn::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 775 · function

```
void FPropertyTableColumn::Tick()
```

AST · строки 775–801

```
777 Если ( !DataSource->AsPropertyPath().IsValid() )
779   Объявляет — const TSharedRef< IPropertyTable > TableRef = GetTable();
780   Объявляет — const TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
782   Если ( !Object.IsValid() )
784     Вызывает TableRef->RemoveColumn( SharedThis( this ) )
786   Иначе
788     Объявляет — const TSharedRef< FObjectPropertyNode > Node = TableRef->GetObjectPropertyNode( Object );
789     Объявляет — EPropertyDataValidationResult Result = Node->EnsureDataIsValid();
791     Если ( Result == EPropertyDataValidationResult::ObjectInvalid )
793       Вызывает TableRef->RemoveColumn( SharedThis( this ) )
795     Иначе
795       Если ( Result == EPropertyDataValidationResult::ArraySizeChanged )
797         Вызывает TableRef->RequestRefresh()
```

<a id="sym-1079349"></a>

## FPropertyTableColumn::SetFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 803 · function

```
void FPropertyTableColumn::SetFrozen(bool InIsFrozen)
```

AST · строки 803–807

```
805 Записывает в bIsFrozen значение InIsFrozen
806 Вызывает FrozenStateChanged.Broadcast( SharedThis(this) )
```

<a id="sym-1079350"></a>

## FPropertyTableColumn::IsSupportedStructProperty

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.cpp, строка 809 · function

```
bool FPropertyTableColumn::IsSupportedStructProperty(const FProperty * InProperty)
```

AST · строки 809–822

```
811 Если ( InProperty != nullptr && CastField<FStructProperty>(InProperty) != nullptr)
813   Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(InProperty);
814   Объявляет — FName StructName = StructProp->Struct->GetFName();
816   Возвращает StructName == NAME_Vector || StructName == NAME_Vector2D || StructName == NAME_Vector4
821 Возвращает false
```

<a id="sym-1079351"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 14 · prototype

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079335)

<a id="sym-1079352"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 16 · prototype

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079336)

<a id="sym-1079353"></a>

## FPropertyTableColumn::FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 18 · prototype

```
FPropertyTableColumn::FPropertyTableColumn(const TSharedRef<IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079337)

<a id="sym-1079354"></a>

## FPropertyTableColumn::~FPropertyTableColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 20 · prototype

```
FPropertyTableColumn::~FPropertyTableColumn()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079355"></a>

## FPropertyTableColumn::GetId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 24 · prototype

```
FName FPropertyTableColumn::GetId() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079340)

<a id="sym-1079356"></a>

## FPropertyTableColumn::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 26 · prototype

```
FText FPropertyTableColumn::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079341)

<a id="sym-1079357"></a>

## FPropertyTableColumn::GetDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 28 · function

```
TSharedRef<IDataSource> FPropertyTableColumn::GetDataSource() const
```

AST · строки 28–28

```
28 Возвращает DataSource
```

<a id="sym-1079358"></a>

## FPropertyTableColumn::GetPartialPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 30 · function

```
TSharedRef<class FPropertyPath> FPropertyTableColumn::GetPartialPath() const
```

AST · строки 30–30

```
30 Возвращает PartialPath
```

<a id="sym-1079359"></a>

## FPropertyTableColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 32 · prototype

```
TSharedRef<class IPropertyTableCell> FPropertyTableColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079342)

<a id="sym-1079360"></a>

## FPropertyTableColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 34 · prototype

```
void FPropertyTableColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079343)

<a id="sym-1079361"></a>

## FPropertyTableColumn::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 36 · prototype

```
TSharedRef<class IPropertyTable> FPropertyTableColumn::GetTable() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079344)

<a id="sym-1079362"></a>

## FPropertyTableColumn::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 38 · function

```
bool FPropertyTableColumn::CanSelectCells() const
```

AST · строки 38–38

```
38 Возвращает !IsHidden()
```

<a id="sym-1079363"></a>

## FPropertyTableColumn::GetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 40 · function

```
EPropertyTableColumnSizeMode::Type FPropertyTableColumn::GetSizeMode() const
```

AST · строки 40–40

```
40 Возвращает SizeMode
```

<a id="sym-1079364"></a>

## FPropertyTableColumn::SetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 42 · function

```
void FPropertyTableColumn::SetSizeMode(EPropertyTableColumnSizeMode::Type InSizeMode)
```

Выполняет присваивание SizeMode из InSizeMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в SizeMode значение InSizeMode
```

<a id="sym-1079365"></a>

## FPropertyTableColumn::GetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 44 · function

```
float FPropertyTableColumn::GetWidth() const
```

AST · строки 44–44

```
44 Возвращает Width
```

<a id="sym-1079366"></a>

## FPropertyTableColumn::SetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 46 · function

```
void FPropertyTableColumn::SetWidth(float InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в Width значение InWidth
```

<a id="sym-1079367"></a>

## FPropertyTableColumn::IsHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 48 · function

```
bool FPropertyTableColumn::IsHidden() const
```

AST · строки 48–48

```
48 Возвращает bIsHidden
```

<a id="sym-1079368"></a>

## FPropertyTableColumn::SetHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 50 · function

```
void FPropertyTableColumn::SetHidden(bool InIsHidden)
```

Выполняет присваивание bIsHidden из InIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bIsHidden значение InIsHidden
```

<a id="sym-1079369"></a>

## FPropertyTableColumn::IsFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 52 · function

```
bool FPropertyTableColumn::IsFrozen() const
```

AST · строки 52–52

```
52 Возвращает bIsFrozen
```

<a id="sym-1079370"></a>

## FPropertyTableColumn::SetFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 54 · prototype

```
void FPropertyTableColumn::SetFrozen(bool InIsFrozen)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079349)

<a id="sym-1079371"></a>

## FPropertyTableColumn::CanSortBy

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 56 · prototype

```
bool FPropertyTableColumn::CanSortBy() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079345)

<a id="sym-1079372"></a>

## FPropertyTableColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 58 · prototype

```
void FPropertyTableColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079347)

<a id="sym-1079373"></a>

## FPropertyTableColumn::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 60 · prototype

```
void FPropertyTableColumn::Tick()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079348)

<a id="sym-1079374"></a>

## FPropertyTableColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 62 · prototype

```
TSharedPtr<struct FCompareRowByColumnBase> FPropertyTableColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079346)

<a id="sym-1079375"></a>

## FPropertyTableColumn::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 64 · prototype

```
FPropertyTableColumn::DECLARE_DERIVED_EVENT(FPropertyTableColumn,IPropertyTableColumn::FFrozenStateChanged,FFrozenStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079376"></a>

## FPropertyTableColumn::OnFrozenStateChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 65 · function

```
FFrozenStateChanged * FPropertyTableColumn::OnFrozenStateChanged()
```

Применяет унарный оператор & к FrozenStateChanged и возвращает результат.

AST · строки 65–65

```
65 Возвращает &FrozenStateChanged
```

<a id="sym-1079377"></a>

## FPropertyTableColumn::IsSupportedStructProperty

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 69 · prototype

```
bool FPropertyTableColumn::IsSupportedStructProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079350)

<a id="sym-1079378"></a>

## FPropertyTableColumn::GenerateColumnId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 73 · prototype

```
void FPropertyTableColumn::GenerateColumnId()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079338)

<a id="sym-1079379"></a>

## FPropertyTableColumn::GenerateColumnDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableColumn.h, строка 75 · prototype

```
void FPropertyTableColumn::GenerateColumnDisplayName()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079339)

<a id="sym-1079380"></a>

## FPropertyTableObjectNameCell::FPropertyTableObjectNameCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 14 · function

```
FPropertyTableObjectNameCell::FPropertyTableObjectNameCell(const TSharedRef<class FPropertyTableObjectNameColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

AST · строки 14–24

```
15 Инициализирует — : EnteredEditModeEvent() , ExitedEditModeEvent() , Column( InColumn ) , Row( InRow ) , ObjectNode( NULL ) , bIsBound( false ) , bInEditMode( false )
23 Вызывает Refresh()
```

<a id="sym-1079381"></a>

## FPropertyTableObjectNameCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 26 · function

```
void FPropertyTableObjectNameCell::Refresh()
```

AST · строки 26–41

```
28 Вызывает ObjectName.Empty()
29 Записывает в bIsBound значение false
30 Объявляет — const TSharedRef< IPropertyTableColumn > ColumnRef = Column.Pin().ToSharedRef();
31 Объявляет — const TSharedRef< IPropertyTableRow > RowRef = Row.Pin().ToSharedRef();
33 Записывает в ObjectNode значение GetTable()->GetObjectPropertyNode( ColumnRef, RowRef )
35 Если ( !ObjectNode.IsValid() || ObjectNode->GetNumObjects() != 1 )
37   Завершает вызов без значения
40 Записывает в bIsBound значение true
```

<a id="sym-1079382"></a>

## FPropertyTableObjectNameCell::IsReadOnly

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 43 · function

```
bool FPropertyTableObjectNameCell::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1079383"></a>

## FPropertyTableObjectNameCell::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 48 · function

```
bool FPropertyTableObjectNameCell::IsValid() const
```

AST · строки 48–51

```
50 Возвращает !IsBound() || (ObjectNode.IsValid() && (ObjectNode->GetNumObjects() == 1))
```

<a id="sym-1079384"></a>

## FPropertyTableObjectNameCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 53 · function

```
FString FPropertyTableObjectNameCell::GetValueAsString() const
```

AST · строки 53–56

```
55 Возвращает Column.Pin()->GetObjectNameAsString( Row.Pin().ToSharedRef() )
```

<a id="sym-1079385"></a>

## FPropertyTableObjectNameCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 58 · function

```
FText FPropertyTableObjectNameCell::GetValueAsText() const
```

AST · строки 58–61

```
60 Возвращает FText::FromString(GetValueAsString())
```

<a id="sym-1079386"></a>

## FPropertyTableObjectNameCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 63 · function

```
TWeakObjectPtr<UObject> FPropertyTableObjectNameCell::GetObject() const
```

AST · строки 63–71

```
65 Если ( !ObjectNode.IsValid() )
67   Возвращает NULL
70 Возвращает ObjectNode->GetUObject( 0 )
```

<a id="sym-1079387"></a>

## FPropertyTableObjectNameCell::GetColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 73 · function

```
TSharedRef<class IPropertyTableColumn> FPropertyTableObjectNameCell::GetColumn() const
```

AST · строки 73–76

```
75 Возвращает Column.Pin().ToSharedRef()
```

<a id="sym-1079388"></a>

## FPropertyTableObjectNameCell::GetRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 78 · function

```
TSharedRef<class IPropertyTableRow> FPropertyTableObjectNameCell::GetRow() const
```

AST · строки 78–81

```
80 Возвращает Row.Pin().ToSharedRef()
```

<a id="sym-1079389"></a>

## FPropertyTableObjectNameCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 83 · function

```
TSharedRef<class IPropertyTable> FPropertyTableObjectNameCell::GetTable() const
```

AST · строки 83–86

```
85 Возвращает Column.Pin()->GetTable()
```

<a id="sym-1079390"></a>

## FPropertyTableObjectNameCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 88 · function

```
void FPropertyTableObjectNameCell::EnterEditMode()
```

AST · строки 88–97

```
90 Если ( !bInEditMode )
92   Объявляет — TSharedRef< IPropertyTable > Table = GetTable();
93   Вызывает Table->SetCurrentCell( SharedThis( this ) )
94   Записывает в bInEditMode значение true
95   Вызывает EnteredEditModeEvent.Broadcast()
```

<a id="sym-1079391"></a>

## FPropertyTableObjectNameCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.cpp, строка 99 · function

```
void FPropertyTableObjectNameCell::ExitEditMode()
```

AST · строки 99–106

```
101 Если ( bInEditMode )
103   Записывает в bInEditMode значение false
104   Вызывает ExitedEditModeEvent.Broadcast()
```

<a id="sym-1079392"></a>

## FPropertyTableObjectNameCell::FPropertyTableObjectNameCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 18 · prototype

```
FPropertyTableObjectNameCell::FPropertyTableObjectNameCell(const TSharedRef<class FPropertyTableObjectNameColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079380)

<a id="sym-1079393"></a>

## FPropertyTableObjectNameCell::~FPropertyTableObjectNameCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 19 · prototype

```
FPropertyTableObjectNameCell::~FPropertyTableObjectNameCell()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079394"></a>

## FPropertyTableObjectNameCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 21 · prototype

```
void FPropertyTableObjectNameCell::Refresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079381)

<a id="sym-1079395"></a>

## FPropertyTableObjectNameCell::IsReadOnly

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 23 · prototype

```
bool FPropertyTableObjectNameCell::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079382)

<a id="sym-1079396"></a>

## FPropertyTableObjectNameCell::IsBound

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 24 · function

```
bool FPropertyTableObjectNameCell::IsBound() const
```

AST · строки 24–24

```
24 Возвращает bIsBound
```

<a id="sym-1079397"></a>

## FPropertyTableObjectNameCell::InEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 25 · function

```
bool FPropertyTableObjectNameCell::InEditMode() const
```

AST · строки 25–25

```
25 Возвращает bInEditMode
```

<a id="sym-1079398"></a>

## FPropertyTableObjectNameCell::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 26 · prototype

```
bool FPropertyTableObjectNameCell::IsValid() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079383)

<a id="sym-1079399"></a>

## FPropertyTableObjectNameCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 28 · prototype

```
FString FPropertyTableObjectNameCell::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079384)

<a id="sym-1079400"></a>

## FPropertyTableObjectNameCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 29 · prototype

```
FText FPropertyTableObjectNameCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079385)

<a id="sym-1079401"></a>

## FPropertyTableObjectNameCell::SetValueFromString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 30 · function

```
void FPropertyTableObjectNameCell::SetValueFromString(const FString & InString)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1079402"></a>

## FPropertyTableObjectNameCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 32 · prototype

```
TWeakObjectPtr<UObject> FPropertyTableObjectNameCell::GetObject() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079386)

<a id="sym-1079403"></a>

## FPropertyTableObjectNameCell::GetNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 34 · function

```
TSharedPtr<class FPropertyNode> FPropertyTableObjectNameCell::GetNode() const
```

AST · строки 34–34

```
34 Возвращает NULL
```

<a id="sym-1079404"></a>

## FPropertyTableObjectNameCell::GetColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 35 · prototype

```
TSharedRef<class IPropertyTableColumn> FPropertyTableObjectNameCell::GetColumn() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079387)

<a id="sym-1079405"></a>

## FPropertyTableObjectNameCell::GetRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 36 · prototype

```
TSharedRef<class IPropertyTableRow> FPropertyTableObjectNameCell::GetRow() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079388)

<a id="sym-1079406"></a>

## FPropertyTableObjectNameCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 37 · prototype

```
TSharedRef<class IPropertyTable> FPropertyTableObjectNameCell::GetTable() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079389)

<a id="sym-1079407"></a>

## FPropertyTableObjectNameCell::GetPropertyHandle

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 38 · function

```
TSharedPtr<class IPropertyHandle> FPropertyTableObjectNameCell::GetPropertyHandle() const
```

AST · строки 38–38

```
38 Возвращает NULL
```

<a id="sym-1079408"></a>

## FPropertyTableObjectNameCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 40 · prototype

```
void FPropertyTableObjectNameCell::EnterEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079390)

<a id="sym-1079409"></a>

## FPropertyTableObjectNameCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 41 · prototype

```
void FPropertyTableObjectNameCell::ExitEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079391)

<a id="sym-1079410"></a>

## FPropertyTableObjectNameCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 43 · prototype

```
FPropertyTableObjectNameCell::DECLARE_DERIVED_EVENT(FPropertyTableObjectNameCell,IPropertyTableCell::FEnteredEditModeEvent,FEnteredEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079411"></a>

## FPropertyTableObjectNameCell::OnEnteredEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 44 · function

```
FEnteredEditModeEvent & FPropertyTableObjectNameCell::OnEnteredEditMode()
```

Границы Ctags · строки 44–44

```
44 Возвращает EnteredEditModeEvent
```

<a id="sym-1079412"></a>

## FPropertyTableObjectNameCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 46 · prototype

```
FPropertyTableObjectNameCell::DECLARE_DERIVED_EVENT(FPropertyTableObjectNameCell,IPropertyTableCell::FExitedEditModeEvent,FExitedEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079413"></a>

## FPropertyTableObjectNameCell::OnExitedEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameCell.h, строка 47 · function

```
FExitedEditModeEvent & FPropertyTableObjectNameCell::OnExitedEditMode()
```

Границы Ctags · строки 47–47

```
47 Возвращает ExitedEditModeEvent
```

<a id="sym-1079414"></a>

## FPropertyTableObjectNameColumn::FPropertyTableObjectNameColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 23 · function

```
FPropertyTableObjectNameColumn::FPropertyTableObjectNameColumn(const TSharedRef<IPropertyTable> & InTable)
```

AST · строки 23–30

```
24 Инициализирует — : Table( InTable ) , Cells() , Width( 2.0f ) , bIsHidden( false )
28 Пустое тело функции.
```

<a id="sym-1079415"></a>

## FPropertyTableObjectNameColumn::~FPropertyTableObjectNameColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 32 · prototype

```
FPropertyTableObjectNameColumn::~FPropertyTableObjectNameColumn()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079416"></a>

## FPropertyTableObjectNameColumn::GetId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 36 · function

```
FName FPropertyTableObjectNameColumn::GetId() const
```

AST · строки 36–36

```
36 Возвращает FName( TEXT("ObjectName") )
```

<a id="sym-1079417"></a>

## FPropertyTableObjectNameColumn::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 38 · function

```
FText FPropertyTableObjectNameColumn::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами  "DisplayName", "Name" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает LOCTEXT( "DisplayName", "Name" )
```

<a id="sym-1079418"></a>

## FPropertyTableObjectNameColumn::GetDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 40 · function

```
TSharedRef<IDataSource> FPropertyTableObjectNameColumn::GetDataSource() const
```

AST · строки 40–40

```
40 Возвращает MakeShareable( new NoDataSource() )
```

<a id="sym-1079419"></a>

## FPropertyTableObjectNameColumn::GetPartialPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 42 · function

```
TSharedRef<class FPropertyPath> FPropertyTableObjectNameColumn::GetPartialPath() const
```

Возвращает результат FPropertyPath::CreateEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FPropertyPath::CreateEmpty()
```

<a id="sym-1079420"></a>

## FPropertyTableObjectNameColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 44 · function

```
TSharedRef<class IPropertyTableCell> FPropertyTableObjectNameColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 44–58

```
47 Объявляет — TSharedRef< IPropertyTableCell >* CellPtr = Cells.Find( Row );
49 Если ( CellPtr != NULL )
51   Возвращает *CellPtr
54 Объявляет — TSharedRef< IPropertyTableCell > Cell = MakeShareable( new FPropertyTableObjectNameCell( SharedThis( this ), Row ) );
55 Вызывает Cells.Add( Row, Cell )
57 Возвращает Cell
```

<a id="sym-1079421"></a>

## FPropertyTableObjectNameColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 60 · function

```
void FPropertyTableObjectNameColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Передаёт управление Cells.Remove с аргументами  Row . Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Cells.Remove( Row )
```

<a id="sym-1079422"></a>

## FPropertyTableObjectNameColumn::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 65 · function

```
TSharedRef<class IPropertyTable> FPropertyTableObjectNameColumn::GetTable() const
```

AST · строки 65–65

```
65 Возвращает Table.Pin().ToSharedRef()
```

<a id="sym-1079423"></a>

## FPropertyTableObjectNameColumn::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 67 · function

```
bool FPropertyTableObjectNameColumn::CanSelectCells() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1079424"></a>

## FPropertyTableObjectNameColumn::GetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 69 · function

```
EPropertyTableColumnSizeMode::Type FPropertyTableObjectNameColumn::GetSizeMode() const
```

AST · строки 69–69

```
69 Возвращает EPropertyTableColumnSizeMode::Fill
```

<a id="sym-1079425"></a>

## FPropertyTableObjectNameColumn::SetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 71 · function

```
void FPropertyTableObjectNameColumn::SetSizeMode(EPropertyTableColumnSizeMode::Type InSizeMode)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1079426"></a>

## FPropertyTableObjectNameColumn::GetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 73 · function

```
float FPropertyTableObjectNameColumn::GetWidth() const
```

AST · строки 73–73

```
73 Возвращает Width
```

<a id="sym-1079427"></a>

## FPropertyTableObjectNameColumn::SetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 75 · function

```
void FPropertyTableObjectNameColumn::SetWidth(float InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в Width значение InWidth
```

<a id="sym-1079428"></a>

## FPropertyTableObjectNameColumn::IsHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 77 · function

```
bool FPropertyTableObjectNameColumn::IsHidden() const
```

AST · строки 77–77

```
77 Возвращает bIsHidden
```

<a id="sym-1079429"></a>

## FPropertyTableObjectNameColumn::SetHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 79 · function

```
void FPropertyTableObjectNameColumn::SetHidden(bool InIsHidden)
```

Выполняет присваивание bIsHidden из InIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bIsHidden значение InIsHidden
```

<a id="sym-1079430"></a>

## FPropertyTableObjectNameColumn::IsFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 81 · function

```
bool FPropertyTableObjectNameColumn::IsFrozen() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1079431"></a>

## FPropertyTableObjectNameColumn::SetFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 83 · function

```
void FPropertyTableObjectNameColumn::SetFrozen(bool InIsFrozen)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1079432"></a>

## FPropertyTableObjectNameColumn::CanSortBy

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 85 · function

```
bool FPropertyTableObjectNameColumn::CanSortBy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1079433"></a>

## FPropertyTableObjectNameColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 87 · function

```
void FPropertyTableObjectNameColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

AST с фрагментами · строки 87–134

```
89 Операция — struct FCompareRowByObjectNameAscending { public: FCompareRowByObjectNameAscending(const TSharedRef< FPropertyTableObjectNameColumn >& Column) : NameColumn(Column) { } FORCEINLINE bool operator()(const TSharedRef< IPropertyTableRow >& Lhs, const TSharedRef< IPropertyTableRow >& Rhs) const { return NameColumn->GetObjectNameAsString(Lhs) < NameColumn->GetObjectNameAsString(Rhs); } TSharedRef< FPropertyTableObjectNameColumn > NameColumn; }
104 Операция — struct FCompareRowByObjectNameDescending { public: FCompareRowByObjectNameDescending(const TSharedRef< FPropertyTableObjectNameColumn >& Column) : Comparer(Column) { } FORCEINLINE bool operator()(const TSharedRef< IPropertyTableRow >& Lhs, const TSharedRef< IPropertyTableRow >& Rhs) const { return !Comparer(Lhs, Rhs); } private: const FCompareRowByObjectNameAscending Comparer; }
121 Если (PrimarySortMode == EColumnSortMode::None)
123   Завершает вызов без значения
126 Если (PrimarySortMode == EColumnSortMode::Ascending )
128   Вызывает Rows.Sort( FCompareRowByObjectNameAscending( SharedThis( this ) ) )
130 Иначе
132   Вызывает Rows.Sort( FCompareRowByObjectNameDescending( SharedThis( this ) ) )
```

<a id="sym-1079434"></a>

## FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameAscending::FCompareRowByObjectNameAscending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 92 · function

```
FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameAscending::FCompareRowByObjectNameAscending(const TSharedRef<FPropertyTableObjectNameColumn> & Column)
```

AST · строки 92–94

```
93 Инициализирует — : NameColumn(Column)
94 Пустое тело функции.
```

<a id="sym-1079435"></a>

## FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameAscending::operator ()

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 96 · function

```
bool FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameAscending::operator ()(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 96–99

```
98 Возвращает NameColumn->GetObjectNameAsString(Lhs) < NameColumn->GetObjectNameAsString(Rhs)
```

<a id="sym-1079436"></a>

## FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameDescending::FCompareRowByObjectNameDescending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 107 · function

```
FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameDescending::FCompareRowByObjectNameDescending(const TSharedRef<FPropertyTableObjectNameColumn> & Column)
```

AST · строки 107–109

```
108 Инициализирует — : Comparer(Column)
109 Пустое тело функции.
```

<a id="sym-1079437"></a>

## FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameDescending::operator ()

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 111 · function

```
bool FPropertyTableObjectNameColumn::Sort::FCompareRowByObjectNameDescending::operator ()(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 111–114

```
113 Возвращает !Comparer(Lhs, Rhs)
```

<a id="sym-1079438"></a>

## FPropertyTableObjectNameColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 136 · function

```
TSharedPtr<struct FCompareRowByColumnBase> FPropertyTableObjectNameColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–140

```
139 Возвращает nullptr
```

<a id="sym-1079439"></a>

## FPropertyTableObjectNameColumn::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 142 · function

```
void FPropertyTableObjectNameColumn::Tick()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1079440"></a>

## FPropertyTableObjectNameColumn::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 144 · prototype

```
FPropertyTableObjectNameColumn::DECLARE_DERIVED_EVENT(FPropertyTableColumn,IPropertyTableColumn::FFrozenStateChanged,FFrozenStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079441"></a>

## FPropertyTableObjectNameColumn::OnFrozenStateChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 145 · function

```
FFrozenStateChanged * FPropertyTableObjectNameColumn::OnFrozenStateChanged()
```

Применяет унарный оператор & к FrozenStateChanged и возвращает результат.

AST · строки 145–145

```
145 Возвращает &FrozenStateChanged
```

<a id="sym-1079442"></a>

## FPropertyTableObjectNameColumn::GetObjectNameAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableObjectNameColumn.h, строка 151 · function

```
FString FPropertyTableObjectNameColumn::GetObjectNameAsString(const TSharedRef<IPropertyTableRow> & Row)
```

AST · строки 151–181

```
153 Объявляет — FString ObjectName;
154 Объявляет — FString Suffix = GetTable()->GetRootPath()->ExtendPath( Row->GetPartialPath() )->ToString();
155 Если ( !Suffix.IsEmpty() )
157   Записывает в Suffix значение FString( TEXT("->") ) + Suffix
160 Объявляет — const UObject* const Object = GetTable()->GetObjectPropertyNode( SharedThis( this ), Row )->GetUObject( 0 );
161 Если ( Object != NULL )
163   Объявляет — UClass* ObjectClass = Object->GetClass();
164   Объявляет — const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>( ObjectClass );
165   Объявляет — const bool IsCDO = Object->HasAnyFlags(RF_ClassDefaultObject);
166   Если ( BlueprintGeneratedClass != NULL && IsCDO )
168     Записывает в ObjectName значение BlueprintGeneratedClass->ClassGeneratedBy->GetFName().ToString()
170   Иначе
170     Если ( Object->IsA( AActor::StaticClass() ) )
172       Записывает в ObjectName значение Cast<const AActor >( Object )->GetActorLabel()
174     Иначе
176       Записывает в ObjectName значение Object->GetFName().ToString()
180 Возвращает ObjectName + Suffix
```

<a id="sym-1079443"></a>

## FPropertyTablePropertyNameCell::FPropertyTablePropertyNameCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 17 · function

```
FPropertyTablePropertyNameCell::FPropertyTablePropertyNameCell(const TSharedRef<class FPropertyTablePropertyNameColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

AST · строки 17–26

```
18 Инициализирует — : bInEditMode( false ) , bIsBound( true ) , Column( InColumn ) , EnteredEditModeEvent() , ExitedEditModeEvent() , Row( InRow )
25 Вызывает Refresh()
```

<a id="sym-1079444"></a>

## FPropertyTablePropertyNameCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 28 · function

```
void FPropertyTablePropertyNameCell::Refresh()
```

AST · строки 28–36

```
30 Объявляет — const TSharedRef< IPropertyTableColumn > ColumnRef = Column.Pin().ToSharedRef();
31 Объявляет — const TSharedRef< IPropertyTableRow > RowRef = Row.Pin().ToSharedRef();
33 Записывает в ObjectNode значение GetTable()->GetObjectPropertyNode( ColumnRef, RowRef )
35 Записывает в bIsBound значение ObjectNode.IsValid()
```

<a id="sym-1079445"></a>

## FPropertyTablePropertyNameCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 38 · function

```
FString FPropertyTablePropertyNameCell::GetValueAsString() const
```

AST · строки 38–41

```
40 Возвращает Row.Pin()->GetDataSource()->AsPropertyPath()->ToString()
```

<a id="sym-1079446"></a>

## FPropertyTablePropertyNameCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 43 · function

```
FText FPropertyTablePropertyNameCell::GetValueAsText() const
```

AST · строки 43–46

```
45 Возвращает FText::FromString(GetValueAsString())
```

<a id="sym-1079447"></a>

## FPropertyTablePropertyNameCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 48 · function

```
TSharedRef<class IPropertyTable> FPropertyTablePropertyNameCell::GetTable() const
```

AST · строки 48–51

```
50 Возвращает Column.Pin()->GetTable()
```

<a id="sym-1079448"></a>

## FPropertyTablePropertyNameCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 53 · function

```
void FPropertyTablePropertyNameCell::EnterEditMode()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1079449"></a>

## FPropertyTablePropertyNameCell::GetColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 57 · function

```
TSharedRef<class IPropertyTableColumn> FPropertyTablePropertyNameCell::GetColumn() const
```

AST · строки 57–60

```
59 Возвращает Column.Pin().ToSharedRef()
```

<a id="sym-1079450"></a>

## FPropertyTablePropertyNameCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 62 · function

```
TWeakObjectPtr<UObject> FPropertyTablePropertyNameCell::GetObject() const
```

AST · строки 62–70

```
64 Если ( !ObjectNode.IsValid() )
66   Возвращает NULL
69 Возвращает ObjectNode->GetUObject( 0 )
```

<a id="sym-1079451"></a>

## FPropertyTablePropertyNameCell::GetRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 72 · function

```
TSharedRef<class IPropertyTableRow> FPropertyTablePropertyNameCell::GetRow() const
```

AST · строки 72–75

```
74 Возвращает Row.Pin().ToSharedRef()
```

<a id="sym-1079452"></a>

## FPropertyTablePropertyNameCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.cpp, строка 77 · function

```
void FPropertyTablePropertyNameCell::ExitEditMode()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1079453"></a>

## FPropertyTablePropertyNameCell::FPropertyTablePropertyNameCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 18 · prototype

```
FPropertyTablePropertyNameCell::FPropertyTablePropertyNameCell(const TSharedRef<class FPropertyTablePropertyNameColumn> & InColumn,const TSharedRef<class IPropertyTableRow> & InRow)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079443)

<a id="sym-1079454"></a>

## FPropertyTablePropertyNameCell::EnterEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 22 · prototype

```
void FPropertyTablePropertyNameCell::EnterEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079448)

<a id="sym-1079455"></a>

## FPropertyTablePropertyNameCell::ExitEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 24 · prototype

```
void FPropertyTablePropertyNameCell::ExitEditMode()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079452)

<a id="sym-1079456"></a>

## FPropertyTablePropertyNameCell::GetColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 26 · prototype

```
TSharedRef<class IPropertyTableColumn> FPropertyTablePropertyNameCell::GetColumn() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079449)

<a id="sym-1079457"></a>

## FPropertyTablePropertyNameCell::GetNode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 28 · function

```
TSharedPtr<class FPropertyNode> FPropertyTablePropertyNameCell::GetNode() const
```

AST · строки 28–28

```
28 Возвращает NULL
```

<a id="sym-1079458"></a>

## FPropertyTablePropertyNameCell::GetObject

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 30 · prototype

```
TWeakObjectPtr<UObject> FPropertyTablePropertyNameCell::GetObject() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079450)

<a id="sym-1079459"></a>

## FPropertyTablePropertyNameCell::GetRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 32 · prototype

```
TSharedRef<class IPropertyTableRow> FPropertyTablePropertyNameCell::GetRow() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079451)

<a id="sym-1079460"></a>

## FPropertyTablePropertyNameCell::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 34 · prototype

```
TSharedRef<class IPropertyTable> FPropertyTablePropertyNameCell::GetTable() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079447)

<a id="sym-1079461"></a>

## FPropertyTablePropertyNameCell::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 36 · prototype

```
FString FPropertyTablePropertyNameCell::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079445)

<a id="sym-1079462"></a>

## FPropertyTablePropertyNameCell::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 38 · prototype

```
FText FPropertyTablePropertyNameCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079446)

<a id="sym-1079463"></a>

## FPropertyTablePropertyNameCell::InEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 40 · function

```
bool FPropertyTablePropertyNameCell::InEditMode() const
```

AST · строки 40–40

```
40 Возвращает bInEditMode
```

<a id="sym-1079464"></a>

## FPropertyTablePropertyNameCell::IsReadOnly

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 42 · function

```
bool FPropertyTablePropertyNameCell::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1079465"></a>

## FPropertyTablePropertyNameCell::IsBound

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 44 · function

```
bool FPropertyTablePropertyNameCell::IsBound() const
```

AST · строки 44–44

```
44 Возвращает bIsBound
```

<a id="sym-1079466"></a>

## FPropertyTablePropertyNameCell::IsValid

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 46 · function

```
bool FPropertyTablePropertyNameCell::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1079467"></a>

## FPropertyTablePropertyNameCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 48 · prototype

```
FPropertyTablePropertyNameCell::DECLARE_DERIVED_EVENT(FPropertyTablePropertyNameCell,IPropertyTableCell::FEnteredEditModeEvent,FEnteredEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079468"></a>

## FPropertyTablePropertyNameCell::OnEnteredEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 49 · function

```
FEnteredEditModeEvent & FPropertyTablePropertyNameCell::OnEnteredEditMode()
```

Границы Ctags · строки 49–49

```
49 Возвращает EnteredEditModeEvent
```

<a id="sym-1079469"></a>

## FPropertyTablePropertyNameCell::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 51 · prototype

```
FPropertyTablePropertyNameCell::DECLARE_DERIVED_EVENT(FPropertyTablePropertyNameCell,IPropertyTableCell::FExitedEditModeEvent,FExitedEditModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079470"></a>

## FPropertyTablePropertyNameCell::OnExitedEditMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 52 · function

```
FExitedEditModeEvent & FPropertyTablePropertyNameCell::OnExitedEditMode()
```

Границы Ctags · строки 52–52

```
52 Возвращает ExitedEditModeEvent
```

<a id="sym-1079471"></a>

## FPropertyTablePropertyNameCell::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 54 · prototype

```
void FPropertyTablePropertyNameCell::Refresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079444)

<a id="sym-1079472"></a>

## FPropertyTablePropertyNameCell::SetValueFromString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameCell.h, строка 56 · function

```
void FPropertyTablePropertyNameCell::SetValueFromString(const FString & InString)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1079473"></a>

## FPropertyTablePropertyNameColumn::FPropertyTablePropertyNameColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 13 · function

```
FPropertyTablePropertyNameColumn::FPropertyTablePropertyNameColumn(const TSharedRef<IPropertyTable> & InTable)
```

AST · строки 13–21

```
14 Инициализирует — : bIsHidden( false ) , Cells() , DataSource( MakeShareable( new NoDataSource() ) ) , Table( InTable ) , Width( 2.0f )
19 Пустое тело функции.
```

<a id="sym-1079474"></a>

## FPropertyTablePropertyNameColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 24 · function

```
TSharedRef<class IPropertyTableCell> FPropertyTablePropertyNameColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 24–37

```
26 Объявляет — TSharedRef< IPropertyTableCell >* CellPtr = Cells.Find( Row );
28 Если ( CellPtr != NULL )
30   Возвращает *CellPtr
33 Объявляет — TSharedRef< IPropertyTableCell > Cell = MakeShareable( new FPropertyTableCell( SharedThis( this ), Row ) );
34 Вызывает Cells.Add( Row, Cell )
36 Возвращает Cell
```

<a id="sym-1079475"></a>

## FPropertyTablePropertyNameColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 40 · function

```
void FPropertyTablePropertyNameColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

AST с фрагментами · строки 40–87

```
42 Операция — struct FCompareRowByPropertyNameAscending { public: FCompareRowByPropertyNameAscending( const TSharedRef< FPropertyTablePropertyNameColumn >& Column ) : NameColumn( Column ) { } FORCEINLINE bool operator()( const TSharedRef< IPropertyTableRow >& Lhs, const TSharedRef< IPropertyTableRow >& Rhs ) const { return NameColumn->GetPropertyNameAsString( Lhs ) < NameColumn->GetPropertyNameAsString( Rhs ); } TSharedRef< FPropertyTablePropertyNameColumn > NameColumn; }
57 Операция — struct FCompareRowByPropertyNameDescending { public: FCompareRowByPropertyNameDescending( const TSharedRef< FPropertyTablePropertyNameColumn >& Column ) : Comparer( Column ) { } FORCEINLINE bool operator()( const TSharedRef< IPropertyTableRow >& Lhs, const TSharedRef< IPropertyTableRow >& Rhs ) const { return !Comparer( Lhs, Rhs ); } private: const FCompareRowByPropertyNameAscending Comparer; }
74 Если (PrimarySortMode == EColumnSortMode::None )
76   Завершает вызов без значения
79 Если (PrimarySortMode == EColumnSortMode::Ascending )
81   Вызывает Rows.Sort( FCompareRowByPropertyNameAscending( SharedThis( this ) ) )
83 Иначе
85   Вызывает Rows.Sort( FCompareRowByPropertyNameDescending( SharedThis( this ) ) )
```

<a id="sym-1079476"></a>

## FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameAscending::FCompareRowByPropertyNameAscending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 45 · function

```
FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameAscending::FCompareRowByPropertyNameAscending(const TSharedRef<FPropertyTablePropertyNameColumn> & Column)
```

AST · строки 45–47

```
46 Инициализирует — : NameColumn( Column )
47 Пустое тело функции.
```

<a id="sym-1079477"></a>

## FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameAscending::operator ()

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 49 · function

```
bool FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameAscending::operator ()(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 49–52

```
51 Возвращает NameColumn->GetPropertyNameAsString( Lhs ) < NameColumn->GetPropertyNameAsString( Rhs )
```

<a id="sym-1079478"></a>

## FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameDescending::FCompareRowByPropertyNameDescending

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 60 · function

```
FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameDescending::FCompareRowByPropertyNameDescending(const TSharedRef<FPropertyTablePropertyNameColumn> & Column)
```

AST · строки 60–62

```
61 Инициализирует — : Comparer( Column )
62 Пустое тело функции.
```

<a id="sym-1079479"></a>

## FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameDescending::operator ()

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 64 · function

```
bool FPropertyTablePropertyNameColumn::Sort::FCompareRowByPropertyNameDescending::operator ()(const TSharedRef<IPropertyTableRow> & Lhs,const TSharedRef<IPropertyTableRow> & Rhs) const
```

AST · строки 64–67

```
66 Возвращает !Comparer( Lhs, Rhs )
```

<a id="sym-1079480"></a>

## FPropertyTablePropertyNameColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 90 · function

```
TSharedPtr<struct FCompareRowByColumnBase> FPropertyTablePropertyNameColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 90–94

```
93 Возвращает nullptr
```

<a id="sym-1079481"></a>

## FPropertyTablePropertyNameColumn::GetPropertyNameAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.cpp, строка 96 · function

```
FString FPropertyTablePropertyNameColumn::GetPropertyNameAsString(const TSharedRef<IPropertyTableRow> & Row)
```

AST · строки 96–105

```
98 Объявляет — FString PropertyName;
99 Если ( Row->GetDataSource()->AsPropertyPath().IsValid() )
101   Объявляет — const TWeakFieldPtr< const FProperty > Property = Row->GetDataSource()->AsPropertyPath()->GetLeafMostProperty().Property;
102   Записывает в PropertyName значение UEditorEngine::GetFriendlyName( Property.Get() )
104 Возвращает PropertyName
```

<a id="sym-1079482"></a>

## FPropertyTablePropertyNameColumn::FPropertyTablePropertyNameColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 17 · prototype

```
FPropertyTablePropertyNameColumn::FPropertyTablePropertyNameColumn(const TSharedRef<IPropertyTable> & InTable)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079473)

<a id="sym-1079483"></a>

## FPropertyTablePropertyNameColumn::~FPropertyTablePropertyNameColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 19 · prototype

```
FPropertyTablePropertyNameColumn::~FPropertyTablePropertyNameColumn()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079484"></a>

## FPropertyTablePropertyNameColumn::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 23 · function

```
bool FPropertyTablePropertyNameColumn::CanSelectCells() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1079485"></a>

## FPropertyTablePropertyNameColumn::CanSortBy

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 25 · function

```
bool FPropertyTablePropertyNameColumn::CanSortBy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1079486"></a>

## FPropertyTablePropertyNameColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 27 · prototype

```
TSharedRef<class IPropertyTableCell> FPropertyTablePropertyNameColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079474)

<a id="sym-1079487"></a>

## FPropertyTablePropertyNameColumn::GetDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 29 · function

```
TSharedRef<IDataSource> FPropertyTablePropertyNameColumn::GetDataSource() const
```

AST · строки 29–29

```
29 Возвращает DataSource
```

<a id="sym-1079488"></a>

## FPropertyTablePropertyNameColumn::GetPartialPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 31 · function

```
TSharedRef<class FPropertyPath> FPropertyTablePropertyNameColumn::GetPartialPath() const
```

Возвращает результат FPropertyPath::CreateEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FPropertyPath::CreateEmpty()
```

<a id="sym-1079489"></a>

## FPropertyTablePropertyNameColumn::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 33 · function

```
FText FPropertyTablePropertyNameColumn::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами  "DisplayName", "Name" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает LOCTEXT( "DisplayName", "Name" )
```

<a id="sym-1079490"></a>

## FPropertyTablePropertyNameColumn::GetId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 35 · function

```
FName FPropertyTablePropertyNameColumn::GetId() const
```

AST · строки 35–35

```
35 Возвращает FName( TEXT("PropertyName") )
```

<a id="sym-1079491"></a>

## FPropertyTablePropertyNameColumn::GetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 37 · function

```
EPropertyTableColumnSizeMode::Type FPropertyTablePropertyNameColumn::GetSizeMode() const
```

AST · строки 37–37

```
37 Возвращает EPropertyTableColumnSizeMode::Fill
```

<a id="sym-1079492"></a>

## FPropertyTablePropertyNameColumn::SetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 39 · function

```
void FPropertyTablePropertyNameColumn::SetSizeMode(EPropertyTableColumnSizeMode::Type InSizeMode)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1079493"></a>

## FPropertyTablePropertyNameColumn::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 41 · function

```
TSharedRef<class IPropertyTable> FPropertyTablePropertyNameColumn::GetTable() const
```

AST · строки 41–41

```
41 Возвращает Table.Pin().ToSharedRef()
```

<a id="sym-1079494"></a>

## FPropertyTablePropertyNameColumn::GetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 43 · function

```
float FPropertyTablePropertyNameColumn::GetWidth() const
```

AST · строки 43–43

```
43 Возвращает Width
```

<a id="sym-1079495"></a>

## FPropertyTablePropertyNameColumn::IsFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 45 · function

```
bool FPropertyTablePropertyNameColumn::IsFrozen() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1079496"></a>

## FPropertyTablePropertyNameColumn::IsHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 47 · function

```
bool FPropertyTablePropertyNameColumn::IsHidden() const
```

AST · строки 47–47

```
47 Возвращает bIsHidden
```

<a id="sym-1079497"></a>

## FPropertyTablePropertyNameColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 49 · function

```
void FPropertyTablePropertyNameColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Передаёт управление Cells.Remove с аргументами  Row . Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Cells.Remove( Row )
```

<a id="sym-1079498"></a>

## FPropertyTablePropertyNameColumn::SetFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 54 · function

```
void FPropertyTablePropertyNameColumn::SetFrozen(bool InIsFrozen)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1079499"></a>

## FPropertyTablePropertyNameColumn::SetHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 56 · function

```
void FPropertyTablePropertyNameColumn::SetHidden(bool InIsHidden)
```

Выполняет присваивание bIsHidden из InIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в bIsHidden значение InIsHidden
```

<a id="sym-1079500"></a>

## FPropertyTablePropertyNameColumn::SetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 58 · function

```
void FPropertyTablePropertyNameColumn::SetWidth(float InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в Width значение InWidth
```

<a id="sym-1079501"></a>

## FPropertyTablePropertyNameColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 60 · prototype

```
void FPropertyTablePropertyNameColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079475)

<a id="sym-1079502"></a>

## FPropertyTablePropertyNameColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 62 · prototype

```
TSharedPtr<struct FCompareRowByColumnBase> FPropertyTablePropertyNameColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079480)

<a id="sym-1079503"></a>

## FPropertyTablePropertyNameColumn::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 64 · function

```
void FPropertyTablePropertyNameColumn::Tick()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1079504"></a>

## FPropertyTablePropertyNameColumn::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 66 · prototype

```
FPropertyTablePropertyNameColumn::DECLARE_DERIVED_EVENT(FPropertyTableColumn,IPropertyTableColumn::FFrozenStateChanged,FFrozenStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079505"></a>

## FPropertyTablePropertyNameColumn::OnFrozenStateChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 67 · function

```
FFrozenStateChanged * FPropertyTablePropertyNameColumn::OnFrozenStateChanged()
```

Применяет унарный оператор & к FrozenStateChanged и возвращает результат.

AST · строки 67–67

```
67 Возвращает &FrozenStateChanged
```

<a id="sym-1079506"></a>

## FPropertyTablePropertyNameColumn::GetPropertyNameAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTablePropertyNameColumn.h, строка 73 · prototype

```
FString FPropertyTablePropertyNameColumn::GetPropertyNameAsString(const TSharedRef<IPropertyTableRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079481)

<a id="sym-1079507"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 19 · function

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 19–26

```
20 Инициализирует — : DataSource( MakeShared<UObjectDataSource>( InObject ) ) , Table( InTable ) , Children() , PartialPath( FPropertyPath::CreateEmpty() )
25 Вызывает GenerateChildren()
```

<a id="sym-1079508"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 28 · function

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath)
```

AST · строки 28–35

```
29 Инициализирует — : DataSource( MakeShared<PropertyPathDataSource>( InPropertyPath ) ) , Table( InTable ) , Children() , PartialPath( FPropertyPath::CreateEmpty() )
34 Вызывает GenerateChildren()
```

<a id="sym-1079509"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 37 · function

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

AST · строки 37–44

```
38 Инициализирует — : DataSource( MakeShared<UObjectDataSource>( InObject ) ) , Table( InTable ) , Children() , PartialPath( InPartialPropertyPath )
43 Вызывает GenerateChildren()
```

<a id="sym-1079510"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 46 · function

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

AST · строки 46–53

```
47 Инициализирует — : DataSource( MakeShared<PropertyPathDataSource>( InPropertyPath ) ) , Table( InTable ) , Children() , PartialPath( InPartialPropertyPath )
52 Вызывает GenerateChildren()
```

<a id="sym-1079511"></a>

## FPropertyTableRow::HasChildren

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 55 · function

```
bool FPropertyTableRow::HasChildren() const
```

AST · строки 55–58

```
57 Возвращает Children.Num() > 0
```

<a id="sym-1079512"></a>

## FPropertyTableRow::GetChildRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 60 · function

```
void FPropertyTableRow::GetChildRows(TArray<TSharedRef<IPropertyTableRow>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами  Children . Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OutChildren.Append( Children )
```

<a id="sym-1079513"></a>

## FPropertyTableRow::GenerateChildren

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 65 · function

```
void FPropertyTableRow::GenerateChildren()
```

AST · строки 65–106

```
67 Если ( !DataSource->IsValid() || DataSource->AsPropertyPath().IsValid() )
69   Завершает вызов без значения
72 Объявляет — const TSharedRef< class IPropertyTable > TableRef = GetTable();
73 Объявляет — TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
74 Объявляет — TSharedRef< FObjectPropertyNode > ObjectNode = TableRef->GetObjectPropertyNode( Object );
75 Объявляет — TSharedRef< FPropertyPath > RootPath = TableRef->GetRootPath();
77 Объявляет — TSharedPtr< FPropertyNode > PropertyNode = FPropertyNode::FindPropertyNodeByPath( RootPath, ObjectNode );
79 Если ( !PropertyNode.IsValid() )
81   Завершает вызов без значения
84 Записывает в PropertyNode значение FPropertyNode::FindPropertyNodeByPath( PartialPath, PropertyNode.ToSharedRef() )
86 Если ( !PropertyNode.IsValid() )
88   Завершает вызов без значения
91 Объявляет — FProperty* Property = PropertyNode->GetProperty();
93 Если ( Property != NULL && Property->IsA( FArrayProperty::StaticClass() ) )
95   Цикл — for (int Index = 0; Index < PropertyNode->GetNumChildNodes(); Index++)
97     Объявляет — TSharedPtr< FPropertyNode > ChildNode = PropertyNode->GetChildNode( Index );
99     Объявляет — FPropertyInfo Extension;
100     Записывает в Extension.Property значение ChildNode->GetProperty()
101     Записывает в Extension.ArrayIndex значение ChildNode->GetArrayIndex()
103     Вызывает Children.Add( MakeShared<FPropertyTableRow>( TableRef, Object, RootPath->ExtendPath( Extension ) ) )
```

<a id="sym-1079514"></a>

## FPropertyTableRow::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 108 · function

```
TSharedRef<class IPropertyTable> FPropertyTableRow::GetTable() const
```

AST · строки 108–111

```
110 Возвращает Table.Pin().ToSharedRef()
```

<a id="sym-1079515"></a>

## FPropertyTableRow::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 113 · function

```
void FPropertyTableRow::Tick()
```

AST · строки 113–165

```
116 Если ( !HasChildren() && !DataSource->AsPropertyPath().IsValid() )
118   Объявляет — const TSharedRef< IPropertyTable > TableRef = GetTable();
119   Объявляет — const TWeakObjectPtr< UObject > Object = DataSource->AsUObject();
121   Если ( !Object.IsValid() )
123     Вызывает TableRef->RemoveRow( SharedThis( this ) )
125   Иначе
127     Объявляет — TSharedPtr< FPropertyNode > Node = TableRef->GetObjectPropertyNode( Object );
128     Если (!Node.IsValid())
130       Вызывает TableRef->RemoveRow( SharedThis( this ) )
131       Завершает вызов без значения
134     Записывает в Node значение FPropertyNode::FindPropertyNodeByPath( GetTable()->GetRootPath(), Node.ToSharedRef() )
135     Если ( !Node.IsValid() )
137       Вызывает TableRef->RemoveRow( SharedThis( this ) )
138       Завершает вызов без значения
141     Записывает в Node значение FPropertyNode::FindPropertyNodeByPath( GetPartialPath(), Node.ToSharedRef() )
143     Если ( !Node.IsValid() )
145       Вызывает TableRef->RemoveRow( SharedThis( this ) )
146       Завершает вызов без значения
149     Объявляет — EPropertyDataValidationResult Result = Node->EnsureDataIsValid();
151     Если ( Result == EPropertyDataValidationResult::ObjectInvalid )
153       Вызывает TableRef->RemoveRow( SharedThis( this ) )
155     Иначе
155       Если ( Result == EPropertyDataValidationResult::ArraySizeChanged )
157         Вызывает TableRef->RequestRefresh()
159       Иначе
159         Если ( Result != EPropertyDataValidationResult::DataValid )
161           Вызывает Refresh()
```

<a id="sym-1079516"></a>

## FPropertyTableRow::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.cpp, строка 167 · function

```
void FPropertyTableRow::Refresh()
```

AST · строки 167–179

```
169 Объявляет — const TSharedRef< IPropertyTable > TableRef = GetTable();
170 Объявляет — const TSharedRef< IPropertyTableRow > SelfRef = SharedThis( this );
171 Цикл — for( auto ColumnIter = TableRef->GetColumns().CreateConstIterator(); ColumnIter; ++ColumnIter )
173   Объявляет — const TSharedRef< IPropertyTableColumn >& CurrentColumn = *ColumnIter;
175   Вызывает CurrentColumn->GetCell( SelfRef )->Refresh()
178 Вызывает Refreshed.Broadcast()
```

<a id="sym-1079517"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 17 · prototype

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079507)

<a id="sym-1079518"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 19 · prototype

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079508)

<a id="sym-1079519"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 21 · prototype

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TWeakObjectPtr<UObject> & InObject,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079509)

<a id="sym-1079520"></a>

## FPropertyTableRow::FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 23 · prototype

```
FPropertyTableRow::FPropertyTableRow(const TSharedRef<class IPropertyTable> & InTable,const TSharedRef<FPropertyPath> & InPropertyPath,const TSharedRef<FPropertyPath> & InPartialPropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079510)

<a id="sym-1079521"></a>

## FPropertyTableRow::~FPropertyTableRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 25 · prototype

```
FPropertyTableRow::~FPropertyTableRow()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079522"></a>

## FPropertyTableRow::GetDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 27 · function

```
TSharedRef<class IDataSource> FPropertyTableRow::GetDataSource() const
```

AST · строки 27–27

```
27 Возвращает DataSource
```

<a id="sym-1079523"></a>

## FPropertyTableRow::HasChildren

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 29 · prototype

```
bool FPropertyTableRow::HasChildren() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079511)

<a id="sym-1079524"></a>

## FPropertyTableRow::GetChildRows

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 31 · prototype

```
void FPropertyTableRow::GetChildRows(TArray<TSharedRef<class IPropertyTableRow>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079512)

<a id="sym-1079525"></a>

## FPropertyTableRow::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 33 · prototype

```
TSharedRef<class IPropertyTable> FPropertyTableRow::GetTable() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079514)

<a id="sym-1079526"></a>

## FPropertyTableRow::HasCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 35 · function

```
bool FPropertyTableRow::HasCells() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1079527"></a>

## FPropertyTableRow::GetPartialPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 37 · function

```
TSharedRef<class FPropertyPath> FPropertyTableRow::GetPartialPath() const
```

AST · строки 37–37

```
37 Возвращает PartialPath
```

<a id="sym-1079528"></a>

## FPropertyTableRow::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 39 · prototype

```
void FPropertyTableRow::Tick()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079515)

<a id="sym-1079529"></a>

## FPropertyTableRow::Refresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 41 · prototype

```
void FPropertyTableRow::Refresh()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079516)

<a id="sym-1079530"></a>

## FPropertyTableRow::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 43 · prototype

```
FPropertyTableRow::DECLARE_DERIVED_EVENT(FPropertyTableRow,IPropertyTableRow::FRefreshed,FRefreshed)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079531"></a>

## FPropertyTableRow::OnRefresh

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 44 · function

```
FRefreshed * FPropertyTableRow::OnRefresh()
```

Применяет унарный оператор & к Refreshed и возвращает результат.

AST · строки 44–44

```
44 Возвращает &Refreshed
```

<a id="sym-1079532"></a>

## FPropertyTableRow::GenerateChildren

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRow.h, строка 49 · prototype

```
void FPropertyTableRow::GenerateChildren()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079513)

<a id="sym-1079533"></a>

## FPropertyTableRowHeaderColumn::FPropertyTableRowHeaderColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 18 · function

```
FPropertyTableRowHeaderColumn::FPropertyTableRowHeaderColumn(const TSharedRef<IPropertyTable> & InTable)
```

AST · строки 18–25

```
19 Инициализирует — : Table( InTable ) , Cells() , bIsHidden( false ) , DataSource( MakeShareable( new NoDataSource() ) )
23 Пустое тело функции.
```

<a id="sym-1079534"></a>

## FPropertyTableRowHeaderColumn::~FPropertyTableRowHeaderColumn

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 27 · prototype

```
FPropertyTableRowHeaderColumn::~FPropertyTableRowHeaderColumn()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079535"></a>

## FPropertyTableRowHeaderColumn::GetId

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 29 · function

```
FName FPropertyTableRowHeaderColumn::GetId() const
```

AST · строки 29–29

```
29 Возвращает FName( TEXT("RowHeader") )
```

<a id="sym-1079536"></a>

## FPropertyTableRowHeaderColumn::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 30 · function

```
FText FPropertyTableRowHeaderColumn::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FText::GetEmpty()
```

<a id="sym-1079537"></a>

## FPropertyTableRowHeaderColumn::GetDataSource

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 31 · function

```
TSharedRef<IDataSource> FPropertyTableRowHeaderColumn::GetDataSource() const
```

AST · строки 31–31

```
31 Возвращает MakeShareable( new PropertyPathDataSource( FPropertyPath::CreateEmpty() ) )
```

<a id="sym-1079538"></a>

## FPropertyTableRowHeaderColumn::GetPartialPath

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 32 · function

```
TSharedRef<class FPropertyPath> FPropertyTableRowHeaderColumn::GetPartialPath() const
```

Возвращает результат FPropertyPath::CreateEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FPropertyPath::CreateEmpty()
```

<a id="sym-1079539"></a>

## FPropertyTableRowHeaderColumn::GetCell

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 34 · function

```
TSharedRef<class IPropertyTableCell> FPropertyTableRowHeaderColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

AST · строки 34–48

```
37 Объявляет — TSharedRef< IPropertyTableCell >* CellPtr = Cells.Find( Row );
39 Если ( CellPtr != NULL )
41   Возвращает *CellPtr
44 Объявляет — TSharedRef< IPropertyTableCell > Cell = MakeShareable( new FPropertyTableCell( SharedThis( this ), Row ) );
45 Вызывает Cells.Add( Row, Cell )
47 Возвращает Cell
```

<a id="sym-1079540"></a>

## FPropertyTableRowHeaderColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 50 · function

```
void FPropertyTableRowHeaderColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Передаёт управление Cells.Remove с аргументами  Row . Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Cells.Remove( Row )
```

<a id="sym-1079541"></a>

## FPropertyTableRowHeaderColumn::GetTable

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 55 · function

```
TSharedRef<class IPropertyTable> FPropertyTableRowHeaderColumn::GetTable() const
```

AST · строки 55–55

```
55 Возвращает Table.Pin().ToSharedRef()
```

<a id="sym-1079542"></a>

## FPropertyTableRowHeaderColumn::CanSelectCells

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 57 · function

```
bool FPropertyTableRowHeaderColumn::CanSelectCells() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1079543"></a>

## FPropertyTableRowHeaderColumn::GetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 59 · function

```
EPropertyTableColumnSizeMode::Type FPropertyTableRowHeaderColumn::GetSizeMode() const
```

AST · строки 59–59

```
59 Возвращает EPropertyTableColumnSizeMode::Fixed
```

<a id="sym-1079544"></a>

## FPropertyTableRowHeaderColumn::SetSizeMode

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 61 · function

```
void FPropertyTableRowHeaderColumn::SetSizeMode(EPropertyTableColumnSizeMode::Type InSizeMode)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1079545"></a>

## FPropertyTableRowHeaderColumn::GetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 63 · function

```
float FPropertyTableRowHeaderColumn::GetWidth() const
```

AST · строки 63–63

```
63 Возвращает 24.0f
```

<a id="sym-1079546"></a>

## FPropertyTableRowHeaderColumn::SetWidth

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 65 · function

```
void FPropertyTableRowHeaderColumn::SetWidth(float InWidth)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1079547"></a>

## FPropertyTableRowHeaderColumn::IsHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 67 · function

```
bool FPropertyTableRowHeaderColumn::IsHidden() const
```

AST · строки 67–67

```
67 Возвращает bIsHidden
```

<a id="sym-1079548"></a>

## FPropertyTableRowHeaderColumn::SetHidden

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 69 · function

```
void FPropertyTableRowHeaderColumn::SetHidden(bool InIsHidden)
```

Выполняет присваивание bIsHidden из InIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bIsHidden значение InIsHidden
```

<a id="sym-1079549"></a>

## FPropertyTableRowHeaderColumn::IsFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 71 · function

```
bool FPropertyTableRowHeaderColumn::IsFrozen() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1079550"></a>

## FPropertyTableRowHeaderColumn::SetFrozen

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 73 · function

```
void FPropertyTableRowHeaderColumn::SetFrozen(bool InIsFrozen)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1079551"></a>

## FPropertyTableRowHeaderColumn::CanSortBy

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 75 · function

```
bool FPropertyTableRowHeaderColumn::CanSortBy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1079552"></a>

## FPropertyTableRowHeaderColumn::Sort

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 77 · function

```
void FPropertyTableRowHeaderColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1079553"></a>

## FPropertyTableRowHeaderColumn::GetPropertySorter

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 79 · function

```
TSharedPtr<struct FCompareRowByColumnBase> FPropertyTableRowHeaderColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-1079554"></a>

## FPropertyTableRowHeaderColumn::Tick

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 81 · function

```
void FPropertyTableRowHeaderColumn::Tick()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1079555"></a>

## FPropertyTableRowHeaderColumn::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 83 · prototype

```
FPropertyTableRowHeaderColumn::DECLARE_DERIVED_EVENT(FPropertyTableColumn,IPropertyTableColumn::FFrozenStateChanged,FFrozenStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1079556"></a>

## FPropertyTableRowHeaderColumn::OnFrozenStateChanged

Source/Editor/PropertyEditor/Private/Presentation/PropertyTable/PropertyTableRowHeaderColumn.h, строка 84 · function

```
FFrozenStateChanged * FPropertyTableRowHeaderColumn::OnFrozenStateChanged()
```

Применяет унарный оператор & к FrozenStateChanged и возвращает результат.

AST · строки 84–84

```
84 Возвращает &FrozenStateChanged
```

<a id="sym-1079557"></a>

## FPropertyChangeListener::SetObject

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 8 · function

```
void FPropertyChangeListener::SetObject(UObject & Object,const FPropertyListenerSettings & InPropertyListenerSettings)
```

AST · строки 8–34

```
10 Записывает в PropertyListenerSettings значение InPropertyListenerSettings
12 Объявляет — bool bInitNode = false;
13 Если ( !RootPropertyNode.IsValid() )
15   Записывает в RootPropertyNode значение MakeShareable( new FObjectPropertyNode )
19 Вызывает RootPropertyNode->AddObject( &Object )
21 Объявляет — FPropertyNodeInitParams InitParams;
22 Записывает в InitParams.ParentNode значение NULL
23 Записывает в InitParams.Property значение NULL
24 Записывает в InitParams.ArrayOffset значение 0
25 Записывает в InitParams.ArrayIndex значение INDEX_NONE
26 Записывает в InitParams.bAllowChildren значение true
27 Записывает в InitParams.bForceHiddenPropertyVisibility значение false
28 Записывает в InitParams.bCreateCategoryNodes значение false
30 Вызывает RootPropertyNode->InitNode( InitParams )
32 Объявляет — TSharedRef<FPropertyNode> Start = RootPropertyNode.ToSharedRef();
33 Вызывает CreatePropertyCaches( Start, &Object )
```

<a id="sym-1079558"></a>

## FValueCache::FValueCache

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 43 · function

```
FValueCache::FValueCache(TSharedRef<FPropertyNode> InPropertyNode,UObject * InOwnerObject)
```

AST · строки 43–49

```
44 Инициализирует — : PropertyNode( InPropertyNode ) , OwnerObject( InOwnerObject )
47 Вызывает check(InPropertyNode->GetProperty())
48 Вызывает check(InOwnerObject)
```

<a id="sym-1079559"></a>

## FValueCache::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 54 · function

```
TSharedPtr<FPropertyNode> FValueCache::GetPropertyNode() const
```

Возвращает результат PropertyNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает PropertyNode.Pin()
```

<a id="sym-1079560"></a>

## FValueCache::CacheValue

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 59 · function

```
void FValueCache::CacheValue()
```

AST · строки 59–91

```
61 Вызывает Data.Reset()
63 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePtr = PropertyNode.Pin();
64 Если (FProperty* Property = PropertyNodePtr ? PropertyNodePtr->GetProperty() : nullptr)
66   Объявляет — FPropertyValueAddresses PropertyValueAddresses = GetPropertyValueAddresses();
67   Если ( PropertyValueAddresses.Address == nullptr )
70     Завершает вызов без значения
74   Вызывает check( !Property->IsA( FArrayProperty::StaticClass() ) )
75   Вызывает check( !Property->IsA( FSetProperty::StaticClass() ) )
76   Вызывает check( !Property->IsA( FMapProperty::StaticClass() ) )
78   Если (PropertyNodePtr->GetArrayIndex() == INDEX_NONE && Property->ArrayDim > 1 )
81     Вызывает Data.AddZeroed( Property->ArrayDim * Property->GetElementSize() )
82     Вызывает Property->CopyCompleteValue( Data.GetData(), PropertyValueAddresses.Address)
84   Иначе
87     Вызывает Data.AddZeroed( Property->GetElementSize() )
88     Вызывает Property->CopySingleValue( Data.GetData(), PropertyValueAddresses.Address )
```

<a id="sym-1079561"></a>

## FValueCache::ScanForChanges

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 99 · function

```
bool FValueCache::ScanForChanges(bool bRecacheNewValues)
```

AST · строки 99–164

```
101 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePtr = PropertyNode.Pin();
102 Если (FProperty* Property = PropertyNodePtr ? PropertyNodePtr->GetProperty() : nullptr)
104   Объявляет — FPropertyValueAddresses PropertyValueAddresses = GetPropertyValueAddresses();
106   Объявляет — bool bPropertyValid = true;
107   Объявляет — bool bChanged = false;
109   Если (PropertyValueAddresses.BaseAddress != nullptr && PropertyValueAddresses.Address != nullptr)
111     Объявляет — FArrayProperty* OuterArrayProperty = Property->GetOwner<FArrayProperty>();
112     Объявляет — FSetProperty* OuterSetProperty = Property->GetOwner<FSetProperty>();
113     Объявляет — FMapProperty* OuterMapProperty = Property->GetOwner<FMapProperty>();
115     Если (OuterArrayProperty != NULL)
118       Объявляет — FScriptArrayHelper ArrayHelper(OuterArrayProperty, PropertyValueAddresses.BaseAddress);
119       Если (PropertyNodePtr->GetArrayIndex() >= ArrayHelper.Num())
121         Записывает в bPropertyValid значение false
124     Иначе
124       Если (OuterSetProperty != NULL)
126         Объявляет — FScriptSetHelper SetHelper(OuterSetProperty, PropertyValueAddresses.BaseAddress);
128         Объявляет — bool bIsValidIndex = PropertyNodePtr->GetArrayIndex() >= 0 && PropertyNodePtr->GetArrayIndex() < SetHelper.Num();
129         Если (!bIsValidIndex)
131           Записывает в bPropertyValid значение false
134       Иначе
134         Если (OuterMapProperty != NULL)
136           Объявляет — FScriptMapHelper MapHelper(OuterMapProperty, PropertyValueAddresses.BaseAddress);
138           Объявляет — bool bIsValidIndex = PropertyNodePtr->GetArrayIndex() >= 0 && PropertyNodePtr->GetArrayIndex() < MapHelper.Num();
139           Если (!bIsValidIndex)
141             Записывает в bPropertyValid значение false
145   Иначе
147     Записывает в bPropertyValid значение false
150   Если (bPropertyValid)
153     Записывает в bChanged значение !Data.IsEmpty() && !Property->Identical(PropertyValueAddresses.Address, Data.GetData())
154     Если (bRecacheNewValues)
156       Вызывает CacheValue()
160   Возвращает bChanged
163 Возвращает false
```

<a id="sym-1079562"></a>

## FValueCache::GetPropertyValueAddresses

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 184 · function

```
FPropertyValueAddresses FValueCache::GetPropertyValueAddresses()
```

AST · строки 184–209

```
188 Объявляет — UObject* OwnerObjectPtr = OwnerObject.Get();
189 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePtr = PropertyNode.Pin();
190 Если (FProperty* Property = (OwnerObjectPtr && PropertyNodePtr) ? PropertyNodePtr->GetProperty() : nullptr)
192   Объявляет — FPropertyNode* ParentNode = PropertyNodePtr->GetParentNode();
193   Объявляет — FArrayProperty* OuterArrayProp = Property->GetOwner<FArrayProperty>();
194   Объявляет — FSetProperty* OuterSetProp = Property->GetOwner<FSetProperty>();
195   Объявляет — FMapProperty* OuterMapProp = Property->GetOwner<FMapProperty>();
197   Объявляет — FPropertyValueAddresses ValueAddresses;
199   Записывает в ValueAddresses.BaseAddress значение (OuterArrayProp == nullptr && OuterSetProp == nullptr && OuterMapProp == nullptr) ? PropertyNodePtr->GetValueBaseAddressFromObject(OwnerObjectPtr) : (ParentNode ? ParentNode->GetValueBaseAddressFromObject(OwnerObjectPtr) : nullptr)
203   Записывает в ValueAddresses.Address значение PropertyNodePtr->GetValueAddressFromObject(OwnerObjectPtr)
205   Возвращает ValueAddresses
208 Возвращает FPropertyValueAddresses()
```

<a id="sym-1079563"></a>

## FPropertyChangeListener::ScanForChanges

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 227 · function

```
bool FPropertyChangeListener::ScanForChanges(bool bRecacheNewValues)
```

AST · строки 227–273

```
229 Объявляет — bool bChangesFound = false;
232 Цикл — for( int32 ValueIndex = 0; ValueIndex < CachedValues.Num(); ++ValueIndex )
234   Объявляет — FValueCache& ValueCache = *CachedValues[ValueIndex];
236   Объявляет — bool bChanged = ValueCache.ScanForChanges( bRecacheNewValues );
237   Если ( bChanged )
240     Вызывает UE_LOGF( LogPropertyNode, Verbose, "Property changed: %ls", *ValueCache.GetPropertyNode()->GetProperty()->GetName() )
241     Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ValueCache.GetPropertyNode();
244     Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindRootObjectItemParent();
247     Объявляет — TArray<UObject*> ObjectsThatChanged;
248     Если (ObjectNode)
250       Вызывает ObjectNode->PurgeKilledObjects()
252       Цикл — for (auto It = ObjectNode->ObjectConstIterator(); It; ++It)
254         Объявляет — UObject* Obj = It->Get();
255         Если (ensure(Obj != nullptr))
257           Вызывает ObjectsThatChanged.Add(Obj)
262     Если ( ObjectsThatChanged.Num() > 0 )
264       Записывает в bChangesFound значение true
265       Объявляет — TSharedPtr<IPropertyHandle> Handle = PropertyEditorHelpers::GetPropertyHandle( PropertyNode.ToSharedRef(), NULL, NULL );
266       Вызывает OnPropertyChangedDelegate.Broadcast( ObjectsThatChanged, *Handle )
272 Возвращает bChangesFound
```

<a id="sym-1079564"></a>

## FPropertyChangeListener::TriggerAllPropertiesChangedDelegate

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 275 · function

```
void FPropertyChangeListener::TriggerAllPropertiesChangedDelegate()
```

AST · строки 275–309

```
278 Цикл — for( int32 ValueIndex = 0; ValueIndex < CachedValues.Num(); ++ValueIndex )
280   Объявляет — FValueCache& ValueCache = *CachedValues[ValueIndex];
282   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ValueCache.GetPropertyNode();
285   Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindRootObjectItemParent();
288   Объявляет — TArray<UObject*> ObjectsThatChanged;
289   Если (ObjectNode)
291     Вызывает ObjectNode->PurgeKilledObjects()
293     Цикл — for (auto It = ObjectNode->ObjectConstIterator(); It; ++It)
295       Объявляет — UObject* Obj = It->Get();
296       Если (ensure(Obj != nullptr))
298         Вызывает ObjectsThatChanged.Add(Obj)
303   Если ( ObjectsThatChanged.Num() > 0 )
305     Объявляет — TSharedPtr<IPropertyHandle> Handle = PropertyEditorHelpers::GetPropertyHandle( PropertyNode.ToSharedRef(), NULL, NULL );
306     Вызывает OnPropertyChangedDelegate.Broadcast( ObjectsThatChanged, *Handle )
```

<a id="sym-1079565"></a>

## FPropertyChangeListener::CreatePropertyCaches

Source/Editor/PropertyEditor/Private/PropertyChangeListener.cpp, строка 311 · function

```
void FPropertyChangeListener::CreatePropertyCaches(TSharedRef<FPropertyNode> & PropertyNode,UObject * ParentObject)
```

AST · строки 311–353

```
313 Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->AsObjectNode();
314 Объявляет — FProperty* Property = PropertyNode->GetProperty();
316 Объявляет — bool bIsBuiltInStructProp = PropertyEditorHelpers::IsBuiltInStructProperty( Property );
318 Если ( PropertyNode->AsItemPropertyNode() && Property )
321   Объявляет — bool bValidProperty = ( !PropertyListenerSettings.bIgnoreObjectProperties || !Property->IsA( FObjectPropertyBase::StaticClass() ) );
323   Обновляет bValidProperty операцией &= с ( !PropertyListenerSettings.bIgnoreArrayProperties || ! ( Property->IsA(FArrayProperty::StaticClass()) || Property->IsA(FSetProperty::StaticClass()) || Property->IsA(FMapProperty::StaticClass()) ) )
325   Обновляет bValidProperty операцией &= с ( PropertyListenerSettings.RequiredPropertyFlags == 0 || Property->HasAllPropertyFlags( PropertyListenerSettings.RequiredPropertyFlags ) )
327   Обновляет bValidProperty операцией &= с (PropertyListenerSettings.DisallowedPropertyFlags == 0 || !Property->HasAnyPropertyFlags( PropertyListenerSettings.DisallowedPropertyFlags ) )
329   Обновляет bValidProperty операцией &= с ( bIsBuiltInStructProp || !Property->IsA( FStructProperty::StaticClass() ) )
332   Если ( bValidProperty && ParentObject )
334     Объявляет — TSharedPtr<FValueCache> ValueCache( new FValueCache( PropertyNode, ParentObject ) );
335     Вызывает ValueCache->CacheValue()
336     Вызывает CachedValues.Add( ValueCache )
341 Если ( !bIsBuiltInStructProp )
344   Объявляет — UObject* NewParent = ObjectNode ? (ObjectNode->GetNumObjects() > 0 ? ObjectNode->GetUObject(0) : nullptr) : ParentObject;
347   Цикл — for( int32 ChildIndex = 0; ChildIndex < PropertyNode->GetNumChildNodes(); ++ChildIndex )
349     Объявляет — TSharedRef<FPropertyNode> ChildNode = PropertyNode->GetChildNode( ChildIndex ).ToSharedRef();
350     Вызывает CreatePropertyCaches( ChildNode, NewParent )
```

<a id="sym-1079566"></a>

## FPropertyChangeListener::~FPropertyChangeListener

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 18 · prototype

```
FPropertyChangeListener::~FPropertyChangeListener()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1079567"></a>

## FPropertyChangeListener::SetObject

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 20 · prototype

```
void FPropertyChangeListener::SetObject(UObject & Object,const FPropertyListenerSettings & InPropertyListenerSettings)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079557)

Комментарий исходника

```
IPropertyChangeListener interface
```

<a id="sym-1079568"></a>

## FPropertyChangeListener::ScanForChanges

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 21 · prototype

```
bool FPropertyChangeListener::ScanForChanges(bool bRecacheNewValues=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079563)

<a id="sym-1079569"></a>

## FPropertyChangeListener::TriggerAllPropertiesChangedDelegate

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 22 · prototype

```
void FPropertyChangeListener::TriggerAllPropertiesChangedDelegate()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079564)

<a id="sym-1079570"></a>

## FPropertyChangeListener::GetOnPropertyChangedDelegate

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 23 · function

```
FOnPropertyChanged & FPropertyChangeListener::GetOnPropertyChangedDelegate()
```

Границы Ctags · строки 23–23

```
23 Возвращает OnPropertyChangedDelegate
```

<a id="sym-1079571"></a>

## FPropertyChangeListener::CreatePropertyCaches

Source/Editor/PropertyEditor/Private/PropertyChangeListener.h, строка 31 · prototype

```
void FPropertyChangeListener::CreatePropertyCaches(TSharedRef<FPropertyNode> & PropertyNode,UObject * ParentObject)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079565)

Комментарий исходника

```
Recursively creates a property value cache for each property node in the tree starting with the passed in property node

@param PropertyNode	The starting propertynode
@param ParentObject	The current parent object to the property in the property node
```

<a id="sym-1079572"></a>

## PropertyCustomizationHelpers::SPropertyEditorButton::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 57 · function

```
PropertyCustomizationHelpers::SPropertyEditorButton::SLATE_BEGIN_ARGS(SPropertyEditorButton)
```

AST · строки 57–61

```
58 Инициализирует — : _Text( ) , _Image( FAppStyle::GetBrush("Default") ) , _IsFocusable( true )
61 Пустое тело функции.
```

<a id="sym-1079573"></a>

## PropertyCustomizationHelpers::SPropertyEditorButton::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 62 · function

```
PropertyCustomizationHelpers::SPropertyEditorButton::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 62–95

```
72 Записывает в OnClickAction значение InArgs._OnClickAction
74 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(InArgs._Text) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked( this, &SPropertyEditorButton::OnClick ) .ContentPadding(0.0f) .IsFocusable(InArgs._IsFocusable) [ SNew( SImage ) .Image( InArgs._Image ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-1079574"></a>

## PropertyCustomizationHelpers::SPropertyEditorButton::OnClick

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 99 · function

```
FReply PropertyCustomizationHelpers::SPropertyEditorButton::OnClick()
```

AST · строки 99–103

```
101 Вызывает OnClickAction.ExecuteIfBound()
102 Возвращает FReply::Handled()
```

<a id="sym-1079575"></a>

## PropertyCustomizationHelpers::MakeCustomButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 108 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeCustomButton(const FSlateBrush * IconBrush,FSimpleDelegate OnClicked,TAttribute<FText> ToolTipText,TAttribute<bool> IsEnabled,TAttribute<EVisibility> IsVisible)
```

AST · строки 108–119

```
111 Возвращает SNew(SPropertyEditorButton) .Text(ToolTipText) .Image(IconBrush) .OnClickAction(OnClicked) .IsEnabled(IsEnabled) .Visibility(IsVisible) .IsFocusable(false)
```

<a id="sym-1079576"></a>

## PropertyCustomizationHelpers::MakeResetButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 121 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeResetButton(FSimpleDelegate OnResetClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 121–131

```
123 Возвращает SNew(SPropertyEditorButton) .Text(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("ResetButtonToolTipText", "Reset Element to Default Value") : OptionalToolTipText) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .OnClickAction(OnResetClicked) .IsEnabled(IsEnabled) .Visibility(IsEnabled.Get() ? EVisibility::Visible : EVisibility::Collapsed) .IsFocusable(false)
```

<a id="sym-1079577"></a>

## PropertyCustomizationHelpers::MakeAddButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 134 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate OnAddClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 134–143

```
136 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "AddButtonToolTipText", "Add Element") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.PlusCircle") ) .OnClickAction( OnAddClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079578"></a>

## PropertyCustomizationHelpers::MakeRemoveButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 145 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeRemoveButton(FSimpleDelegate OnRemoveClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 145–154

```
147 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "RemoveButtonToolTipText", "Remove Element") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.Minus") ) .OnClickAction( OnRemoveClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079579"></a>

## PropertyCustomizationHelpers::MakeEditButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 156 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditButton(FSimpleDelegate OnEditClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 156–165

```
158 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "EditButtonToolTipText", "Edit Element") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.Edit") ) .OnClickAction( OnEditClicked ) .IsEnabled( IsEnabled ) .IsFocusable( false )
```

<a id="sym-1079580"></a>

## PropertyCustomizationHelpers::MakeEmptyButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 167 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEmptyButton(FSimpleDelegate OnEmptyClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 167–176

```
169 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "EmptyButtonToolTipText", "Remove All Elements") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.Delete") ) .OnClickAction( OnEmptyClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079581"></a>

## PropertyCustomizationHelpers::MakeUseSelectedButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 178 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate OnUseSelectedClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled,const bool IsActor)
```

AST · строки 178–191

```
180 Возвращает SNew( SPropertyEditorButton ) .Text( !OptionalToolTipText.Get().IsEmpty() ? OptionalToolTipText : IsActor ? LOCTEXT( "UseActorButtonToolTipText", "Use Selected Actor from the Level Editor") : LOCTEXT( "UseButtonToolTipText", "Use Selected Asset from Content Browser") ) .Image( FAppStyle::GetBrush("Icons.Use") ) .OnClickAction( OnUseSelectedClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079582"></a>

## PropertyCustomizationHelpers::MakeDeleteButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 193 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate OnDeleteClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 193–202

```
195 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "DeleteButtonToolTipText", "Delete") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.Delete") ) .OnClickAction( OnDeleteClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079583"></a>

## PropertyCustomizationHelpers::MakeClearButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 204 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate OnClearClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 204–213

```
206 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "ClearButtonToolTipText", "Clear") : OptionalToolTipText ) .Image(FAppStyle::Get().GetBrush("Icons.X")) .OnClickAction( OnClearClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079584"></a>

## PropertyCustomizationHelpers::MakeSetOptionalButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 215 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSetOptionalButton(FOnSetOptional OnSetOptional,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 215–234

```
218 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .IsEnabled(IsEnabled) .ToolTipText(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("SetOptionalButtonToolTipText", "Set Optional to default value.") : OptionalToolTipText) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked_Lambda([OnSetOptional](){ OnSetOptional.ExecuteIfBound(nullptr, nullptr); return FReply::Handled(); }) .Text(LOCTEXT("SetButtonText", "Set to Value")) .ContentPadding(0.0f) .IsFocusable(false) ]
```

<a id="sym-1079585"></a>

## PropertyCustomizationHelpers::MakeSetOptionalButton::__anond027a7220102

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 226 · function

```
PropertyCustomizationHelpers::MakeSetOptionalButton::__anond027a7220102()
```

Лямбда AST · строки 226–229

```
226 Захват лямбды — [OnSetOptional]
227 Вызывает OnSetOptional.ExecuteIfBound(nullptr, nullptr)
228 Возвращает FReply::Handled()
```

<a id="sym-1079586"></a>

## PropertyCustomizationHelpers::MakePickOptionalButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 236 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePickOptionalButton(FOnSetOptional OnSetOptional,FSimpleDelegate OnClearOptional,const TSharedRef<FPropertyNode> & PropertyNode,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 236–295

```
238 Объявляет — const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(PropertyNode->GetProperty());
239 Объявляет — const FProperty* ValueProperty = OptionalProperty->GetValueProperty();
241 Объявляет — const UClass* MetaClass = UObject::StaticClass();
242 Объявляет — const UClass* RequiredInterface = nullptr;
243 Объявляет — const UClass* SelectedClass = nullptr;
245 Если (const FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(ValueProperty))
247   Записывает в RequiredInterface значение InterfaceProperty->InterfaceClass
249 Иначе
249   Если (ValueProperty->IsA(FClassProperty::StaticClass()) || ValueProperty->IsA(FSoftClassProperty::StaticClass()))
251     Записывает в MetaClass значение ValueProperty->IsA(FClassProperty::StaticClass()) ? CastFieldChecked<FClassProperty>(ValueProperty)->MetaClass : CastFieldChecked<FSoftClassProperty>(ValueProperty)->MetaClass
254     Записывает в RequiredInterface значение ValueProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"))
256   Иначе
256     Если (ValueProperty->IsA(FObjectProperty::StaticClass()) || ValueProperty->IsA(FSoftObjectProperty::StaticClass()))
258       Записывает в MetaClass значение ValueProperty->IsA(FObjectProperty::StaticClass()) ? CastFieldChecked<FObjectProperty>(ValueProperty)->PropertyClass : CastFieldChecked<FSoftObjectProperty>(ValueProperty)->PropertyClass
263       Записывает в RequiredInterface значение ValueProperty->GetOwnerProperty()->GetClassMetaData(TEXT("ObjectMustImplement"))
266 Объявляет — TWeakPtr<FPropertyNode> WeakPropertyNode = PropertyNode;
268 Объявляет — uint8* ValueAddress = nullptr;
269 Объявляет — const bool bMultipleValues = PropertyNode->GetSingleReadAddress(ValueAddress) == FPropertyAccess::MultipleValues;
271 Возвращает SNew(SPropertyEditorClass) .MetaClass(MetaClass) .RequiredInterface(RequiredInterface) .AllowAbstract(false) .AllowNone(bMultipleValues) // selecting `None` is how we clear multiple-values .ShowTree(false) .SelectedClass(SelectedClass) .IsEnabled(IsEnabled) .ToolTipText(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("PickOptionalButtonToolTipText", "Pick a value to set this Optional to.") : OptionalToolTipText) .OnSetClass_Lambda([OnSetOptional, OnClearOptional, WeakPropertyNode] (const UClass* SelectedClass){ if (WeakPropertyNode.IsValid()) { if (SelectedClass) { OnSetOptional.ExecuteIfBound(nullptr, SelectedClass); } else { OnClearOptional.ExecuteIfBound(); } } }) .InvalidObjectDisplayText("Set to Value") .bIsMultiOptionalSetter(true)
```

<a id="sym-1079587"></a>

## PropertyCustomizationHelpers::MakePickOptionalButton::__anond027a7220202

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 280 · function

```
PropertyCustomizationHelpers::MakePickOptionalButton::__anond027a7220202(const UClass* SelectedClass)
```

Лямбда AST · строки 280–292

```
280 Захват лямбды — [OnSetOptional, OnClearOptional, WeakPropertyNode]
281 Если (WeakPropertyNode.IsValid())
283   Если (SelectedClass)
285     Вызывает OnSetOptional.ExecuteIfBound(nullptr, SelectedClass)
287   Иначе
289     Вызывает OnClearOptional.ExecuteIfBound()
```

<a id="sym-1079588"></a>

## PropertyCustomizationHelpers::MakeClearOptionalButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 297 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeClearOptionalButton(FSimpleDelegate OnClearOptional,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 297–306

```
299 Возвращает SNew(SPropertyEditorButton) .Text(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("ClearOptionalButtonToolTipText", "Clear Optional") : OptionalToolTipText) .Image(FAppStyle::Get().GetBrush("Icons.X")) .OnClickAction(OnClearOptional) .IsEnabled(IsEnabled) .IsFocusable(false)
```

<a id="sym-1079589"></a>

## PropertyCustomizationHelpers::MakeFunctionCallButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 308 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeFunctionCallButton(const FPropertyFunctionCallArgs & InArgs)
```

AST · строки 308–358

```
310 Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
311 Если (const UFunction* Function = InArgs.Function.Get())
313   Объявляет — const FText Label = InArgs.LabelOverride.Get(Function->GetDisplayNameText());
314   Объявляет — FText ToolTipText = InArgs.ToolTipTextOverride.Get(Function->GetToolTipText());
315   Если (ToolTipText.IsEmpty())
317     Записывает в ToolTipText значение Label
320   Объявляет — TAttribute<bool> IsEnabled;
321   Если (InArgs.OnCanExecute.IsBound())
323     Вызывает IsEnabled.Bind( TAttribute<bool>::FGetter::CreateLambda( [WeakFunctionPtr = InArgs.Function, CanExecute = InArgs.OnCanExecute]() { return CanExecute.Execute(WeakFunctionPtr); }) )
331   Иначе
333     Записывает в IsEnabled значение true
336   Записывает в Widget значение SNew(SButton) .Text(Label) .OnClicked_Lambda([WeakFunctionPtr = InArgs.Function, OnExecute = InArgs.OnExecute]() { return OnExecute.Execute(WeakFunctionPtr); }) .IsEnabled(IsEnabled) .ToolTipText(ToolTipText.IsEmptyOrWhitespace() ? LOCTEXT("CallInEditorTooltip", "Call an event on the selected object(s)") : ToolTipText)
345   Если (InArgs.SearchText != nullptr)
347     Вызывает InArgs.SearchText->AppendLine(Label)
348     Вызывает InArgs.SearchText->AppendLine(ToolTipText)
350     Если (Label.ToString() != Function->GetName())
352       Вызывает InArgs.SearchText->AppendLine(FText::FromString(Function->GetName()))
357 Возвращает Widget
```

<a id="sym-1079590"></a>

## PropertyCustomizationHelpers::MakeFunctionCallButton::__anond027a7220302

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 326 · function

```
PropertyCustomizationHelpers::MakeFunctionCallButton::__anond027a7220302()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [WeakFunctionPtr = InArgs.Function, CanExecute = InArgs.OnCanExecute]
327 Возвращает CanExecute.Execute(WeakFunctionPtr)
```

<a id="sym-1079591"></a>

## PropertyCustomizationHelpers::MakeFunctionCallButton::__anond027a7220402

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 339 · function

```
PropertyCustomizationHelpers::MakeFunctionCallButton::__anond027a7220402()
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [WeakFunctionPtr = InArgs.Function, OnExecute = InArgs.OnExecute]
340 Возвращает OnExecute.Execute(WeakFunctionPtr)
```

<a id="sym-1079592"></a>

## PropertyCustomizationHelpers::FCategorizedFunctionCallEntry::FCategorizedFunctionCallEntry

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 367 · function

```
PropertyCustomizationHelpers::FCategorizedFunctionCallEntry::FCategorizedFunctionCallEntry(FName InCategoryName)
```

AST · строки 367–380

```
368 Инициализирует — : CategoryName(InCategoryName)
370 Записывает в WrapBox значение SNew(SWrapBox) // Setting the preferred size here (despite using UseAllottedSize) is a workaround for an issue // when contained in a scroll box: prior to the first tick, the wrap box will use preferred size // instead of allotted, and if preferred size is set small, it will cause the box to wrap a lot and // request too much space from the scroll box. On next tick, SWrapBox is updated but the scroll box // does not realize that it needs to show more elements, until it is scrolled. // Setting a large value here means that the SWrapBox will request too little space prior to tick, // which will cause the scroll box to virtualize more elements at the start, but this is less broken. .PreferredSize(2000) .UseAllottedSize(true)
```

<a id="sym-1079593"></a>

## PropertyCustomizationHelpers::GetFunctionCallWidgets

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 383 · function

```
void PropertyCustomizationHelpers::GetFunctionCallWidgets(const TArrayView<UFunction * > & InCallInEditorFunctions,const FPropertyFunctionCallDelegates & InArgs,TArray<FCategorizedFunctionCallEntry,TInlineAllocator<8>> & OutCategorizedEntries)
```

AST · строки 383–497

```
385 Если (InCallInEditorFunctions.IsEmpty())
387   Завершает вызов без значения
391 Объявляет — FName ActiveCategory;
393 Объявляет — const bool bUseDisplayNames = GEditor && GetDefault<UEditorStyleSettings>()->bShowFriendlyNames;
396 Объявляет — static const FName NAME_FunctionCategory(TEXT("Category"));
398 Объявляет — FPropertyFunctionCallDelegates::FOnExecute OnExecute = InArgs.OnExecute;
399 Объявляет — FPropertyFunctionCallDelegates::FOnCanExecute OnCanExecute = InArgs.OnCanExecute;
401 Если (!OnExecute.IsBound() && InArgs.OnGetExecutionContext.IsBound())
404   Объявляет — static const FName NAME_WorldContext(TEXT("WorldContext"));
406   Записывает в OnExecute значение FPropertyFunctionCallDelegates::FOnExecute::CreateLambda( [OnGetExecutionContext = InArgs.OnGetExecutionContext](const TWeakObjectPtr<UFunction>& InWeakFunction) { using namespace UE::Reflection; if (UFunction* Function = InWeakFunction.Get()) { FText TransactionName = ObjectTools::GetUserFacingFunctionName(Function); if (TransactionName.IsEmptyOrWhitespace()) { TransactionName = LOCTEXT("ExecuteCallInEditorMethod", "Call In Editor Action"); } FScopedTransaction Transaction(TransactionName); TStrongObjectPtr<UFunction> CallingFunction(Function); if (Function->HasMetaData(NAME_WorldContext) && DoesStaticFunctionSignatureMatch<void(TObjectPtr<UObject>)>(Function)) { FEditorScriptExecutionGuard ScriptGuard; UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine); UObject* WorldContextObject = EditorEngine->GetEditorWorldContext().World(); TStrongObjectPtr<UObject> CDO(Function->GetOwnerClass()->GetDefaultObject(false)); CDO->ProcessEvent(Function, &WorldContextObject); } else { TArray<TWeakObjectPtr<UObject>> WeakExecutionObjects = OnGetExecutionContext.Execute(InWeakFunction); if (!WeakExecutionObjects.IsEmpty()) { FEditorScriptExecutionGuard ScriptGuard; for (const TWeakObjectPtr<UObject>& WeakExecutionObject : WeakExecutionObjects) { if (UObject* ExecutionObject = WeakExecutionObject.Get()) { ensure(Function->ParmsSize == 0); TStrongObjectPtr<UObject> StrongExecutionObject(ExecutionObject); // Prevent GC during call ExecutionObject->ProcessEvent(Function, nullptr); } } } } } return FReply::Handled(); })
453 Перебор — for (UFunction* Function : InCallInEditorFunctions)
455   Если (!Function)
457     Переходит к следующей итерации — continue;
460   Объявляет — FName FunctionCategoryName(NAME_Default);
461   Если (Function->HasMetaData(NAME_FunctionCategory))
463     Записывает в FunctionCategoryName значение FName(*Function->GetMetaData(NAME_FunctionCategory))
466   Если (FunctionCategoryName != ActiveCategory)
468     Записывает в ActiveCategory значение FunctionCategoryName
469     Вызывает OutCategorizedEntries.Emplace(FunctionCategoryName)
472   Объявляет — FCategorizedFunctionCallEntry& CategoryEntry = OutCategorizedEntries.Last();
474   Объявляет — FText ButtonLabel = ObjectTools::GetUserFacingFunctionName(Function);
475   Объявляет — FText ButtonToolTip = Function->GetToolTipText();
476   Если (ButtonToolTip.IsEmpty())
478     Записывает в ButtonToolTip значение ButtonLabel
481   Операция — CategoryEntry.WrapBox->AddSlot() .Padding(0.0f, 0.0f, 5.0f, 3.0f) [ PropertyCustomizationHelpers::MakeFunctionCallButton( FPropertyFunctionCallArgs( Function, OnExecute, OnCanExecute, ButtonLabel, ButtonToolTip, &CategoryEntry.FunctionSearchText) ) ]
495   Записывает в CategoryEntry.RowTag значение Function->GetFName()
```

<a id="sym-1079594"></a>

## PropertyCustomizationHelpers::GetFunctionCallWidgets::__anond027a7220502

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 408 · function

```
PropertyCustomizationHelpers::GetFunctionCallWidgets::__anond027a7220502(const TWeakObjectPtr<UFunction>& InWeakFunction)
```

Лямбда AST · строки 408–450

```
407 Захват лямбды — [OnGetExecutionContext = InArgs.OnGetExecutionContext]
409 Объявляет — using namespace UE::Reflection;
410 Если (UFunction* Function = InWeakFunction.Get())
412   Объявляет — FText TransactionName = ObjectTools::GetUserFacingFunctionName(Function);
413   Если (TransactionName.IsEmptyOrWhitespace())
415     Записывает в TransactionName значение LOCTEXT("ExecuteCallInEditorMethod", "Call In Editor Action")
418   Объявляет — FScopedTransaction Transaction(TransactionName);
419   Объявляет — TStrongObjectPtr<UFunction> CallingFunction(Function);
421   Если (Function->HasMetaData(NAME_WorldContext) && DoesStaticFunctionSignatureMatch<void(TObjectPtr<UObject>)>(Function))
424     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
425     Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
426     Объявляет — UObject* WorldContextObject = EditorEngine->GetEditorWorldContext().World();
427     Объявляет — TStrongObjectPtr<UObject> CDO(Function->GetOwnerClass()->GetDefaultObject(false));
428     Вызывает CDO->ProcessEvent(Function, &WorldContextObject)
430   Иначе
432     Объявляет — TArray<TWeakObjectPtr<UObject>> WeakExecutionObjects = OnGetExecutionContext.Execute(InWeakFunction);
433     Если (!WeakExecutionObjects.IsEmpty())
435       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
436       Перебор — for (const TWeakObjectPtr<UObject>& WeakExecutionObject : WeakExecutionObjects)
438         Если (UObject* ExecutionObject = WeakExecutionObject.Get())
440           Вызывает ensure(Function->ParmsSize == 0)
441           Объявляет — TStrongObjectPtr<UObject> StrongExecutionObject(ExecutionObject);
442           Вызывает ExecutionObject->ProcessEvent(Function, nullptr)
449 Возвращает FReply::Handled()
```

<a id="sym-1079595"></a>

## PropertyCustomizationHelpers::AddFunctionCallWidgets

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 499 · function

```
void PropertyCustomizationHelpers::AddFunctionCallWidgets(IDetailGroup & RootGroup,const TArrayView<UFunction * > & InCallInEditorFunctions,const FPropertyFunctionCallDelegates & InArgs)
```

AST · строки 499–535

```
501 Объявляет — TArray<FCategorizedFunctionCallEntry, TInlineAllocator<8>> CategorizedEntries;
502 Вызывает GetFunctionCallWidgets(InCallInEditorFunctions, InArgs, CategorizedEntries)
504 Объявляет — TMap<FName, IDetailGroup*> Groups;
507 Перебор — for (FCategorizedFunctionCallEntry& CategoryEntry : CategorizedEntries)
509   Объявляет — IDetailGroup* Group = nullptr;
510   Если (CategoryEntry.CategoryName == NAME_Default)
512     Записывает в Group значение &RootGroup
514   Иначе
514     Если (IDetailGroup** ExistingGroup = Groups.Find(CategoryEntry.CategoryName))
516       Записывает в Group значение *ExistingGroup
518     Иначе
520       Записывает в Group значение Groups.Emplace( CategoryEntry.CategoryName, &RootGroup.AddGroup( CategoryEntry.CategoryName, FText::FromName(CategoryEntry.CategoryName)))
527   Операция — Group->AddWidgetRow() .FilterString(CategoryEntry.FunctionSearchText.ToText()) .ShouldAutoExpand(true) .RowTag(CategoryEntry.RowTag) [ CategoryEntry.WrapBox.ToSharedRef() ]
```

<a id="sym-1079596"></a>

## PropertyCustomizationHelpers::AddFunctionCallWidgets

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 537 · function

```
void PropertyCustomizationHelpers::AddFunctionCallWidgets(IDetailLayoutBuilder & DetailBuilder,const TArrayView<UFunction * > & InCallInEditorFunctions,const FPropertyFunctionCallDelegates & InArgs)
```

AST · строки 537–552

```
539 Объявляет — TArray<FCategorizedFunctionCallEntry, TInlineAllocator<8>> CategorizedEntries;
540 Вызывает GetFunctionCallWidgets(InCallInEditorFunctions, InArgs, CategorizedEntries)
543 Перебор — for (FCategorizedFunctionCallEntry& CategoryEntry : CategorizedEntries)
545   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryEntry.CategoryName);
546   Операция — CategoryBuilder.AddCustomRow(CategoryEntry.FunctionSearchText.ToText()) .RowTag(CategoryEntry.RowTag) [ CategoryEntry.WrapBox.ToSharedRef() ]
```

<a id="sym-1079597"></a>

## PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 554 · function

```
void PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass(IDetailGroup & RootGroup,const UClass * Class,const FPropertyFunctionCallDelegates & InArgs)
```

AST · строки 554–565

```
556 Объявляет — TArray<UFunction*> CallInEditorFunctions;
557 Вызывает PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass( Class, CallInEditorFunctions)
561 Если (!CallInEditorFunctions.IsEmpty())
563   Вызывает AddFunctionCallWidgets(RootGroup, CallInEditorFunctions, InArgs)
```

<a id="sym-1079598"></a>

## PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 567 · function

```
void PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass(IDetailLayoutBuilder & DetailBuilder,const UClass * Class,const FPropertyFunctionCallDelegates & InArgs)
```

AST · строки 567–578

```
569 Объявляет — TArray<UFunction*> CallInEditorFunctions;
570 Вызывает PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass( Class, CallInEditorFunctions)
574 Если (!CallInEditorFunctions.IsEmpty())
576   Вызывает AddFunctionCallWidgets(DetailBuilder, CallInEditorFunctions, InArgs)
```

<a id="sym-1079599"></a>

## PropertyCustomizationHelpers::GetVisibilityDisplay

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 580 · function

```
FText PropertyCustomizationHelpers::GetVisibilityDisplay(TAttribute<bool> bEnabled)
```

AST · строки 580–583

```
582 Возвращает bEnabled.Get() ? FEditorFontGlyphs::Eye : FEditorFontGlyphs::Eye_Slash
```

<a id="sym-1079600"></a>

## PropertyCustomizationHelpers::MakeVisibilityButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 585 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeVisibilityButton(FOnClicked OnVisibilityClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> VisibilityDelegate)
```

AST · строки 585–604

```
587 Объявляет — TAttribute<FText>::FGetter DynamicVisibilityGetter;
588 Вызывает DynamicVisibilityGetter.BindStatic(&GetVisibilityDisplay, VisibilityDelegate)
589 Объявляет — TAttribute<FText> DynamicVisibilityAttribute = TAttribute<FText>::Create(DynamicVisibilityGetter);
590 Возвращает SNew( SButton ) .OnClicked( OnVisibilityClicked ) .IsEnabled(true) .IsFocusable( false ) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("ToggleVisibility", "Toggle Visibility")) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(DynamicVisibilityAttribute) ]
```

<a id="sym-1079601"></a>

## PropertyCustomizationHelpers::MakeBrowseButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 606 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate OnFindClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled,const bool IsActor,const TAttribute<const FSlateBrush * > & InIconOverride)
```

AST · строки 606–622

```
608 Объявляет — TAttribute<const FSlateBrush*> IconAttribute = InIconOverride;
610 Если (!IconAttribute.IsSet())
612   Записывает в IconAttribute значение IsActor ? FAppStyle::Get().GetBrush("Icons.SelectInViewport") : FAppStyle::Get().GetBrush("Icons.BrowseContent")
615 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "BrowseButtonToolTipText", "Browse to Asset in Content Browser") : OptionalToolTipText ) .Image( IconAttribute ) .OnClickAction( OnFindClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079602"></a>

## PropertyCustomizationHelpers::MakeNewBlueprintButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 624 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeNewBlueprintButton(FSimpleDelegate OnNewBlueprintClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 624–633

```
626 Возвращает SNew( SPropertyEditorButton ) .Text( OptionalToolTipText.Get().IsEmpty() ? LOCTEXT( "NewBlueprintButtonToolTipText", "Create New Blueprint") : OptionalToolTipText ) .Image( FAppStyle::GetBrush("Icons.PlusCircle") ) .OnClickAction( OnNewBlueprintClicked ) .IsEnabled(IsEnabled) .IsFocusable( false )
```

<a id="sym-1079603"></a>

## PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 635 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton(FExecuteAction OnInsertClicked,FExecuteAction OnDeleteClicked,FExecuteAction OnDuplicateClicked)
```

AST · строки 635–668

```
637 Объявляет — FMenuBuilder MenuContentBuilder( true, nullptr, nullptr, true );
639 Если (OnInsertClicked.IsBound())
641   Объявляет — FUIAction InsertAction(OnInsertClicked);
642   Вызывает MenuContentBuilder.AddMenuEntry(LOCTEXT("InsertButtonLabel", "Insert"), FText::GetEmpty(), FSlateIcon(), InsertAction)
645 Если (OnDeleteClicked.IsBound())
647   Объявляет — FUIAction DeleteAction(OnDeleteClicked);
648   Вызывает MenuContentBuilder.AddMenuEntry(LOCTEXT("DeleteButtonLabel", "Delete"), FText::GetEmpty(), FSlateIcon(), DeleteAction)
651 Если (OnDuplicateClicked.IsBound())
653   Объявляет — FUIAction DuplicateAction( OnDuplicateClicked );
654   Вызывает MenuContentBuilder.AddMenuEntry( LOCTEXT( "DuplicateButtonLabel", "Duplicate"), FText::GetEmpty(), FSlateIcon(), DuplicateAction )
658 Возвращает SNew(SComboButton) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButton" ) .ContentPadding(2.0f) .ForegroundColor( FSlateColor::UseForeground() ) .HasDownArrow(true) .MenuContent() [ MenuContentBuilder.MakeWidget() ]
```

<a id="sym-1079604"></a>

## PropertyCustomizationHelpers::MakeAssetPickerAnchorButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 670 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerAnchorButton(FOnGetAllowedClasses OnGetAllowedClasses,FOnAssetSelected OnAssetSelectedFromPicker,const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 670–677

```
672 Возвращает SNew( SPropertyAssetPicker ) .OnGetAllowedClasses( OnGetAllowedClasses ) .OnAssetSelected( OnAssetSelectedFromPicker ) .PropertyHandle( PropertyHandle )
```

<a id="sym-1079605"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 681 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const TArray<const UClass * > & AllowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle,const TArray<FAssetData> & OwnerAssetArray)
```

Возвращает результат MakeAssetPickerWithMenu с аргументами InitialObject, AllowClear, true, AllowedClasses, EmptyClassArray, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает MakeAssetPickerWithMenu(InitialObject, AllowClear, true, AllowedClasses, EmptyClassArray, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray)
```

<a id="sym-1079606"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 686 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const TArray<const UClass * > & AllowedClasses,const TArray<const UClass * > & DisallowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle,const TArray<FAssetData> & OwnerAssetArray)
```

Возвращает результат MakeAssetPickerWithMenu с аргументами InitialObject, AllowClear, true, AllowedClasses, DisallowedClasses, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает MakeAssetPickerWithMenu(InitialObject, AllowClear, true, AllowedClasses, DisallowedClasses, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray)
```

<a id="sym-1079607"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 691 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const bool AllowCopyPaste,const TArray<const UClass * > & AllowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle,const TArray<FAssetData> & OwnerAssetArray)
```

Возвращает результат MakeAssetPickerWithMenu с аргументами InitialObject, AllowClear, AllowCopyPaste, AllowedClasses, EmptyClassArray, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает MakeAssetPickerWithMenu(InitialObject, AllowClear, AllowCopyPaste, AllowedClasses, EmptyClassArray, NewAssetFactories, OnShouldFilterAsset, OnSet, OnClose, PropertyHandle, OwnerAssetArray)
```

<a id="sym-1079608"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 696 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const bool AllowCopyPaste,const TArray<const UClass * > & AllowedClasses,const TArray<const UClass * > & DisallowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle,const TArray<FAssetData> & OwnerAssetArray)
```

AST · строки 696–711

```
698 Возвращает SNew(SPropertyMenuAssetPicker) .InitialObject(InitialObject) .PropertyHandle(PropertyHandle) .OwnerAssetArray(OwnerAssetArray) .AllowClear(AllowClear) .AllowCopyPaste(AllowCopyPaste) .AllowedClasses(AllowedClasses) .DisallowedClasses(DisallowedClasses) .NewAssetFactories(NewAssetFactories) .OnShouldFilterAsset(OnShouldFilterAsset) .OnSet(OnSet) .OnClose(OnClose)
```

<a id="sym-1079609"></a>

## PropertyCustomizationHelpers::MakeActorPickerAnchorButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 713 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerAnchorButton(FOnGetActorFilters OnGetActorFilters,FOnActorSelected OnActorSelectedFromPicker)
```

AST · строки 713–719

```
715 Возвращает SNew( SPropertySceneOutliner ) .OnGetActorFilters( OnGetActorFilters ) .OnActorSelected( OnActorSelectedFromPicker )
```

<a id="sym-1079610"></a>

## PropertyCustomizationHelpers::MakeActorPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 721 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerWithMenu(AActor * const InitialActor,const bool AllowClear,FOnShouldFilterActor ActorFilter,FOnActorSelected OnSet,FSimpleDelegate OnClose,FSimpleDelegate OnUseSelected)
```

AST · строки 721–732

```
723 Возвращает SNew( SPropertyMenuActorPicker ) .InitialActor(InitialActor) .AllowClear(AllowClear) .AllowPickingLevelInstanceContent(false) .ActorFilter(ActorFilter) .OnSet(OnSet) .OnClose(OnClose) .OnUseSelected(OnUseSelected)
```

<a id="sym-1079611"></a>

## PropertyCustomizationHelpers::MakeActorPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 734 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerWithMenu(AActor * const InitialActor,const bool AllowClear,const bool AllowPickingLevelInstanceContent,FOnShouldFilterActor ActorFilter,FOnActorSelected OnSet,FSimpleDelegate OnClose,FSimpleDelegate OnUseSelected,bool bDisplayUseSelected,bool bShowTransient)
```

AST · строки 734–747

```
736 Возвращает SNew(SPropertyMenuActorPicker) .InitialActor(InitialActor) .AllowClear(AllowClear) .AllowPickingLevelInstanceContent(AllowPickingLevelInstanceContent) .ActorFilter(ActorFilter) .OnSet(OnSet) .OnClose(OnClose) .OnUseSelected(OnUseSelected) .DisplayUseSelected(bDisplayUseSelected) .ShowTransient(bShowTransient)
```

<a id="sym-1079612"></a>

## PropertyCustomizationHelpers::MakeComponentPickerWithMenu

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 749 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeComponentPickerWithMenu(UActorComponent * const InitialComponent,const bool AllowClear,FOnShouldFilterActor ActorFilter,FOnShouldFilterComponent ComponentFilter,FOnComponentSelected OnSet,FSimpleDelegate OnClose,UWorld * PickerWorld,bool bShowTransient)
```

AST · строки 749–761

```
751 Возвращает SNew(SPropertyMenuComponentPicker) .InitialComponent(InitialComponent) .AllowClear(AllowClear) .ShowTransient(bShowTransient) .ActorFilter(ActorFilter) .ComponentFilter(ComponentFilter) .OnSet(OnSet) .OnClose(OnClose) .PickerWorld(PickerWorld)
```

<a id="sym-1079613"></a>

## PropertyCustomizationHelpers::MakeInteractiveActorPicker

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 763 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeInteractiveActorPicker(FOnGetAllowedClasses OnGetAllowedClasses,FOnShouldFilterActor OnShouldFilterActor,FOnActorSelected OnActorSelectedFromPicker)
```

AST · строки 763–771

```
765 Возвращает SNew(SPropertyEditorInteractiveActorPicker) .ToolTipText(LOCTEXT("PickButtonLabel", "Pick Actor from scene")) .OnGetAllowedClasses(OnGetAllowedClasses) .OnShouldFilterActor(OnShouldFilterActor) .OnActorSelected(OnActorSelectedFromPicker)
```

<a id="sym-1079614"></a>

## PropertyCustomizationHelpers::MakeSceneDepthPicker

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 773 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSceneDepthPicker(FOnSceneDepthLocationSelected OnSceneDepthLocationSelected)
```

AST · строки 773–779

```
775 Возвращает SNew(SPropertyEditorSceneDepthPicker) .ToolTipText(LOCTEXT("PickSceneDepthLabel", "Sample Scene Depth from scene")) .OnSceneDepthLocationSelected(OnSceneDepthLocationSelected)
```

<a id="sym-1079615"></a>

## PropertyCustomizationHelpers::MakeEditConfigHierarchyButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 781 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditConfigHierarchyButton(FSimpleDelegate OnEditConfigClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 781–790

```
783 Возвращает SNew(SPropertyEditorButton) .Text(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("EditConfigHierarchyButtonToolTipText", "Edit the config values of this property") : OptionalToolTipText) .Image(FAppStyle::GetBrush("DetailsView.EditConfigProperties")) .OnClickAction(OnEditConfigClicked) .IsEnabled(IsEnabled) .IsFocusable(false)
```

<a id="sym-1079616"></a>

## PropertyCustomizationHelpers::MakeDocumentationButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 792 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeDocumentationButton(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 792–811

```
794 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyEditor->GetPropertyHandle();
796 Объявляет — FString DocLink;
797 Объявляет — FString DocExcerptName;
799 Если (PropertyHandle.IsValid() && PropertyHandle->HasDocumentation())
801   Записывает в DocLink значение PropertyHandle->GetDocumentationLink()
802   Записывает в DocExcerptName значение PropertyHandle->GetDocumentationExcerptName()
804 Иначе
806   Записывает в DocLink значение InPropertyEditor->GetDocumentationLink()
807   Записывает в DocExcerptName значение InPropertyEditor->GetDocumentationExcerptName()
810 Возвращает IDocumentation::Get()->CreateAnchor(DocLink, FString(), DocExcerptName)
```

<a id="sym-1079617"></a>

## PropertyCustomizationHelpers::MakeSaveButton

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 813 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSaveButton(FSimpleDelegate OnSaveClicked,TAttribute<FText> OptionalToolTipText,TAttribute<bool> IsEnabled)
```

AST · строки 813–822

```
815 Возвращает SNew(SPropertyEditorButton) .Text(OptionalToolTipText.Get().IsEmpty() ? LOCTEXT("SaveButtonTooltipText", "Save the currently selected asset.") : OptionalToolTipText) .Image(FAppStyle::GetBrush("Icons.Save")) .OnClickAction(OnSaveClicked) .IsEnabled(IsEnabled) .IsFocusable(false)
```

<a id="sym-1079618"></a>

## PropertyCustomizationHelpers::GetEditConditionProperty

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 824 · function

```
FBoolProperty * PropertyCustomizationHelpers::GetEditConditionProperty(const FProperty * InProperty,bool & bNegate)
```

AST · строки 824–851

```
826 Объявляет — FBoolProperty* EditConditionProperty = NULL;
827 Записывает в bNegate значение false
829 Если ( InProperty != NULL )
832   Объявляет — FString ConditionPropertyName = InProperty->GetMetaData(TEXT("EditCondition"));
835   Если ( ConditionPropertyName.StartsWith(FString(TEXT("!"))) )
837     Записывает в bNegate значение true
839     Записывает в ConditionPropertyName значение ConditionPropertyName.Right(ConditionPropertyName.Len() - 1)
843   Если ( ConditionPropertyName.Len() > 0 && !ConditionPropertyName.Contains(TEXT(".")) )
845     Объявляет — UStruct* Scope = InProperty->GetOwnerStruct();
846     Записывает в EditConditionProperty значение FindFProperty<FBoolProperty>(Scope, *ConditionPropertyName)
850 Возвращает EditConditionProperty
```

<a id="sym-1079619"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 853 · function

```
TArray<UFactory * > PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(const TArray<const UClass * > & Classes)
```

Возвращает результат GetNewAssetFactoriesForClasses с аргументами Classes, EmptyClassArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает GetNewAssetFactoriesForClasses(Classes, EmptyClassArray)
```

<a id="sym-1079620"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 858 · function

```
TArray<UFactory * > PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(const TArray<const UClass * > & Classes,const TArray<const UClass * > & DisallowedClasses)
```

AST · строки 858–883

```
860 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
861 Объявляет — TArray<UFactory*> AllFactories = AssetTools.GetNewAssetFactories();
862 Объявляет — TArray<UFactory*> FilteredFactories;
864 Перебор — for (UFactory* Factory : AllFactories)
866   Объявляет — UClass* SupportedClass = Factory->GetSupportedClass();
867   Объявляет — auto IsChildOfLambda = [SupportedClass](const UClass* InClass) { return SupportedClass->IsChildOf(InClass); };
869   Если (SupportedClass != nullptr && Classes.ContainsByPredicate(IsChildOfLambda) && !DisallowedClasses.ContainsByPredicate(IsChildOfLambda))
873     Вызывает FilteredFactories.Add(Factory)
877 Вызывает FilteredFactories.Sort([](UFactory& A, UFactory& B) -> bool { return A.GetDisplayName().CompareToCaseIgnored(B.GetDisplayName()) < 0; })
882 Возвращает FilteredFactories
```

<a id="sym-1079621"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses::__anond027a7220602

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 867 · function

```
PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses::__anond027a7220602(const UClass* InClass)
```

Лямбда AST · строки 867–867

```
867 Захват лямбды — [SupportedClass]
867 Возвращает SupportedClass->IsChildOf(InClass)
```

<a id="sym-1079622"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses::__anond027a7220702

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 878 · function

```
bool PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses::__anond027a7220702(UFactory& A, UFactory& B)
```

Лямбда AST · строки 878–880

```
877 Захват лямбды — []
879 Возвращает A.GetDisplayName().CompareToCaseIgnored(B.GetDisplayName()) < 0
```

<a id="sym-1079623"></a>

## SObjectPropertyEntryBox::Construct

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 886 · function

```
void SObjectPropertyEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 886–974

```
888 Записывает в ObjectPath значение InArgs._ObjectPath
889 Записывает в OnObjectChanged значение InArgs._OnObjectChanged
890 Записывает в OnShouldSetAsset значение InArgs._OnShouldSetAsset
891 Записывает в OnIsEnabled значение InArgs._OnIsEnabled
892 Записывает в OnShouldFilterActor значение InArgs._OnShouldFilterActor
894 Объявляет — const TArray<FAssetData>& OwnerAssetDataArray = InArgs._OwnerAssetDataArray;
896 Объявляет — bool bDisplayThumbnail = InArgs._DisplayThumbnail;
897 Объявляет — FIntPoint ThumbnailSize(48, 48);
898 Если (InArgs._ThumbnailSizeOverride.IsSet())
900   Записывает в ThumbnailSize значение InArgs._ThumbnailSizeOverride.Get()
903 Если ( InArgs._PropertyHandle.IsValid() && InArgs._PropertyHandle->IsValidHandle() )
905   Записывает в PropertyHandle значение InArgs._PropertyHandle
908   Объявляет — const FString& DisplayThumbnailString = PropertyHandle->GetMetaData(TEXT("DisplayThumbnail"));
909   Если (DisplayThumbnailString.Len() > 0)
911     Записывает в bDisplayThumbnail значение DisplayThumbnailString == TEXT("true")
915   Объявляет — const FString& ThumbnailSizeString = PropertyHandle->GetMetaData(TEXT("ThumbnailSize"));
916   Если ( ThumbnailSizeString.Len() > 0 )
918     Объявляет — FVector2D ParsedVector;
919     Если ( ParsedVector.InitFromString(ThumbnailSizeString) )
921       Записывает в ThumbnailSize.X значение (int32)ParsedVector.X
922       Записывает в ThumbnailSize.Y значение (int32)ParsedVector.Y
927   Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyHandle->GetProperty());
928   Если (ObjectProperty != NULL)
930     Вызывает checkSlow(InArgs._AllowedClass->IsChildOf(ObjectProperty->PropertyClass))
934 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SAssignNew(PropertyEditorAsset, SPropertyEditorAsset) .ObjectPath( this, &SObjectPropertyEntryBox::OnGetObjectPath ) .Class( InArgs._AllowedClass ) .NewAssetFactories( InArgs._NewAssetFactories ) .IsEnabled(this, &SObjectPropertyEntryBox::IsEnabled) .OnSetObject(this, &SObjectPropertyEntryBox::OnSetObject) .ThumbnailPool(InArgs._ThumbnailPool) .DisplayThumbnail(bDisplayThumbnail) .OnShouldFilterAsset(InArgs._OnShouldFilterAsset) .AllowClear(InArgs._AllowClear) .AllowCreate(InArgs._AllowCreate) .DisplayUseSelected(InArgs._DisplayUseSelected) .DisplayBrowse(InArgs._DisplayBrowse) .OnBrowseOverride(InArgs._OnBrowseOverride) .OnBrowseToolTipOverride(InArgs._OnBrowseToolTipOverride) .OnBrowseIconOverride(InArgs._OnBrowseIconOverride) .EnableContentPicker(InArgs._EnableContentPicker) .PropertyHandle(PropertyHandle) .OwnerAssetDataArray(OwnerAssetDataArray) .ThumbnailSize(ThumbnailSize) .DisplayCompactSize(InArgs._DisplayCompactSize) .OnShouldFilterActor(InArgs._OnShouldFilterActor) .bOnlyRecognizeOnDragEnter(InArgs._bOnlyRecognizeOnDragEnter) .CustomContentSlot() [ InArgs._CustomContentSlot.Widget ] .CustomButtonSlot() [ InArgs._CustomButtonSlot.Widget ] ] ]
```

<a id="sym-1079624"></a>

## SObjectPropertyEntryBox::GetDesiredWidth

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 976 · function

```
void SObjectPropertyEntryBox::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 976–980

```
978 Вызывает checkf(PropertyEditorAsset.IsValid(), TEXT("SObjectPropertyEntryBox hasn't been constructed yet."))
979 Вызывает PropertyEditorAsset->GetDesiredWidth(OutMinDesiredWidth, OutMaxDesiredWidth)
```

<a id="sym-1079625"></a>

## SObjectPropertyEntryBox::OpenEntryBox

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 982 · function

```
void SObjectPropertyEntryBox::OpenEntryBox()
```

AST · строки 982–988

```
984 Если (PropertyEditorAsset.IsValid())
986   Вызывает PropertyEditorAsset->OpenComboButton()
```

<a id="sym-1079626"></a>

## SObjectPropertyEntryBox::OnGetObjectPath

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 990 · function

```
FString SObjectPropertyEntryBox::OnGetObjectPath() const
```

AST · строки 990–1003

```
992 Объявляет — FString StringReference;
993 Если (ObjectPath.IsSet())
995   Записывает в StringReference значение ObjectPath.Get()
997 Иначе
997   Если ( PropertyHandle.IsValid() )
999     Вызывает PropertyHandle->GetValueAsFormattedString( StringReference )
1002 Возвращает StringReference
```

<a id="sym-1079627"></a>

## SObjectPropertyEntryBox::OnSetObject

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1005 · function

```
void SObjectPropertyEntryBox::OnSetObject(const FAssetData & AssetData)
```

AST · строки 1005–1015

```
1007 Если ( PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() )
1009   Если (!OnShouldSetAsset.IsBound() || OnShouldSetAsset.Execute(AssetData))
1011     Вызывает PropertyHandle->SetValue(AssetData)
1014 Вызывает OnObjectChanged.ExecuteIfBound(AssetData)
```

<a id="sym-1079628"></a>

## SObjectPropertyEntryBox::IsEnabled

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1017 · function

```
bool SObjectPropertyEntryBox::IsEnabled() const
```

AST · строки 1017–1031

```
1019 Объявляет — bool IsEnabled = true;
1020 Если (PropertyHandle.IsValid())
1022   Обновляет IsEnabled операцией &= с PropertyHandle->IsEditable()
1025 Если (OnIsEnabled.IsBound())
1027   Обновляет IsEnabled операцией &= с OnIsEnabled.Execute()
1030 Возвращает IsEnabled
```

<a id="sym-1079629"></a>

## SClassPropertyEntryBox::Construct

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1033 · function

```
void SClassPropertyEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 1033–1057

```
1035 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(PropertyEditorClass, SPropertyEditorClass) .MetaClass(InArgs._MetaClass) .RequiredInterface(InArgs._RequiredInterface) .AllowedClasses(InArgs._AllowedClasses) .DisallowedClasses(InArgs._DisallowedClasses) .AllowAbstract(InArgs._AllowAbstract) .IsBlueprintBaseOnly(InArgs._IsBlueprintBaseOnly) .AllowNone(InArgs._AllowNone) .ShowViewOptions(!InArgs._HideViewOptions) .ShowDisplayNames(InArgs._ShowDisplayNames) .ShowTree(InArgs._ShowTreeView) .SelectedClass(InArgs._SelectedClass) .OnSetClass(InArgs._OnSetClass) .ClassViewerFilters(InArgs._ClassViewerFilters) ] ]
```

<a id="sym-1079630"></a>

## SStructPropertyEntryBox::Construct

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1059 · function

```
void SStructPropertyEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 1059–1077

```
1061 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(PropertyEditorStruct, SPropertyEditorStruct) .MetaStruct(InArgs._MetaStruct) .AllowNone(InArgs._AllowNone) .ShowViewOptions(!InArgs._HideViewOptions) .ShowDisplayNames(InArgs._ShowDisplayNames) .ShowTree(InArgs._ShowTreeView) .SelectedStruct(InArgs._SelectedStruct) .OnSetStruct(InArgs._OnSetStruct) ] ]
```

<a id="sym-1079631"></a>

## SProperty::Construct

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1079 · function

```
void SProperty::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1079–1159

```
1081 Объявляет — TSharedPtr<SWidget> ChildSlotContent;
1083 Объявляет — const FText& DisplayName = InArgs._DisplayName.Get();
1085 Записывает в PropertyHandle значение InPropertyHandle
1087 Если ( PropertyHandle->IsValidHandle() )
1089   Вызывает InPropertyHandle->MarkHiddenByCustomization()
1091   Если ( InArgs._CustomWidget.Widget != SNullWidget::NullWidget )
1093     Объявляет — TSharedRef<SWidget> CustomWidget = InArgs._CustomWidget.Widget;
1096     Если ( InArgs._ShouldDisplayName )
1098       Записывает в CustomWidget значение SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding( 4.0f, 0.0f ) .FillWidth(1.0f) [ InPropertyHandle->CreatePropertyNameWidget( DisplayName ) ] + SHorizontalBox::Slot() .Padding( 0.0f, 0.0f ) .VAlign(VAlign_Center) .FillWidth(1.0f) [ CustomWidget ]
1117     Записывает в ChildSlotContent значение CustomWidget
1119   Иначе
1121     Если ( InArgs._ShouldDisplayName )
1123       Записывает в ChildSlotContent значение SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding( 3.0f, 0.0f ) .FillWidth(1.0f) [ InPropertyHandle->CreatePropertyNameWidget( DisplayName ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ InPropertyHandle->CreatePropertyValueWidget() ]
1140     Иначе
1142       Записывает в ChildSlotContent значение InPropertyHandle->CreatePropertyValueWidget()
1146 Иначе
1150   Записывает в ChildSlotContent значение SNew( SSpacer ) .Visibility( EVisibility::Collapsed )
1155 Операция — ChildSlot [ ChildSlotContent.ToSharedRef() ]
```

<a id="sym-1079632"></a>

## SProperty::ResetToDefault

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1161 · function

```
void SProperty::ResetToDefault()
```

AST · строки 1161–1167

```
1163 Если ( PropertyHandle->IsValidHandle() )
1165   Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1079633"></a>

## SProperty::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1169 · function

```
FText SProperty::GetResetToDefaultLabel() const
```

AST · строки 1169–1177

```
1171 Если ( PropertyHandle->IsValidHandle() )
1173   Возвращает PropertyHandle->GetResetToDefaultLabel()
1176 Возвращает FText()
```

<a id="sym-1079634"></a>

## SProperty::ShouldShowResetToDefault

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1179 · function

```
bool SProperty::ShouldShowResetToDefault() const
```

AST · строки 1179–1182

```
1181 Возвращает PropertyHandle->IsValidHandle() && !PropertyHandle->IsEditConst() && PropertyHandle->DiffersFromDefault()
```

<a id="sym-1079635"></a>

## SProperty::IsValidProperty

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1184 · function

```
bool SProperty::IsValidProperty() const
```

AST · строки 1184–1187

```
1186 Возвращает PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()
```

<a id="sym-1079636"></a>

## PropertyCustomizationHelpers::MakePropertyComboBox

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1189 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePropertyComboBox(const FPropertyComboBoxArgs & InArgs)
```

AST · строки 1189–1192

```
1191 Возвращает SNew(SPropertyEditorCombo).ComboArgs(InArgs)
```

<a id="sym-1079637"></a>

## PropertyCustomizationHelpers::MakePropertyComboBox

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1194 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePropertyComboBox(const TSharedPtr<IPropertyHandle> & InPropertyHandle,FOnGetPropertyComboBoxStrings OnGetStrings,FOnGetPropertyComboBoxValue OnGetValue,FOnPropertyComboBoxValueSelected OnValueSelected)
```

AST · строки 1194–1197

```
1196 Возвращает MakePropertyComboBox(FPropertyComboBoxArgs(InPropertyHandle, OnGetStrings, OnGetValue, OnValueSelected))
```

<a id="sym-1079638"></a>

## PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1199 · function

```
void PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI(TMap<FName,IDetailGroup * > & ExistingGroup,IDetailCategoryBuilder & BaseCategory,TSharedRef<IPropertyHandle> & BaseProperty,FOnInstancedPropertyIteration AddRowDelegate)
```

AST · строки 1199–1242

```
1201 Объявляет — uint32 NumChildren = 0;
1202 Вызывает BaseProperty->GetNumChildren(NumChildren)
1203 Цикл — for (uint32 PropertyIndex = 0; PropertyIndex < NumChildren; ++PropertyIndex)
1205   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = BaseProperty->GetChildHandle(PropertyIndex).ToSharedRef();
1207   Если (ChildHandle->GetProperty())
1209     Объявляет — const FName DefaultCategoryName = ChildHandle->GetDefaultCategoryName();
1210     Объявляет — const bool DelegateIsBound = AddRowDelegate.IsBound();
1211     Объявляет — IDetailGroup* DetailGroup = nullptr;
1213     Если (!DefaultCategoryName.IsNone())
1216       Объявляет — IDetailGroup*& DetailGroupPtr = ExistingGroup.FindOrAdd(DefaultCategoryName);
1217       Если (!DetailGroupPtr)
1219         Записывает в DetailGroupPtr значение &BaseCategory.AddGroup(DefaultCategoryName, ChildHandle->GetDefaultCategoryText())
1221       Записывает в DetailGroup значение DetailGroupPtr
1224     Если (DelegateIsBound)
1226       Вызывает AddRowDelegate.Execute(BaseCategory, DetailGroup, ChildHandle)
1228     Иначе
1228       Если (DetailGroup)
1230         Вызывает DetailGroup->AddPropertyRow(ChildHandle)
1232       Иначе
1234         Вызывает BaseCategory.AddProperty(ChildHandle)
1237   Иначе
1239     Вызывает MakeInstancedPropertyCustomUI(ExistingGroup, BaseCategory, ChildHandle, AddRowDelegate)
```

<a id="sym-1079639"></a>

## PropertyCustomizationHelpers::GetClassesFromMetadataString

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1244 · function

```
TArray<const UClass * > PropertyCustomizationHelpers::GetClassesFromMetadataString(const FString & MetadataString)
```

AST · строки 1244–1294

```
1246 Если (MetadataString.IsEmpty())
1248   Возвращает TArray<const UClass*>()
1251 Объявляет — auto FindClass = [](const FString& InClassName) -> const UClass* { const UClass* Class = UClass::TryFindTypeSlow<const UClass>(InClassName, EFindFirstObjectOptions::EnsureIfAmbiguous); if (!Class) { Class = LoadObject<const UClass>(nullptr, *InClassName); } return Class; };
1261 Объявляет — TArray<FString> ClassNames;
1262 Вызывает MetadataString.ParseIntoArrayWS(ClassNames, TEXT(","), true)
1264 Объявляет — TArray<const UClass*> Classes;
1265 Вызывает Classes.Reserve(ClassNames.Num())
1267 Перебор — for (const FString& ClassName : ClassNames)
1269   Объявляет — const UClass* Class = FindClass(ClassName);
1270   Если (!Class)
1272     Переходит к следующей итерации — continue;
1276   Если (Class->HasAnyClassFlags(CLASS_Interface))
1278     Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
1280       Объявляет — const UClass* ClassWithInterface = (*ClassIt);
1281       Если (ClassWithInterface->ImplementsInterface(Class))
1283         Вызывает Classes.Add(ClassWithInterface)
1287   Иначе
1289     Вызывает Classes.Add(Class)
1293 Возвращает Classes
```

<a id="sym-1079640"></a>

## PropertyCustomizationHelpers::GetClassesFromMetadataString::__anond027a7220802

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1252 · function

```
const UClass * PropertyCustomizationHelpers::GetClassesFromMetadataString::__anond027a7220802(const FString& InClassName)
```

Лямбда AST · строки 1252–1259

```
1251 Захват лямбды — []
1253 Объявляет — const UClass* Class = UClass::TryFindTypeSlow<const UClass>(InClassName, EFindFirstObjectOptions::EnsureIfAmbiguous);
1254 Если (!Class)
1256   Записывает в Class значение LoadObject<const UClass>(nullptr, *InClassName)
1258 Возвращает Class
```

<a id="sym-1079641"></a>

## PropertyCustomizationHelpers::GetStructsFromMetadataString

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1296 · function

```
TArray<const UScriptStruct * > PropertyCustomizationHelpers::GetStructsFromMetadataString(const FString & MetadataString)
```

AST · строки 1296–1331

```
1298 Если (MetadataString.IsEmpty())
1300   Возвращает TArray<const UScriptStruct*>()
1303 Объявляет — auto FindClass = [](const FString& InStructName) -> const UScriptStruct* { const UScriptStruct* Struct = UClass::TryFindTypeSlow<const UScriptStruct>(InStructName, EFindFirstObjectOptions::EnsureIfAmbiguous); if (!Struct) { Struct = LoadObject<const UScriptStruct>(nullptr, *InStructName); } return Struct; };
1313 Объявляет — TArray<FString> StructNames;
1314 Вызывает MetadataString.ParseIntoArrayWS(StructNames, TEXT(","), true)
1316 Объявляет — TArray<const UScriptStruct*> Structs;
1317 Вызывает Structs.Reserve(StructNames.Num())
1319 Перебор — for (const FString& StructName : StructNames)
1321   Объявляет — const UScriptStruct* Struct = FindClass(StructName);
1322   Если (!Struct)
1324     Переходит к следующей итерации — continue;
1327   Вызывает Structs.Add(Struct)
1330 Возвращает Structs
```

<a id="sym-1079642"></a>

## PropertyCustomizationHelpers::GetStructsFromMetadataString::__anond027a7220902

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1304 · function

```
const UScriptStruct * PropertyCustomizationHelpers::GetStructsFromMetadataString::__anond027a7220902(const FString& InStructName)
```

Лямбда AST · строки 1304–1311

```
1303 Захват лямбды — []
1305 Объявляет — const UScriptStruct* Struct = UClass::TryFindTypeSlow<const UScriptStruct>(InStructName, EFindFirstObjectOptions::EnsureIfAmbiguous);
1306 Если (!Struct)
1308   Записывает в Struct значение LoadObject<const UScriptStruct>(nullptr, *InStructName)
1310 Возвращает Struct
```

<a id="sym-1079643"></a>

## PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1334 · function

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker(TSharedRef<IPropertyHandle> PropertyHandle,FOnClassPicked OnClassPicked,TSharedPtr<IClassViewerFilter> AdditionalClassFilter)
```

AST · строки 1334–1343

```
1336 Возвращает SPropertyEditorEditInline::GenerateClassPicker(PropertyHandle, FOnClassPicked::CreateLambda([OnClassPicked, PropertyHandle](UClass* ClassPicked) { SPropertyEditorEditInline::OnClassPicked(ClassPicked, PropertyHandle); OnClassPicked.ExecuteIfBound(ClassPicked); }), AdditionalClassFilter)
```

<a id="sym-1079644"></a>

## PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker::__anond027a7220a02

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1338 · function

```
PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker::__anond027a7220a02(UClass* ClassPicked)
```

Лямбда AST · строки 1338–1341

```
1337 Захват лямбды — [OnClassPicked, PropertyHandle]
1339 Вызывает SPropertyEditorEditInline::OnClassPicked(ClassPicked, PropertyHandle)
1340 Вызывает OnClassPicked.ExecuteIfBound(ClassPicked)
```

<a id="sym-1079645"></a>

## PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1345 · function

```
void PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(TSharedRef<IPropertyHandle> PropertyHandle,UClass * Class,EPropertyValueSetFlags::Type Flags)
```

Передаёт управление SPropertyEditorEditInline::OnClassPicked с аргументами Class, PropertyHandle, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 1345–1348

```
1347 Вызывает SPropertyEditorEditInline::OnClassPicked(Class, PropertyHandle, Flags)
```

<a id="sym-1079646"></a>

## PropertyCustomizationHelpers::Private::CanCallFunctionBasedOnParams

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1357 · function

```
bool PropertyCustomizationHelpers::Private::CanCallFunctionBasedOnParams(const UFunction * TestFunction)
```

AST · строки 1357–1377

```
1362 Если (UClass* TestFunctionOwnerClass = TestFunction->GetOwnerClass())
1364   Если (UBlueprint* Blueprint = Cast<UBlueprint>(TestFunctionOwnerClass->ClassGeneratedBy))
1366     Если (FBlueprintEditorUtils::IsEditorUtilityBlueprint(Blueprint) && Blueprint->BlueprintType == BPTYPE_FunctionLibrary)
1368       Объявляет — using namespace UE::Reflection;
1369       Возвращает TestFunction->HasMetaData(NAME_WorldContext) && DoesStaticFunctionSignatureMatch<void(TObjectPtr<UObject>)>(TestFunction)
1375 Объявляет — const bool bCanCall = TestFunction->GetBoolMetaData(NAME_CallInEditor) && (TestFunction->ParmsSize == 0);
1376 Возвращает bCanCall
```

<a id="sym-1079647"></a>

## PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1379 · function

```
void PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal(const UClass * InClass,TOptional<TFunctionRef<bool (const UFunction *)>> InFunctionFilter,TArray<UFunction * > & OutCallInEditorFunctions,EFieldIterationFlags InIterationFlags)
```

AST · строки 1379–1446

```
1382 Объявляет — static const FName NAME_DisplayPriority("DisplayPriority");
1384 Объявляет — const bool bDisallowEditorUtilityBlueprintFunctions = GetDefault<UBlueprintEditorProjectSettings>()->bDisallowEditorUtilityBlueprintFunctionsInDetailsView;
1387 Цикл — for (TFieldIterator<UFunction> FunctionIter(InClass, InIterationFlags); FunctionIter; ++FunctionIter)
1389   Объявляет — const UFunction* TestFunction = *FunctionIter;
1390   Если (CanCallFunctionBasedOnParams(TestFunction) && (!InFunctionFilter.IsSet() || InFunctionFilter.GetValue()(TestFunction)))
1392     Объявляет — const FName FunctionName = TestFunction->GetFName();
1394     Если (const bool bFunctionIsPermissible = FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(TestFunction->GetOwnerClass(), FunctionName); !bFunctionIsPermissible)
1397       Переходит к следующей итерации — continue;
1400     Если (const bool bFunctionAlreadyAdded = OutCallInEditorFunctions.ContainsByPredicate([&FunctionName](UFunction*& Func) { return Func->GetFName() == FunctionName; }); bFunctionAlreadyAdded)
1403       Переходит к следующей итерации — continue;
1406     Вызывает OutCallInEditorFunctions.Add(*FunctionIter)
1410 Если (OutCallInEditorFunctions.IsEmpty())
1412   Завершает вызов без значения
1417 Объявляет — static const FName NAME_FunctionCategory(TEXT("Category"));
1420 Вызывает OutCallInEditorFunctions.Sort([](const UFunction& A, const UFunction& B) { const int32 CategorySort = A.GetMetaData(NAME_FunctionCategory).Compare(B.GetMetaData(NAME_FunctionCategory)); if (CategorySort != 0) { return (CategorySort <= 0); } else { const FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr)); if (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr)) { DisplayPriorityA = MAX_int32; } const FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr)); if (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr)) { DisplayPriorityB = MAX_int32; } return (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB); } })
```

<a id="sym-1079648"></a>

## PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal::__anond027a7220b02

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1400 · function

```
PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal::__anond027a7220b02(UFunction*& Func)
```

Лямбда AST · строки 1400–1400

```
1400 Захват лямбды — [&FunctionName]
1400 Возвращает Func->GetFName() == FunctionName
```

<a id="sym-1079649"></a>

## PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal::__anond027a7220c02

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1421 · function

```
PropertyCustomizationHelpers::Private::GetCallInEditorFunctionsForClassInternal::__anond027a7220c02(const UFunction& A, const UFunction& B)
```

Лямбда AST · строки 1421–1445

```
1420 Захват лямбды — []
1422 Объявляет — const int32 CategorySort = A.GetMetaData(NAME_FunctionCategory).Compare(B.GetMetaData(NAME_FunctionCategory));
1423 Если (CategorySort != 0)
1425   Возвращает (CategorySort <= 0)
1427 Иначе
1429   Объявляет — const FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority);
1430   Объявляет — int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr));
1431   Если (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr))
1433     Записывает в DisplayPriorityA значение MAX_int32
1436   Объявляет — const FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority);
1437   Объявляет — int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr));
1438   Если (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr))
1440     Записывает в DisplayPriorityB значение MAX_int32
1443   Возвращает (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB)
```

<a id="sym-1079650"></a>

## PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1449 · function

```
void PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass(const UClass * InClass,TArray<UFunction * > & OutCallInEditorFunctions,EFieldIterationFlags InIterationFlags)
```

Возвращает результат Private::GetCallInEditorFunctionsForClassInternal с аргументами InClass, {}, OutCallInEditorFunctions, InIterationFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1449–1452

```
1451 Возвращает Private::GetCallInEditorFunctionsForClassInternal(InClass, {}, OutCallInEditorFunctions, InIterationFlags)
```

<a id="sym-1079651"></a>

## PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1454 · function

```
void PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass(const UClass * InClass,const TFunctionRef<bool (const UFunction *)> & InFunctionFilter,TArray<UFunction * > & OutCallInEditorFunctions,EFieldIterationFlags InIterationFlags)
```

Возвращает результат Private::GetCallInEditorFunctionsForClassInternal с аргументами InClass, InFunctionFilter, OutCallInEditorFunctions, InIterationFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1457

```
1456 Возвращает Private::GetCallInEditorFunctionsForClassInternal(InClass, InFunctionFilter, OutCallInEditorFunctions, InIterationFlags)
```

<a id="sym-1079652"></a>

## FSectionListBuilder::FSectionListBuilder

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1472 · function

```
FSectionListBuilder::FSectionListBuilder(int32 InThumbnailSize)
```

AST · строки 1472–1474

```
1473 Инициализирует — :ThumbnailSize(InThumbnailSize)
1474 Пустое тело функции.
```

<a id="sym-1079653"></a>

## FSectionListBuilder::AddSection

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1483 · function

```
void FSectionListBuilder::AddSection(int32 LodIndex,int32 SectionIndex,FName InMaterialSlotName,int32 InMaterialSlotIndex,FName InOriginalMaterialSlotName,const TMap<int32,FName> & InAvailableMaterialSlotName,const UMaterialInterface * Material,bool IsSectionUsingCloth,bool bIsChunkSection,int32 DefaultMaterialIndex)
```

AST · строки 1483–1511

```
1485 Объявляет — FSectionListItem SectionItem(LodIndex, SectionIndex, InMaterialSlotName, InMaterialSlotIndex, InOriginalMaterialSlotName, InAvailableMaterialSlotName, Material, IsSectionUsingCloth, ThumbnailSize, bIsChunkSection, DefaultMaterialIndex);
1486 Если (!Sections.Contains(SectionItem))
1488   Вызывает Sections.Add(SectionItem)
1489   Если (!SectionsByLOD.Contains(SectionItem.LodIndex))
1491     Объявляет — TArray<FSectionListItem> LodSectionsArray;
1492     Вызывает LodSectionsArray.Add(SectionItem)
1493     Вызывает SectionsByLOD.Add(SectionItem.LodIndex, LodSectionsArray)
1495   Иначе
1498     Объявляет — TArray<FSectionListItem> &ExistingSections = *SectionsByLOD.Find(SectionItem.LodIndex);
1499     Цикл — for (int32 ExistingSectionIndex = 0; ExistingSectionIndex < ExistingSections.Num(); ++ExistingSectionIndex)
1501       Объявляет — const FSectionListItem &ExistingSectionItem = ExistingSections[ExistingSectionIndex];
1502       Если (ExistingSectionItem.LodIndex == LodIndex && ExistingSectionItem.SectionIndex == SectionIndex)
1504         Вызывает ExistingSections.RemoveAt(ExistingSectionIndex)
1505         Выходит из ближайшего цикла или switch — break;
1508     Вызывает ExistingSections.Add(SectionItem)
```

<a id="sym-1079654"></a>

## FSectionListBuilder::Empty

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1514 · function

```
void FSectionListBuilder::Empty()
```

AST · строки 1514–1518

```
1516 Вызывает Sections.Reset()
1517 Вызывает SectionsByLOD.Reset()
```

<a id="sym-1079655"></a>

## FSectionListBuilder::Sort

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1521 · function

```
void FSectionListBuilder::Sort()
```

AST · строки 1521–1532

```
1523 Операция — struct FSortByIndex { bool operator()(const FSectionListItem& A, const FSectionListItem& B) const { return (A.LodIndex == B.LodIndex) ? A.SectionIndex < B.SectionIndex : A.LodIndex < B.LodIndex; } }
1531 Вызывает Sections.Sort(FSortByIndex())
```

<a id="sym-1079656"></a>

## FSectionListBuilder::Sort::FSortByIndex::operator ()

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1525 · function

```
bool FSectionListBuilder::Sort::FSortByIndex::operator ()(const FSectionListItem & A,const FSectionListItem & B) const
```

AST · строки 1525–1528

```
1527 Возвращает (A.LodIndex == B.LodIndex) ? A.SectionIndex < B.SectionIndex : A.LodIndex < B.LodIndex
```

<a id="sym-1079657"></a>

## FSectionListBuilder::GetNumSections

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1535 · function

```
uint32 FSectionListBuilder::GetNumSections() const
```

Возвращает результат Sections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1538

```
1537 Возвращает Sections.Num()
```

<a id="sym-1079658"></a>

## FSectionListBuilder::GetNumSections

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1540 · function

```
uint32 FSectionListBuilder::GetNumSections(int32 LodIndex) const
```

AST · строки 1540–1543

```
1542 Возвращает SectionsByLOD.Contains(LodIndex) ? SectionsByLOD.Find(LodIndex)->Num() : 0
```

<a id="sym-1079659"></a>

## FSectionItemView::Create

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1567 · function

```
TSharedRef<FSectionItemView> FSectionItemView::Create(const FSectionListItem & Section,FOnSectionChanged InOnSectionChanged,FOnGenerateWidgetsForSection InOnGenerateNameWidgetsForSection,FOnGenerateWidgetsForSection InOnGenerateWidgetsForSection,FOnResetSectionToDefaultClicked InOnResetToDefaultClicked,int32 InMultipleSectionCount,int32 InThumbnailSize)
```

AST · строки 1567–1577

```
1576 Возвращает MakeShareable(new FSectionItemView(Section, InOnSectionChanged, InOnGenerateNameWidgetsForSection, InOnGenerateWidgetsForSection, InOnResetToDefaultClicked, InMultipleSectionCount, InThumbnailSize))
```

<a id="sym-1079660"></a>

## FSectionItemView::CreateNameContent

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1579 · function

```
TSharedRef<SWidget> FSectionItemView::CreateNameContent()
```

AST · строки 1579–1598

```
1581 Объявляет — FFormatNamedArguments Arguments;
1582 Вызывает Arguments.Add(TEXT("SectionIndex"), SectionItem.SectionIndex)
1583 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("SectionIndex", "Section {SectionIndex}"), Arguments)) ] + SVerticalBox::Slot() .Padding(0.0f, 4.0f) .AutoHeight() [ OnGenerateCustomNameWidgets.IsBound() ? OnGenerateCustomNameWidgets.Execute(SectionItem.LodIndex, SectionItem.SectionIndex) : StaticCastSharedRef<SWidget>(SNullWidget::NullWidget) ]
```

<a id="sym-1079661"></a>

## FSectionItemView::CreateValueContent

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1600 · function

```
TSharedRef<SWidget> FSectionItemView::CreateValueContent(const TSharedPtr<FAssetThumbnailPool> & ThumbnailPool)
```

AST · строки 1600–1712

```
1602 Объявляет — FFormatNamedArguments Arguments;
1603 Вызывает Arguments.Add(TEXT("DefaultMaterialIndex"), SectionItem.DefaultMaterialIndex)
1604 Объявляет — FText BaseMaterialSlotTooltip = SectionItem.DefaultMaterialIndex != SectionItem.MaterialSlotIndex ? FText::Format(LOCTEXT("SectionIndex_BaseMaterialSlotNameTooltip", "This section material slot was change from the default value [{DefaultMaterialIndex}]."), Arguments) : FText::GetEmpty();
1605 Объявляет — FText MaterialSlotNameTooltipText = SectionItem.IsSectionUsingCloth ? FText(LOCTEXT("SectionIndex_MaterialSlotNameTooltip", "Cannot change the material slot when the mesh section use the cloth system.")) : BaseMaterialSlotTooltip;
1606 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) .Visibility(SectionItem.bIsChunkSection ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SPropertyEditorAsset) .ObjectPath(SectionItem.Material->GetPathName()) .Class(UMaterialInterface::StaticClass()) .DisplayThumbnail(true) .ThumbnailSize(FIntPoint(ThumbnailSize, ThumbnailSize)) .DisplayUseSelected(false) .AllowClear(false) .DisplayBrowse(false) .EnableContentPicker(false) .ThumbnailPool(ThumbnailPool) .DisplayCompactSize(true) .CustomContentSlot() [ SNew( SBox ) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Right) .MinDesiredWidth(65.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SectionListItemMaterialSlotNameLabel", "Material Slot")) .ToolTipText(MaterialSlotNameTooltipText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .MinDesiredWidth(210.0f) [ //Material Slot Name SNew(SComboButton) .OnGetMenuContent(this, &FSectionItemView::OnGetMaterialSlotNameMenuForSection) .VAlign(VAlign_Center) .ContentPadding(2.0f) .IsEnabled(!SectionItem.IsSectionUsingCloth) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSectionItemView::GetCurrentMaterialSlotName) .ToolTipText(MaterialSlotNameTooltipText) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ OnGenerateCustomSectionWidgets.IsBound() ? OnGenerateCustomSectionWidgets.Execute(SectionItem.LodIndex, SectionItem.SectionIndex) : StaticCastSharedRef<SWidget>(SNullWidget::NullWidget) ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) .Visibility(SectionItem.bIsChunkSection ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SectionListItemChunkSectionValueLabel", "Chunked")) ] ] ]
```

<a id="sym-1079662"></a>

## FSectionItemView::FSectionItemView

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1716 · function

```
FSectionItemView::FSectionItemView(const FSectionListItem & InSection,FOnSectionChanged & InOnSectionChanged,FOnGenerateWidgetsForSection & InOnGenerateNameWidgets,FOnGenerateWidgetsForSection & InOnGenerateSectionWidgets,FOnResetSectionToDefaultClicked & InOnResetToDefaultClicked,int32 InMultipleSectionCount,int32 InThumbnailSize)
```

AST · строки 1716–1732

```
1723 Инициализирует — : SectionItem(InSection) , OnSectionChanged(InOnSectionChanged) , OnGenerateCustomNameWidgets(InOnGenerateNameWidgets) , OnGenerateCustomSectionWidgets(InOnGenerateSectionWidgets) , OnResetToDefaultClicked(InOnResetToDefaultClicked) , MultipleSectionCount(InMultipleSectionCount) , ThumbnailSize(InThumbnailSize)
1730 Пустое тело функции.
```

<a id="sym-1079663"></a>

## FSectionItemView::OnGetMaterialSlotNameMenuForSection

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1734 · function

```
TSharedRef<SWidget> FSectionItemView::OnGetMaterialSlotNameMenuForSection()
```

AST · строки 1734–1753

```
1736 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1739 Перебор — for (auto kvp : SectionItem.AvailableMaterialSlotName)
1741   Объявляет — FName AvailableMaterialSlotName = kvp.Value;
1742   Объявляет — int32 AvailableMaterialSlotIndex = kvp.Key;
1744   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FSectionItemView::SetMaterialSlotName, AvailableMaterialSlotIndex, AvailableMaterialSlotName));
1746   Объявляет — FString MaterialSlotDisplayName;
1747   Вызывает AvailableMaterialSlotName.ToString(MaterialSlotDisplayName)
1748   Записывает в MaterialSlotDisplayName значение TEXT("[") + FString::FromInt(kvp.Key) + TEXT("] ") + MaterialSlotDisplayName
1749   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(MaterialSlotDisplayName), LOCTEXT("BrowseAvailableMaterialSlotName_ToolTip", "Set the material slot name for this section"), FSlateIcon(), Action)
1752 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1079664"></a>

## FSectionItemView::SetMaterialSlotName

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1755 · function

```
void FSectionItemView::SetMaterialSlotName(int32 MaterialSlotIndex,FName NewSlotName)
```

Передаёт управление OnSectionChanged.ExecuteIfBound с аргументами SectionItem.LodIndex, SectionItem.SectionIndex, MaterialSlotIndex, NewSlotName. Сам вызов записан как отдельная инструкция.

AST · строки 1755–1758

```
1757 Вызывает OnSectionChanged.ExecuteIfBound(SectionItem.LodIndex, SectionItem.SectionIndex, MaterialSlotIndex, NewSlotName)
```

<a id="sym-1079665"></a>

## FSectionItemView::GetCurrentMaterialSlotName

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1760 · function

```
FText FSectionItemView::GetCurrentMaterialSlotName() const
```

AST · строки 1760–1771

```
1762 Объявляет — FString MaterialSlotDisplayName;
1763 Вызывает SectionItem.MaterialSlotName.ToString(MaterialSlotDisplayName)
1764 Объявляет — FString MaterialSlotRemapString = TEXT("");
1765 Если (SectionItem.DefaultMaterialIndex != INDEX_NONE && SectionItem.DefaultMaterialIndex != SectionItem.MaterialSlotIndex)
1767   Записывает в MaterialSlotRemapString значение TEXT(" (Modified)")
1769 Записывает в MaterialSlotDisplayName значение TEXT("[") + FString::FromInt(SectionItem.MaterialSlotIndex) + TEXT("] ") + MaterialSlotDisplayName + MaterialSlotRemapString
1770 Возвращает FText::FromString(MaterialSlotDisplayName)
```

<a id="sym-1079666"></a>

## FSectionItemView::OnResetToBaseClicked

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1776 · function

```
void FSectionItemView::OnResetToBaseClicked(TSharedRef<IPropertyHandle> PropertyHandle)
```

Передаёт управление OnResetToDefaultClicked.ExecuteIfBound с аргументами SectionItem.LodIndex, SectionItem.SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1776–1779

```
1778 Вызывает OnResetToDefaultClicked.ExecuteIfBound(SectionItem.LodIndex, SectionItem.SectionIndex)
```

<a id="sym-1079667"></a>

## FSectionList::FSectionList

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1792 · function

```
FSectionList::FSectionList(IDetailLayoutBuilder & InDetailLayoutBuilder,FSectionListDelegates & InSectionListDelegates,bool bInInitiallyCollapsed,int32 InThumbnailSize,int32 InSectionsLodIndex,FName InSectionListName)
```

AST · строки 1792–1801

```
1793 Инициализирует — : SectionListDelegates(InSectionListDelegates) , DetailLayoutBuilder(InDetailLayoutBuilder) , SectionListBuilder(new FSectionListBuilder(InThumbnailSize)) , bInitiallyCollapsed(bInInitiallyCollapsed) , SectionListName(InSectionListName) , ThumbnailSize(InThumbnailSize) , SectionsLodIndex(InSectionsLodIndex)
1800 Пустое тело функции.
```

<a id="sym-1079668"></a>

## FSectionList::OnDisplaySectionsForLod

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1803 · function

```
void FSectionList::OnDisplaySectionsForLod(int32 LodIndex)
```

AST · строки 1803–1812

```
1806 Вызывает ExpandedSlots.Add(LodIndex)
1808 Вызывает SectionListBuilder->Empty()
1809 Вызывает SectionListDelegates.OnGetSections.ExecuteIfBound(*SectionListBuilder)
1811 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1079669"></a>

## FSectionList::OnHideSectionsForLod

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1814 · function

```
void FSectionList::OnHideSectionsForLod(int32 SlotIndex)
```

AST · строки 1814–1824

```
1817 Вызывает ExpandedSlots.Remove(SlotIndex)
1820 Вызывает SectionListBuilder->Empty()
1821 Вызывает SectionListDelegates.OnGetSections.ExecuteIfBound(*SectionListBuilder)
1823 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1079670"></a>

## FSectionList::Tick

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1827 · function

```
void FSectionList::Tick(float DeltaTime)
```

AST · строки 1827–1865

```
1830 Если (SectionListDelegates.OnGetSections.IsBound())
1833   Объявляет — bool bRefrestSectionList = false;
1836   Вызывает SectionListBuilder->Empty()
1837   Вызывает SectionListDelegates.OnGetSections.ExecuteIfBound(*SectionListBuilder)
1839   Если (SectionListBuilder->GetNumSections() != DisplayedSections.Num())
1842     Записывает в bRefrestSectionList значение true
1844   Иначе
1847     Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionListBuilder->Sections.Num(); ++SectionIndex)
1849       Объявляет — const FSectionListItem& Item = SectionListBuilder->Sections[SectionIndex];
1852       Если (!DisplayedSections.IsValidIndex(SectionIndex) || DisplayedSections[SectionIndex] != Item)
1854         Записывает в bRefrestSectionList значение true
1855         Выходит из ближайшего цикла или switch — break;
1860   Если (bRefrestSectionList)
1862     Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1079671"></a>

## FSectionList::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1867 · function

```
void FSectionList::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1867–1878

```
1869 Вызывает NodeRow.CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnCopySectionList), FCanExecuteAction::CreateSP(this, &FSectionList::OnCanCopySectionList)))
1870 Вызывает NodeRow.PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnPasteSectionList)))
1872 Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SectionHeaderTitle", "Sections")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1079672"></a>

## FSectionList::GenerateChildContent

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1880 · function

```
void FSectionList::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1880–1922

```
1882 Вызывает ViewedSections.Empty()
1883 Вызывает DisplayedSections.Empty()
1884 Если (SectionListBuilder->GetNumSections() > 0)
1886   Записывает в DisplayedSections значение SectionListBuilder->Sections
1888   Вызывает SectionListBuilder->Sort()
1889   Объявляет — TArray<FSectionListItem>& Sections = SectionListBuilder->Sections;
1891   Объявляет — int32 CurrentLODIndex = INDEX_NONE;
1892   Объявляет — bool bDisplayAllSectionsInSlot = true;
1893   Цикл — for (auto It = Sections.CreateConstIterator(); It; ++It)
1895     Объявляет — const FSectionListItem& Section = *It;
1897     Записывает в CurrentLODIndex значение Section.LodIndex
1900     Если (bDisplayAllSectionsInSlot)
1902       Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow(Section.Material.IsValid() ? FText::FromString(Section.Material->GetName()) : FText::GetEmpty());
1903       Вызывает AddSectionItem(ChildRow, CurrentLODIndex, FSectionListItem(CurrentLODIndex, Section.SectionIndex, Section.MaterialSlotName, Section.MaterialSlotIndex, Section.OriginalMaterialSlotName, Section.AvailableMaterialSlotName, Section.Material.Get(), Section.IsSectionUsingCloth, ThumbnailSize, Section.bIsChunkSection, Section.DefaultMaterialIndex), !bDisplayAllSectionsInSlot)
1907 Иначе
1909   Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow(LOCTEXT("NoSections", "No Sections"));
1911   Операция — ChildRow [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoSections", "No Sections")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1079673"></a>

## FSectionList::OnCanCopySectionList

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1924 · function

```
bool FSectionList::OnCanCopySectionList() const
```

AST · строки 1924–1932

```
1926 Если (SectionListDelegates.OnCanCopySectionList.IsBound())
1928   Возвращает SectionListDelegates.OnCanCopySectionList.Execute()
1931 Возвращает false
```

<a id="sym-1079674"></a>

## FSectionList::OnCopySectionList

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1934 · function

```
void FSectionList::OnCopySectionList()
```

AST · строки 1934–1940

```
1936 Если (SectionListDelegates.OnCopySectionList.IsBound())
1938   Вызывает SectionListDelegates.OnCopySectionList.Execute()
```

<a id="sym-1079675"></a>

## FSectionList::OnPasteSectionList

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1942 · function

```
void FSectionList::OnPasteSectionList()
```

AST · строки 1942–1948

```
1944 Если (SectionListDelegates.OnPasteSectionList.IsBound())
1946   Вызывает SectionListDelegates.OnPasteSectionList.Execute()
```

<a id="sym-1079676"></a>

## FSectionList::OnCanCopySectionItem

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1950 · function

```
bool FSectionList::OnCanCopySectionItem(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 1950–1958

```
1952 Если (SectionListDelegates.OnCanCopySectionItem.IsBound())
1954   Возвращает SectionListDelegates.OnCanCopySectionItem.Execute(LODIndex, SectionIndex)
1957 Возвращает false
```

<a id="sym-1079677"></a>

## FSectionList::OnCopySectionItem

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1960 · function

```
void FSectionList::OnCopySectionItem(int32 LODIndex,int32 SectionIndex)
```

AST · строки 1960–1966

```
1962 Если (SectionListDelegates.OnCopySectionItem.IsBound())
1964   Вызывает SectionListDelegates.OnCopySectionItem.Execute(LODIndex, SectionIndex)
```

<a id="sym-1079678"></a>

## FSectionList::OnPasteSectionItem

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1968 · function

```
void FSectionList::OnPasteSectionItem(int32 LODIndex,int32 SectionIndex)
```

AST · строки 1968–1974

```
1970 Если (SectionListDelegates.OnPasteSectionItem.IsBound())
1972   Вызывает SectionListDelegates.OnPasteSectionItem.Execute(LODIndex, SectionIndex)
```

<a id="sym-1079679"></a>

## FSectionList::OnEnableSectionItem

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1976 · function

```
void FSectionList::OnEnableSectionItem(int32 LodIndex,int32 SectionIndex,bool bEnable)
```

Передаёт управление SectionListDelegates.OnEnableSectionItem.ExecuteIfBound с аргументами LodIndex, SectionIndex, bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 1976–1979

```
1978 Вызывает SectionListDelegates.OnEnableSectionItem.ExecuteIfBound(LodIndex, SectionIndex, bEnable)
```

<a id="sym-1079680"></a>

## FSectionList::AddSectionItem

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 1981 · function

```
void FSectionList::AddSectionItem(FDetailWidgetRow & Row,int32 LodIndex,const struct FSectionListItem & Item,bool bDisplayLink)
```

AST · строки 1981–2036

```
1983 Объявляет — uint32 NumSections = SectionListBuilder->GetNumSections(LodIndex);
1985 Объявляет — bool bIsChunkSection = Item.bIsChunkSection;
1986 Объявляет — TSharedRef<FSectionItemView> NewView = FSectionItemView::Create(Item, SectionListDelegates.OnSectionChanged, SectionListDelegates.OnGenerateCustomNameWidgets, SectionListDelegates.OnGenerateCustomSectionWidgets, SectionListDelegates.OnResetSectionToDefaultClicked, NumSections, ThumbnailSize);
1988 Объявляет — TSharedPtr<SWidget> RightSideContent;
1989 Если (bDisplayLink)
1991   Объявляет — FFormatNamedArguments Arguments;
1992   Вызывает Arguments.Add(TEXT("NumSections"), NumSections)
1994   Записывает в RightSideContent значение SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SHyperlink) .TextStyle(FAppStyle::Get(), "MaterialList.HyperlinkStyle") .Text(FText::Format(LOCTEXT("DisplayAllSectionLinkText", "Display {NumSections} Sections"), Arguments)) .ToolTipText(LOCTEXT("DisplayAllSectionLink_ToolTip", "Display all Sections. Drag and drop a Section here to replace all Sections.")) .OnNavigate(this, &FSectionList::OnDisplaySectionsForLod, LodIndex) ]
2006 Иначе
2008   Записывает в RightSideContent значение NewView->CreateValueContent(DetailLayoutBuilder.GetThumbnailPool())
2009   Вызывает ViewedSections.Add(NewView)
2013 Если (!bIsChunkSection)
2015   Вызывает Row.CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnCopySectionItem, LodIndex, Item.SectionIndex), FCanExecuteAction::CreateSP(this, &FSectionList::OnCanCopySectionItem, LodIndex, Item.SectionIndex)))
2016   Вызывает Row.PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnPasteSectionItem, LodIndex, Item.SectionIndex)))
2018   Если (SectionListDelegates.OnEnableSectionItem.IsBound())
2020     Вызывает Row.AddCustomContextMenuAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnEnableSectionItem, LodIndex, Item.SectionIndex, true)), LOCTEXT("SectionItemContexMenu_Enable", "Enable"))
2021     Вызывает Row.AddCustomContextMenuAction(FUIAction(FExecuteAction::CreateSP(this, &FSectionList::OnEnableSectionItem, LodIndex, Item.SectionIndex, false)), LOCTEXT("SectionItemContexMenu_Disable", "Disable"))
2025 Вызывает Row.RowTag(SectionListName)
2026 Операция — Row.NameContent() [ NewView->CreateNameContent() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) // no maximum [ RightSideContent.ToSharedRef() ]
```

<a id="sym-1079681"></a>

## SMaterialSlotWidget::Construct

Source/Editor/PropertyEditor/Private/PropertyCustomizationHelpers.cpp, строка 2039 · function

```
void SMaterialSlotWidget::Construct(const FArguments & InArgs,int32 SlotIndex,bool bIsMaterialUsed)
```

AST · строки 2039–2099

```
2041 Объявляет — TSharedPtr<SHorizontalBox> SlotNameBox;
2043 Объявляет — TSharedRef<SWidget> DeleteButton = PropertyCustomizationHelpers::MakeDeleteButton( InArgs._OnDeleteMaterialSlot, LOCTEXT("CustomNameMaterialNotUsedDeleteTooltip", "Delete this material slot"), InArgs._CanDeleteMaterialSlot);
2049 Вызывает DeleteButton->SetVisibility(InArgs._DeleteMaterialSlotVisibility)
2051 Операция — ChildSlot [ SAssignNew(SlotNameBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaterialArrayNameLabelStringKey", "Slot")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5.0f, 0.0f, 0.0f,0.0f) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredWidth(160.0f) [ SNew(SEditableTextBox) .Text(InArgs._MaterialName) .IsReadOnly(InArgs._IsMaterialSlotNameReadOnly) .OnTextChanged(InArgs._OnMaterialNameChanged) .OnTextCommitted(InArgs._OnMaterialNameCommitted) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
2086 Если (bIsMaterialUsed)
2088   Вызывает DeleteButton->SetEnabled(false)
2092 Операция — SlotNameBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2) [ DeleteButton ]
```

<a id="sym-1079682"></a>

## PropertyEditorPolicy::GetArchetype

Source/Editor/PropertyEditor/Private/PropertyEditorArchetypePolicy.cpp, строка 8 · function

```
UObject * PropertyEditorPolicy::GetArchetype(const UObject * Object)
```

Возвращает результат FPropertyNode::GetArchetype с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FPropertyNode::GetArchetype(Object)
```

<a id="sym-1079683"></a>

## PropertyEditorPolicy::RegisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyEditorArchetypePolicy.cpp, строка 13 · function

```
void PropertyEditorPolicy::RegisterArchetypePolicy(IArchetypePolicy * Policy)
```

Передаёт управление FPropertyNode::RegisterArchetypePolicy с аргументами Policy. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FPropertyNode::RegisterArchetypePolicy(Policy)
```

<a id="sym-1079684"></a>

## PropertyEditorPolicy::UnregisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyEditorArchetypePolicy.cpp, строка 18 · function

```
void PropertyEditorPolicy::UnregisterArchetypePolicy(IArchetypePolicy * Policy)
```

Передаёт управление FPropertyNode::UnregisterArchetypePolicy с аргументами Policy. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FPropertyNode::UnregisterArchetypePolicy(Policy)
```

<a id="sym-1079685"></a>

## UE::PropertyEditor::Internal::IsJsonString

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 15 · function

```
bool UE::PropertyEditor::Internal::IsJsonString(const FString & InStr)
```

AST · строки 15–26

```
17 Если (InStr.IsEmpty())
19   Возвращает false
23 Объявляет — TSharedPtr<FJsonObject> UnusedJsonObject;
24 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(*InStr);
25 Возвращает FJsonSerializer::Deserialize(JsonReader, UnusedJsonObject)
```

<a id="sym-1079686"></a>

## UE::PropertyEditor::Internal::TryWriteClipboard

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 28 · function

```
bool UE::PropertyEditor::Internal::TryWriteClipboard(const TMap<FName,FString> & InTaggedClipboardPairs,FString & OutClipboardStr)
```

AST · строки 28–47

```
30 Объявляет — const TSharedPtr<FJsonObject> RootJsonObject = MakeShared<FJsonObject>();
31 Объявляет — TArray<TSharedPtr<FJsonValue>> TaggedValuesJson;
32 Вызывает TaggedValuesJson.Reserve(InTaggedClipboardPairs.Num())
33 Перебор — for (const TPair<FName, FString>& TaggedPair : InTaggedClipboardPairs)
35   Объявляет — TArray<TSharedPtr<FJsonValue>> TaggedPairJson;
36   Вызывает TaggedPairJson.Reserve(2)
38   Вызывает TaggedPairJson.Add(MakeShared<FJsonValueString>(TaggedPair.Key.ToString()))
39   Вызывает TaggedPairJson.Add(MakeShared<FJsonValueString>(TaggedPair.Value))
41   Вызывает TaggedValuesJson.Add(MakeShared<FJsonValueArray>(MoveTemp(TaggedPairJson)))
43 Вызывает RootJsonObject->SetArrayField(ClipboardMapKeyName, TaggedValuesJson)
45 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutClipboardStr);
46 Возвращает FJsonSerializer::Serialize(RootJsonObject.ToSharedRef(), JsonWriter)
```

<a id="sym-1079687"></a>

## UE::PropertyEditor::Internal::TryParseClipboard

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 49 · function

```
bool UE::PropertyEditor::Internal::TryParseClipboard(const FString & InClipboardStr,TMap<FName,FString> & OutTaggedClipboard)
```

AST · строки 49–81

```
51 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
52 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(InClipboardStr);
53 Если (FJsonSerializer::Deserialize(JsonReader, RootJsonObject))
55   Объявляет — const TArray<TSharedPtr<FJsonValue>>* TaggedValueArray = nullptr;
56   Если (RootJsonObject->TryGetArrayField(ClipboardMapKeyName, TaggedValueArray))
58     Вызывает OutTaggedClipboard.Reserve(TaggedValueArray->Num())
59     Перебор — for (const TSharedPtr<FJsonValue>& TaggedValueEntry : *TaggedValueArray)
61       Объявляет — const TArray<TSharedPtr<FJsonValue>>* TaggedValuePair = nullptr;
62       Если (TaggedValueEntry->TryGetArray(TaggedValuePair))
65         Если (TaggedValuePair->Num() < 2)
67           Переходит к следующей итерации — continue;
70         Объявляет — FString TagName = (*TaggedValuePair)[0]->AsString();
71         Объявляет — FString TagValue = (*TaggedValuePair)[1]->AsString();
73         Вызывает OutTaggedClipboard.Add(FName(TagName), TagValue)
76     Возвращает true
80 Возвращает false
```

<a id="sym-1079688"></a>

## FPropertyEditorClipboard::Get

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 84 · function

```
TSharedRef<FPropertyEditorClipboard> FPropertyEditorClipboard::Get()
```

AST · строки 84–88

```
86 Объявляет — static TSharedRef<FPropertyEditorClipboard> Instance = MakeShared<FPropertyEditorClipboard>();
87 Возвращает Instance
```

<a id="sym-1079689"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 90 · function

```
void FPropertyEditorClipboard::ClipboardCopy(const TCHAR * Str)
```

AST · строки 90–94

```
92 Вызывает FPropertyEditorClipboard::Get()->ClipboardContents.Reset()
93 Вызывает FPlatformApplicationMisc::ClipboardCopy(Str)
```

<a id="sym-1079690"></a>

## EncodeClipboardCopy

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 96 · function

```
bool EncodeClipboardCopy(const TMap<FName,FString> & InTaggedClipboard)
```

AST с фрагментами · строки 96–117

```
98 Объявляет — FString ClipboardStr;
99 Если (UE::PropertyEditor::Internal::TryWriteClipboard(InTaggedClipboard, ClipboardStr))
102   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardStr)
105   Возвращает true
109 Вызывает UE_LOGF(LogPropertyNode, Warning, "Failed to encode tagged clipboard as json.")
112 Если (const FString* DefaultClipboardStr = InTaggedClipboard.Find(NAME_None))
114   Вызывает FPlatformApplicationMisc::ClipboardCopy(**DefaultClipboardStr)
116 Возвращает false
```

<a id="sym-1079691"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 119 · function

```
void FPropertyEditorClipboard::ClipboardCopy(const TCHAR * Str,FName Tag)
```

AST · строки 119–135

```
123 Если (Tag == NAME_None)
125   Возвращает ClipboardCopy(Str)
128 Объявляет — TMap<FName, FString>& TaggedContents = FPropertyEditorClipboard::Get()->ClipboardContents;
129 Вызывает TaggedContents.Reset()
131 Вызывает TaggedContents.Add(NAME_None, Str)
132 Вызывает TaggedContents.Add(Tag, Str)
134 Вызывает EncodeClipboardCopy(TaggedContents)
```

<a id="sym-1079692"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 137 · function

```
void FPropertyEditorClipboard::ClipboardCopy(TUniqueFunction<void (TMap<FName,FString> &)> && TagMappingFunc)
```

AST · строки 137–144

```
140 Объявляет — TMap<FName, FString>& TaggedContents = FPropertyEditorClipboard::Get()->ClipboardContents;
141 Вызывает TaggedContents.Reset()
143 Вызывает ClipboardAppend(MoveTemp(TagMappingFunc))
```

<a id="sym-1079693"></a>

## FPropertyEditorClipboard::ClipboardAppend

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 146 · function

```
void FPropertyEditorClipboard::ClipboardAppend(TUniqueFunction<void (TMap<FName,FString> &)> && TagMappingFunc)
```

AST · строки 146–153

```
148 Объявляет — TMap<FName, FString>& TaggedContents = FPropertyEditorClipboard::Get()->ClipboardContents;
150 Вызывает TagMappingFunc(TaggedContents)
152 Вызывает EncodeClipboardCopy(TaggedContents)
```

<a id="sym-1079694"></a>

## FPropertyEditorClipboard::ClipboardPaste

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 155 · function

```
bool FPropertyEditorClipboard::ClipboardPaste(FString & Dest)
```

AST · строки 155–159

```
157 Вызывает FPlatformApplicationMisc::ClipboardPaste(Dest)
158 Возвращает true
```

<a id="sym-1079695"></a>

## FPropertyEditorClipboard::ClipboardPaste

Source/Editor/PropertyEditor/Private/PropertyEditorClipboard.cpp, строка 161 · function

```
bool FPropertyEditorClipboard::ClipboardPaste(FString & Dest,FName Tag)
```

AST · строки 161–175

```
163 Если (Tag != NAME_None)
166   Если (FString* ClipboardText = FPropertyEditorClipboard::Get()->ClipboardContents.Find(Tag))
168     Записывает в Dest значение *ClipboardText
169     Возвращает true
174 Возвращает ClipboardPaste(Dest)
```

<a id="sym-1079696"></a>

## UE::PropertyEditor::Internal::IsJsonString

Source/Editor/PropertyEditor/Private/PropertyEditorClipboardPrivate.h, строка 15 · prototype

```
bool UE::PropertyEditor::Internal::IsJsonString(const FString & InStr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079685)

<a id="sym-1079697"></a>

## UE::PropertyEditor::Internal::TryWriteClipboard

Source/Editor/PropertyEditor/Private/PropertyEditorClipboardPrivate.h, строка 16 · prototype

```
bool UE::PropertyEditor::Internal::TryWriteClipboard(const TMap<FName,FString> & InTaggedClipboardPairs,FString & OutClipboardStr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079686)

<a id="sym-1079698"></a>

## UE::PropertyEditor::Internal::TryParseClipboard

Source/Editor/PropertyEditor/Private/PropertyEditorClipboardPrivate.h, строка 17 · prototype

```
bool UE::PropertyEditor::Internal::TryParseClipboard(const FString & InClipboardStr,TMap<FName,FString> & OutTaggedClipboard)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079687)

<a id="sym-1079699"></a>

## UE::PropertyEditor::Internal::FClipboardData::Reset

Source/Editor/PropertyEditor/Private/PropertyEditorClipboardPrivate.h, строка 38 · function

```
void UE::PropertyEditor::Internal::FClipboardData::Reset()
```

AST · строки 38–45

```
40 Вызывает Content.Reset()
41 Записывает в bIsApplicable значение false
42 Записывает в PreviousPropertyHandleNum значение INDEX_NONE
43 Вызывает PropertyValues.Reset()
44 Вызывает PropertyNames.Reset()
```

<a id="sym-1079700"></a>

## UE::PropertyEditor::Internal::FClipboardData::Reserve

Source/Editor/PropertyEditor/Private/PropertyEditorClipboardPrivate.h, строка 47 · function

```
void UE::PropertyEditor::Internal::FClipboardData::Reserve(const int32 & InNum)
```

AST · строки 47–51

```
49 Вызывает PropertyValues.Reserve(InNum)
50 Вызывает PropertyNames.Reserve(InNum)
```

<a id="sym-1079701"></a>

## FPropertyEditorCommands::FPropertyEditorCommands

Source/Editor/PropertyEditor/Private/PropertyEditorCommands.cpp, строка 8 · function

```
FPropertyEditorCommands::FPropertyEditorCommands()
```

AST · строки 8–17

```
9 Инициализирует — : TCommands<FPropertyEditorCommands> ( TEXT("PropertyEditor"), LOCTEXT("PropertyEditorContext", "Property Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
16 Пустое тело функции.
```

<a id="sym-1079702"></a>

## FPropertyEditorCommands::RegisterCommands

Source/Editor/PropertyEditor/Private/PropertyEditorCommands.cpp, строка 19 · function

```
void FPropertyEditorCommands::RegisterCommands()
```

AST · строки 19–23

```
21 Вызывает UI_COMMAND(ExpandAll, "Expand All", "Expand all elements in this details view", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::X))
22 Вызывает UI_COMMAND(CollapseAll, "Collapse All", "Collapse all elements in this details view", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
```

<a id="sym-1079703"></a>

## UE::PropertyEditor::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyEditorCopyPaste.cpp, строка 10 · function

```
FString UE::PropertyEditor::GetPropertyPath(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

Возвращает результат Private::GetPropertyPath с аргументами  [InPropertyHandle] { return InPropertyHandle; }, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–15

```
12 Возвращает Private::GetPropertyPath( [InPropertyHandle] { return InPropertyHandle; }, {})
```

<a id="sym-1079704"></a>

## UE::PropertyEditor::GetPropertyPath::__anon771d8e350102

Source/Editor/PropertyEditor/Private/PropertyEditorCopyPaste.cpp, строка 13 · function

```
UE::PropertyEditor::GetPropertyPath::__anon771d8e350102
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [InPropertyHandle]
13 Возвращает InPropertyHandle
```

<a id="sym-1079705"></a>

## UE::PropertyEditor::TagMatchesProperty

Source/Editor/PropertyEditor/Private/PropertyEditorCopyPaste.cpp, строка 17 · function

```
bool UE::PropertyEditor::TagMatchesProperty(const FString & InTag,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 17–28

```
19 Если (InTag.IsEmpty())
21   Возвращает true
24 Объявляет — const FString PropertyPath = UE::PropertyEditor::GetPropertyPath(InPropertyHandle);
27 Возвращает InTag.Equals(PropertyPath)
```

<a id="sym-1079706"></a>

## UE::PropertyEditor::Private::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyEditorCopyPaste.cpp, строка 32 · function

```
FString UE::PropertyEditor::Private::GetPropertyPath(TUniqueFunction<const TSharedPtr<IPropertyHandle> ()> && GetPropertyHandle,TUniqueFunction<const TSharedPtr<FPropertyNode> ()> && GetPropertyNode)
```

AST · строки 32–59

```
36 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
37 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
39   Объявляет — FString PropertyPath = PropertyHandle->GeneratePathToProperty();
40   Если (!PropertyPath.IsEmpty())
42     Возвращает PropertyPath
46 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = nullptr;
47 Если (GetPropertyNode)
49   Записывает в PropertyNode значение GetPropertyNode()
52 Если (!PropertyNode && PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
54   Записывает в PropertyNode значение StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode()
57 Объявляет — const static FString EmptyString = TEXT("");
58 Возвращает PropertyNode.IsValid() ? PropertyNode->GetPropertyPath() : EmptyString
```

<a id="sym-1079707"></a>

## UE::PropertyEditor::Private::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyEditorCopyPastePrivate.h, строка 13 · prototype

```
FString UE::PropertyEditor::Private::GetPropertyPath(TUniqueFunction<const TSharedPtr<IPropertyHandle> ()> && GetPropertyHandle,TUniqueFunction<const TSharedPtr<FPropertyNode> ()> && GetPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079706)

Комментарий исходника

```
Get property path from handle, or node if the handle isn't valid.
```

<a id="sym-1079708"></a>

## FPropertyAndParent::FPropertyAndParent

Source/Editor/PropertyEditor/Private/PropertyEditorDelegates.cpp, строка 13 · function

```
FPropertyAndParent::FPropertyAndParent(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 13–17

```
13 Инициализирует — : Property(*InPropertyHandle->GetProperty())
16 Вызывает Initialize(StaticCastSharedRef<FPropertyHandleBase>(InPropertyHandle)->GetPropertyNode().ToSharedRef())
```

<a id="sym-1079709"></a>

## FPropertyAndParent::FPropertyAndParent

Source/Editor/PropertyEditor/Private/PropertyEditorDelegates.cpp, строка 19 · function

```
FPropertyAndParent::FPropertyAndParent(const TSharedRef<FPropertyNode> & InPropertyNode)
```

AST · строки 19–23

```
19 Инициализирует — : Property(*InPropertyNode->GetProperty())
22 Вызывает Initialize(InPropertyNode)
```

<a id="sym-1079710"></a>

## FPropertyAndParent::Initialize

Source/Editor/PropertyEditor/Private/PropertyEditorDelegates.cpp, строка 25 · function

```
void FPropertyAndParent::Initialize(const TSharedRef<FPropertyNode> & InPropertyNode)
```

AST · строки 25–52

```
27 Вызывает checkf(InPropertyNode->GetProperty() != nullptr, TEXT("Creating an FPropertyAndParent with a null property!"))
29 Объявляет — FObjectPropertyNode* ObjectNode = InPropertyNode->FindObjectItemParent();
30 Если (ObjectNode)
32   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNode->GetNumObjects(); ++ObjectIndex)
34     Вызывает Objects.Add(ObjectNode->GetUObject(ObjectIndex))
38 Записывает в ArrayIndex значение InPropertyNode->GetArrayIndex()
40 Объявляет — TSharedPtr<FPropertyNode> ParentNode = InPropertyNode->GetParentNodeSharedPtr();
41 Цикл с условием — while (ParentNode.IsValid())
43   Объявляет — const FProperty* ParentProperty = ParentNode->GetProperty();
44   Если (ParentProperty != nullptr)
46     Вызывает ParentProperties.Add(ParentProperty)
47     Вызывает ParentArrayIndices.Add(ParentNode->GetArrayIndex())
50   Записывает в ParentNode значение ParentNode->GetParentNodeSharedPtr()
```

<a id="sym-1079711"></a>

## PropertyEditorPolicy::RegisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyEditorEditConstPolicy.cpp, строка 8 · function

```
void PropertyEditorPolicy::RegisterEditConstPolicy(IEditConstPolicy * Policy)
```

Передаёт управление FPropertyNode::RegisterEditConstPolicy с аргументами Policy. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает FPropertyNode::RegisterEditConstPolicy(Policy)
```

<a id="sym-1079712"></a>

## PropertyEditorPolicy::UnregisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyEditorEditConstPolicy.cpp, строка 13 · function

```
void PropertyEditorPolicy::UnregisterEditConstPolicy(IEditConstPolicy * Policy)
```

Передаёт управление FPropertyNode::UnregisterEditConstPolicy с аргументами Policy. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FPropertyNode::UnregisterEditConstPolicy(Policy)
```

<a id="sym-1079713"></a>

## PropertyEditorPolicy::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyEditorEditConstPolicy.cpp, строка 18 · function

```
bool PropertyEditorPolicy::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

Возвращает результат FPropertyNode::IsPropertyEditConst с аргументами PropertyChain, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FPropertyNode::IsPropertyEditConst(PropertyChain, Object)
```

<a id="sym-1079714"></a>

## PropertyEditorPolicy::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyEditorEditConstPolicy.cpp, строка 23 · function

```
bool PropertyEditorPolicy::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

Возвращает результат FPropertyNode::IsPropertyEditConst с аргументами Property, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FPropertyNode::IsPropertyEditConst(Property, Object)
```

<a id="sym-1079715"></a>

## SPropertyNameWidget::Construct

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 39 · function

```
void SPropertyNameWidget::Construct(const FArguments & InArgs,TSharedPtr<FPropertyEditor> InPropertyEditor)
```

AST · строки 39–78

```
41 Записывает в PropertyEditor значение InPropertyEditor
43 Объявляет — TWeakPtr<FPropertyEditor> WeakPropertyEditor = PropertyEditor;
46 Объявляет — auto CreateDocumentationToolTipDeferred = [WeakPropertyEditor, ToolTipText = PropertyEditor->GetToolTipText()]() { if (TSharedPtr<FPropertyEditor> PropertyEditorPinned = WeakPropertyEditor.Pin()) { return IDocumentation::Get()->CreateToolTip(ToolTipText, NULL, PropertyEditorPinned->GetDocumentationLink(), PropertyEditorPinned->GetDocumentationExcerptName()); }; return SNew(SToolTip) .Text(LOCTEXT("EditorDestroyedToolTip", "Invalid ToolTip, source editor closed.")); };
56 Объявляет — TSharedRef<SDeferredToolTip> DeferredDocumentationToolTip = MakeShared<SDeferredToolTip>(FOnGetDeferredToolTip::CreateLambda(CreateDocumentationToolTipDeferred));
58 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
59 Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0.0f, 1.0f, 0.0f, 1.0f) ) .FillWidth(1) [ SNew(SBorder) .BorderImage_Static( &PropertyEditorConstants::GetOverlayBrush, PropertyEditor.ToSharedRef() ) .Padding( FMargin( 0.0f, 2.0f ) ) .VAlign(VAlign_Center) [ SNew( SPropertyEditorTitle, PropertyEditor.ToSharedRef() ) .OnDoubleClicked( InArgs._OnDoubleClicked ) .ToolTip(DeferredDocumentationToolTip) ] ] ]
```

<a id="sym-1079716"></a>

## SPropertyNameWidget::Construct::__anon6bc791300102

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 47 · function

```
SPropertyNameWidget::Construct::__anon6bc791300102()
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [WeakPropertyEditor, ToolTipText = PropertyEditor->GetToolTipText()]
48 Если (TSharedPtr<FPropertyEditor> PropertyEditorPinned = WeakPropertyEditor.Pin())
50   Возвращает IDocumentation::Get()->CreateToolTip(ToolTipText, NULL, PropertyEditorPinned->GetDocumentationLink(), PropertyEditorPinned->GetDocumentationExcerptName())
51 Операция — ;
53 Возвращает SNew(SToolTip) .Text(LOCTEXT("EditorDestroyedToolTip", "Invalid ToolTip, source editor closed."))
```

<a id="sym-1079717"></a>

## SPropertyValueWidget::Construct

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 80 · function

```
void SPropertyValueWidget::Construct(const FArguments & InArgs,TSharedPtr<FPropertyEditor> PropertyEditor,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 80–141

```
82 Записывает в MinDesiredWidth значение 0.0f
83 Записывает в MaxDesiredWidth значение 0.0f
84 Если (InArgs._InWidgetRow.IsSet())
86   Записывает в WidgetRow значение InArgs._InWidgetRow
89 Вызывает SetEnabled( TAttribute<bool>( PropertyEditor.ToSharedRef(), &FPropertyEditor::IsPropertyEditingEnabled ) )
91 Записывает в ValueEditorWidget значение ConstructPropertyEditorWidget( PropertyEditor, InPropertyUtilities )
93 Если ( !ValueEditorWidget->GetToolTip().IsValid() )
95   Вызывает ValueEditorWidget->SetToolTipText(TAttribute<FText>(PropertyEditor.ToSharedRef(), &FPropertyEditor::GetValueAsText))
99 Если ( InArgs._ShowPropertyButtons )
101   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
103   Операция — HorizontalBox->AddSlot() .FillWidth(1) // Fill the entire width if possible .VAlign(VAlign_Center) [ ValueEditorWidget.ToSharedRef() ]
110   Объявляет — TArray< TSharedRef<SWidget> > RequiredButtons;
111   Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons( PropertyEditor.ToSharedRef(), /*OUT*/RequiredButtons )
113   Цикл — for( int32 ButtonIndex = 0; ButtonIndex < RequiredButtons.Num(); ++ButtonIndex )
115     Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 2.0f, 0.0f ) [ RequiredButtons[ButtonIndex] ]
125   Операция — ChildSlot [ HorizontalBox ]
131 Иначе
133   Операция — ChildSlot .VAlign(VAlign_Center) [ ValueEditorWidget.ToSharedRef() ]
```

<a id="sym-1079718"></a>

## SPropertyValueWidget::ConstructPropertyEditorWidget

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 143 · function

```
TSharedRef<SWidget> SPropertyValueWidget::ConstructPropertyEditorWidget(TSharedPtr<FPropertyEditor> & PropertyEditor,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 143–362

```
145 Объявляет — const TSharedRef<FPropertyEditor> PropertyEditorRef = PropertyEditor.ToSharedRef();
148 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditorRef->GetPropertyNode();
149 Объявляет — FProperty* Property = PropertyNode->GetProperty();
151 Объявляет — FSlateFontInfo FontStyle = FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle );
152 Объявляет — TSharedPtr<SWidget> PropertyWidget;
153 Если ( Property )
156   Если ( SPropertyEditorArray::Supports(PropertyEditorRef) )
158     Объявляет — TSharedRef<SPropertyEditorArray> ArrayWidget = SAssignNew( PropertyWidget, SPropertyEditorArray, PropertyEditorRef ) .Font( FontStyle );
162     Вызывает ArrayWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
164   Иначе
164     Если ( SPropertyEditorSet::Supports(PropertyEditorRef) )
166       Объявляет — TSharedRef<SPropertyEditorSet> SetWidget = SAssignNew( PropertyWidget, SPropertyEditorSet, PropertyEditorRef ) .Font( FontStyle );
170       Вызывает SetWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
172     Иначе
172       Если ( SPropertyEditorMap::Supports(PropertyEditorRef) )
174         Объявляет — TSharedRef<SPropertyEditorMap> MapWidget = SAssignNew( PropertyWidget, SPropertyEditorMap, PropertyEditorRef ) .Font( FontStyle );
178         Вызывает MapWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
180       Иначе
180         Если (SPropertyEditorOptional::Supports(PropertyEditorRef))
182           Объявляет — TSharedRef<SPropertyEditorOptional> OptionalWidget = SAssignNew(PropertyWidget, SPropertyEditorOptional, PropertyEditorRef, InPropertyUtilities.ToSharedRef()) .Font(FontStyle);
186           Вызывает OptionalWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
188         Иначе
188           Если (SPropertyEditorClass::Supports(PropertyEditorRef))
190             Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NullFilters;
191             Объявляет — TSharedRef<SPropertyEditorClass> ClassWidget = SAssignNew(PropertyWidget, SPropertyEditorClass, PropertyEditorRef) .Font(FontStyle) .ClassViewerFilters(InPropertyUtilities.IsValid() ? InPropertyUtilities->GetClassViewerFilters() : NullFilters);
196             Вызывает ClassWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
198           Иначе
198             Если (SPropertyEditorStruct::Supports(PropertyEditorRef))
200               Объявляет — TSharedRef<SPropertyEditorStruct> StructWidget = SAssignNew(PropertyWidget, SPropertyEditorStruct, PropertyEditorRef) .Font(FontStyle);
204               Вызывает StructWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
206             Иначе
206               Если ( SPropertyEditorAsset::Supports( PropertyEditorRef ) )
209                 Объявляет — TSharedRef<SPropertyEditorAsset> AssetWidget = SAssignNew( PropertyWidget, SPropertyEditorAsset, PropertyEditorRef ) .ThumbnailPool( InPropertyUtilities.IsValid() ? InPropertyUtilities->GetThumbnailPool() : nullptr ) .InWidgetRow(WidgetRow);
214                 Вызывает AssetWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
216               Иначе
216                 Если ( SPropertyEditorNumeric<float>::Supports( PropertyEditorRef ) )
218                   Объявляет — auto NumericWidget = SAssignNew( PropertyWidget, SPropertyEditorNumeric<float>, PropertyEditorRef ) .Font( FontStyle );
222                   Вызывает NumericWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
224                 Иначе
224                   Если ( SPropertyEditorNumeric<double>::Supports( PropertyEditorRef ) )
226                     Объявляет — auto NumericWidget = SAssignNew( PropertyWidget, SPropertyEditorNumeric<double>, PropertyEditorRef ) .Font( FontStyle );
230                     Вызывает NumericWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
232                   Иначе
232                     Если (SPropertyEditorNumeric<int8>::Supports(PropertyEditorRef))
234                       Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int8>, PropertyEditorRef) .Font(FontStyle);
238                       Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
240                     Иначе
240                       Если (SPropertyEditorNumeric<int16>::Supports(PropertyEditorRef))
242                         Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int16>, PropertyEditorRef) .Font(FontStyle);
246                         Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
248                       Иначе
248                         Если ( SPropertyEditorNumeric<int32>::Supports( PropertyEditorRef ) )
250                           Объявляет — auto NumericWidget = SAssignNew( PropertyWidget, SPropertyEditorNumeric<int32>, PropertyEditorRef ) .Font( FontStyle );
254                           Вызывает NumericWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
256                         Иначе
256                           Если (SPropertyEditorNumeric<int64>::Supports(PropertyEditorRef))
258                             Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int64>, PropertyEditorRef) .Font(FontStyle);
262                             Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
264                           Иначе
264                             Если ( SPropertyEditorNumeric<uint8>::Supports( PropertyEditorRef ) )
266                               Объявляет — auto NumericWidget = SAssignNew( PropertyWidget, SPropertyEditorNumeric<uint8>, PropertyEditorRef ) .Font( FontStyle );
270                               Вызывает NumericWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
272                             Иначе
272                               Если (SPropertyEditorNumeric<uint16>::Supports(PropertyEditorRef))
274                                 Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint16>, PropertyEditorRef) .Font(FontStyle);
278                                 Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
280                               Иначе
280                                 Если (SPropertyEditorNumeric<uint32>::Supports(PropertyEditorRef))
282                                   Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint32>, PropertyEditorRef) .Font(FontStyle);
286                                   Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
288                                 Иначе
288                                   Если (SPropertyEditorNumeric<uint64>::Supports(PropertyEditorRef))
290                                     Объявляет — auto NumericWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint64>, PropertyEditorRef) .Font(FontStyle);
294                                     Вызывает NumericWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
296                                   Иначе
296                                     Если ( SPropertyEditorCombo::Supports( PropertyEditorRef ) )
298                                       Объявляет — FPropertyComboBoxArgs ComboArgs;
299                                       Записывает в ComboArgs.Font значение FontStyle
301                                       Объявляет — TSharedRef<SPropertyEditorCombo> ComboWidget = SAssignNew( PropertyWidget, SPropertyEditorCombo, PropertyEditorRef ) .ComboArgs( ComboArgs );
305                                       Вызывает ComboWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
307                                     Иначе
307                                       Если ( SPropertyEditorEditInline::Supports( PropertyEditorRef ) )
309                                         Объявляет — TSharedRef<SPropertyEditorEditInline> EditInlineWidget = SAssignNew( PropertyWidget, SPropertyEditorEditInline, PropertyEditorRef ) .Font( FontStyle );
313                                         Вызывает EditInlineWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
315                                       Иначе
315                                         Если ( SPropertyEditorText::Supports( PropertyEditorRef ) )
317                                           Объявляет — TSharedRef<SPropertyEditorText> TextWidget = SAssignNew( PropertyWidget, SPropertyEditorText, PropertyEditorRef ) .Font( FontStyle );
321                                           Вызывает TextWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
323                                         Иначе
323                                           Если ( SPropertyEditorBool::Supports( PropertyEditorRef ) )
325                                             Объявляет — TSharedRef<SPropertyEditorBool> BoolWidget = SAssignNew( PropertyWidget, SPropertyEditorBool, PropertyEditorRef );
328                                             Вызывает BoolWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
331                                           Иначе
331                                             Если ( SPropertyEditorColor::Supports( PropertyEditorRef ) )
333                                               Объявляет — TSharedRef<SPropertyEditorColor> ColorWidget = SAssignNew( PropertyWidget, SPropertyEditorColor, PropertyEditorRef, InPropertyUtilities.ToSharedRef() );
336                                             Иначе
336                                               Если ( SPropertyEditorArrayItem::Supports( PropertyEditorRef ) )
338                                                 Объявляет — TSharedRef<SPropertyEditorArrayItem> ArrayItemWidget = SAssignNew( PropertyWidget, SPropertyEditorArrayItem, PropertyEditorRef ) .Font( FontStyle );
342                                                 Вызывает ArrayItemWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
344                                               Иначе
344                                                 Если ( SPropertyEditorDateTime::Supports( PropertyEditorRef ) )
346                                                   Объявляет — TSharedRef<SPropertyEditorDateTime> DateTimeWidget = SAssignNew( PropertyWidget, SPropertyEditorDateTime, PropertyEditorRef ) .Font( FontStyle );
352 Если ( !PropertyWidget.IsValid() )
354   Объявляет — TSharedRef<SPropertyEditor> BasePropertyEditorWidget = SAssignNew( PropertyWidget, SPropertyEditor, PropertyEditorRef ) .Font( FontStyle );
358   Вызывает BasePropertyEditorWidget->GetDesiredWidth( MinDesiredWidth, MaxDesiredWidth )
361 Возвращает PropertyWidget.ToSharedRef()
```

<a id="sym-1079719"></a>

## SEditConditionWidget::Construct

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 364 · function

```
void SEditConditionWidget::Construct(const FArguments & Args)
```

AST · строки 364–379

```
366 Записывает в EditConditionValue значение Args._EditConditionValue
367 Записывает в OnEditConditionValueChanged значение Args._OnEditConditionValueChanged
369 Операция — ChildSlot [ // Some properties become irrelevant depending on the value of other properties. // We prevent the user from editing those properties by disabling their widgets. // This is a shortcut for toggling the property that disables us. SNew(SCheckBox) .OnCheckStateChanged(this, &SEditConditionWidget::OnEditConditionCheckChanged) .IsChecked(this, &SEditConditionWidget::OnGetEditConditionCheckState) .Visibility(this, &SEditConditionWidget::GetVisibility) ]
```

<a id="sym-1079720"></a>

## SEditConditionWidget::GetVisibility

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 381 · function

```
EVisibility SEditConditionWidget::GetVisibility() const
```

AST · строки 381–384

```
383 Возвращает HasEditConditionToggle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1079721"></a>

## SEditConditionWidget::HasEditConditionToggle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 386 · function

```
bool SEditConditionWidget::HasEditConditionToggle() const
```

Возвращает результат OnEditConditionValueChanged.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает OnEditConditionValueChanged.IsBound()
```

<a id="sym-1079722"></a>

## SEditConditionWidget::OnEditConditionCheckChanged

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 391 · function

```
void SEditConditionWidget::OnEditConditionCheckChanged(ECheckBoxState CheckState)
```

AST · строки 391–398

```
393 Вызывает checkSlow(HasEditConditionToggle())
395 Объявляет — FScopedTransaction EditConditionChangedTransaction(LOCTEXT("UpdatedEditConditionFmt", "Edit Condition Changed"));
397 Вызывает OnEditConditionValueChanged.ExecuteIfBound(CheckState == ECheckBoxState::Checked)
```

<a id="sym-1079723"></a>

## SEditConditionWidget::OnGetEditConditionCheckState

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 400 · function

```
ECheckBoxState SEditConditionWidget::OnGetEditConditionCheckState() const
```

AST · строки 400–403

```
402 Возвращает EditConditionValue.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1079724"></a>

## PropertyEditorHelpers::ShouldBeVisible

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 407 · function

```
bool PropertyEditorHelpers::ShouldBeVisible(const FPropertyNode & InParentNode,const FProperty * Property)
```

AST · строки 407–423

```
409 Объявляет — const bool bShouldShowHiddenProperties = !!InParentNode.HasNodeFlags(EPropertyNodeFlags::ShouldShowHiddenProperties);
410 Если (bShouldShowHiddenProperties)
412   Возвращает true
415 Объявляет — const bool bShouldShowDisableEditOnInstance = !!InParentNode.HasNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance);
417 Объявляет — static const FName Name_InlineEditConditionToggle("InlineEditConditionToggle");
418 Объявляет — const bool bOnlyShowAsInlineEditCondition = Property->HasMetaData(Name_InlineEditConditionToggle);
419 Объявляет — const bool bShowIfEditableProperty = Property->HasAnyPropertyFlags(CPF_Edit);
420 Объявляет — const bool bShowIfDisableEditOnInstance = bShouldShowDisableEditOnInstance || !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance);
422 Возвращает bShowIfEditableProperty && !bOnlyShowAsInlineEditCondition && bShowIfDisableEditOnInstance
```

<a id="sym-1079725"></a>

## PropertyEditorHelpers::IsBuiltInStructProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 425 · function

```
bool PropertyEditorHelpers::IsBuiltInStructProperty(const FProperty * Property)
```

AST · строки 425–445

```
427 Объявляет — bool bIsBuiltIn = false;
429 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>( Property );
430 Если ( StructProp && StructProp->Struct )
432   Объявляет — FName StructName = StructProp->Struct->GetFName();
434   Записывает в bIsBuiltIn значение StructName == NAME_Rotator || StructName == NAME_Color || StructName == NAME_LinearColor || StructName == NAME_Vector || StructName == NAME_Quat || StructName == NAME_Vector4 || StructName == NAME_Vector2D || StructName == NAME_IntPoint
444 Возвращает bIsBuiltIn
```

<a id="sym-1079726"></a>

## PropertyEditorHelpers::IsChildOfArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 447 · function

```
bool PropertyEditorHelpers::IsChildOfArray(const FPropertyNode & InPropertyNode)
```

AST · строки 447–450

```
449 Возвращает GetArrayParent( InPropertyNode ) != NULL
```

<a id="sym-1079727"></a>

## PropertyEditorHelpers::IsChildOfSet

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 452 · function

```
bool PropertyEditorHelpers::IsChildOfSet(const FPropertyNode & InPropertyNode)
```

AST · строки 452–455

```
454 Возвращает GetSetParent( InPropertyNode ) != NULL
```

<a id="sym-1079728"></a>

## PropertyEditorHelpers::IsChildOfMap

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 457 · function

```
bool PropertyEditorHelpers::IsChildOfMap(const FPropertyNode & InPropertyNode)
```

AST · строки 457–460

```
459 Возвращает GetMapParent(InPropertyNode) != NULL
```

<a id="sym-1079729"></a>

## PropertyEditorHelpers::IsChildOfOption

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 462 · function

```
bool PropertyEditorHelpers::IsChildOfOption(const FPropertyNode & InPropertyNode)
```

AST · строки 462–465

```
464 Возвращает GetOptionParent(InPropertyNode) != NULL
```

<a id="sym-1079730"></a>

## PropertyEditorHelpers::IsStaticArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 467 · function

```
bool PropertyEditorHelpers::IsStaticArray(const FPropertyNode & InPropertyNode)
```

AST · строки 467–471

```
469 Объявляет — const FProperty* NodeProperty = InPropertyNode.GetProperty();
470 Возвращает NodeProperty && NodeProperty->ArrayDim != 1 && InPropertyNode.GetArrayIndex() == -1
```

<a id="sym-1079731"></a>

## PropertyEditorHelpers::IsDynamicArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 473 · function

```
bool PropertyEditorHelpers::IsDynamicArray(const FPropertyNode & InPropertyNode)
```

AST · строки 473–477

```
475 Объявляет — const FProperty* NodeProperty = InPropertyNode.GetProperty();
476 Возвращает NodeProperty && CastField<const FArrayProperty>(NodeProperty) != NULL
```

<a id="sym-1079732"></a>

## PropertyEditorHelpers::IsOptionalProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 479 · function

```
bool PropertyEditorHelpers::IsOptionalProperty(const FPropertyNode & InPropertyNode)
```

AST · строки 479–483

```
481 Объявляет — const FProperty* NodeProperty = InPropertyNode.GetProperty();
482 Возвращает NodeProperty && CastField<const FOptionalProperty>(NodeProperty) != NULL
```

<a id="sym-1079733"></a>

## PropertyEditorHelpers::GetArrayParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 485 · function

```
const FProperty * PropertyEditorHelpers::GetArrayParent(const FPropertyNode & InPropertyNode)
```

AST · строки 485–499

```
487 Объявляет — const FProperty* ParentProperty = InPropertyNode.GetParentNode() != NULL ? InPropertyNode.GetParentNode()->GetProperty() : NULL;
489 Если ( ParentProperty )
491   Если ( (ParentProperty->IsA<FArrayProperty>()) || // dynamic array (InPropertyNode.GetArrayIndex() != INDEX_NONE && ParentProperty->ArrayDim > 0) )
494     Возвращает ParentProperty
498 Возвращает NULL
```

<a id="sym-1079734"></a>

## PropertyEditorHelpers::GetSetParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 501 · function

```
const FProperty * PropertyEditorHelpers::GetSetParent(const FPropertyNode & InPropertyNode)
```

AST · строки 501–514

```
503 Объявляет — const FProperty* ParentProperty = InPropertyNode.GetParentNode() != NULL ? InPropertyNode.GetParentNode()->GetProperty() : NULL;
505 Если ( ParentProperty )
507   Если (ParentProperty->IsA<FSetProperty>())
509     Возвращает ParentProperty
513 Возвращает NULL
```

<a id="sym-1079735"></a>

## PropertyEditorHelpers::GetMapParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 516 · function

```
const FProperty * PropertyEditorHelpers::GetMapParent(const FPropertyNode & InPropertyNode)
```

AST · строки 516–531

```
518 Объявляет — const FProperty* ParentProperty = InPropertyNode.GetParentNode() != NULL ? InPropertyNode.GetParentNode()->GetProperty() : NULL;
520 Если (ParentProperty)
522   Если (ParentProperty->IsA<FMapProperty>())
524     Возвращает ParentProperty
530 Возвращает NULL
```

<a id="sym-1079736"></a>

## PropertyEditorHelpers::GetOptionParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 533 · function

```
const FProperty * PropertyEditorHelpers::GetOptionParent(const FPropertyNode & InPropertyNode)
```

AST · строки 533–548

```
535 Объявляет — const FProperty* ParentProperty = InPropertyNode.GetParentNode() != NULL ? InPropertyNode.GetParentNode()->GetProperty() : NULL;
537 Если (ParentProperty)
539   Если (ParentProperty->IsA<FOptionalProperty>())
541     Возвращает ParentProperty
547 Возвращает NULL
```

<a id="sym-1079737"></a>

## PropertyEditorHelpers::IsEditInlineClassAllowed

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 550 · function

```
bool PropertyEditorHelpers::IsEditInlineClassAllowed(UClass * CheckClass,bool bAllowAbstract)
```

AST · строки 550–554

```
552 Возвращает !CheckClass->HasAnyClassFlags(CLASS_Hidden|CLASS_HideDropDown|CLASS_Deprecated) && (bAllowAbstract || !CheckClass->HasAnyClassFlags(CLASS_Abstract))
```

<a id="sym-1079738"></a>

## PropertyEditorHelpers::GetToolTipText

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 556 · function

```
FText PropertyEditorHelpers::GetToolTipText(const FProperty * const Property)
```

AST · строки 556–564

```
558 Если ( Property )
560   Возвращает Property->GetToolTipText()
563 Возвращает FText::GetEmpty()
```

<a id="sym-1079739"></a>

## PropertyEditorHelpers::GetDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 566 · function

```
FString PropertyEditorHelpers::GetDocumentationLink(const FProperty * const Property)
```

AST · строки 566–579

```
568 Если ( Property != NULL )
570   Объявляет — UStruct* OwnerStruct = Property->GetOwnerStruct();
572   Если ( OwnerStruct != NULL )
574     Возвращает FString::Printf( TEXT("Shared/Types/%s%s"), OwnerStruct->GetPrefixCPP(), *OwnerStruct->GetName() )
578 Возвращает TEXT("")
```

<a id="sym-1079740"></a>

## PropertyEditorHelpers::GetEnumDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 581 · function

```
FString PropertyEditorHelpers::GetEnumDocumentationLink(const FProperty * const Property)
```

AST · строки 581–613

```
583 Если (Property != NULL)
585   Объявляет — const FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
586   Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
587   Если (ByteProperty || EnumProperty || (Property->IsA(FStrProperty::StaticClass()) && Property->HasMetaData(TEXT("Enum"))))
589     Объявляет — UEnum* Enum = nullptr;
590     Если (ByteProperty)
592       Записывает в Enum значение ByteProperty->Enum
594     Иначе
594       Если (EnumProperty)
596         Записывает в Enum значение EnumProperty->GetEnum()
598       Иначе
601         Объявляет — const FString& EnumName = Property->GetMetaData(TEXT("Enum"));
602         Записывает в Enum значение UClass::TryFindTypeSlow<UEnum>(EnumName, EFindFirstObjectOptions::ExactClass)
605     Если (Enum)
607       Возвращает FString::Printf(TEXT("Shared/Enums/%s"), *Enum->GetName())
612 Возвращает TEXT("")
```

<a id="sym-1079741"></a>

## PropertyEditorHelpers::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 615 · function

```
FString PropertyEditorHelpers::GetDocumentationExcerptName(const FProperty * const Property)
```

AST · строки 615–623

```
617 Если ( Property != NULL )
619   Возвращает Property->GetName()
622 Возвращает TEXT("")
```

<a id="sym-1079742"></a>

## PropertyEditorHelpers::GetPropertyHandle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 625 · function

```
TSharedPtr<IPropertyHandle> PropertyEditorHelpers::GetPropertyHandle(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 625–706

```
627 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
630 Если ( FPropertyHandleArray::Supports( PropertyNode ) )
632   Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleArray( PropertyNode, NotifyHook, PropertyUtilities ) )
634 Иначе
634   Если ( FPropertyHandleInt::Supports( PropertyNode ) )
636     Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleInt( PropertyNode, NotifyHook, PropertyUtilities ) )
638   Иначе
638     Если ( FPropertyHandleFloat::Supports( PropertyNode ) )
640       Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleFloat( PropertyNode, NotifyHook, PropertyUtilities ) )
642     Иначе
642       Если ( FPropertyHandleDouble::Supports( PropertyNode ) )
644         Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleDouble( PropertyNode, NotifyHook, PropertyUtilities ) )
646       Иначе
646         Если ( FPropertyHandleBool::Supports( PropertyNode ) )
648           Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleBool( PropertyNode, NotifyHook, PropertyUtilities ) )
650         Иначе
650           Если ( FPropertyHandleByte::Supports( PropertyNode ) )
652             Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleByte( PropertyNode, NotifyHook, PropertyUtilities ) )
654           Иначе
654             Если ( FPropertyHandleObject::Supports( PropertyNode ) )
656               Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleObject( PropertyNode, NotifyHook, PropertyUtilities ) )
658             Иначе
658               Если ( FPropertyHandleString::Supports( PropertyNode ) )
660                 Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleString( PropertyNode, NotifyHook, PropertyUtilities ) )
662               Иначе
662                 Если (FPropertyHandleText::Supports(PropertyNode))
664                   Записывает в PropertyHandle значение MakeShareable(new FPropertyHandleText(PropertyNode, NotifyHook, PropertyUtilities))
666                 Иначе
666                   Если ( FPropertyHandleVector::Supports( PropertyNode ) )
668                     Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleVector( PropertyNode, NotifyHook, PropertyUtilities ) )
670                   Иначе
670                     Если ( FPropertyHandleRotator::Supports( PropertyNode ) )
672                       Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleRotator( PropertyNode, NotifyHook, PropertyUtilities ) )
674                     Иначе
674                       Если (FPropertyHandleColor::Supports(PropertyNode))
676                         Записывает в PropertyHandle значение MakeShareable(new FPropertyHandleColor(PropertyNode, NotifyHook, PropertyUtilities))
678                       Иначе
678                         Если (FPropertyHandleSet::Supports(PropertyNode))
680                           Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleSet( PropertyNode, NotifyHook, PropertyUtilities ) )
682                         Иначе
682                           Если ( FPropertyHandleMap::Supports(PropertyNode) )
684                             Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleMap( PropertyNode, NotifyHook, PropertyUtilities ) )
686                           Иначе
686                             Если (FPropertyHandleFieldPath::Supports(PropertyNode))
688                               Записывает в PropertyHandle значение MakeShareable(new FPropertyHandleFieldPath(PropertyNode, NotifyHook, PropertyUtilities))
690                             Иначе
690                               Если (FPropertyHandleOptional::Supports(PropertyNode))
692                                 Записывает в PropertyHandle значение MakeShareable(new FPropertyHandleOptional(PropertyNode, NotifyHook, PropertyUtilities))
695                               Иначе
695                                 Если (FPropertyHandleStruct::Supports(PropertyNode))
697                                   Записывает в PropertyHandle значение MakeShareable(new FPropertyHandleStruct(PropertyNode, NotifyHook, PropertyUtilities))
699                                 Иначе
702                                   Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleBase( PropertyNode, NotifyHook, PropertyUtilities ) )
705 Возвращает PropertyHandle
```

<a id="sym-1079743"></a>

## PropertyEditorHelpers::SupportsObjectPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 708 · function

```
bool PropertyEditorHelpers::SupportsObjectPropertyButtons(FProperty * NodeProperty,bool bUsingAssetPicker)
```

AST · строки 708–711

```
710 Возвращает (NodeProperty->IsA<FObjectPropertyBase>() || NodeProperty->IsA<FInterfaceProperty>()) && (!bUsingAssetPicker || !SPropertyEditorAsset::Supports(NodeProperty))
```

<a id="sym-1079744"></a>

## PropertyEditorHelpers::IsSoftObjectPath

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 713 · function

```
bool PropertyEditorHelpers::IsSoftObjectPath(const FProperty * Property)
```

AST · строки 713–717

```
715 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>( Property );
716 Возвращает StructProp && StructProp->Struct == TBaseStructure<FSoftObjectPath>::Get()
```

<a id="sym-1079745"></a>

## PropertyEditorHelpers::IsSoftClassPath

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 719 · function

```
bool PropertyEditorHelpers::IsSoftClassPath(const FProperty * Property)
```

AST · строки 719–723

```
721 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
722 Возвращает StructProp && StructProp->Struct == TBaseStructure<FSoftClassPath>::Get()
```

<a id="sym-1079746"></a>

## PropertyEditorHelpers::GetRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 725 · function

```
void PropertyEditorHelpers::GetRequiredPropertyButtons(TSharedRef<FPropertyNode> PropertyNode,TArray<EPropertyButton::Type> & OutRequiredButtons,bool bUsingAssetPicker)
```

AST · строки 725–901

```
727 Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
730 Если ( !NodeProperty )
732   Завершает вызов без значения
735 Объявляет — const FProperty* MetadataProperty = PropertyNode->GetMetaDataProperty();
736 Вызывает check(MetadataProperty)
739 Объявляет — const FArrayProperty* OuterArrayProp = NodeProperty->GetOwner<FArrayProperty>();
740 Объявляет — const FSetProperty* OuterSetProp = NodeProperty->GetOwner<FSetProperty>();
741 Объявляет — const FMapProperty* OuterMapProp = NodeProperty->GetOwner<FMapProperty>();
744 Объявляет — bool bStaticSizedArray = (NodeProperty->ArrayDim > 1) && (PropertyNode->GetArrayIndex() == -1);
748 Если ( NodeProperty->IsA(FArrayProperty::StaticClass()) || NodeProperty->IsA(FSetProperty::StaticClass()) || NodeProperty->IsA(FMapProperty::StaticClass()) )
750   Если ( !(NodeProperty->PropertyFlags & CPF_EditFixedSize) )
752     Вызывает OutRequiredButtons.Add( EPropertyButton::Add )
753     Вызывает OutRequiredButtons.Add( EPropertyButton::Empty )
759 Объявляет — FClassProperty* ClassProp = CastField<FClassProperty>(NodeProperty);
760 Объявляет — FSoftClassProperty* SoftClassProp = CastField<FSoftClassProperty>(NodeProperty);
761 Если ( ClassProp || SoftClassProp || IsSoftClassPath(NodeProperty))
763   Если (!bStaticSizedArray)
765     Вызывает OutRequiredButtons.Add(EPropertyButton::Use)
766     Вызывает OutRequiredButtons.Add(EPropertyButton::Browse)
768     Объявляет — UClass* Class = nullptr;
769     Если (ClassProp)
771       Записывает в Class значение ClassProp->MetaClass
773     Иначе
773       Если (SoftClassProp)
775         Записывает в Class значение SoftClassProp->MetaClass
777       Иначе
779         Записывает в Class значение NodeProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MetaClass"))
782     Если (Class && FKismetEditorUtilities::CanCreateBlueprintOfClass(Class) && !MetadataProperty->HasMetaData("DisallowCreateNew"))
784       Вызывает OutRequiredButtons.Add(EPropertyButton::NewBlueprint)
787     Если (!(NodeProperty->PropertyFlags & CPF_NoClear))
789       Вызывает OutRequiredButtons.Add(EPropertyButton::Clear)
796 Если (SPropertyEditorStruct::Supports(NodeProperty))
798   Вызывает OutRequiredButtons.Add(EPropertyButton::Use)
800   Вызывает OutRequiredButtons.Add(EPropertyButton::Browse)
802   Если (!(NodeProperty->PropertyFlags & CPF_NoClear))
804     Вызывает OutRequiredButtons.Add(EPropertyButton::Clear)
810 Если ( SupportsObjectPropertyButtons( NodeProperty, bUsingAssetPicker ) )
813   Если (!bStaticSizedArray)
815     Если ( PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) )
820       Если ( !(NodeProperty->PropertyFlags & CPF_NoClear) )
822         Вызывает OutRequiredButtons.Add( EPropertyButton::Clear )
825     Иначе
828       Если ( (CastField<const FClassProperty>( NodeProperty ) == NULL) && (CastField<const FSoftClassProperty>( NodeProperty ) == NULL) )
830         Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>( NodeProperty );
832         Если ( ObjectProperty && ObjectProperty->PropertyClass->IsChildOf( AActor::StaticClass() ) )
835           Вызывает OutRequiredButtons.Add( EPropertyButton::PickActorInteractive )
837         Иначе
840           Вызывает OutRequiredButtons.Add( EPropertyButton::Use )
844         Вызывает OutRequiredButtons.Add( EPropertyButton::Browse )
847         Если ( !(NodeProperty->PropertyFlags & CPF_NoClear) )
850           Вызывает OutRequiredButtons.Add( EPropertyButton::Clear )
854         Если ( ( ObjectProperty && !ObjectProperty->PropertyClass->IsChildOf( AActor::StaticClass() ) ) || IsSoftObjectPath(NodeProperty) )
857           Вызывает OutRequiredButtons.Add( EPropertyButton::PickAsset )
859         Иначе
859           Если ( ObjectProperty && ObjectProperty->PropertyClass->IsChildOf( AActor::StaticClass() ) )
862             Вызывает OutRequiredButtons.Add( EPropertyButton::PickActor )
869 Если ( OuterArrayProp )
871   Если ( PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly) && !(MetadataProperty->PropertyFlags & CPF_EditFixedSize) )
873     Если (MetadataProperty->HasMetaData(TEXT("NoElementDuplicate")))
875       Вызывает OutRequiredButtons.Add( EPropertyButton::Insert_Delete )
877     Иначе
879       Вызывает OutRequiredButtons.Add( EPropertyButton::Insert_Delete_Duplicate )
884 Если (OuterSetProp || OuterMapProp)
886   Объявляет — FProperty* OuterNodeProperty = NodeProperty->GetOwner<FProperty>();
888   Если ( PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly) && !(OuterNodeProperty->PropertyFlags & CPF_EditFixedSize) )
890     Вызывает OutRequiredButtons.Add(EPropertyButton::Delete)
896 Если (PropertyEditorHelpers::IsChildOfOption(*PropertyNode))
899   Вызывает OutRequiredButtons.Add(EPropertyButton::OptionalClear)
```

<a id="sym-1079747"></a>

## PropertyEditorHelpers::MakeRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 903 · function

```
void PropertyEditorHelpers::MakeRequiredPropertyButtons(const TSharedRef<FPropertyNode> & PropertyNode,const TSharedRef<IPropertyUtilities> & PropertyUtilities,TArray<TSharedRef<SWidget>> & OutButtons,const TArray<EPropertyButton::Type> & ButtonsToIgnore,bool bUsingAssetPicker)
```

AST · строки 903–907

```
905 Объявляет — const TSharedRef<FPropertyEditor> PropertyEditor = FPropertyEditor::Create( PropertyNode, PropertyUtilities );
906 Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons( PropertyEditor, OutButtons, ButtonsToIgnore, bUsingAssetPicker )
```

<a id="sym-1079748"></a>

## PropertyEditorHelpers::IsPropertyButtonEnabled

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 909 · function

```
bool PropertyEditorHelpers::IsPropertyButtonEnabled(TWeakPtr<FPropertyNode> PropertyNode)
```

AST · строки 909–912

```
911 Возвращает PropertyNode.IsValid() ? !PropertyNode.Pin()->IsEditConst() : false
```

<a id="sym-1079749"></a>

## PropertyEditorHelpers::MakePropertyReorderHandle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 914 · function

```
TSharedRef<SWidget> PropertyEditorHelpers::MakePropertyReorderHandle(TSharedPtr<SDetailSingleItemRow> InParentRow,TAttribute<bool> InEnabledAttr)
```

AST · строки 914–942

```
916 Объявляет — const TWeakPtr<SDetailSingleItemRow> RowPtr = InParentRow.ToWeakPtr();
917 Объявляет — TSharedRef<SArrayRowHandle> Handle = SNew(SArrayRowHandle) .Content() [ SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] .ParentRow(InParentRow) .Cursor(EMouseCursor::GrabHand) .IsEnabled(InEnabledAttr) .Visibility_Lambda([RowPtr]() { if( const TSharedPtr<SDetailSingleItemRow> Row = RowPtr.Pin()) { return Row->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; });
941 Возвращает Handle
```

<a id="sym-1079750"></a>

## PropertyEditorHelpers::MakePropertyReorderHandle::__anon6bc791300202

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 934 · function

```
PropertyEditorHelpers::MakePropertyReorderHandle::__anon6bc791300202()
```

Лямбда AST · строки 934–940

```
933 Захват лямбды — [RowPtr]
935 Если ( const TSharedPtr<SDetailSingleItemRow> Row = RowPtr.Pin())
937   Возвращает Row->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
939 Возвращает EVisibility::Hidden
```

<a id="sym-1079751"></a>

## PropertyEditorHelpers::MakeRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 944 · function

```
void PropertyEditorHelpers::MakeRequiredPropertyButtons(const TSharedRef<FPropertyEditor> & PropertyEditor,TArray<TSharedRef<SWidget>> & OutButtons,const TArray<EPropertyButton::Type> & ButtonsToIgnore,bool bUsingAssetPicker)
```

AST · строки 944–956

```
946 Объявляет — TArray< EPropertyButton::Type > RequiredButtons;
947 Вызывает GetRequiredPropertyButtons( PropertyEditor->GetPropertyNode(), RequiredButtons, bUsingAssetPicker )
949 Цикл — for( int32 ButtonIndex = 0; ButtonIndex < RequiredButtons.Num(); ++ButtonIndex )
951   Если ( !ButtonsToIgnore.Contains( RequiredButtons[ButtonIndex] ) )
953     Вызывает OutButtons.Add( MakePropertyButton( RequiredButtons[ButtonIndex], PropertyEditor ) )
```

<a id="sym-1079752"></a>

## PropertyEditorHelpers::GetSelectionPathNameForProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 966 · function

```
FString PropertyEditorHelpers::GetSelectionPathNameForProperty(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 966–1019

```
968 Объявляет — FString SelectionPathName;
970 Объявляет — FProperty* Property = PropertyNode->GetProperty();
971 Объявляет — FClassProperty* ClassProperty = CastField<FClassProperty>(Property);
972 Объявляет — FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(Property);
974 Если (ClassProperty || SoftClassProperty)
976   Объявляет — UClass const* const SelectedClass = GEditor->GetFirstSelectedClass(ClassProperty ? ClassProperty->MetaClass : SoftClassProperty->MetaClass);
977   Если (SelectedClass != nullptr)
979     Записывает в SelectionPathName значение SelectedClass->GetPathName()
982 Иначе
984   Объявляет — UClass* ObjectClass = UObject::StaticClass();
986   Объявляет — bool bMustBeLevelActor = false;
987   Объявляет — UClass* RequiredInterface = nullptr;
989   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
991     Записывает в ObjectClass значение ObjectProperty->PropertyClass
992     Записывает в bMustBeLevelActor значение ObjectProperty->GetOwnerProperty()->GetBoolMetaData(TEXT("MustBeLevelActor"))
993     Записывает в RequiredInterface значение ObjectProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"))
995   Иначе
995     Если (FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(Property))
997       Записывает в ObjectClass значение InterfaceProperty->InterfaceClass
1000   Объявляет — UObject* SelectedObject = nullptr;
1001   Если (bMustBeLevelActor)
1003     Объявляет — USelection* const SelectedSet = GEditor->GetSelectedActors();
1004     Записывает в SelectedObject значение SelectedSet->GetTop(ObjectClass, RequiredInterface)
1006   Иначе
1008     Объявляет — USelection* const SelectedSet = GEditor->GetSelectedSet(ObjectClass);
1009     Записывает в SelectedObject значение SelectedSet->GetTop(ObjectClass, RequiredInterface)
1012   Если (SelectedObject != nullptr)
1014     Записывает в SelectionPathName значение SelectedObject->GetPathName()
1018 Возвращает SelectionPathName
```

<a id="sym-1079753"></a>

## PropertyEditorHelpers::IsUseSelectedUnrestricted

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1028 · function

```
bool PropertyEditorHelpers::IsUseSelectedUnrestricted(TWeakPtr<FPropertyNode> PropertyNode)
```

AST · строки 1028–1032

```
1030 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1031 Возвращает ( PropertyNodePin.IsValid() && IsPropertyButtonEnabled(PropertyNode) ) ? !PropertyNodePin->IsRestricted( GetSelectionPathNameForProperty( PropertyNodePin.ToSharedRef() ) ) : false
```

<a id="sym-1079754"></a>

## PropertyEditorHelpers::GetUseSelectedTooltip

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1042 · function

```
FText PropertyEditorHelpers::GetUseSelectedTooltip(TWeakPtr<FPropertyNode> PropertyNode)
```

AST · строки 1042–1052

```
1044 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1045 Объявляет — FText ToolTip;
1046 Если (PropertyNodePin.IsValid() && !PropertyNodePin->GenerateRestrictionToolTip(GetSelectionPathNameForProperty(PropertyNodePin.ToSharedRef()), ToolTip))
1048   Записывает в ToolTip значение LOCTEXT("UseButtonToolTipText", "Use Selected Asset from Content Browser")
1051 Возвращает ToolTip
```

<a id="sym-1079755"></a>

## PropertyEditorHelpers::MakePropertyButton

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1054 · function

```
TSharedRef<SWidget> PropertyEditorHelpers::MakePropertyButton(const EPropertyButton::Type ButtonType,const TSharedRef<FPropertyEditor> & PropertyEditor)
```

AST · строки 1054–1176

```
1056 Объявляет — TSharedPtr<SWidget> NewButton;
1058 Объявляет — TWeakPtr<FPropertyNode> WeakPropertyNode = PropertyEditor->GetPropertyNode();
1060 Объявляет — TAttribute<bool>::FGetter IsPropertyButtonEnabledDelegate = TAttribute<bool>::FGetter::CreateStatic(&IsPropertyButtonEnabled, WeakPropertyNode);
1061 Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::Create( IsPropertyButtonEnabledDelegate );
1063 Объявляет — TAttribute<bool> IsAddEnabledAttribute = TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateLambda([WeakPropertyNode, PropertyEditor]() { if (WeakPropertyNode.IsValid()) { FProperty* Property = WeakPropertyNode.Pin()->GetProperty(); // Check for multiple array selections with mismatched values FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property); if (ArrayProperty) { void* ValueAddress; FPropertyAccess::Result GetValResult = PropertyEditor->GetPropertyHandle()->GetValueData(ValueAddress); return IsPropertyButtonEnabled(WeakPropertyNode) && GetValResult == FPropertyAccess::Success; } } return IsPropertyButtonEnabled(WeakPropertyNode); }));
1080 Выбор ветви — switch( ButtonType )
1082   Ветка EPropertyButton::Add
1083     Записывает в NewButton значение PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP( PropertyEditor, &FPropertyEditor::AddItem ), FText(), IsAddEnabledAttribute)
1084     Выходит из ближайшего цикла или switch — break;
1086   Ветка EPropertyButton::Empty
1087     Записывает в NewButton значение PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP( PropertyEditor, &FPropertyEditor::EmptyArray ), FText(), IsEnabledAttribute )
1088     Выходит из ближайшего цикла или switch — break;
1090   Ветка EPropertyButton::Delete
1091   Ветка EPropertyButton::Insert_Delete
1092   Ветка EPropertyButton::Insert_Delete_Duplicate
1094     Объявляет — FExecuteAction InsertAction;
1095     Объявляет — FExecuteAction DeleteAction = FExecuteAction::CreateSP( PropertyEditor, &FPropertyEditor::DeleteItem );
1096     Объявляет — FExecuteAction DuplicateAction;
1098     Если (ButtonType == EPropertyButton::Insert_Delete || ButtonType == EPropertyButton::Insert_Delete_Duplicate)
1100       Записывает в InsertAction значение FExecuteAction::CreateSP(PropertyEditor, &FPropertyEditor::InsertItem)
1103     Если (ButtonType == EPropertyButton::Insert_Delete_Duplicate)
1105       Записывает в DuplicateAction значение FExecuteAction::CreateSP( PropertyEditor, &FPropertyEditor::DuplicateItem )
1108     Записывает в NewButton значение PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton( InsertAction, DeleteAction, DuplicateAction )
1109     Вызывает NewButton->SetEnabled( IsEnabledAttribute )
1110     Выходит из ближайшего цикла или switch — break;
1113   Ветка EPropertyButton::Browse
1114     Записывает в NewButton значение PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP( PropertyEditor, &FPropertyEditor::BrowseTo ) )
1115     Выходит из ближайшего цикла или switch — break;
1117   Ветка EPropertyButton::Clear
1118     Записывает в NewButton значение PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP( PropertyEditor, &FPropertyEditor::ClearItem ), FText(), IsEnabledAttribute )
1119     Выходит из ближайшего цикла или switch — break;
1121   Ветка EPropertyButton::Use
1123     Объявляет — FSimpleDelegate OnClickDelegate = FSimpleDelegate::CreateSP(PropertyEditor, &FPropertyEditor::UseSelected);
1124     Объявляет — TAttribute<bool>::FGetter EnabledDelegate = TAttribute<bool>::FGetter::CreateStatic(&IsUseSelectedUnrestricted, WeakPropertyNode);
1125     Объявляет — TAttribute<FText>::FGetter TooltipDelegate = TAttribute<FText>::FGetter::CreateStatic(&GetUseSelectedTooltip, WeakPropertyNode);
1127     Записывает в NewButton значение PropertyCustomizationHelpers::MakeUseSelectedButton(OnClickDelegate, TAttribute<FText>::Create(TooltipDelegate), TAttribute<bool>::Create(EnabledDelegate))
1128     Выходит из ближайшего цикла или switch — break;
1131   Ветка EPropertyButton::PickAsset
1132     Записывает в NewButton значение PropertyCustomizationHelpers::MakeAssetPickerAnchorButton( FOnGetAllowedClasses::CreateSP( PropertyEditor, &FPropertyEditor::OnGetClassesForAssetPicker ), FOnAssetSelected::CreateSP( PropertyEditor, &FPropertyEditor::OnAssetSelected ), PropertyEditor->GetPropertyHandle())
1133     Выходит из ближайшего цикла или switch — break;
1135   Ветка EPropertyButton::PickActor
1136     Записывает в NewButton значение PropertyCustomizationHelpers::MakeActorPickerAnchorButton( FOnGetActorFilters::CreateSP( PropertyEditor, &FPropertyEditor::OnGetActorFiltersForSceneOutliner ), FOnActorSelected::CreateSP( PropertyEditor, &FPropertyEditor::OnActorSelected ) )
1137     Выходит из ближайшего цикла или switch — break;
1139   Ветка EPropertyButton::PickActorInteractive
1140     Записывает в NewButton значение PropertyCustomizationHelpers::MakeInteractiveActorPicker( FOnGetAllowedClasses::CreateSP( PropertyEditor, &FPropertyEditor::OnGetClassesForAssetPicker ), FOnShouldFilterActor(), FOnActorSelected::CreateSP( PropertyEditor, &FPropertyEditor::OnActorSelected ) )
1141     Выходит из ближайшего цикла или switch — break;
1143   Ветка EPropertyButton::NewBlueprint
1144     Записывает в NewButton значение PropertyCustomizationHelpers::MakeNewBlueprintButton( FSimpleDelegate::CreateSP( PropertyEditor, &FPropertyEditor::MakeNewBlueprint ) )
1145     Выходит из ближайшего цикла или switch — break;
1147   Ветка EPropertyButton::EditConfigHierarchy
1148     Записывает в NewButton значение PropertyCustomizationHelpers::MakeEditConfigHierarchyButton(FSimpleDelegate::CreateSP(PropertyEditor, &FPropertyEditor::EditConfigHierarchy))
1149     Выходит из ближайшего цикла или switch — break;
1151   Ветка EPropertyButton::Documentation
1152     Записывает в NewButton значение PropertyCustomizationHelpers::MakeDocumentationButton(PropertyEditor)
1153     Выходит из ближайшего цикла или switch — break;
1155   Ветка EPropertyButton::OptionalSet
1156     Записывает в NewButton значение PropertyCustomizationHelpers::MakeSetOptionalButton(FOnSetOptional::CreateSP(PropertyEditor, &FPropertyEditor::SetOptionalItem), FText(), IsEnabledAttribute)
1157     Выходит из ближайшего цикла или switch — break;
1159   Ветка EPropertyButton::OptionalPick
1160     Записывает в NewButton значение PropertyCustomizationHelpers::MakePickOptionalButton( FOnSetOptional::CreateSP(PropertyEditor, &FPropertyEditor::SetOptionalItem), FSimpleDelegate::CreateSP(PropertyEditor, &FPropertyEditor::ClearOptionalItem), PropertyEditor->GetPropertyNode(), FText(), IsEnabledAttribute)
1164     Выходит из ближайшего цикла или switch — break;
1166   Ветка EPropertyButton::OptionalClear
1167     Записывает в NewButton значение PropertyCustomizationHelpers::MakeClearOptionalButton(FSimpleDelegate::CreateSP(PropertyEditor, &FPropertyEditor::ClearOptionalItem), FText(), IsEnabledAttribute)
1168     Выходит из ближайшего цикла или switch — break;
1170   Ветка default
1171     Вызывает checkf( 0, TEXT( "Unknown button type" ) )
1172     Выходит из ближайшего цикла или switch — break;
1175 Возвращает NewButton.ToSharedRef()
```

<a id="sym-1079756"></a>

## PropertyEditorHelpers::MakePropertyButton::__anon6bc791300302

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1064 · function

```
PropertyEditorHelpers::MakePropertyButton::__anon6bc791300302()
```

Лямбда AST · строки 1064–1078

```
1064 Захват лямбды — [WeakPropertyNode, PropertyEditor]
1065 Если (WeakPropertyNode.IsValid())
1067   Объявляет — FProperty* Property = WeakPropertyNode.Pin()->GetProperty();
1069   Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
1070   Если (ArrayProperty)
1072     Объявляет — void* ValueAddress;
1073     Объявляет — FPropertyAccess::Result GetValResult = PropertyEditor->GetPropertyHandle()->GetValueData(ValueAddress);
1074     Возвращает IsPropertyButtonEnabled(WeakPropertyNode) && GetValResult == FPropertyAccess::Success
1077 Возвращает IsPropertyButtonEnabled(WeakPropertyNode)
```

<a id="sym-1079757"></a>

## PropertyEditorHelpers::CollectObjectNodes

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1178 · function

```
void PropertyEditorHelpers::CollectObjectNodes(TSharedPtr<FPropertyNode> StartNode,TArray<FObjectPropertyNode * > & OutObjectNodes)
```

AST · строки 1178–1189

```
1180 Если ( StartNode->AsObjectNode() != nullptr )
1182   Вызывает OutObjectNodes.Add( StartNode->AsObjectNode() )
1185 Цикл — for( int32 ChildIndex = 0; ChildIndex < StartNode->GetNumChildNodes(); ++ChildIndex )
1187   Вызывает CollectObjectNodes( StartNode->GetChildNode( ChildIndex ), OutObjectNodes )
```

<a id="sym-1079758"></a>

## PropertyEditorHelpers::GetValidEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1191 · function

```
TArray<FName> PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

AST · строки 1191–1211

```
1193 Объявляет — TArray<FName> ValidEnumValues;
1195 Объявляет — static const FName ValidEnumValuesName("ValidEnumValues");
1197 Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
1198 Если (OwnerProperty->HasMetaData(ValidEnumValuesName))
1200   Объявляет — TArray<FString> ValidEnumValuesAsString;
1201   Вызывает OwnerProperty->GetMetaData(ValidEnumValuesName).ParseIntoArray(ValidEnumValuesAsString, TEXT(","))
1203   Перебор — for (FString& Value : ValidEnumValuesAsString)
1205     Вызывает Value.TrimStartInline()
1206     Вызывает ValidEnumValues.Add(*InEnum->GenerateFullEnumName(*Value))
1210 Возвращает ValidEnumValues
```

<a id="sym-1079759"></a>

## PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1213 · function

```
TArray<FName> PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

AST · строки 1213–1233

```
1215 Объявляет — TArray<FName> InvalidEnumValues;
1217 Объявляет — static const FName InvalidEnumValuesName("InvalidEnumValues");
1219 Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
1220 Если (OwnerProperty->HasMetaData(InvalidEnumValuesName))
1222   Объявляет — TArray<FString> InvalidEnumValuesAsString;
1224   Вызывает OwnerProperty->GetMetaData(InvalidEnumValuesName).ParseIntoArray(InvalidEnumValuesAsString, TEXT(","))
1225   Перебор — for (FString& Value : InvalidEnumValuesAsString)
1227     Вызывает Value.TrimStartInline()
1228     Вызывает InvalidEnumValues.Add(*InEnum->GenerateFullEnumName(*Value))
1232 Возвращает InvalidEnumValues
```

<a id="sym-1079760"></a>

## PropertyEditorHelpers::GetRestrictedEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1235 · function

```
TArray<FName> PropertyEditorHelpers::GetRestrictedEnumsFromPropertyOverride(TArrayView<UObject * > ObjectList,const FProperty * Property,const UEnum * InEnum)
```

AST · строки 1235–1268

```
1237 Объявляет — TArray<FName> RestrictedEnumValues;
1239 Объявляет — static const FName GetRestrictedEnumValuesName("GetRestrictedEnumValues");
1240 Объявляет — TArray<FString> ValidEnumValuesAsString;
1242 Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
1243 Если (OwnerProperty->HasMetaData(GetRestrictedEnumValuesName))
1245   Объявляет — const FString GetRestrictedEnumValuesNameFunctionName = OwnerProperty->GetMetaData(GetRestrictedEnumValuesName);
1246   Если (!GetRestrictedEnumValuesNameFunctionName.IsEmpty())
1248     Перебор — for (UObject* Object : ObjectList)
1250       Объявляет — const UFunction* GetRestrictedEnumValuesNameFunction = Object ? Object->FindFunction(*GetRestrictedEnumValuesNameFunctionName) : nullptr;
1251       Если (GetRestrictedEnumValuesNameFunction)
1253         Вызывает DECLARE_DELEGATE_RetVal(TArray<FString>, FGetValidEnumValuesNameF)
1255         Вызывает ValidEnumValuesAsString.Append(FGetValidEnumValuesNameF::CreateUFunction(Object, GetRestrictedEnumValuesNameFunction->GetFName()).Execute())
1260   Перебор — for (FString& Value : ValidEnumValuesAsString)
1262     Вызывает Value.TrimStartInline()
1263     Вызывает RestrictedEnumValues.AddUnique(*InEnum->GenerateFullEnumName(*Value))
1267 Возвращает RestrictedEnumValues
```

<a id="sym-1079761"></a>

## PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1270 · function

```
TMap<FName,FText> PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

AST · строки 1270–1295

```
1272 Объявляет — TMap<FName, FText> DisplayNameOverrides;
1274 Объявляет — static const FName NAME_EnumValueDisplayNameOverrides = "EnumValueDisplayNameOverrides";
1276 Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
1277 Объявляет — const FString& DisplayNameOverridesStr = OwnerProperty->GetMetaData(NAME_EnumValueDisplayNameOverrides);
1278 Если (DisplayNameOverridesStr.Len() > 0)
1280   Объявляет — TArray<FString> DisplayNameOverridePairs;
1281   Вызывает DisplayNameOverridesStr.ParseIntoArray(DisplayNameOverridePairs, TEXT(";"))
1283   Перебор — for (const FString& DisplayNameOverridePair : DisplayNameOverridePairs)
1285     Объявляет — FString DisplayNameKey;
1286     Объявляет — FString DisplayNameValue;
1287     Если (DisplayNameOverridePair.Split(TEXT("="), &DisplayNameKey, &DisplayNameValue))
1289       Вызывает DisplayNameOverrides.Add(*InEnum->GenerateFullEnumName(*DisplayNameKey), FTextStringHelper::CreateFromBuffer(*DisplayNameValue))
1294 Возвращает DisplayNameOverrides
```

<a id="sym-1079762"></a>

## PropertyEditorHelpers::IsCategoryHiddenByClass

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1297 · function

```
bool PropertyEditorHelpers::IsCategoryHiddenByClass(const TSharedPtr<FComplexPropertyNode> & InRootNode,FName CategoryName)
```

AST · строки 1297–1300

```
1299 Возвращает InRootNode->AsObjectNode() && InRootNode->AsObjectNode()->GetHiddenCategories().Contains(CategoryName)
```

<a id="sym-1079763"></a>

## PropertyEditorHelpers::IsVisibleStandaloneProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1309 · function

```
bool PropertyEditorHelpers::IsVisibleStandaloneProperty(const FPropertyNode & PropertyNode,const FPropertyNode & ParentNode)
```

AST · строки 1309–1335

```
1311 Объявляет — const FProperty* Property = PropertyNode.GetProperty();
1312 Объявляет — const FArrayProperty* ParentArrayProperty = CastField<const FArrayProperty>(ParentNode.GetProperty());
1314 Объявляет — bool bIsVisibleStandalone = false;
1315 Если (Property)
1317   Если (Property->IsA(FObjectPropertyBase::StaticClass()))
1320     Записывает в bIsVisibleStandalone значение !ParentArrayProperty && (PropertyNode.GetNumChildNodes() == 0 || PropertyNode.GetNumChildNodes() > 1)
1322   Иначе
1322     Если (Property->IsA(FArrayProperty::StaticClass()) || (Property->ArrayDim > 1 && PropertyNode.GetArrayIndex() == INDEX_NONE))
1325       Записывает в bIsVisibleStandalone значение true
1327     Иначе
1329       Записывает в bIsVisibleStandalone значение true
1334 Возвращает bIsVisibleStandalone
```

<a id="sym-1079764"></a>

## PropertyEditorHelpers::OrderPropertiesFromMetadata

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1340 · function

```
void PropertyEditorHelpers::OrderPropertiesFromMetadata(TArray<FProperty * > & Properties)
```

AST · строки 1340–1434

```
1342 Объявляет — TMap<FName, TArray<TTuple<FProperty*, int32>>> DisplayAfterPropertyMap;
1343 Объявляет — TArray<TTuple<FProperty*, int32>> OrderedProperties;
1344 Вызывает OrderedProperties.Reserve(Properties.Num())
1348 Перебор — for (FProperty* Prop : Properties)
1350   Объявляет — const FString& DisplayPriorityStr = Prop->GetMetaData(NAME_DisplayPriority);
1351   Объявляет — int32 DisplayPriority = (DisplayPriorityStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityStr));
1352   Если (DisplayPriority == 0 && !FCString::IsNumeric(*DisplayPriorityStr))
1355     Записывает в DisplayPriority значение MAX_int32
1358   Объявляет — auto InsertProperty = [Prop, DisplayPriority](TArray<TTuple<FProperty*, int32>>& InsertToArray) { bool bInserted = false; if (DisplayPriority != MAX_int32) { for (int32 InsertIndex = 0; InsertIndex < InsertToArray.Num(); ++InsertIndex) { const int32 PriorityAtIndex = InsertToArray[InsertIndex].Get<1>(); if (DisplayPriority < PriorityAtIndex) { InsertToArray.Insert(MakeTuple(Prop, DisplayPriority), InsertIndex); bInserted = true; break; } } } if (!bInserted) { InsertToArray.Emplace(MakeTuple(Prop, DisplayPriority)); } };
1381   Объявляет — const FString& DisplayAfterPropertyName = Prop->GetMetaData(NAME_DisplayAfter);
1382   Если (DisplayAfterPropertyName.IsEmpty())
1384     Вызывает InsertProperty(OrderedProperties)
1386   Иначе
1388     Объявляет — TArray<TPair<FProperty*, int32>>& DisplayAfterProperties = DisplayAfterPropertyMap.FindOrAdd(FName(*DisplayAfterPropertyName));
1389     Вызывает InsertProperty(DisplayAfterProperties)
1394 Объявляет — int32 RemainingDisplayAfterNodes = -1;
1395 Цикл с условием — while (DisplayAfterPropertyMap.Num() > 0 && DisplayAfterPropertyMap.Num() != RemainingDisplayAfterNodes)
1397   Записывает в RemainingDisplayAfterNodes значение DisplayAfterPropertyMap.Num()
1399   Цикл — for (int32 InsertIndex = 0; InsertIndex < OrderedProperties.Num(); ++InsertIndex)
1401     Объявляет — FProperty* Prop = OrderedProperties[InsertIndex].Get<0>();
1403     Если (TArray<TTuple<FProperty*, int32>>* DisplayAfterProperties = DisplayAfterPropertyMap.Find(Prop->GetFName()))
1405       Вызывает OrderedProperties.Insert(MoveTemp(*DisplayAfterProperties), InsertIndex + 1)
1406       Вызывает DisplayAfterPropertyMap.Remove(Prop->GetFName())
1407       Если (DisplayAfterPropertyMap.Num() == 0)
1409         Выходит из ближайшего цикла или switch — break;
1416 Вызывает Properties.Reset()
1417 Перебор — for (const TTuple<FProperty*, int32>& Property : OrderedProperties)
1419   Вызывает Properties.Add(Property.Get<0>())
1422 Если (DisplayAfterPropertyMap.Num() != 0)
1426   Перебор — for (TPair<FName, TArray<TTuple<FProperty*, int32>>>& DisplayAfterProperties : DisplayAfterPropertyMap)
1428     Перебор — for (const TTuple<FProperty*, int32>& Property : DisplayAfterProperties.Value)
1430       Вызывает Properties.Add(Property.Get<0>())
```

<a id="sym-1079765"></a>

## PropertyEditorHelpers::OrderPropertiesFromMetadata::__anon6bc791300402

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1359 · function

```
PropertyEditorHelpers::OrderPropertiesFromMetadata::__anon6bc791300402(TArray<TTuple<FProperty*, int32>>& InsertToArray)
```

Лямбда AST · строки 1359–1379

```
1358 Захват лямбды — [Prop, DisplayPriority]
1360 Объявляет — bool bInserted = false;
1361 Если (DisplayPriority != MAX_int32)
1363   Цикл — for (int32 InsertIndex = 0; InsertIndex < InsertToArray.Num(); ++InsertIndex)
1365     Объявляет — const int32 PriorityAtIndex = InsertToArray[InsertIndex].Get<1>();
1366     Если (DisplayPriority < PriorityAtIndex)
1368       Вызывает InsertToArray.Insert(MakeTuple(Prop, DisplayPriority), InsertIndex)
1369       Записывает в bInserted значение true
1370       Выходит из ближайшего цикла или switch — break;
1375 Если (!bInserted)
1377   Вызывает InsertToArray.Emplace(MakeTuple(Prop, DisplayPriority))
```

<a id="sym-1079766"></a>

## PropertyEditorHelpers::GetPropertyOptionsMetaDataKey

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1436 · function

```
FName PropertyEditorHelpers::GetPropertyOptionsMetaDataKey(const FProperty * Property)
```

AST · строки 1436–1467

```
1439 Если (Property->IsA(FStrProperty::StaticClass()) || Property->IsA(FNameProperty::StaticClass()))
1441   Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
1442   Объявляет — static const FName GetOptionsName("GetOptions");
1443   Если (OwnerProperty->HasMetaData(GetOptionsName))
1445     Возвращает GetOptionsName
1449   Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(OwnerProperty);
1450   Если (MapProperty)
1452     Объявляет — static const FName GetKeyOptionsName("GetKeyOptions");
1453     Если (MapProperty->HasMetaData(GetKeyOptionsName) && MapProperty->GetKeyProperty() == Property)
1455       Возвращает GetKeyOptionsName
1458     Объявляет — static const FName GetValueOptionsName("GetValueOptions");
1459     Если (MapProperty->HasMetaData(GetValueOptionsName) && MapProperty->GetValueProperty() == Property)
1461       Возвращает GetValueOptionsName
1466 Возвращает NAME_None
```

<a id="sym-1079767"></a>

## PropertyEditorHelpers::FindOrLoadClass

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1469 · function

```
const UClass * PropertyEditorHelpers::FindOrLoadClass(const FString & ClassPath)
```

AST · строки 1469–1488

```
1471 Если (const UObject* Object = StaticLoadObject(nullptr, nullptr, ClassPath))
1473   Если (const UClass* Class = Cast<UClass>(Object))
1475     Возвращает Class
1477   Иначе
1479     Вызывает UE_LOGF(LogPropertyNode, Error, "Found object '%ls' instead of a class.", *Object->GetFullName())
1482 Иначе
1484   Вызывает UE_LOGF(LogPropertyNode, Error, "Unable to load class '%ls'.", *ClassPath)
1487 Возвращает nullptr
```

<a id="sym-1079768"></a>

## PropertyEditorHelpers::GetNumElementsText

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.cpp, строка 1490 · function

```
FText PropertyEditorHelpers::GetNumElementsText(const FText & InContainerText,const FPropertyEditor & InPropertyEditor)
```

AST · строки 1490–1499

```
1492 Объявляет — void* DummyValueAddress;
1493 Если (InPropertyEditor.GetPropertyHandle()->GetValueData(DummyValueAddress) == FPropertyAccess::MultipleValues)
1495   Возвращает PropertyEditorConstants::DefaultUndeterminedText
1498 Возвращает FText::Format(LOCTEXT("NumItemsFmt", "{0} {1} {0}|plural(one=element,other=elements)"), FText::AsNumber(InPropertyEditor.GetPropertyNode()->GetNumChildNodes()), InContainerText)
```

<a id="sym-1079769"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 21 · function

```
bool UE::Editor::ContentBrowser::IsNewStyleEnabled()
```

AST · строки 21–34

```
23 Объявляет — static bool bIsNewStyleEnabled = [&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); return CVar->GetBool(); } return false; }();
33 Возвращает bIsNewStyleEnabled
```

<a id="sym-1079770"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled::__anonc862ae550102

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 24 · function

```
UE::Editor::ContentBrowser::IsNewStyleEnabled::__anonc862ae550102()
```

Лямбда AST · строки 24–31

```
23 Захват лямбды — [&]
25 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
27   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
28   Возвращает CVar->GetBool()
30 Возвращает false
```

<a id="sym-1079771"></a>

## SPropertyNameWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 67 · function

```
SPropertyNameWidget::SLATE_BEGIN_ARGS(SPropertyNameWidget)
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1079772"></a>

## SPropertyNameWidget::SLATE_EVENT

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 69 · prototype

```
SPropertyNameWidget::SLATE_EVENT(FOnClicked,OnDoubleClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1079773"></a>

## SPropertyValueWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 81 · function

```
SPropertyValueWidget::SLATE_BEGIN_ARGS(SPropertyValueWidget)
```

AST · строки 81–83

```
82 Инициализирует — : _ShowPropertyButtons( true )
83 Пустое тело функции.
```

<a id="sym-1079774"></a>

## SPropertyValueWidget::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 84 · prototype

```
SPropertyValueWidget::SLATE_ARGUMENT(bool,ShowPropertyButtons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1079775"></a>

## SPropertyValueWidget::GetMinDesiredWidth

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 91 · function

```
float SPropertyValueWidget::GetMinDesiredWidth() const
```

AST · строки 91–91

```
91 Возвращает MinDesiredWidth
```

<a id="sym-1079776"></a>

## SPropertyValueWidget::GetMaxDesiredWidth

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 94 · function

```
float SPropertyValueWidget::GetMaxDesiredWidth() const
```

AST · строки 94–94

```
94 Возвращает MaxDesiredWidth
```

<a id="sym-1079777"></a>

## SPropertyValueWidget::ConstructPropertyEditorWidget

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 97 · prototype

```
TSharedRef<SWidget> SPropertyValueWidget::ConstructPropertyEditorWidget(TSharedPtr<FPropertyEditor> & PropertyEditor,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079718)

<a id="sym-1079778"></a>

## SEditConditionWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 111 · function

```
SEditConditionWidget::SLATE_BEGIN_ARGS(SEditConditionWidget)
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-1079779"></a>

## SEditConditionWidget::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 113 · prototype

```
SEditConditionWidget::SLATE_ATTRIBUTE(bool,EditConditionValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1079780"></a>

## SEditConditionWidget::OnEditConditionCheckChanged

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 120 · prototype

```
void SEditConditionWidget::OnEditConditionCheckChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079722)

<a id="sym-1079781"></a>

## SEditConditionWidget::HasEditConditionToggle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 121 · prototype

```
bool SEditConditionWidget::HasEditConditionToggle() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079721)

<a id="sym-1079782"></a>

## SEditConditionWidget::OnGetEditConditionCheckState

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 122 · prototype

```
ECheckBoxState SEditConditionWidget::OnGetEditConditionCheckState() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079723)

<a id="sym-1079783"></a>

## SEditConditionWidget::GetVisibility

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 123 · prototype

```
EVisibility SEditConditionWidget::GetVisibility() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079720)

<a id="sym-1079784"></a>

## PropertyEditorHelpers::ShouldBeVisible

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 136 · prototype

```
bool PropertyEditorHelpers::ShouldBeVisible(const FPropertyNode & InParentNode,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079724)

Комментарий исходника

```
Perform common checks from metadata to determine if a given Property
should be visible when displayed underneath the given property node.
```

<a id="sym-1079785"></a>

## PropertyEditorHelpers::IsBuiltInStructProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 143 · prototype

```
bool PropertyEditorHelpers::IsBuiltInStructProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079725)

Комментарий исходника

```
Returns whether or not a property is a built in struct property like a vector or color

@return true if the property is built in type, false otherwise
```

<a id="sym-1079786"></a>

## PropertyEditorHelpers::IsChildOfArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 150 · prototype

```
bool PropertyEditorHelpers::IsChildOfArray(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079726)

Комментарий исходника

```
Returns whether or not a property is a child of an array (static or dynamic)

@return true if the property is in an array, false otherwise
```

<a id="sym-1079787"></a>

## PropertyEditorHelpers::IsChildOfSet

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 155 · prototype

```
bool PropertyEditorHelpers::IsChildOfSet(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079727)

Комментарий исходника

```
@return true if the property is a child (within) a set, false otherwise
```

<a id="sym-1079788"></a>

## PropertyEditorHelpers::IsChildOfMap

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 160 · prototype

```
bool PropertyEditorHelpers::IsChildOfMap(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079728)

Комментарий исходника

```
@return true if the property is a child (within) a map, false otherwise
```

<a id="sym-1079789"></a>

## PropertyEditorHelpers::IsChildOfOption

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 165 · prototype

```
bool PropertyEditorHelpers::IsChildOfOption(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079729)

Комментарий исходника

```
@return true if the property is a child (within) a option, false otherwise
```

<a id="sym-1079790"></a>

## PropertyEditorHelpers::IsStaticArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 172 · prototype

```
bool PropertyEditorHelpers::IsStaticArray(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079730)

Комментарий исходника

```
Returns whether or not a property a static array

@param InPropertyNode	The property node containing the property to check
```

<a id="sym-1079791"></a>

## PropertyEditorHelpers::IsDynamicArray

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 179 · prototype

```
bool PropertyEditorHelpers::IsDynamicArray(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079731)

Комментарий исходника

```
Returns whether or not a property a static array

@param InPropertyNode	The property node containing the property to check
```

<a id="sym-1079792"></a>

## PropertyEditorHelpers::IsOptionalProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 186 · prototype

```
bool PropertyEditorHelpers::IsOptionalProperty(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079732)

Комментарий исходника

```
Returns whether or not a property is an optional wrapper

@param InPropertyNode	The property node containing the property to check
```

<a id="sym-1079793"></a>

## PropertyEditorHelpers::IsSoftObjectPath

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 191 · prototype

```
bool PropertyEditorHelpers::IsSoftObjectPath(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079744)

Комментарий исходника

```
Returns true if this is an FSoftObjectPath and should be treated like a TSoftObjectPtr
```

<a id="sym-1079794"></a>

## PropertyEditorHelpers::IsSoftClassPath

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 196 · prototype

```
bool PropertyEditorHelpers::IsSoftClassPath(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079745)

Комментарий исходника

```
Returns true if this is an FSoftClassPath and should be treated like a TSoftClassPtr
```

<a id="sym-1079795"></a>

## PropertyEditorHelpers::GetArrayParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 201 · prototype

```
const FProperty * PropertyEditorHelpers::GetArrayParent(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079733)

Комментарий исходника

```
Gets the array parent of a property if it is in a dynamic or static array
```

<a id="sym-1079796"></a>

## PropertyEditorHelpers::GetSetParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 206 · prototype

```
const FProperty * PropertyEditorHelpers::GetSetParent(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079734)

Комментарий исходника

```
Gets the set parent of a property if it is in a set
```

<a id="sym-1079797"></a>

## PropertyEditorHelpers::GetMapParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 211 · prototype

```
const FProperty * PropertyEditorHelpers::GetMapParent(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079735)

Комментарий исходника

```
Gets the map parent of a property if it is in a map
```

<a id="sym-1079798"></a>

## PropertyEditorHelpers::GetOptionParent

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 216 · prototype

```
const FProperty * PropertyEditorHelpers::GetOptionParent(const FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079736)

Комментарий исходника

```
Gets the option parent of a property if it is in an option
```

<a id="sym-1079799"></a>

## PropertyEditorHelpers::IsEditInlineClassAllowed

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 224 · prototype

```
bool PropertyEditorHelpers::IsEditInlineClassAllowed(UClass * CheckClass,bool bAllowAbstract)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079737)

Комментарий исходника

```
Returns if a class is acceptable for edit inline

@param CheckClass		The class to check
@param bAllowAbstract	True if abstract classes are allowed
```

<a id="sym-1079800"></a>

## PropertyEditorHelpers::GetToolTipText

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 229 · prototype

```
FText PropertyEditorHelpers::GetToolTipText(const FProperty * const Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079738)

Комментарий исходника

```
@return The text that represents the specified properties tooltip
```

<a id="sym-1079801"></a>

## PropertyEditorHelpers::GetDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 234 · prototype

```
FString PropertyEditorHelpers::GetDocumentationLink(const FProperty * const Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079739)

Комментарий исходника

```
@return The link to the documentation that describes this property in detail
```

<a id="sym-1079802"></a>

## PropertyEditorHelpers::GetEnumDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 239 · prototype

```
FString PropertyEditorHelpers::GetEnumDocumentationLink(const FProperty * const Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079740)

Комментарий исходника

```
@return The link to the documentation that describes this enum property in detail
```

<a id="sym-1079803"></a>

## PropertyEditorHelpers::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 244 · prototype

```
FString PropertyEditorHelpers::GetDocumentationExcerptName(const FProperty * const Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079741)

Комментарий исходника

```
@return The name of the excerpt that describes this property in detail in the documentation file linked to this property
```

<a id="sym-1079804"></a>

## PropertyEditorHelpers::GetPropertyHandle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 252 · prototype

```
TSharedPtr<IPropertyHandle> PropertyEditorHelpers::GetPropertyHandle(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079742)

Комментарий исходника

```
Gets a property handle for the specified property node

@param PropertyNode		The property node to get the handle from
@param NotifyHook		Optional notify hook for the handle to use
```

<a id="sym-1079805"></a>

## PropertyEditorHelpers::GetRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 261 · prototype

```
void PropertyEditorHelpers::GetRequiredPropertyButtons(TSharedRef<FPropertyNode> PropertyNode,TArray<EPropertyButton::Type> & OutRequiredButtons,bool bUsingAssetPicker=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079746)

Комментарий исходника

```
Generates a list of required button types for the property

@param PropertyNode			The property node to get required buttons from
@param OutRequiredbuttons	The list of required buttons 
@param bUsingAssetPicker		Whether or not the property editor is using the asset picker
```

<a id="sym-1079806"></a>

## PropertyEditorHelpers::MakeRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 272 · prototype

```
void PropertyEditorHelpers::MakeRequiredPropertyButtons(const TSharedRef<FPropertyNode> & PropertyNode,const TSharedRef<IPropertyUtilities> & PropertyUtilities,TArray<TSharedRef<SWidget>> & OutButtons,const TArray<EPropertyButton::Type> & ButtonsToIgnore=TArray<EPropertyButton::Type> (),bool bUsingAssetPicker=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079747)

Комментарий исходника

```
Makes property buttons widgets that accompany a property

@param PropertyNode				The property node to make buttons for
@param ButtonTypeToDelegateMap	A mapping of button type to the delegate to call when the button is clicked
@param OutButtons				The populated list of button widgets
@param ButtonsToIgnore			Specify those buttons which should be ignored and not added
@param bUsingAssetPicker			Whether or not the property editor is using the asset picker
```

<a id="sym-1079807"></a>

## PropertyEditorHelpers::MakeRequiredPropertyButtons

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 273 · prototype

```
void PropertyEditorHelpers::MakeRequiredPropertyButtons(const TSharedRef<FPropertyEditor> & PropertyEditor,TArray<TSharedRef<SWidget>> & OutButtons,const TArray<EPropertyButton::Type> & ButtonsToIgnore=TArray<EPropertyButton::Type> (),bool bUsingAssetPicker=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079751)

<a id="sym-1079808"></a>

## PropertyEditorHelpers::MakePropertyButton

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 275 · prototype

```
TSharedRef<SWidget> PropertyEditorHelpers::MakePropertyButton(const EPropertyButton::Type ButtonType,const TSharedRef<FPropertyEditor> & PropertyEditor)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079755)

<a id="sym-1079809"></a>

## PropertyEditorHelpers::MakePropertyReorderHandle

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 276 · prototype

```
TSharedRef<SWidget> PropertyEditorHelpers::MakePropertyReorderHandle(TSharedPtr<SDetailSingleItemRow> InParentRow,TAttribute<bool> InEnabledAttr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079749)

<a id="sym-1079810"></a>

## PropertyEditorHelpers::CollectObjectNodes

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 283 · prototype

```
void PropertyEditorHelpers::CollectObjectNodes(TSharedPtr<FPropertyNode> StartNode,TArray<FObjectPropertyNode * > & OutObjectNodes)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079757)

Комментарий исходника

```
Recursively finds all object property nodes in a property tree

@param StartNode	The node to start from
@param OutObjectNodes	List of all object nodes found
```

<a id="sym-1079811"></a>

## PropertyEditorHelpers::GetValidEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 292 · prototype

```
TArray<FName> PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079758)

Комментарий исходника

```
Returns any enums that are explicitly allowed by the "ValidEnumValues" metadata on FProperty using the specified enum.

@param Property	The property which may contain the "ValidEnumValues" metadata
@param InEnum	The enum to search
@return The array of allowed enums.  NOTE: If an empty array is returned all enum values are allowed. It is an error for a property to hide all enum values so that state is undefined here.
```

<a id="sym-1079812"></a>

## PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 301 · prototype

```
TArray<FName> PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079759)

Комментарий исходника

```
Returns any enums that are explicitly Disallowed by the "InvalidEnumValues" metadata on FProperty using the specified enum.

@param Property	The property which may contain the "InvalidEnumValues" metadata
@param InEnum	The enum to search
@return The array of disallowed enums.
```

<a id="sym-1079813"></a>

## PropertyEditorHelpers::GetRestrictedEnumsFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 311 · prototype

```
TArray<FName> PropertyEditorHelpers::GetRestrictedEnumsFromPropertyOverride(TArrayView<UObject * > ObjectList,const FProperty * Property,const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079760)

Комментарий исходника

```
Returns any enums that are explicitly restricted by the "GetRestrictedEnumValues" metadata on FProperty using the specified enum.

@param ObjectList The list of objects currently edited
@param Property	The property which may contain the "GetRestrictedEnumValues" metadata
@param InEnum	The enum to search
@return The array of restricted enums.
```

<a id="sym-1079814"></a>

## PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 320 · prototype

```
TMap<FName,FText> PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride(const FProperty * Property,const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079761)

Комментарий исходника

```
Returns any enums that are have an overridden display name from the "EnumValueDisplayNameOverrides" metadata on FProperty using the specified enum.

@param Property	The property which may contain the "EnumValueDisplayNameOverrides" metadata
@param InEnum	The enum to search
@return The map of display name overrides.
```

<a id="sym-1079815"></a>

## PropertyEditorHelpers::IsCategoryHiddenByClass

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 328 · prototype

```
bool PropertyEditorHelpers::IsCategoryHiddenByClass(const TSharedPtr<FComplexPropertyNode> & InRootNode,FName CategoryName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079762)

Комментарий исходника

```
Whether or not a category is hidden by a given root object
@param InRootNode	The root node that for the objects we are customizing
@param CategoryName	The name of the category to check
@return true if a category is hidden, false otherwise
```

<a id="sym-1079816"></a>

## PropertyEditorHelpers::IsVisibleStandaloneProperty

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 337 · prototype

```
bool PropertyEditorHelpers::IsVisibleStandaloneProperty(const FPropertyNode & PropertyNode,const FPropertyNode & ParentNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079763)

Комментарий исходника

```
Determines whether or not a property should be visible in the default generated detail layout

@param PropertyNode	The property node to check
@param ParentNode	The parent property node to check
@return true if the property should be visible
```

<a id="sym-1079817"></a>

## PropertyEditorHelpers::OrderPropertiesFromMetadata

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 339 · prototype

```
void PropertyEditorHelpers::OrderPropertiesFromMetadata(TArray<FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079764)

<a id="sym-1079818"></a>

## PropertyEditorHelpers::GetPropertyOptionsMetaDataKey

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 345 · prototype

```
FName PropertyEditorHelpers::GetPropertyOptionsMetaDataKey(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079766)

Комментарий исходника

```
For properties that support options lists, returns the metadata key which holds the name of the UFunction to call.
Returns NAME_None if the property doesn't support, or doesn't have, options.
```

<a id="sym-1079819"></a>

## PropertyEditorHelpers::FindOrLoadClass

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 353 · prototype

```
const UClass * PropertyEditorHelpers::FindOrLoadClass(const FString & ClassPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079767)

Комментарий исходника

```
Attempts to find the class with the given object path.
@param ClassPath  The asset path of the class to find or load (eg: /Game/Blueprints/BP_Example.BP_Example_C)

@return nullptr if the class could not be found, or if the path doesn't correspond to a class object
```

<a id="sym-1079820"></a>

## PropertyEditorHelpers::GetNumElementsText

Source/Editor/PropertyEditor/Private/PropertyEditorHelpers.h, строка 361 · prototype

```
FText PropertyEditorHelpers::GetNumElementsText(const FText & InContainerText,const FPropertyEditor & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079768)

Комментарий исходника

```
Returns the text to inform the users of the number of elements in a given container property 
@param InContainerText the name of the container to use in the text (e.g. "Map" for a TMap)
@param InPropertyEditor container to use in the text (e.g. "Map" for a TMap)

@return the localized text
```

<a id="sym-1079821"></a>

## IMPLEMENT_MODULE

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FPropertyEditorModule,PropertyEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1079822"></a>

## FPropertyTypeLayoutCallback::GetCustomizationInstance

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 48 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyTypeLayoutCallback::GetCustomizationInstance() const
```

Возвращает результат PropertyTypeLayoutDelegate.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает PropertyTypeLayoutDelegate.Execute()
```

<a id="sym-1079823"></a>

## FPropertyTypeLayoutCallbackList::Add

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 53 · function

```
void FPropertyTypeLayoutCallbackList::Add(const FPropertyTypeLayoutCallback & NewCallback)
```

AST · строки 53–63

```
55 Если ( !NewCallback.PropertyTypeIdentifier.IsValid() )
57   Записывает в BaseCallback значение NewCallback
59 Иначе
61   Вызывает IdentifierList.Add( NewCallback )
```

<a id="sym-1079824"></a>

## FPropertyTypeLayoutCallbackList::Remove

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 65 · function

```
void FPropertyTypeLayoutCallbackList::Remove(const TSharedPtr<IPropertyTypeIdentifier> & InIdentifier)
```

AST · строки 65–75

```
67 Если ( !InIdentifier.IsValid() )
69   Записывает в BaseCallback значение FPropertyTypeLayoutCallback()
71 Иначе
73   Вызывает IdentifierList.RemoveAllSwap( [&InIdentifier]( FPropertyTypeLayoutCallback& Callback) { return Callback.PropertyTypeIdentifier == InIdentifier; } )
```

<a id="sym-1079825"></a>

## FPropertyTypeLayoutCallbackList::Remove::__anona3e22c030102

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 73 · function

```
FPropertyTypeLayoutCallbackList::Remove::__anona3e22c030102( FPropertyTypeLayoutCallback& Callback)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [&InIdentifier]
73 Возвращает Callback.PropertyTypeIdentifier == InIdentifier
```

<a id="sym-1079826"></a>

## FPropertyTypeLayoutCallbackList::Find

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 77 · function

```
const FPropertyTypeLayoutCallback & FPropertyTypeLayoutCallbackList::Find(const IPropertyHandle & PropertyHandle) const
```

Границы Ctags · строки 77–97

```
79 Если ( IdentifierList.Num() > 0 )
81   Объявляет — const FPropertyTypeLayoutCallback* Callback = IdentifierList.FindByPredicate ( [&]( const FPropertyTypeLayoutCallback& InCallback ) { return InCallback.PropertyTypeIdentifier->IsPropertyTypeCustomized( PropertyHandle ); } );
90   Если ( Callback )
92     Возвращает *Callback
96 Возвращает BaseCallback
```

<a id="sym-1079827"></a>

## FPropertyTypeLayoutCallbackList::Find::__anona3e22c030202

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 85 · function

```
FPropertyTypeLayoutCallbackList::Find::__anona3e22c030202( const FPropertyTypeLayoutCallback& InCallback )
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&]
86 Возвращает InCallback.PropertyTypeIdentifier->IsPropertyTypeCustomized( PropertyHandle )
```

<a id="sym-1079828"></a>

## FPropertyEditorModule::StartupModule

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 99 · function

```
void FPropertyEditorModule::StartupModule()
```

AST · строки 99–110

```
101 Записывает в StructOnScopePropertyOwner значение nullptr
103 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FPropertyEditorModule::ReplaceViewedObjects)
105 Вызывает FDetailsViewStyle::InitializeDetailsViewStyles()
107 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPropertyEditorModule::RegisterMenus))
109 Вызывает FCoreDelegates::GetOnPostEngineInit().Add(FSimpleMulticastDelegate::FDelegate::CreateStatic(SDetailsViewBase::ResetTransientPerViewDetailExpansion))
```

<a id="sym-1079829"></a>

## FPropertyEditorModule::ShutdownModule

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 112 · function

```
void FPropertyEditorModule::ShutdownModule()
```

AST · строки 112–132

```
114 Вызывает UToolMenus::UnRegisterStartupCallback(this)
115 Вызывает UToolMenus::UnregisterOwner(this)
117 Вызывает FPropertyEditorCommands::Unregister()
120 Записывает в StructOnScopePropertyOwner значение nullptr
126 Вызывает DestroyColorPicker()
128 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
130 Вызывает AllDetailViews.Empty()
131 Вызывает AllSinglePropertyViews.Empty()
```

<a id="sym-1079830"></a>

## FPropertyEditorModule::NotifyCustomizationModuleChanged

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 134 · function

```
void FPropertyEditorModule::NotifyCustomizationModuleChanged()
```

AST · строки 134–149

```
136 Если (FSlateApplication::IsInitialized())
139   Цикл — for (int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex)
141     Если (AllDetailViews[ViewIndex].IsValid())
143       Объявляет — TSharedPtr<SDetailsView> DetailViewPin = AllDetailViews[ViewIndex].Pin();
145       Вызывает DetailViewPin->ForceRefresh()
```

<a id="sym-1079831"></a>

## FPropertyEditorModule::RequestRefreshOfAllDetailsPanels

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 151 · function

```
void FPropertyEditorModule::RequestRefreshOfAllDetailsPanels()
```

AST · строки 151–164

```
153 Если (FSlateApplication::IsInitialized())
155   Цикл — for (int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex)
157     Если (AllDetailViews[ViewIndex].IsValid())
159       Объявляет — TSharedPtr<SDetailsView> DetailViewPin = AllDetailViews[ViewIndex].Pin();
160       Вызывает DetailViewPin->RequestForceRefresh()
```

<a id="sym-1079832"></a>

## ShouldShowProperty

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 166 · function

```
bool ShouldShowProperty(const FPropertyAndParent & PropertyAndParent,bool bHaveTemplate)
```

AST · строки 166–182

```
168 Объявляет — const FProperty& Property = PropertyAndParent.Property;
170 Если ( bHaveTemplate )
172   Объявляет — const UClass* PropertyOwnerClass = Property.GetOwner<const UClass>();
173   Объявляет — const bool bDisableEditOnTemplate = PropertyOwnerClass && PropertyOwnerClass->IsNative() && Property.HasAnyPropertyFlags(CPF_DisableEditOnTemplate);
176   Если (bDisableEditOnTemplate)
178     Возвращает false
181 Возвращает true
```

<a id="sym-1079833"></a>

## FPropertyEditorModule::CreateFloatingDetailsView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 184 · function

```
TSharedRef<SWindow> FPropertyEditorModule::CreateFloatingDetailsView(const TArray<UObject * > & InObjects,bool bIsLockable)
```

AST · строки 184–239

```
187 Объявляет — TSharedRef<SWindow> NewSlateWindow = SNew(SWindow) .Title( NSLOCTEXT("PropertyEditor", "WindowTitle", "Property Editor") ) .ClientSize( FVector2D(400, 550) );
192 Объявляет — TSharedPtr< SWindow > ParentWindow;
193 Если ( FModuleManager::Get().IsModuleLoaded( "MainFrame" ) )
195   Объявляет — IMainFrameModule& MainFrame = FModuleManager::GetModuleChecked<IMainFrameModule>( "MainFrame" );
196   Записывает в ParentWindow значение MainFrame.GetParentWindow()
199 Если ( ParentWindow.IsValid() )
202   Вызывает FSlateApplication::Get().AddWindowAsNativeChild( NewSlateWindow, ParentWindow.ToSharedRef() )
204 Иначе
206   Вызывает FSlateApplication::Get().AddWindow( NewSlateWindow )
209 Объявляет — FDetailsViewArgs Args;
210 Записывает в Args.bHideSelectionTip значение true
211 Записывает в Args.bLockable значение bIsLockable
213 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
214 Объявляет — TSharedRef<IDetailsView> DetailView = PropertyEditorModule.CreateDetailView( Args );
216 Объявляет — bool bHaveTemplate = false;
217 Цикл — for(int32 i=0; i<InObjects.Num(); i++)
219   Если (InObjects[i] != NULL && InObjects[i]->IsTemplate())
221     Записывает в bHaveTemplate значение true
222     Выходит из ближайшего цикла или switch — break;
226 Вызывает DetailView->SetIsPropertyVisibleDelegate( FIsPropertyVisible::CreateStatic(&ShouldShowProperty, bHaveTemplate) )
228 Вызывает DetailView->SetObjects( InObjects )
230 Вызывает NewSlateWindow->SetContent( SNew(SBorder) .BorderImage( FAppStyle::GetBrush(TEXT("PropertyWindow.WindowBorder")) ) [ DetailView ] )
238 Возвращает NewSlateWindow
```

<a id="sym-1079834"></a>

## FPropertyEditorModule::CreatePropertyView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 241 · function

```
TSharedRef<SPropertyTreeViewImpl> FPropertyEditorModule::CreatePropertyView(UObject * InObject,bool bAllowFavorites,bool bIsLockable,bool bHiddenPropertyVisibility,bool bAllowSearch,bool ShowTopLevelNodes,FNotifyHook * InNotifyHook,float InNameColumnWidth,FOnPropertySelectionChanged OnPropertySelectionChanged,FOnPropertyClicked OnPropertyMiddleClicked,FConstructExternalColumnHeaders ConstructExternalColumnHeaders,FConstructExternalColumnCell ConstructExternalColumnCell)
```

AST · строки 241–277

```
255 Объявляет — TSharedRef<SPropertyTreeViewImpl> PropertyView = SNew( SPropertyTreeViewImpl ) .IsLockable( bIsLockable ) .AllowFavorites( bAllowFavorites ) .HiddenPropertyVis( bHiddenPropertyVisibility ) .NotifyHook( InNotifyHook ) .AllowSearch( bAllowSearch ) .ShowTopLevelNodes( ShowTopLevelNodes ) .NameColumnWidth( InNameColumnWidth ) .OnPropertySelectionChanged( OnPropertySelectionChanged ) .OnPropertyMiddleClicked( OnPropertyMiddleClicked ) .ConstructExternalColumnHeaders( ConstructExternalColumnHeaders ) .ConstructExternalColumnCell( ConstructExternalColumnCell );
269 Если ( InObject )
271   Объявляет — TArray<UObject*> Objects;
272   Вызывает Objects.Add( InObject )
273   Вызывает PropertyView->SetObjectArray( Objects )
276 Возвращает PropertyView
```

<a id="sym-1079835"></a>

## FPropertyEditorModule::GetThumbnailPool

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 279 · function

```
TSharedPtr<FAssetThumbnailPool> FPropertyEditorModule::GetThumbnailPool()
```

AST · строки 279–288

```
281 Если (!GlobalThumbnailPool.IsValid())
284   Записывает в GlobalThumbnailPool значение MakeShareable(new FAssetThumbnailPool(50))
287 Возвращает GlobalThumbnailPool
```

<a id="sym-1079836"></a>

## FPropertyEditorModule::CreateDetailView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 290 · function

```
TSharedRef<IDetailsView> FPropertyEditorModule::CreateDetailView(const FDetailsViewArgs & DetailsViewArgs)
```

AST · строки 290–310

```
292 Вызывает LLM_SCOPE(ELLMTag::UI)
295 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex )
297   Если ( !AllDetailViews[ViewIndex].IsValid() )
299     Вызывает AllDetailViews.RemoveAtSwap( ViewIndex )
300     Операция — --ViewIndex
304 Объявляет — TSharedRef<SDetailsView> DetailView = SNew(SDetailsView, DetailsViewArgs);
306 Вызывает AllDetailViews.Add( DetailView )
308 Вызывает PropertyEditorOpened.Broadcast()
309 Возвращает DetailView
```

<a id="sym-1079837"></a>

## FPropertyEditorModule::FindDetailView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 312 · function

```
TSharedPtr<IDetailsView> FPropertyEditorModule::FindDetailView(const FName ViewIdentifier) const
```

AST · строки 312–329

```
314 Если (ViewIdentifier.IsNone())
316   Возвращает nullptr
319 Цикл — for(auto It = AllDetailViews.CreateConstIterator(); It; ++It)
321   Объявляет — TSharedPtr<SDetailsView> DetailsView = It->Pin();
322   Если (DetailsView.IsValid() && DetailsView->GetIdentifier() == ViewIdentifier)
324     Возвращает DetailsView
328 Возвращает nullptr
```

<a id="sym-1079838"></a>

## FPropertyEditorModule::CreateSingleProperty

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 331 · function

```
TSharedPtr<ISinglePropertyView> FPropertyEditorModule::CreateSingleProperty(UObject * InObject,FName InPropertyName,const FSinglePropertyParams & InitParams)
```

AST · строки 331–334

```
333 Возвращает CreateSinglePropertyImpl(InObject, TSharedPtr<IStructureDataProvider>(), InPropertyName, InitParams)
```

<a id="sym-1079839"></a>

## FPropertyEditorModule::CreateSingleProperty

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 336 · function

```
TSharedPtr<class ISinglePropertyView> FPropertyEditorModule::CreateSingleProperty(const TSharedPtr<IStructureDataProvider> & InStruct,FName InPropertyName,const struct FSinglePropertyParams & InitParams)
```

Возвращает результат CreateSinglePropertyImpl с аргументами nullptr, InStruct, InPropertyName, InitParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает CreateSinglePropertyImpl(nullptr, InStruct, InPropertyName, InitParams)
```

<a id="sym-1079840"></a>

## FPropertyEditorModule::CreateSinglePropertyImpl

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 341 · function

```
TSharedPtr<class ISinglePropertyView> FPropertyEditorModule::CreateSinglePropertyImpl(UObject * InObject,const TSharedPtr<IStructureDataProvider> & InStruct,FName InPropertyName,const struct FSinglePropertyParams & InitParams)
```

AST · строки 341–366

```
344 Вызывает CompactSinglePropertyViewArray()
346 Объявляет — TSharedRef<SSingleProperty> Property = SNew(SSingleProperty) .Object(InObject) .StructData(InStruct) .PropertyName(InPropertyName) .NamePlacement(InitParams.NamePlacement) .NameOverride(InitParams.NameOverride) .NotifyHook(InitParams.NotifyHook) .PropertyFont(InitParams.Font) .bShouldHideAssetThumbnail(InitParams.bHideAssetThumbnail) .bShouldHideResetToDefault(InitParams.bHideResetToDefault);
358 Если (Property->HasValidProperty())
360   Вызывает AllSinglePropertyViews.Add(Property)
362   Возвращает Property
365 Возвращает nullptr
```

<a id="sym-1079841"></a>

## FPropertyEditorModule::CompactSinglePropertyViewArray

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 368 · function

```
void FPropertyEditorModule::CompactSinglePropertyViewArray()
```

AST · строки 368–378

```
370 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllSinglePropertyViews.Num(); ++ViewIndex )
372   Если (!AllSinglePropertyViews[ViewIndex].IsValid())
374     Вызывает AllSinglePropertyViews.RemoveAtSwap(ViewIndex)
375     Операция — --ViewIndex
```

<a id="sym-1079842"></a>

## FPropertyEditorModule::CreatePropertyTable

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 380 · function

```
TSharedRef<IPropertyTable> FPropertyEditorModule::CreatePropertyTable()
```

AST · строки 380–383

```
382 Возвращает MakeShareable( new FPropertyTable() )
```

<a id="sym-1079843"></a>

## FPropertyEditorModule::CreatePropertyTableWidget

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 385 · function

```
TSharedRef<SWidget> FPropertyEditorModule::CreatePropertyTableWidget(const TSharedRef<class IPropertyTable> & PropertyTable)
```

Возвращает результат SNew с аргументами  SPropertyTable, PropertyTable . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает SNew( SPropertyTable, PropertyTable )
```

<a id="sym-1079844"></a>

## FPropertyEditorModule::CreatePropertyTableWidget

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 390 · function

```
TSharedRef<SWidget> FPropertyEditorModule::CreatePropertyTableWidget(const TSharedRef<IPropertyTable> & PropertyTable,const TArray<TSharedRef<class IPropertyTableCustomColumn>> & Customizations)
```

AST · строки 390–394

```
392 Возвращает SNew( SPropertyTable, PropertyTable ) .ColumnCustomizations( Customizations )
```

<a id="sym-1079845"></a>

## FPropertyEditorModule::CreatePropertyTableWidgetHandle

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 396 · function

```
TSharedRef<IPropertyTableWidgetHandle> FPropertyEditorModule::CreatePropertyTableWidgetHandle(const TSharedRef<IPropertyTable> & PropertyTable)
```

AST · строки 396–403

```
398 Объявляет — TSharedRef< FPropertyTableWidgetHandle > FWidgetHandle = MakeShareable( new FPropertyTableWidgetHandle( SNew( SPropertyTable, PropertyTable ) ) );
400 Объявляет — TSharedRef< IPropertyTableWidgetHandle > IWidgetHandle = StaticCastSharedRef<IPropertyTableWidgetHandle>(FWidgetHandle);
402 Возвращает IWidgetHandle
```

<a id="sym-1079846"></a>

## FPropertyEditorModule::CreatePropertyTableWidgetHandle

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 405 · function

```
TSharedRef<IPropertyTableWidgetHandle> FPropertyEditorModule::CreatePropertyTableWidgetHandle(const TSharedRef<IPropertyTable> & PropertyTable,const TArray<TSharedRef<class IPropertyTableCustomColumn>> & Customizations)
```

AST · строки 405–413

```
407 Объявляет — TSharedRef< FPropertyTableWidgetHandle > FWidgetHandle = MakeShareable( new FPropertyTableWidgetHandle( SNew( SPropertyTable, PropertyTable ) .ColumnCustomizations( Customizations )));
410 Объявляет — TSharedRef< IPropertyTableWidgetHandle > IWidgetHandle = StaticCastSharedRef<IPropertyTableWidgetHandle>(FWidgetHandle);
412 Возвращает IWidgetHandle
```

<a id="sym-1079847"></a>

## FPropertyEditorModule::CreateTextPropertyCellPresenter

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 415 · function

```
TSharedRef<IPropertyTableCellPresenter> FPropertyEditorModule::CreateTextPropertyCellPresenter(const TSharedRef<class FPropertyNode> & InPropertyNode,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities,const FSlateFontInfo * InFontPtr,const TSharedPtr<IPropertyTableCell> & InCell)
```

AST · строки 415–432

```
418 Объявляет — FSlateFontInfo InFont;
420 Если (InFontPtr == NULL)
423   Записывает в InFont значение FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle )
425 Иначе
427   Записывает в InFont значение *InFontPtr
430 Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( InPropertyNode, InPropertyUtilities );
431 Возвращает MakeShareable( new FTextPropertyTableCellPresenter( PropertyEditor, InPropertyUtilities, InFont, InCell) )
```

<a id="sym-1079848"></a>

## FPropertyEditorModule::RegisterStructProperty

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 434 · function

```
FStructProperty * FPropertyEditorModule::RegisterStructProperty(const UStruct * StructClass)
```

AST · строки 434–461

```
436 Вызывает check(StructClass)
438 Объявляет — const FName StructName = StructClass->GetFName();
439 Объявляет — FStructProperty* StructProperty = RegisteredStructToProxyMap.FindRef(StructName);
441 Если (!StructProperty)
443   Если (!StructOnScopePropertyOwner)
448     Записывает в StructOnScopePropertyOwner значение NewObject<UStruct>(GetTransientPackage(), TEXT("StructOnScope"), RF_Transient)
449     Вызывает StructOnScopePropertyOwner->AddToRoot()
451   Объявляет — UScriptStruct* InnerStruct = CastChecked<UScriptStruct>(const_cast<UStruct*>(StructClass));
452   Записывает в StructProperty значение new FStructProperty(StructOnScopePropertyOwner, *MakeUniqueObjectName(StructOnScopePropertyOwner, UField::StaticClass(), InnerStruct->GetFName()).ToString())
453   Записывает в StructProperty->Struct значение InnerStruct
454   Вызывает StructProperty->SetElementSize(StructClass->GetStructureSize())
455   Вызывает StructOnScopePropertyOwner->AddCppProperty(StructProperty)
457   Вызывает RegisteredStructToProxyMap.Add(StructName, StructProperty)
460 Возвращает StructProperty
```

<a id="sym-1079849"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 463 · function

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

Возвращает результат FPropertyEditorToolkit::CreateEditor с аргументами EToolkitMode::Standalone, InitToolkitHost, ObjectToEdit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает FPropertyEditorToolkit::CreateEditor(EToolkitMode::Standalone, InitToolkitHost, ObjectToEdit)
```

<a id="sym-1079850"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 469 · function

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

Возвращает результат FPropertyEditorToolkit::CreateEditor с аргументами EToolkitMode::Standalone, InitToolkitHost, ObjectsToEdit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает FPropertyEditorToolkit::CreateEditor(EToolkitMode::Standalone, InitToolkitHost, ObjectsToEdit)
```

<a id="sym-1079851"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 474 · function

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<TWeakObjectPtr<UObject>> & ObjectsToEdit)
```

AST · строки 474–483

```
476 Объявляет — TArray< UObject* > RawObjectsToEdit;
477 Цикл — for( auto ObjectIter = ObjectsToEdit.CreateConstIterator(); ObjectIter; ++ObjectIter )
479   Вызывает RawObjectsToEdit.Add( ObjectIter->Get() )
482 Возвращает FPropertyEditorToolkit::CreateEditor(EToolkitMode::Standalone, InitToolkitHost, RawObjectsToEdit )
```

<a id="sym-1079852"></a>

## FPropertyEditorModule::CreatePropertyChangeListener

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 485 · function

```
TSharedRef<IPropertyChangeListener> FPropertyEditorModule::CreatePropertyChangeListener()
```

Возвращает результат MakeShareable с аргументами  new FPropertyChangeListener . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает MakeShareable( new FPropertyChangeListener )
```

<a id="sym-1079853"></a>

## FPropertyEditorModule::RegisterCustomClassLayout

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 490 · function

```
void FPropertyEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate,FRegisterCustomClassLayoutParams Params)
```

AST · строки 490–500

```
492 Если (ClassName != NAME_None)
494   Объявляет — FDetailLayoutCallback Callback;
495   Записывает в Callback.DetailLayoutDelegate значение DetailLayoutDelegate
496   Записывает в Callback.Order значение Params.OptionalOrder.Get(ClassNameToDetailLayoutNameMap.Num())
498   Вызывает ClassNameToDetailLayoutNameMap.Add(ClassName, Callback)
```

<a id="sym-1079854"></a>

## FPropertyEditorModule::UnregisterCustomClassLayout

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 503 · function

```
void FPropertyEditorModule::UnregisterCustomClassLayout(FName ClassName)
```

AST · строки 503–509

```
505 Если (ClassName.IsValid() && (ClassName != NAME_None))
507   Вызывает ClassNameToDetailLayoutNameMap.Remove(ClassName)
```

<a id="sym-1079855"></a>

## FPropertyEditorModule::RegisterCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 512 · function

```
void FPropertyEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 512–532

```
514 Если ( PropertyTypeName != NAME_None )
516   Объявляет — FPropertyTypeLayoutCallback Callback;
517   Записывает в Callback.PropertyTypeLayoutDelegate значение PropertyTypeLayoutDelegate
518   Записывает в Callback.PropertyTypeIdentifier значение Identifier
520   Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = GlobalPropertyTypeToLayoutMap.Find(PropertyTypeName);
521   Если (LayoutCallbacks)
523     Вызывает LayoutCallbacks->Add(Callback)
525   Иначе
527     Объявляет — FPropertyTypeLayoutCallbackList NewLayoutCallbacks;
528     Вызывает NewLayoutCallbacks.Add(Callback)
529     Вызывает GlobalPropertyTypeToLayoutMap.Add(PropertyTypeName, NewLayoutCallbacks)
```

<a id="sym-1079856"></a>

## FPropertyEditorModule::UnregisterCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 534 · function

```
void FPropertyEditorModule::UnregisterCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 534–547

```
536 Если (!PropertyTypeName.IsValid() || (PropertyTypeName == NAME_None))
538   Завершает вызов без значения
541 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = GlobalPropertyTypeToLayoutMap.Find(PropertyTypeName);
543 Если (LayoutCallbacks)
545   Вызывает LayoutCallbacks->Remove(Identifier)
```

<a id="sym-1079857"></a>

## FPropertyEditorModule::RegisterPropertyHandleLayoutOverride

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 549 · function

```
FDelegateHandle FPropertyEditorModule::RegisterPropertyHandleLayoutOverride(const FName PropertyTypeName,const FPropertyHandleLayoutOverride & Delegate)
```

AST · строки 549–554

```
552 Вызывает PropertyHandleLayoutOverrides.Add(PropertyTypeName, Delegate)
553 Возвращает Delegate.GetHandle()
```

<a id="sym-1079858"></a>

## FPropertyEditorModule::UnregisterPropertyHandleLayoutOverride

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 556 · function

```
void FPropertyEditorModule::UnregisterPropertyHandleLayoutOverride(const FDelegateHandle DelegateHandle)
```

AST · строки 556–565

```
558 Цикл — for (auto It = PropertyHandleLayoutOverrides.CreateIterator(); It; ++It)
560   Если (It->Value.GetHandle() == DelegateHandle)
562     Вызывает It.RemoveCurrent()
```

<a id="sym-1079859"></a>

## FPropertySection::AddCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 567 · function

```
void FPropertySection::AddCategory(FName CategoryName)
```

AST · строки 567–578

```
569 Вызывает checkf(!CategoryName.ToString().Contains(TEXT("|")), TEXT("Cannnot register a section mapping for a subcategory. Section: '%s', Category: '%s'"), *Name.ToString(), *CategoryName.ToString())
572 Объявляет — FString CategoryString = CategoryName.ToString();
573 Вызывает CategoryString.RemoveSpacesInline()
574 Записывает в CategoryName значение FName(*CategoryString)
576 Вызывает AddedCategories.Add(CategoryName)
577 Вызывает RemovedCategories.Remove(CategoryName)
```

<a id="sym-1079860"></a>

## FPropertySection::RemoveCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 580 · function

```
void FPropertySection::RemoveCategory(FName CategoryName)
```

AST · строки 580–591

```
582 Вызывает checkf(!CategoryName.ToString().Contains(TEXT("|")), TEXT("Cannnot register a section mapping for a subcategory. Section: '%s', Category: '%s'"), *Name.ToString(), *CategoryName.ToString())
585 Объявляет — FString CategoryString = CategoryName.ToString();
586 Вызывает CategoryString.RemoveSpacesInline()
587 Записывает в CategoryName значение FName(*CategoryString)
589 Вызывает RemovedCategories.Add(CategoryName)
590 Вызывает AddedCategories.Remove(CategoryName)
```

<a id="sym-1079861"></a>

## FPropertySection::HasAddedCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 593 · function

```
bool FPropertySection::HasAddedCategory(FName CategoryName) const
```

AST · строки 593–599

```
595 Объявляет — FString CategoryString = CategoryName.ToString();
596 Вызывает CategoryString.RemoveSpacesInline()
598 Возвращает AddedCategories.Contains(*CategoryString)
```

<a id="sym-1079862"></a>

## FPropertySection::HasRemovedCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 601 · function

```
bool FPropertySection::HasRemovedCategory(FName CategoryName) const
```

AST · строки 601–607

```
603 Объявляет — FString CategoryString = CategoryName.ToString();
604 Вызывает CategoryString.RemoveSpacesInline()
606 Возвращает RemovedCategories.Contains(*CategoryString)
```

<a id="sym-1079863"></a>

## FClassSectionMapping::FClassSectionMapping

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 609 · function

```
FClassSectionMapping::FClassSectionMapping(FName InClassName)
```

AST · строки 609–613

```
609 Инициализирует — : ClassName(InClassName)
611 Пустое тело функции.
```

<a id="sym-1079864"></a>

## FClassSectionMapping::FindSection

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 615 · function

```
TSharedPtr<FPropertySection> FClassSectionMapping::FindSection(FName SectionName) const
```

AST · строки 615–624

```
617 Объявляет — const TSharedPtr<FPropertySection>* Section = DefinedSections.Find(SectionName);
618 Если (Section == nullptr)
620   Возвращает TSharedPtr<FPropertySection>()
623 Возвращает *Section
```

<a id="sym-1079865"></a>

## FClassSectionMapping::FindOrAddSection

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 626 · function

```
TSharedRef<FPropertySection> FClassSectionMapping::FindOrAddSection(FName SectionName,FText DisplayName,const int32 Order)
```

AST · строки 626–636

```
628 Объявляет — TSharedPtr<FPropertySection> Section = FindSection(SectionName);
629 Если (!Section.IsValid())
631   Записывает в Section значение MakeShared<FPropertySection>(SectionName, DisplayName, Order)
632   Вызывает DefinedSections.Add(SectionName, Section)
635 Возвращает Section.ToSharedRef()
```

<a id="sym-1079866"></a>

## FClassSectionMapping::RemoveSection

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 638 · function

```
void FClassSectionMapping::RemoveSection(FName SectionName)
```

Передаёт управление DefinedSections.Remove с аргументами SectionName. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает DefinedSections.Remove(SectionName)
```

<a id="sym-1079867"></a>

## FClassSectionMapping::GetSectionsForCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 643 · function

```
bool FClassSectionMapping::GetSectionsForCategory(FName CategoryName,TArray<TSharedPtr<FPropertySection>> & OutSections) const
```

AST · строки 643–673

```
645 Объявляет — bool bModified = false;
647 Перебор — for (const TPair<FName, TSharedPtr<FPropertySection>>& Pair : DefinedSections)
649   Если (Pair.Value->HasAddedCategory(CategoryName))
651     Вызывает OutSections.Add(Pair.Value)
652     Записывает в bModified значение true
655   Если (Pair.Value->HasRemovedCategory(CategoryName))
659     Цикл — for (int32 Idx = 0; Idx < OutSections.Num(); ++Idx)
661       Если (OutSections[Idx]->GetName() == Pair.Key)
663         Вызывает OutSections.RemoveAt(Idx)
664         Операция — --Idx
668     Записывает в bModified значение true
672 Возвращает bModified
```

<a id="sym-1079868"></a>

## FPropertyEditorModule::RemoveSection

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 676 · function

```
void FPropertyEditorModule::RemoveSection(FName ClassName,FName SectionName)
```

AST · строки 676–683

```
678 Объявляет — TSharedPtr<FClassSectionMapping>* ClassMapping = ClassSectionMappings.Find(ClassName);
679 Если (ClassMapping != nullptr)
681   Вызывает (*ClassMapping)->RemoveSection(SectionName)
```

<a id="sym-1079869"></a>

## FPropertyEditorModule::FindOrCreateSection

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 686 · function

```
TSharedRef<FPropertySection> FPropertyEditorModule::FindOrCreateSection(FName ClassName,FName SectionName,FText DisplayName,const int32 Order)
```

AST · строки 686–704

```
688 Вызывает checkf(!ClassName.IsNone(), TEXT("Invalid class name given."))
689 Вызывает checkf(!SectionName.IsNone(), TEXT("Invalid section name given."))
691 Объявляет — TSharedPtr<FClassSectionMapping> ClassMapping;
693 Объявляет — TSharedPtr<FClassSectionMapping>* ExistingMapping = ClassSectionMappings.Find(ClassName);
694 Если (ExistingMapping == nullptr)
696   Записывает в ClassMapping значение ClassSectionMappings.Add(ClassName, MakeShared<FClassSectionMapping>(ClassName))
698 Иначе
700   Записывает в ClassMapping значение *ExistingMapping
703 Возвращает ClassMapping->FindOrAddSection(SectionName, DisplayName, Order)
```

<a id="sym-1079870"></a>

## FPropertyEditorModule::FindSectionsForCategory

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 706 · function

```
TArray<TSharedPtr<FPropertySection>> FPropertyEditorModule::FindSectionsForCategory(const UStruct * Struct,FName CategoryName) const
```

AST · строки 706–722

```
708 Объявляет — TArray<TSharedPtr<FPropertySection>> Sections;
711 Объявляет — FString CategoryString = CategoryName.ToString();
712 Вызывает CategoryString.RemoveSpacesInline()
713 Записывает в CategoryName значение FName(*CategoryString)
715 Если (Struct != nullptr)
717   Объявляет — TSet<const UStruct*> SearchedStructs;
718   Вызывает FindSectionsForCategoryHelper(Struct, CategoryName, Sections, SearchedStructs)
721 Возвращает MoveTemp(Sections)
```

<a id="sym-1079871"></a>

## FPropertyEditorModule::FindSectionsForCategoryHelper

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 724 · function

```
void FPropertyEditorModule::FindSectionsForCategoryHelper(const UStruct * Struct,FName CategoryName,TArray<TSharedPtr<FPropertySection>> & OutSections,TSet<const UStruct * > & SearchedStructs) const
```

AST · строки 724–758

```
726 Если (Struct == nullptr)
728   Завершает вызов без значения
731 Объявляет — bool bAlreadySearched = false;
732 Вызывает SearchedStructs.Add(Struct, &bAlreadySearched)
734 Если (bAlreadySearched)
736   Завершает вызов без значения
740 Вызывает FindSectionsForCategoryHelper(Struct->GetSuperStruct(), CategoryName, OutSections, SearchedStructs)
743 Цикл — for (TFieldIterator<FObjectPropertyBase> It(Struct); It; ++It)
745   Объявляет — const FObjectPropertyBase* Property = *It;
746   Если (Property->HasAnyPropertyFlags(CPF_InstancedReference | CPF_ContainsInstancedReference))
748     Вызывает FindSectionsForCategoryHelper(Property->PropertyClass, CategoryName, OutSections, SearchedStructs)
753 Объявляет — const TSharedPtr<FClassSectionMapping>* SectionMapping = ClassSectionMappings.Find(Struct->GetFName());
754 Если (SectionMapping != nullptr)
756   Вызывает (*SectionMapping)->GetSectionsForCategory(CategoryName, OutSections)
```

<a id="sym-1079872"></a>

## FPropertyEditorModule::RegisterMenus

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 760 · function

```
void FPropertyEditorModule::RegisterMenus()
```

AST · строки 760–787

```
763 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
765 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
766 Если (!ToolMenus)
768   Завершает вызов без значения
773 Объявляет — static FName MenuName = UE::PropertyEditor::RowContextMenuName;
774 Если (!ToolMenus->IsMenuRegistered(MenuName))
776   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu, false);
777   Вызывает Menu->AddSection( TEXT("Expansion"), NSLOCTEXT("PropertyView", "ExpansionHeading", "Expansion"), FToolMenuInsert(TEXT("Edit"), EToolMenuInsertType::Before))
782   Вызывает Menu->AddSection(TEXT("Edit"), NSLOCTEXT("PropertyView", "EditHeading", "Edit"))
784   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateStatic(&FPropertyEditorModule::PopulateRowContextMenu))
```

<a id="sym-1079873"></a>

## FPropertyEditorModule::PopulateRowContextMenu

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 789 · function

```
void FPropertyEditorModule::PopulateRowContextMenu(UToolMenu * InToolMenu)
```

AST · строки 789–809

```
791 Если (!InToolMenu)
793   Завершает вызов без значения
796 Объявляет — const UDetailRowMenuContextPrivate* MenuContext = InToolMenu->FindContext<UDetailRowMenuContextPrivate>();
797 Если (!MenuContext)
799   Завершает вызов без значения
802 Объявляет — const TSharedPtr<SDetailTableRowBase> RowContext = MenuContext->GetRowWidget<SDetailTableRowBase>();
803 Если (!RowContext.IsValid())
805   Завершает вызов без значения
808 Вызывает RowContext->PopulateContextMenu(InToolMenu)
```

<a id="sym-1079874"></a>

## FPropertyEditorModule::GetAllSections

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 811 · function

```
void FPropertyEditorModule::GetAllSections(const UStruct * Struct,TArray<TSharedPtr<FPropertySection>> & OutSections) const
```

AST · строки 811–820

```
813 Если (Struct == nullptr)
815   Завершает вызов без значения
818 Объявляет — TSet<const UStruct*> ProcessedStructs;
819 Вызывает GetAllSectionsHelper(Struct, OutSections, ProcessedStructs)
```

<a id="sym-1079875"></a>

## FPropertyEditorModule::GetAllSectionsHelper

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 822 · function

```
void FPropertyEditorModule::GetAllSectionsHelper(const UStruct * Struct,TArray<TSharedPtr<FPropertySection>> & OutSections,TSet<const UStruct * > & ProcessedStructs) const
```

AST · строки 822–866

```
824 Если (Struct == nullptr)
826   Завершает вызов без значения
829 Объявляет — bool bAlreadyProcessed = false;
830 Вызывает ProcessedStructs.Add(Struct, &bAlreadyProcessed)
832 Если (bAlreadyProcessed)
834   Завершает вызов без значения
838 Вызывает GetAllSectionsHelper(Struct->GetSuperStruct(), OutSections, ProcessedStructs)
841 Цикл — for (TFieldIterator<FStructProperty> It(Struct); It; ++It)
843   Объявляет — const FStructProperty* Property = *It;
844   Вызывает GetAllSectionsHelper(Property->Struct, OutSections, ProcessedStructs)
848 Цикл — for (TFieldIterator<FObjectPropertyBase> It(Struct); It; ++It)
850   Объявляет — const FObjectPropertyBase* Property = *It;
851   Если (Property->HasAnyPropertyFlags(CPF_InstancedReference | CPF_ContainsInstancedReference))
853     Вызывает GetAllSectionsHelper(Property->PropertyClass, OutSections, ProcessedStructs)
858 Объявляет — const TSharedPtr<FClassSectionMapping>* SectionMapping = ClassSectionMappings.Find(Struct->GetFName());
859 Если (SectionMapping != nullptr)
861   Перебор — for (const TPair<FName, TSharedPtr<FPropertySection>>& Pair : (*SectionMapping)->DefinedSections)
863     Вызывает OutSections.Add(Pair.Value)
```

<a id="sym-1079876"></a>

## FPropertyEditorModule::HasUnlockedDetailViews

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 868 · function

```
bool FPropertyEditorModule::HasUnlockedDetailViews() const
```

AST · строки 868–885

```
870 Объявляет — uint32 NumUnlockedViews = 0;
871 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex )
873   Объявляет — const TWeakPtr<SDetailsView>& DetailView = AllDetailViews[ ViewIndex ];
874   Если ( DetailView.IsValid() )
876     Объявляет — TSharedPtr<SDetailsView> DetailViewPin = DetailView.Pin();
877     Если ( DetailViewPin->IsUpdatable() && !DetailViewPin->IsLocked() )
879       Возвращает true
884 Возвращает false
```

<a id="sym-1079877"></a>

## FPropertyEditorModule::UpdatePropertyViews

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 892 · function

```
void FPropertyEditorModule::UpdatePropertyViews(const TArray<UObject * > & NewObjectList)
```

AST · строки 892–916

```
894 Вызывает DestroyColorPicker()
896 Объявляет — TSet<AActor*> ValidObjects;
898 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex )
900   Если ( AllDetailViews[ ViewIndex ].IsValid() )
902     Объявляет — TSharedPtr<SDetailsView> DetailViewPin = AllDetailViews[ ViewIndex ].Pin();
903     Если ( DetailViewPin->IsUpdatable() )
905       Если ( !DetailViewPin->IsLocked() )
907         Вызывает DetailViewPin->SetObjects(NewObjectList, true)
909       Иначе
911         Вызывает DetailViewPin->ForceRefresh()
```

<a id="sym-1079878"></a>

## FPropertyEditorModule::ReplaceViewedObjects

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 918 · function

```
void FPropertyEditorModule::ReplaceViewedObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 918–941

```
921 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex )
923   Если ( AllDetailViews[ ViewIndex ].IsValid() )
925     Объявляет — TSharedPtr<SDetailsView> DetailViewPin = AllDetailViews[ ViewIndex ].Pin();
927     Вызывает DetailViewPin->ReplaceObjects( OldToNewObjectMap )
932 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllSinglePropertyViews.Num(); ++ViewIndex )
934   Если ( AllSinglePropertyViews[ ViewIndex ].IsValid() )
936     Объявляет — TSharedPtr<SSingleProperty> SinglePropPin = AllSinglePropertyViews[ ViewIndex ].Pin();
938     Вызывает SinglePropPin->ReplaceObjects( OldToNewObjectMap )
```

<a id="sym-1079879"></a>

## FPropertyEditorModule::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 943 · function

```
void FPropertyEditorModule::RemoveDeletedObjects(TArray<UObject * > & DeletedObjects)
```

AST · строки 943–968

```
945 Вызывает DestroyColorPicker()
948 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllDetailViews.Num(); ++ViewIndex )
950   Если ( AllDetailViews[ ViewIndex ].IsValid() )
952     Объявляет — TSharedPtr<SDetailsView> DetailViewPin = AllDetailViews[ ViewIndex ].Pin();
954     Вызывает DetailViewPin->RemoveDeletedObjects( DeletedObjects )
959 Цикл — for( int32 ViewIndex = 0; ViewIndex < AllSinglePropertyViews.Num(); ++ViewIndex )
961   Если ( AllSinglePropertyViews[ ViewIndex ].IsValid() )
963     Объявляет — TSharedPtr<SSingleProperty> SinglePropPin = AllSinglePropertyViews[ ViewIndex ].Pin();
965     Вызывает SinglePropPin->RemoveDeletedObjects( DeletedObjects )
```

<a id="sym-1079880"></a>

## FPropertyEditorModule::IsCustomizedStruct

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 970 · function

```
bool FPropertyEditorModule::IsCustomizedStruct(const UStruct * Struct,const FCustomPropertyTypeLayoutMap & InstancePropertyTypeLayoutMap) const
```

AST · строки 970–997

```
972 Объявляет — bool bFound = false;
973 Если (Struct && !Struct->IsA<UUserDefinedStruct>())
975   Записывает в bFound значение InstancePropertyTypeLayoutMap.Contains( Struct->GetFName() )
976   Если ( !bFound )
978     Записывает в bFound значение GlobalPropertyTypeToLayoutMap.Contains( Struct->GetFName() )
981   Если ( !bFound )
983     Объявляет — static const FName NAME_PresentAsTypeMetadata(TEXT("PresentAsType"));
984     Если (const FString* DisplayType = Struct->FindMetaData(NAME_PresentAsTypeMetadata))
987       Записывает в bFound значение InstancePropertyTypeLayoutMap.Contains( FName(*DisplayType) )
988       Если ( !bFound )
990         Записывает в bFound значение GlobalPropertyTypeToLayoutMap.Contains( FName(*DisplayType) )
996 Возвращает bFound
```

<a id="sym-1079881"></a>

## FPropertyEditorModule::GetPropertyTypeCustomization

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 999 · function

```
FPropertyTypeLayoutCallback FPropertyEditorModule::GetPropertyTypeCustomization(const FProperty * Property,const IPropertyHandle & PropertyHandle,const FCustomPropertyTypeLayoutMap & InstancedPropertyTypeLayoutMap)
```

AST · строки 999–1078

```
1001 Если ( Property )
1003   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
1004   Объявляет — bool bStructProperty = StructProperty && StructProperty->Struct;
1005   Объявляет — const bool bUserDefinedStruct = bStructProperty && StructProperty->Struct->IsA<UUserDefinedStruct>();
1006   Обновляет bStructProperty операцией &= с !bUserDefinedStruct
1008   Объявляет — const UEnum* Enum = nullptr;
1010   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
1012     Записывает в Enum значение ByteProperty->Enum
1014   Иначе
1014     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1016       Записывает в Enum значение EnumProperty->GetEnum()
1019   Если (Enum && Enum->IsA<UUserDefinedEnum>())
1021     Записывает в Enum значение nullptr
1024   Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
1025   Объявляет — const bool bObjectProperty = ObjectProperty != NULL && ObjectProperty->PropertyClass != NULL;
1027   Объявляет — FName PropertyTypeName;
1028   Если ( bStructProperty )
1030     Записывает в PropertyTypeName значение StructProperty->Struct->GetFName()
1032   Иначе
1032     Если ( Enum )
1034       Записывает в PropertyTypeName значение Enum->GetFName()
1036     Иначе
1036       Если ( bObjectProperty )
1041         Объявляет — UClass* InstanceBaseClass = nullptr;
1042         Вызывает PropertyHandle.EnumerateConstRawData([&InstanceBaseClass, ObjectProperty](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (!RawData) { return true; } if (const UObject* Object = ObjectProperty->GetObjectPropertyValue(RawData)) { UClass* Class = Object->GetClass(); InstanceBaseClass = InstanceBaseClass ? UClass::FindCommonBase(InstanceBaseClass, Class) : Class; } return true; })
1056         Объявляет — const UClass* PropertyClass = InstanceBaseClass ? InstanceBaseClass : ObjectProperty->PropertyClass.Get();
1058         Цикл с условием — while (PropertyClass)
1060           Объявляет — const FPropertyTypeLayoutCallback& Callback = FindPropertyTypeLayoutCallback(PropertyClass->GetFName(), PropertyHandle, InstancedPropertyTypeLayoutMap);
1061           Если (Callback.IsValid())
1063             Возвращает Callback
1066           Записывает в PropertyClass значение PropertyClass->GetSuperClass()
1069       Иначе
1071         Записывает в PropertyTypeName значение Property->GetClass()->GetFName()
1074   Возвращает FindPropertyTypeLayoutCallback(PropertyTypeName, PropertyHandle, InstancedPropertyTypeLayoutMap)
1077 Возвращает FPropertyTypeLayoutCallback()
```

<a id="sym-1079882"></a>

## FPropertyEditorModule::GetPropertyTypeCustomization::__anona3e22c030302

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1043 · function

```
FPropertyEditorModule::GetPropertyTypeCustomization::__anona3e22c030302(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 1043–1055

```
1042 Захват лямбды — [&InstanceBaseClass, ObjectProperty]
1044 Если (!RawData)
1046   Возвращает true
1049 Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(RawData))
1051   Объявляет — UClass* Class = Object->GetClass();
1052   Записывает в InstanceBaseClass значение InstanceBaseClass ? UClass::FindCommonBase(InstanceBaseClass, Class) : Class
1054 Возвращает true
```

<a id="sym-1079883"></a>

## FPropertyEditorModule::FindPropertyTypeLayoutCallback

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1080 · function

```
FPropertyTypeLayoutCallback FPropertyEditorModule::FindPropertyTypeLayoutCallback(FName PropertyTypeName,const IPropertyHandle & PropertyHandle,const FCustomPropertyTypeLayoutMap & InstancedPropertyTypeLayoutMap)
```

AST · строки 1080–1132

```
1082 Если (PropertyTypeName != NAME_None)
1084   Цикл — for (auto It = PropertyHandleLayoutOverrides.CreateConstKeyIterator(PropertyTypeName); It; ++It)
1086     Объявляет — const FName TypeOverrideName = It->Value.Execute(PropertyHandle);
1087     Если (TypeOverrideName != NAME_None)
1089       Записывает в PropertyTypeName значение TypeOverrideName
1090       Выходит из ближайшего цикла или switch — break;
1094   Объявляет — const FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancedPropertyTypeLayoutMap.Find( PropertyTypeName );
1096   Если ( !LayoutCallbacks )
1098     Записывает в LayoutCallbacks значение GlobalPropertyTypeToLayoutMap.Find(PropertyTypeName)
1101   Если ( !LayoutCallbacks )
1103     Если (const FStructProperty* AsStructProperty = CastField<FStructProperty>(PropertyHandle.GetProperty()))
1105       Объявляет — static const FName NAME_PresentAsTypeMetadata(TEXT("PresentAsType"));
1106       Если (const FString* DisplayType = AsStructProperty->Struct->FindMetaData(NAME_PresentAsTypeMetadata))
1108         Если (UE::FPropertyTypeNameBuilder Type; Type.TryParse(*DisplayType))
1110           Объявляет — const FName DisplayStruct = Type.Build().GetName();
1112           Записывает в LayoutCallbacks значение InstancedPropertyTypeLayoutMap.Find(DisplayStruct)
1114           Если ( !LayoutCallbacks )
1116             Записывает в LayoutCallbacks значение GlobalPropertyTypeToLayoutMap.Find(DisplayStruct)
1124   Если ( LayoutCallbacks )
1126     Объявляет — const FPropertyTypeLayoutCallback& Callback = LayoutCallbacks->Find(PropertyHandle);
1127     Возвращает Callback
1131 Возвращает FPropertyTypeLayoutCallback()
```

<a id="sym-1079884"></a>

## FPropertyEditorModule::CreateStructureDetailView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1134 · function

```
TSharedRef<class IStructureDetailsView> FPropertyEditorModule::CreateStructureDetailView(const FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,const FText & CustomName)
```

AST · строки 1134–1222

```
1136 Объявляет — TSharedRef<SStructureDetailsView> DetailView = SNew(SStructureDetailsView) .DetailsViewArgs(DetailsViewArgs) .CustomName(CustomName);
1141 Операция — struct FStructureDetailsViewFilter { static bool HasFilter( const FStructureDetailsViewArgs InStructureDetailsViewArgs ) { const bool bShowEverything = InStructureDetailsViewArgs.bShowObjects && InStructureDetailsViewArgs.bShowAssets && InStructureDetailsViewArgs.bShowClasses && InStructureDetailsViewArgs.bShowInterfaces; return !bShowEverything; } static bool PassesFilter( const FPropertyAndParent& PropertyAndParent, const FStructureDetailsViewArgs InStructureDetailsViewArgs ) { const auto ArrayProperty = CastField<FArrayProperty>(&PropertyAndParent.Property); const auto SetProperty = CastField<FSetProperty>(&PropertyAndParent.Property); const auto MapProperty = CastField<FMapProperty>(&PropertyAndParent.Property); // If the property is a container type, the filter should test against the type of the container's contents
			const FProperty* PropertyToTest = ArrayProperty ? ArrayProperty->Inner : &PropertyAndParent.Property;
			PropertyToTest = SetProperty ? SetProperty->ElementProp : PropertyToTest;
			PropertyToTest = MapProperty ? MapProperty->ValueProp : PropertyToTest;

			// Meta-data should always be queried off the top-level property, as the inner (for container types) is generated by UHT
			const FProperty* MetaDataProperty = &PropertyAndParent.Property;

			if( InStructureDetailsViewArgs.bShowClasses && (PropertyToTest->IsA<FClassProperty>() || PropertyToTest->IsA<FSoftClassProperty>()) )
			{
				return true;
			}

			if( InStructureDetailsViewArgs.bShowInterfaces && PropertyToTest->IsA<FInterfaceProperty>() )
			{
				return true;
			}

			const auto ObjectProperty = CastField<FObjectPropertyBase>(PropertyToTest);
			if( ObjectProperty )
			{
				if (InStructureDetailsViewArgs.bShowClasses && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UScriptStruct::StaticClass()))
				{
					return true;
				}

				if( InStructureDetailsViewArgs.bShowAssets )
				{
					// Is this an "asset" property?
					if( PropertyToTest->IsA<FSoftObjectProperty>())
					{
						return true;
					}

					// Not an "asset" property, but it may still be a property using an asset class type (such as a raw pointer)
					if( ObjectProperty->PropertyClass )
					{
						if (ensure(MetaDataProperty) && MetaDataProperty->HasMetaData(TEXT("AllowedClasses")))
						{
							return true;
						}
						else
						{
							// We can use the asset tools module to see whether this type has asset actions (which likely means it's an asset class type) FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule(); return AssetToolsModule.Get().GetAssetTypeActionsForClass(ObjectProperty->PropertyClass).IsValid(); } } } return InStructureDetailsViewArgs.bShowObjects; } return true; } }
1216 Если (FStructureDetailsViewFilter::HasFilter(StructureDetailsViewArgs))
1218   Вызывает DetailView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&FStructureDetailsViewFilter::PassesFilter, StructureDetailsViewArgs))
1221 Возвращает DetailView
```

<a id="sym-1079885"></a>

## FPropertyEditorModule::CreateStructureDetailView::FStructureDetailsViewFilter::HasFilter

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1143 · function

```
bool FPropertyEditorModule::CreateStructureDetailView::FStructureDetailsViewFilter::HasFilter(const FStructureDetailsViewArgs InStructureDetailsViewArgs)
```

AST · строки 1143–1150

```
1145 Объявляет — const bool bShowEverything = InStructureDetailsViewArgs.bShowObjects && InStructureDetailsViewArgs.bShowAssets && InStructureDetailsViewArgs.bShowClasses && InStructureDetailsViewArgs.bShowInterfaces;
1149 Возвращает !bShowEverything
```

<a id="sym-1079886"></a>

## FPropertyEditorModule::CreateStructureDetailView::FStructureDetailsViewFilter::PassesFilter

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1152 · function

```
bool FPropertyEditorModule::CreateStructureDetailView::FStructureDetailsViewFilter::PassesFilter(const FPropertyAndParent & PropertyAndParent,const FStructureDetailsViewArgs InStructureDetailsViewArgs)
```

AST · строки 1152–1212

```
1154 Объявляет — const auto ArrayProperty = CastField<FArrayProperty>(&PropertyAndParent.Property);
1155 Объявляет — const auto SetProperty = CastField<FSetProperty>(&PropertyAndParent.Property);
1156 Объявляет — const auto MapProperty = CastField<FMapProperty>(&PropertyAndParent.Property);
1159 Объявляет — const FProperty* PropertyToTest = ArrayProperty ? ArrayProperty->Inner : &PropertyAndParent.Property;
1160 Записывает в PropertyToTest значение SetProperty ? SetProperty->ElementProp : PropertyToTest
1161 Записывает в PropertyToTest значение MapProperty ? MapProperty->ValueProp : PropertyToTest
1164 Объявляет — const FProperty* MetaDataProperty = &PropertyAndParent.Property;
1166 Если ( InStructureDetailsViewArgs.bShowClasses && (PropertyToTest->IsA<FClassProperty>() || PropertyToTest->IsA<FSoftClassProperty>()) )
1168   Возвращает true
1171 Если ( InStructureDetailsViewArgs.bShowInterfaces && PropertyToTest->IsA<FInterfaceProperty>() )
1173   Возвращает true
1176 Объявляет — const auto ObjectProperty = CastField<FObjectPropertyBase>(PropertyToTest);
1177 Если ( ObjectProperty )
1179   Если (InStructureDetailsViewArgs.bShowClasses && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UScriptStruct::StaticClass()))
1181     Возвращает true
1184   Если ( InStructureDetailsViewArgs.bShowAssets )
1187     Если ( PropertyToTest->IsA<FSoftObjectProperty>())
1189       Возвращает true
1193     Если ( ObjectProperty->PropertyClass )
1195       Если (ensure(MetaDataProperty) && MetaDataProperty->HasMetaData(TEXT("AllowedClasses")))
1197         Возвращает true
1199       Иначе
1202         Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
1203         Возвращает AssetToolsModule.Get().GetAssetTypeActionsForClass(ObjectProperty->PropertyClass).IsValid()
1208   Возвращает InStructureDetailsViewArgs.bShowObjects
1211 Возвращает true
```

<a id="sym-1079887"></a>

## FPropertyEditorModule::CreateStructureDetailView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1224 · function

```
TSharedRef<IStructureDetailsView> FPropertyEditorModule::CreateStructureDetailView(const FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,TSharedPtr<FStructOnScope> StructData,const FText & CustomName)
```

AST · строки 1224–1231

```
1228 Объявляет — TSharedRef<IStructureDetailsView> DetailView = CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, CustomName);
1229 Вызывает DetailView->SetStructureData(StructData)
1230 Возвращает DetailView
```

<a id="sym-1079888"></a>

## FPropertyEditorModule::CreateStructureProviderDetailView

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1233 · function

```
TSharedRef<IStructureDetailsView> FPropertyEditorModule::CreateStructureProviderDetailView(const FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,TSharedPtr<IStructureDataProvider> StructProvider,const FText & CustomName)
```

AST · строки 1233–1240

```
1237 Объявляет — TSharedRef<IStructureDetailsView> DetailView = CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, CustomName);
1238 Вызывает DetailView->SetStructureProvider(StructProvider)
1239 Возвращает DetailView
```

<a id="sym-1079889"></a>

## FPropertyEditorModule::CreatePropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyEditorModule.cpp, строка 1242 · function

```
TSharedRef<class IPropertyRowGenerator> FPropertyEditorModule::CreatePropertyRowGenerator(const struct FPropertyRowGeneratorArgs & InArgs)
```

AST · строки 1242–1245

```
1244 Возвращает MakeShared<FPropertyRowGenerator>(InArgs)
```

<a id="sym-1079890"></a>

## FPropertyEditorToolkit::RegisterTabSpawners

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 29 · function

```
void FPropertyEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 29–47

```
31 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_PropertyEditorToolkit", "Property Editor"))
33 Вызывает InTabManager->RegisterTabSpawner( GridTabId, FOnSpawnTab::CreateSP(this, &FPropertyEditorToolkit::SpawnTab_PropertyTable) ) .SetDisplayName( LOCTEXT("PropertyTableTab", "Grid") ) .SetGroup( WorkspaceMenuCategory.ToSharedRef() ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
38 Вызывает InTabManager->RegisterTabSpawner( TreeTabId, FOnSpawnTab::CreateSP(this, &FPropertyEditorToolkit::SpawnTab_PropertyTree) ) .SetDisplayName( LOCTEXT("PropertiesTab", "Pinned Columns") ) .SetGroup( WorkspaceMenuCategory.ToSharedRef() ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyEditor.Grid.TabIcon"))
43 Вызывает InTabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &FPropertyEditorToolkit::SpawnTab_DetailsPanel)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1079891"></a>

## FPropertyEditorToolkit::UnregisterTabSpawners

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 49 · function

```
void FPropertyEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 49–54

```
51 Вызывает InTabManager->UnregisterTabSpawner( GridTabId )
52 Вызывает InTabManager->UnregisterTabSpawner( TreeTabId )
53 Вызывает InTabManager->UnregisterTabSpawner( DetailsTabId )
```

<a id="sym-1079892"></a>

## FPropertyEditorToolkit::FPropertyEditorToolkit

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 56 · function

```
FPropertyEditorToolkit::FPropertyEditorToolkit()
```

AST · строки 56–62

```
57 Инициализирует — : PropertyTree() , PropertyTable() , PathToRoot() , DetailsView()
61 Пустое тело функции.
```

<a id="sym-1079893"></a>

## FPropertyEditorToolkit::FindExistingEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 65 · function

```
TSharedPtr<FPropertyEditorToolkit> FPropertyEditorToolkit::FindExistingEditor(UObject * Object)
```

AST · строки 65–81

```
68 Объявляет — const TArray<IAssetEditorInstance*> Editors = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorsForAsset( Object );
70 Объявляет — IAssetEditorInstance* const * ExistingInstance = Editors.FindByPredicate( [&]( IAssetEditorInstance* Editor ){ return Editor->GetEditorName() == ToolkitFName; } );
74 Если ( ExistingInstance )
76   Объявляет — auto* PropertyEditor = static_cast<FPropertyEditorToolkit*>( *ExistingInstance );
77   Возвращает PropertyEditor->SharedThis( PropertyEditor )
80 Возвращает nullptr
```

<a id="sym-1079894"></a>

## FPropertyEditorToolkit::FindExistingEditor::__anon39e8d2630102

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 70 · function

```
FPropertyEditorToolkit::FindExistingEditor::__anon39e8d2630102( IAssetEditorInstance* Editor )
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [&]
71 Возвращает Editor->GetEditorName() == ToolkitFName
```

<a id="sym-1079895"></a>

## FPropertyEditorToolkit::CreateEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 83 · function

```
TSharedRef<FPropertyEditorToolkit> FPropertyEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 83–99

```
85 Объявляет — auto ExistingEditor = FindExistingEditor( ObjectToEdit );
86 Если ( ExistingEditor.IsValid() )
88   Вызывает ExistingEditor->FocusWindow()
89   Возвращает ExistingEditor.ToSharedRef()
92 Объявляет — TSharedRef< FPropertyEditorToolkit > NewEditor( new FPropertyEditorToolkit() );
94 Объявляет — TArray<UObject*> ObjectsToEdit;
95 Вызывает ObjectsToEdit.Add( ObjectToEdit )
96 Вызывает NewEditor->Initialize( Mode, InitToolkitHost, ObjectsToEdit )
98 Возвращает NewEditor
```

<a id="sym-1079896"></a>

## FPropertyEditorToolkit::CreateEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 102 · function

```
TSharedRef<FPropertyEditorToolkit> FPropertyEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

AST · строки 102–118

```
104 Если ( ObjectsToEdit.Num() == 1 )
106   Объявляет — auto ExistingEditor = FindExistingEditor( ObjectsToEdit[0] );
107   Если ( ExistingEditor.IsValid() )
109     Вызывает ExistingEditor->FocusWindow()
110     Возвращает ExistingEditor.ToSharedRef()
114 Объявляет — TSharedRef< FPropertyEditorToolkit > NewEditor( new FPropertyEditorToolkit() );
115 Вызывает NewEditor->Initialize( Mode, InitToolkitHost, ObjectsToEdit )
117 Возвращает NewEditor
```

<a id="sym-1079897"></a>

## FPropertyEditorToolkit::Initialize

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 121 · function

```
void FPropertyEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

AST · строки 121–189

```
123 Объявляет — TArray< UObject* > AdjustedObjectsToEdit;
124 Цикл — for( auto ObjectIter = ObjectsToEdit.CreateConstIterator(); ObjectIter; ++ObjectIter )
127   Объявляет — UObject* Object = *ObjectIter;
128   Если ( Object->IsA( UBlueprint::StaticClass() ) )
130     Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>( Object );
133     Если ( ensureMsgf(Blueprint->GeneratedClass != NULL, TEXT("Blueprint %s has no generated class"), *Blueprint->GetName()) )
135       Вызывает AdjustedObjectsToEdit.Add( Blueprint->GeneratedClass->GetDefaultObject() )
138   Иначе
140     Вызывает AdjustedObjectsToEdit.Add( Object )
144 Если (AdjustedObjectsToEdit.Num() > 0)
147   Вызывает CreatePropertyTree()
148   Вызывает CreatePropertyTable()
149   Вызывает CreateDetailsPanel()
151   Вызывает PropertyTable->SetObjects(AdjustedObjectsToEdit)
152   Вызывает TableColumnsChanged()
154   Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_PropertyEditorToolkit_Layout_v1.1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(GridTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(TreeTabId, ETabState::OpenedTab) ->AddTab(DetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(TreeTabId) ) );
175   Объявляет — const bool bCreateDefaultStandaloneMenu = true;
176   Объявляет — const bool bCreateDefaultToolbar = true;
177   Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, ApplicationId, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, AdjustedObjectsToEdit)
179   Объявляет — TArray<UObject*> AdjustedObjectsToEditWeak;
180   Цикл — for (auto ObjectIter = AdjustedObjectsToEdit.CreateConstIterator(); ObjectIter; ++ObjectIter)
182     Вызывает AdjustedObjectsToEditWeak.Add(*ObjectIter)
184   Вызывает PropertyTree->SetObjectArray(AdjustedObjectsToEditWeak)
186   Вызывает DetailsView->SetObjects(AdjustedObjectsToEditWeak, true)
```

<a id="sym-1079898"></a>

## FPropertyEditorToolkit::SpawnTab_PropertyTree

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 192 · function

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_PropertyTree(const FSpawnTabArgs & Args)
```

AST · строки 192–211

```
194 Вызывает check( Args.GetTabId() == TreeTabId )
196 Объявляет — TSharedRef<SDockTab> TreeToolkitTab = SNew(SDockTab) .Label( LOCTEXT("GenericDetailsTitle", "Pinned Columns") ) .TabColorScale( GetTabColorScale() ) .Content() [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Content() [ PropertyTree.ToSharedRef() ] ];
210 Возвращает TreeToolkitTab
```

<a id="sym-1079899"></a>

## FPropertyEditorToolkit::SpawnTab_PropertyTable

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 214 · function

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_PropertyTable(const FSpawnTabArgs & Args)
```

AST · строки 214–228

```
216 Вызывает check( Args.GetTabId() == GridTabId )
218 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
219 Объявляет — TSharedRef<SDockTab> GridToolkitTab = SNew(SDockTab) .Label( LOCTEXT("GenericGridTitle", "Grid") ) .TabColorScale( GetTabColorScale() ) .Content() [ PropertyEditorModule.CreatePropertyTableWidget( PropertyTable.ToSharedRef() ) ];
227 Возвращает GridToolkitTab
```

<a id="sym-1079900"></a>

## FPropertyEditorToolkit::SpawnTab_DetailsPanel

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 230 · function

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_DetailsPanel(const FSpawnTabArgs & Args)
```

AST · строки 230–241

```
232 Вызывает check(Args.GetTabId() == DetailsTabId)
234 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("GenericDetailsPanel", "Details")) [ DetailsView.ToSharedRef() ];
240 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-1079901"></a>

## FPropertyEditorToolkit::CreatePropertyTree

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 244 · function

```
void FPropertyEditorToolkit::CreatePropertyTree()
```

AST · строки 244–253

```
246 Записывает в PropertyTree значение SNew( SPropertyTreeViewImpl ) .AllowFavorites( false ) .ShowTopLevelNodes(false) .OnPropertyMiddleClicked( this, &FPropertyEditorToolkit::ToggleColumnForProperty ) .ConstructExternalColumnHeaders( this, &FPropertyEditorToolkit::ConstructTreeColumns ) .ConstructExternalColumnCell( this, &FPropertyEditorToolkit::ConstructTreeCell ) .NameColumnWidth( 0.5f )
```

<a id="sym-1079902"></a>

## FPropertyEditorToolkit::CreatePropertyTable

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 256 · function

```
void FPropertyEditorToolkit::CreatePropertyTable()
```

AST · строки 256–264

```
258 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
259 Записывает в PropertyTable значение PropertyEditorModule.CreatePropertyTable()
261 Вызывает PropertyTable->OnSelectionChanged()->AddSP( this, &FPropertyEditorToolkit::GridSelectionChanged )
262 Вызывает PropertyTable->OnColumnsChanged()->AddSP( this, &FPropertyEditorToolkit::TableColumnsChanged )
263 Вызывает PropertyTable->OnRootPathChanged()->AddSP( this, &FPropertyEditorToolkit::GridRootPathChanged )
```

<a id="sym-1079903"></a>

## FPropertyEditorToolkit::CreateDetailsPanel

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 266 · function

```
void FPropertyEditorToolkit::CreateDetailsPanel()
```

AST · строки 266–272

```
268 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
269 Объявляет — FDetailsViewArgs DetailsViewArgs;
270 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
271 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-1079904"></a>

## FPropertyEditorToolkit::ConstructTreeColumns

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 274 · function

```
void FPropertyEditorToolkit::ConstructTreeColumns(const TSharedRef<class SHeaderRow> & HeaderRow)
```

AST · строки 274–295

```
276 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
277 Операция — ColumnArgs .ColumnId( TreePinAsColumnHeaderId ) .FixedWidth(24) [ SNew(SBorder) .Padding( 0.0f ) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .ToolTipText( LOCTEXT("AddColumnLabel", "Push Pins to Add Columns") ) [ SNew( SImage ) .Image( FAppStyle::GetBrush(TEXT("Icons.Unpinned")) ) .ColorAndOpacity(FStyleColors::Foreground) ] ]
294 Вызывает HeaderRow->InsertColumn( ColumnArgs, 0 )
```

<a id="sym-1079905"></a>

## FPropertyEditorToolkit::ConstructTreeCell

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 297 · function

```
TSharedRef<SWidget> FPropertyEditorToolkit::ConstructTreeCell(const FName & ColumnName,const TSharedRef<IPropertyTreeRow> & Row)
```

AST · строки 297–313

```
299 Если ( ColumnName == TreePinAsColumnHeaderId )
301   Объявляет — const TWeakPtr<IPropertyTreeRow> RowPtr = Row;
302   Вызывает PinRows.Add( Row )
304   Возвращает SNew(SSimpleButton) .ToolTipText(NSLOCTEXT("PropertyEditor", "ToggleColumnButtonToolTip", "Toggle Column")) .OnClicked( this, &FPropertyEditorToolkit::OnToggleColumnClicked, RowPtr ) .Icon(this, &FPropertyEditorToolkit::GetToggleColumnButtonImageBrush, RowPtr)
312 Возвращает SNullWidget::NullWidget
```

<a id="sym-1079906"></a>

## FPropertyEditorToolkit::ToggleColumnForProperty

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 315 · function

```
void FPropertyEditorToolkit::ToggleColumnForProperty(const TSharedPtr<FPropertyPath> & PropertyPath)
```

AST · строки 315–364

```
317 Если ( !PropertyPath.IsValid() )
319   Завершает вызов без значения
322 Объявляет — TSharedRef< FPropertyPath > NewPath = PropertyPath->TrimRoot( PropertyTable->GetRootPath()->GetNumProperties() );
323 Объявляет — const TSet< TSharedRef< IPropertyTableRow > > SelectedRows = PropertyTable->GetSelectedRows();
325 Если (auto RowIter = SelectedRows.CreateConstIterator(); RowIter)
327   Записывает в NewPath значение NewPath->TrimRoot( (*RowIter)->GetPartialPath()->GetNumProperties() )
330 Если ( NewPath->GetNumProperties() == 0 )
332   Завершает вызов без значения
335 Объявляет — TSharedPtr< IPropertyTableColumn > ExistingColumn;
336 Цикл — for( auto ColumnIter = PropertyTable->GetColumns().CreateConstIterator(); ColumnIter; ++ColumnIter )
338   Объявляет — TSharedRef< IPropertyTableColumn > Column = *ColumnIter;
339   Объявляет — const TSharedPtr< FPropertyPath > Path = Column->GetDataSource()->AsPropertyPath();
341   Если ( Path.IsValid() && FPropertyPath::AreEqual( Path.ToSharedRef(), NewPath ) )
343     Записывает в ExistingColumn значение Column
347 Если ( ExistingColumn.IsValid() )
349   Вызывает PropertyTable->RemoveColumn( ExistingColumn.ToSharedRef() )
350   Объявляет — const TSharedRef< FPropertyPath > ColumnPath = ExistingColumn->GetDataSource()->AsPropertyPath().ToSharedRef();
351   Цикл — for (int Index = PropertyPathsAddedAsColumns.Num() - 1; Index >= 0 ; Index--)
353     Если ( FPropertyPath::AreEqual( ColumnPath, PropertyPathsAddedAsColumns[ Index ] ) )
355       Вызывает PropertyPathsAddedAsColumns.RemoveAt( Index )
359 Иначе
361   Вызывает PropertyTable->AddColumn( NewPath )
362   Вызывает PropertyPathsAddedAsColumns.Add( NewPath )
```

<a id="sym-1079907"></a>

## FPropertyEditorToolkit::TableHasCustomColumns

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 367 · function

```
bool FPropertyEditorToolkit::TableHasCustomColumns() const
```

AST · строки 367–370

```
369 Возвращает PropertyPathsAddedAsColumns.Num() > 0
```

<a id="sym-1079908"></a>

## FPropertyEditorToolkit::OnAssetsSaved

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 372 · function

```
void FPropertyEditorToolkit::OnAssetsSaved(const TArray<UObject * > & SavedObjects)
```

AST · строки 372–376

```
374 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
375 Вызывает PropertyEditorModule.OnPropertyMatrixAssetsSaved().Broadcast(SavedObjects)
```

<a id="sym-1079909"></a>

## FPropertyEditorToolkit::IsExposedAsColumn

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 378 · function

```
bool FPropertyEditorToolkit::IsExposedAsColumn(const TWeakPtr<IPropertyTreeRow> & Row) const
```

AST · строки 378–407

```
380 Объявляет — bool Result = false;
382 Если (Row.IsValid())
384   Объявляет — const TSharedPtr< FPropertyPath > RowPathPtr = Row.Pin()->GetPropertyPath();
385   Если ( RowPathPtr.IsValid() )
387     Объявляет — TSharedRef< FPropertyPath > TrimmedPath = RowPathPtr->TrimRoot( PropertyTable->GetRootPath()->GetNumProperties() );
388     Объявляет — const TSet< TSharedRef< IPropertyTableRow > > SelectedRows = PropertyTable->GetSelectedRows();
390     Если (auto RowIter = SelectedRows.CreateConstIterator(); RowIter)
392       Записывает в TrimmedPath значение TrimmedPath->TrimRoot( (*RowIter)->GetPartialPath()->GetNumProperties() )
395     Цикл — for (int Index = 0; Index < PropertyPathsAddedAsColumns.Num(); Index++)
397       Если ( FPropertyPath::AreEqual( TrimmedPath, PropertyPathsAddedAsColumns[ Index ] ) )
399         Записывает в Result значение true
400         Выходит из ближайшего цикла или switch — break;
406 Возвращает Result
```

<a id="sym-1079910"></a>

## FPropertyEditorToolkit::TableColumnsChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 409 · function

```
void FPropertyEditorToolkit::TableColumnsChanged()
```

AST · строки 409–423

```
411 Вызывает PropertyPathsAddedAsColumns.Empty()
413 Цикл — for( auto ColumnIter = PropertyTable->GetColumns().CreateConstIterator(); ColumnIter; ++ColumnIter )
415   Объявляет — TSharedRef< IPropertyTableColumn > Column = *ColumnIter;
416   Объявляет — TSharedPtr< FPropertyPath > ColumnPath = Column->GetDataSource()->AsPropertyPath();
418   Если ( ColumnPath.IsValid() && ColumnPath->GetNumProperties() > 0 )
420     Вызывает PropertyPathsAddedAsColumns.Add( ColumnPath.ToSharedRef() )
```

<a id="sym-1079911"></a>

## FPropertyEditorToolkit::GridSelectionChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 426 · function

```
void FPropertyEditorToolkit::GridSelectionChanged()
```

AST · строки 426–461

```
428 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
429 Вызывает PropertyTable->GetSelectedTableObjects( SelectedObjects )
431 Если (SelectedObjects.Num() == 0)
434   Записывает в SelectedObjects значение PropertyTable->GetSelectedObjects()
437 Объявляет — TArray<UObject*> SelectedRawObjects;
438 Вызывает SelectedRawObjects.Reserve(SelectedObjects.Num())
440 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
442   Вызывает SelectedRawObjects.Add(Object.Get())
445 Вызывает PropertyTree->SetObjectArray(SelectedRawObjects)
446 Вызывает DetailsView->SetObjects(SelectedRawObjects, true)
448 Объявляет — const TSet< TSharedRef< IPropertyTableRow > > SelectedRows = PropertyTable->GetSelectedRows();
450 Если ( SelectedRows.Num() == 1 )
452   Если (auto RowIter = SelectedRows.CreateConstIterator(); RowIter)
454     Вызывает PropertyTree->SetRootPath( PropertyTable->GetRootPath()->ExtendPath( (*RowIter)->GetPartialPath() ) )
457 Иначе
457   Если ( !FPropertyPath::AreEqual( PropertyTree->GetRootPath(), PropertyTable->GetRootPath() ) )
459     Вызывает PropertyTree->SetRootPath( PropertyTable->GetRootPath() )
```

<a id="sym-1079912"></a>

## FPropertyEditorToolkit::GridRootPathChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 464 · function

```
void FPropertyEditorToolkit::GridRootPathChanged()
```

AST · строки 464–468

```
466 Вызывает GridSelectionChanged()
467 Вызывает PropertyTree->SetRootPath( PropertyTable->GetRootPath() )
```

<a id="sym-1079913"></a>

## FPropertyEditorToolkit::GetToolkitFName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 470 · function

```
FName FPropertyEditorToolkit::GetToolkitFName() const
```

AST · строки 470–473

```
472 Возвращает ToolkitFName
```

<a id="sym-1079914"></a>

## FPropertyEditorToolkit::GetBaseToolkitName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 475 · function

```
FText FPropertyEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Property Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает LOCTEXT("AppLabel", "Property Editor")
```

<a id="sym-1079915"></a>

## FPropertyEditorToolkit::GetToolkitName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 480 · function

```
FText FPropertyEditorToolkit::GetToolkitName() const
```

AST · строки 480–531

```
482 Объявляет — const auto& EditingObjs = GetEditingObjects();
484 Объявляет — int32 NumEditingObjects = EditingObjs.Num();
486 Вызывает check( NumEditingObjects > 0 )
488 Если ( NumEditingObjects == 1 )
490   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
492   Объявляет — FFormatNamedArguments Args;
493   Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( EditingObject->GetName() ) )
494   Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
495   Возвращает FText::Format( LOCTEXT("ToolkitName_SingleObject", "{ObjectName} - {ToolkitName}"), Args )
497 Иначе
499   Объявляет — UClass* SharedBaseClass = NULL;
500   Цикл — for( int32 x = 0; x < NumEditingObjects; ++x )
502     Объявляет — UObject* Obj = EditingObjs[ x ];
503     Вызывает check( Obj )
505     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
506     Если (ObjClass == NULL)
508       Записывает в ObjClass значение Obj->GetClass()
510     Вызывает check( ObjClass )
513     Если ( SharedBaseClass == NULL )
515       Записывает в SharedBaseClass значение ObjClass
520     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
522       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
526   Объявляет — FFormatNamedArguments Args;
527   Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
528   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
529   Возвращает FText::Format( LOCTEXT("ToolkitName_MultiObject", "{NumberOfObjects} {ClassName} Objects - Property Matrix Editor"), Args )
```

<a id="sym-1079916"></a>

## FPropertyEditorToolkit::GetToolkitToolTipText

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 534 · function

```
FText FPropertyEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 534–581

```
536 Объявляет — const auto& EditingObjs = GetEditingObjects();
538 Объявляет — int32 NumEditingObjects = EditingObjs.Num();
540 Вызывает check( NumEditingObjects > 0 )
542 Если ( NumEditingObjects == 1 )
544   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
545   Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
547 Иначе
549   Объявляет — UClass* SharedBaseClass = NULL;
550   Цикл — for( int32 x = 0; x < NumEditingObjects; ++x )
552     Объявляет — UObject* Obj = EditingObjs[ x ];
553     Вызывает check( Obj )
555     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
556     Если (ObjClass == NULL)
558       Записывает в ObjClass значение Obj->GetClass()
560     Вызывает check( ObjClass )
563     Если ( SharedBaseClass == NULL )
565       Записывает в SharedBaseClass значение ObjClass
570     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
572       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
576   Объявляет — FFormatNamedArguments Args;
577   Вызывает Args.Add( TEXT("NumberOfObjects"), NumEditingObjects )
578   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
579   Возвращает FText::Format( LOCTEXT("ToolkitName_MultiObjectToolTip", "{NumberOfObjects} {ClassName} Objects - Property Matrix Editor"), Args )
```

<a id="sym-1079917"></a>

## FPropertyEditorToolkit::OnToggleColumnClicked

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 584 · function

```
FReply FPropertyEditorToolkit::OnToggleColumnClicked(const TWeakPtr<IPropertyTreeRow> Row)
```

AST · строки 584–592

```
586 Если (Row.IsValid())
588   Вызывает ToggleColumnForProperty( Row.Pin()->GetPropertyPath() )
591 Возвращает FReply::Handled()
```

<a id="sym-1079918"></a>

## FPropertyEditorToolkit::GetToggleColumnButtonImageBrush

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 595 · function

```
const FSlateBrush * FPropertyEditorToolkit::GetToggleColumnButtonImageBrush(const TWeakPtr<IPropertyTreeRow> Row) const
```

AST · строки 595–603

```
597 Если ( IsExposedAsColumn( Row ) )
599   Возвращает FAppStyle::GetBrush("Icons.Pinned")
602 Возвращает FAppStyle::GetBrush("Icons.Unpinned")
```

<a id="sym-1079919"></a>

## FPropertyEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 605 · function

```
FString FPropertyEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 605–609

```
607 Вызывает check(0)
608 Возвращает TEXT("")
```

<a id="sym-1079920"></a>

## FPropertyEditorToolkit::GetWorldCentricTabColorScale

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.cpp, строка 612 · function

```
FLinearColor FPropertyEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 612–616

```
614 Вызывает check(0)
615 Возвращает FLinearColor()
```

<a id="sym-1079921"></a>

## FPropertyEditorToolkit::FPropertyEditorToolkit

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 23 · prototype

```
FPropertyEditorToolkit::FPropertyEditorToolkit()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079892)

<a id="sym-1079922"></a>

## FPropertyEditorToolkit::RegisterTabSpawners

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 25 · prototype

```
void FPropertyEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079890)

<a id="sym-1079923"></a>

## FPropertyEditorToolkit::UnregisterTabSpawners

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 27 · prototype

```
void FPropertyEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079891)

<a id="sym-1079924"></a>

## FPropertyEditorToolkit::GetToolkitFName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 29 · prototype

```
FName FPropertyEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079913)

<a id="sym-1079925"></a>

## FPropertyEditorToolkit::GetBaseToolkitName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 31 · prototype

```
FText FPropertyEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079914)

<a id="sym-1079926"></a>

## FPropertyEditorToolkit::GetToolkitName

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 33 · prototype

```
FText FPropertyEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079915)

<a id="sym-1079927"></a>

## FPropertyEditorToolkit::GetToolkitToolTipText

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 35 · prototype

```
FText FPropertyEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079916)

<a id="sym-1079928"></a>

## FPropertyEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 37 · prototype

```
FString FPropertyEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079919)

<a id="sym-1079929"></a>

## FPropertyEditorToolkit::GetWorldCentricTabColorScale

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 39 · prototype

```
FLinearColor FPropertyEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079920)

<a id="sym-1079930"></a>

## FPropertyEditorToolkit::IncludeAssetInRestoreOpenAssetsPrompt

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 41 · function

```
bool FPropertyEditorToolkit::IncludeAssetInRestoreOpenAssetsPrompt(UObject * Asset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1079931"></a>

## FPropertyEditorToolkit::IsExposedAsColumn

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 43 · prototype

```
bool FPropertyEditorToolkit::IsExposedAsColumn(const TWeakPtr<IPropertyTreeRow> & Row) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079909)

<a id="sym-1079932"></a>

## FPropertyEditorToolkit::ToggleColumnForProperty

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 45 · prototype

```
void FPropertyEditorToolkit::ToggleColumnForProperty(const TSharedPtr<class FPropertyPath> & PropertyPath)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079906)

<a id="sym-1079933"></a>

## FPropertyEditorToolkit::TableHasCustomColumns

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 47 · prototype

```
bool FPropertyEditorToolkit::TableHasCustomColumns() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079907)

<a id="sym-1079934"></a>

## FPropertyEditorToolkit::IsPrimaryEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 49 · function

```
bool FPropertyEditorToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1079935"></a>

## FPropertyEditorToolkit::OnAssetsSaved

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 51 · prototype

```
void FPropertyEditorToolkit::OnAssetsSaved(const TArray<UObject * > & SavedObjects)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079908)

<a id="sym-1079936"></a>

## FPropertyEditorToolkit::CreateEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 55 · prototype

```
TSharedRef<FPropertyEditorToolkit> FPropertyEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079895)

<a id="sym-1079937"></a>

## FPropertyEditorToolkit::CreateEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 57 · prototype

```
TSharedRef<FPropertyEditorToolkit> FPropertyEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079896)

<a id="sym-1079938"></a>

## FPropertyEditorToolkit::IsFindInContentBrowserButtonVisible

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 63 · function

```
bool FPropertyEditorToolkit::IsFindInContentBrowserButtonVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1079939"></a>

## FPropertyEditorToolkit::FindExistingEditor

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 66 · prototype

```
TSharedPtr<FPropertyEditorToolkit> FPropertyEditorToolkit::FindExistingEditor(UObject * Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079893)

<a id="sym-1079940"></a>

## FPropertyEditorToolkit::Initialize

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 68 · prototype

```
void FPropertyEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079897)

<a id="sym-1079941"></a>

## FPropertyEditorToolkit::CreatePropertyTree

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 70 · prototype

```
void FPropertyEditorToolkit::CreatePropertyTree()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079901)

<a id="sym-1079942"></a>

## FPropertyEditorToolkit::CreatePropertyTable

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 72 · prototype

```
void FPropertyEditorToolkit::CreatePropertyTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079902)

<a id="sym-1079943"></a>

## FPropertyEditorToolkit::CreateGridView

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 74 · prototype

```
void FPropertyEditorToolkit::CreateGridView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1079944"></a>

## FPropertyEditorToolkit::CreateDetailsPanel

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 76 · prototype

```
void FPropertyEditorToolkit::CreateDetailsPanel()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079903)

<a id="sym-1079945"></a>

## FPropertyEditorToolkit::SpawnTab_PropertyTree

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 78 · prototype

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_PropertyTree(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079898)

<a id="sym-1079946"></a>

## FPropertyEditorToolkit::SpawnTab_PropertyTable

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 80 · prototype

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_PropertyTable(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079899)

<a id="sym-1079947"></a>

## FPropertyEditorToolkit::SpawnTab_DetailsPanel

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 82 · prototype

```
TSharedRef<SDockTab> FPropertyEditorToolkit::SpawnTab_DetailsPanel(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079900)

<a id="sym-1079948"></a>

## FPropertyEditorToolkit::GridSelectionChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 84 · prototype

```
void FPropertyEditorToolkit::GridSelectionChanged()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079911)

<a id="sym-1079949"></a>

## FPropertyEditorToolkit::GridRootPathChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 86 · prototype

```
void FPropertyEditorToolkit::GridRootPathChanged()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079912)

<a id="sym-1079950"></a>

## FPropertyEditorToolkit::ConstructTreeColumns

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 88 · prototype

```
void FPropertyEditorToolkit::ConstructTreeColumns(const TSharedRef<class SHeaderRow> & HeaderRow)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079904)

<a id="sym-1079951"></a>

## FPropertyEditorToolkit::ConstructTreeCell

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 90 · prototype

```
TSharedRef<SWidget> FPropertyEditorToolkit::ConstructTreeCell(const FName & ColumnName,const TSharedRef<class IPropertyTreeRow> & Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079905)

<a id="sym-1079952"></a>

## FPropertyEditorToolkit::OnToggleColumnClicked

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 92 · prototype

```
FReply FPropertyEditorToolkit::OnToggleColumnClicked(const TWeakPtr<class IPropertyTreeRow> Row)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079917)

<a id="sym-1079953"></a>

## FPropertyEditorToolkit::GetToggleColumnButtonImageBrush

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 94 · prototype

```
const FSlateBrush * FPropertyEditorToolkit::GetToggleColumnButtonImageBrush(const TWeakPtr<class IPropertyTreeRow> Row) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079918)

<a id="sym-1079954"></a>

## FPropertyEditorToolkit::GetToggleColumnButtonVisibility

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 96 · prototype

```
EVisibility FPropertyEditorToolkit::GetToggleColumnButtonVisibility(const TSharedRef<class IPropertyTreeRow> Row) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1079955"></a>

## FPropertyEditorToolkit::TableColumnsChanged

Source/Editor/PropertyEditor/Private/PropertyEditorToolkit.h, строка 98 · prototype

```
void FPropertyEditorToolkit::TableColumnsChanged()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079910)

<a id="sym-1079956"></a>

## PropertyEditorUtils::GetPropertyOptions

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 13 · function

```
void PropertyEditorUtils::GetPropertyOptions(TArray<UObject * > & InOutContainers,FString & InOutPropertyPath,TArray<TSharedPtr<FString>> & InOutOptions)
```

AST · строки 13–21

```
16 Объявляет — TArray<FString> OptionsStrings;
17 Объявляет — TArray<FText>* NullDisplayNames = nullptr;
18 Вызывает GetPropertyOptions(InOutContainers, InOutPropertyPath, OptionsStrings, NullDisplayNames)
20 Вызывает Algo::Transform(OptionsStrings, InOutOptions, [](const FString& InString) { return MakeShared<FString>(InString); })
```

<a id="sym-1079957"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0102

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 20 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0102(const FString& InString)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — []
20 Возвращает MakeShared<FString>(InString)
```

<a id="sym-1079958"></a>

## PropertyEditorUtils::GetTypeHash

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 28 · function

```
uint32 PropertyEditorUtils::GetTypeHash(const FOptionsData & Data)
```

AST · строки 28–32

```
31 Возвращает HashCombine(GetTypeHash(Data.ValueString), GetTypeHash(Data.DisplayName.ToString()))
```

<a id="sym-1079959"></a>

## PropertyEditorUtils::FOptionsData::operator ==

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 34 · function

```
bool PropertyEditorUtils::FOptionsData::operator ==(const FOptionsData & Other) const
```

AST · строки 34–37

```
36 Возвращает ValueString == Other.ValueString && DisplayName.IdenticalTo(Other.DisplayName, ETextIdenticalModeFlags::LexicalCompareInvariants)
```

<a id="sym-1079960"></a>

## PropertyEditorUtils::FOptionsData::operator !=

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 39 · function

```
bool PropertyEditorUtils::FOptionsData::operator !=(const FOptionsData & Other) const
```

AST с фрагментами · строки 39–42

```
41 Возвращает !(this->operator==(Other))
```

<a id="sym-1079961"></a>

## PropertyEditorUtils::GetPropertyOptions

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 45 · function

```
void PropertyEditorUtils::GetPropertyOptions(TArray<UObject * > & InOutContainers,FString & InOutPropertyPath,TArray<FString> & InOutOptions,TArray<FText> * OutDisplayNames)
```

AST · строки 45–148

```
49 Если (InOutPropertyPath.Contains(TEXT(".")))
51   Вызывает InOutContainers.Empty()
52   Объявляет — UFunction* GetOptionsFunction = FindObject<UFunction>(nullptr, *InOutPropertyPath, EFindObjectFlags::ExactClass);
54   Если (ensureMsgf(GetOptionsFunction && GetOptionsFunction->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("Invalid GetOptions: %s"), *InOutPropertyPath))
56     Объявляет — UObject* GetOptionsCDO = GetOptionsFunction->GetOuterUClass()->GetDefaultObject();
57     Вызывает GetOptionsFunction->GetName(InOutPropertyPath)
58     Вызывает InOutContainers.Add(GetOptionsCDO)
62 Если (InOutContainers.Num() > 0)
64   Объявляет — TArray<FOptionsData> OptionIntersection;
65   Объявляет — TSet<FOptionsData> OptionIntersectionSet;
68   Объявляет — TArray<FOptionsData> LoopOptions;
69   Объявляет — TArray<FString> StringOptions;
70   Объявляет — TArray<FText> DisplayNameOptions;
71   Объявляет — TArray<FName> NameOptions;
72   Объявляет — TArray<FPropertyTextString> StringDisplayNameOptions;
73   Объявляет — TArray<FPropertyTextFName> FNameDisplayNameOptions;
78   Объявляет — bool bUseDisplayNames = true;
80   Перебор — for (UObject* Target : InOutContainers)
82     Вызывает LoopOptions.Empty(LoopOptions.Num())
83     Вызывает StringOptions.Empty(StringOptions.Num())
84     Вызывает DisplayNameOptions.Empty(DisplayNameOptions.Num())
85     Вызывает NameOptions.Empty(NameOptions.Num())
86     Вызывает StringDisplayNameOptions.Empty(StringDisplayNameOptions.Num())
87     Вызывает FNameDisplayNameOptions.Empty(FNameDisplayNameOptions.Num())
89     Объявляет — FEditorScriptExecutionGuard ScriptExecutionGuard;
92     Объявляет — FCachedPropertyPath Path(InOutPropertyPath);
95     Если (PropertyPathHelpers::GetPropertyValue(Target, Path, StringOptions))
97       Вызывает Algo::Transform(StringOptions, LoopOptions, [](const FString& InName) { return FOptionsData{ .ValueString = InName, .DisplayName = FText() }; })
97       Операция — ;
98       Записывает в bUseDisplayNames значение false
101     Иначе
101       Если (PropertyPathHelpers::GetPropertyValue(Target, Path, NameOptions))
103         Вызывает Algo::Transform(NameOptions, LoopOptions, [](const FName& InName) { return FOptionsData{ .ValueString = InName.ToString(), .DisplayName = FText() }; })
103         Операция — ;
104         Записывает в bUseDisplayNames значение false
106       Иначе
106         Если (OutDisplayNames && bUseDisplayNames)
109           Если (PropertyPathHelpers::GetPropertyValue(Target, Path, StringDisplayNameOptions))
111             Вызывает Algo::Transform(StringDisplayNameOptions, LoopOptions, [](const FPropertyTextString& Pair) { return FOptionsData{ .ValueString = Pair.ValueString, .DisplayName = Pair.DisplayName }; })
111             Операция — ;
114           Иначе
114             Если (PropertyPathHelpers::GetPropertyValue(Target, Path, FNameDisplayNameOptions))
116               Вызывает Algo::Transform(FNameDisplayNameOptions, LoopOptions, [](const FPropertyTextFName& Pair) { return FOptionsData{ .ValueString = Pair.ValueString.ToString(), .DisplayName = Pair.DisplayName }; })
116               Операция — ;
122     Если (OptionIntersection.Num() == 0)
124       Записывает в OptionIntersection значение LoopOptions
125       Записывает в OptionIntersectionSet значение TSet<FOptionsData>(LoopOptions)
127     Иначе
129       Объявляет — TSet<FOptionsData> LoopOptionsSet(LoopOptions);
130       Записывает в OptionIntersectionSet значение LoopOptionsSet.Intersect(OptionIntersectionSet)
131       Вызывает OptionIntersection.RemoveAll([&OptionIntersectionSet](const FOptionsData& Option){ return !OptionIntersectionSet.Contains(Option); })
135     Если (OptionIntersection.Num() == 0)
137       Выходит из ближайшего цикла или switch — break;
141   Вызывает Algo::Transform(OptionIntersection, InOutOptions, [](const FOptionsData& Option) { return Option.ValueString; })
142   Если (OutDisplayNames && bUseDisplayNames)
144     Объявляет — TArray<FText>& OutDisplayNamesRef = *OutDisplayNames;
145     Вызывает Algo::Transform(OptionIntersection, OutDisplayNamesRef, [](const FOptionsData& Option) { return Option.DisplayName; })
```

<a id="sym-1079962"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0202

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 97 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0202(const FString& InName)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Возвращает FOptionsData{ .ValueString = InName, .DisplayName = FText() }
```

<a id="sym-1079963"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0302

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 103 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0302(const FName& InName)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает FOptionsData{ .ValueString = InName.ToString(), .DisplayName = FText() }
```

<a id="sym-1079964"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0402

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 111 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0402(const FPropertyTextString& Pair)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает FOptionsData{ .ValueString = Pair.ValueString, .DisplayName = Pair.DisplayName }
```

<a id="sym-1079965"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0502

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 116 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0502(const FPropertyTextFName& Pair)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает FOptionsData{ .ValueString = Pair.ValueString.ToString(), .DisplayName = Pair.DisplayName }
```

<a id="sym-1079966"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0602

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 131 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0602(const FOptionsData& Option)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [&OptionIntersectionSet]
131 Возвращает !OptionIntersectionSet.Contains(Option)
```

<a id="sym-1079967"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0702

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 141 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0702(const FOptionsData& Option)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Возвращает Option.ValueString
```

<a id="sym-1079968"></a>

## PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0802

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 145 · function

```
PropertyEditorUtils::GetPropertyOptions::__anon9b245d8e0802(const FOptionsData& Option)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Возвращает Option.DisplayName
```

<a id="sym-1079969"></a>

## PropertyEditorUtils::GetAllowedAndDisallowedClasses

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 150 · function

```
void PropertyEditorUtils::GetAllowedAndDisallowedClasses(const TArray<UObject * > & ObjectList,const FProperty & MetadataProperty,TArray<const UClass * > & AllowedClasses,TArray<const UClass * > & DisallowedClasses,bool bExactClass,const UClass * ObjectClass)
```

AST · строки 150–257

```
152 Записывает в AllowedClasses значение PropertyCustomizationHelpers::GetClassesFromMetadataString(MetadataProperty.GetOwnerProperty()->GetMetaData("AllowedClasses"))
153 Записывает в DisallowedClasses значение PropertyCustomizationHelpers::GetClassesFromMetadataString(MetadataProperty.GetOwnerProperty()->GetMetaData("DisallowedClasses"))
155 Объявляет — bool bMergeAllowedClasses = !AllowedClasses.IsEmpty();
157 Если (MetadataProperty.GetOwnerProperty()->HasMetaData("GetAllowedClasses"))
159   Объявляет — const FString GetAllowedClassesFunctionName = MetadataProperty.GetOwnerProperty()->GetMetaData("GetAllowedClasses");
160   Если (!GetAllowedClassesFunctionName.IsEmpty())
162     Объявляет — auto GetAllowedClasses = [&bMergeAllowedClasses, &AllowedClasses, &bExactClass, &DisallowedClasses, ObjectClass](UObject* InObject, const UFunction* InGetAllowedClassesFunction)-> bool { DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetAllowedClasses); if (!bMergeAllowedClasses) { AllowedClasses.Append(FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute()); if (AllowedClasses.IsEmpty()) { // No allowed class means all classes are valid return true; } bMergeAllowedClasses = true; } else { TArray<UClass*> MergedClasses = FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute(); if (MergedClasses.IsEmpty()) { // No allowed class means all classes are valid return true; } TArray<const UClass*> CurrentAllowedClassFilters = MoveTemp(AllowedClasses); ensure(AllowedClasses.IsEmpty()); for (const UClass* MergedClass : MergedClasses) { // Keep classes that match both allow list for (const UClass* CurrentClass : CurrentAllowedClassFilters) { if (CurrentClass == MergedClass || (!bExactClass && CurrentClass->IsChildOf(MergedClass))) { AllowedClasses.Add(CurrentClass); break; } if (!bExactClass && MergedClass->IsChildOf(CurrentClass)) { AllowedClasses.Add(MergedClass); break; } } } if (AllowedClasses.IsEmpty()) { // An empty AllowedClasses array means that everything is allowed: in this case, forbid UObject DisallowedClasses.Add(ObjectClass); return false; } } return true; };
214     Если (GetAllowedClassesFunctionName.Contains(TEXT(".")))
216       Объявляет — const UFunction* GetAllowedClassesFunction = FindObject<UFunction>(nullptr, *GetAllowedClassesFunctionName, EFindObjectFlags::ExactClass);
217       Если (ensureMsgf(GetAllowedClassesFunction && GetAllowedClassesFunction->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("Invalid GetAllowedClasses: %s"), *GetAllowedClassesFunctionName))
219         Объявляет — UObject* GetAllowedClassesCDO = GetAllowedClassesFunction->GetOwnerClass()->GetDefaultObject();
220         Вызывает GetAllowedClasses(GetAllowedClassesCDO, GetAllowedClassesFunction)
223     Иначе
226       Перебор — for (UObject* Object : ObjectList)
228         Объявляет — const UFunction* GetAllowedClassesFunction = Object ? Object->FindFunction(*GetAllowedClassesFunctionName) : nullptr;
229         Если (GetAllowedClassesFunction)
231           Если (!GetAllowedClasses(Object, GetAllowedClassesFunction))
233             Завершает вызов без значения
241 Если (MetadataProperty.GetOwnerProperty()->HasMetaData("GetDisallowedClasses"))
243   Объявляет — const FString GetDisallowedClassesFunctionName = MetadataProperty.GetOwnerProperty()->GetMetaData("GetDisallowedClasses");
244   Если (!GetDisallowedClassesFunctionName.IsEmpty())
246     Перебор — for (UObject* Object : ObjectList)
248       Объявляет — const UFunction* GetDisallowedClassesFunction = Object ? Object->FindFunction(*GetDisallowedClassesFunctionName) : nullptr;
249       Если (GetDisallowedClassesFunction)
251         Вызывает DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetDisallowedClasses)
252         Вызывает DisallowedClasses.Append(FGetDisallowedClasses::CreateUFunction(Object, GetDisallowedClassesFunction->GetFName()).Execute())
```

<a id="sym-1079970"></a>

## PropertyEditorUtils::GetAllowedAndDisallowedClasses::__anon9b245d8e0902

Source/Editor/PropertyEditor/Private/PropertyEditorUtils.cpp, строка 163 · function

```
bool PropertyEditorUtils::GetAllowedAndDisallowedClasses::__anon9b245d8e0902(UObject* InObject, const UFunction* InGetAllowedClassesFunction)
```

Лямбда AST · строки 163–211

```
162 Захват лямбды — [&bMergeAllowedClasses, &AllowedClasses, &bExactClass, &DisallowedClasses, ObjectClass]
164 Вызывает DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetAllowedClasses)
165 Если (!bMergeAllowedClasses)
167   Вызывает AllowedClasses.Append(FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute())
168   Если (AllowedClasses.IsEmpty())
171     Возвращает true
173   Записывает в bMergeAllowedClasses значение true
175 Иначе
177   Объявляет — TArray<UClass*> MergedClasses = FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute();
178   Если (MergedClasses.IsEmpty())
181     Возвращает true
184   Объявляет — TArray<const UClass*> CurrentAllowedClassFilters = MoveTemp(AllowedClasses);
185   Вызывает ensure(AllowedClasses.IsEmpty())
186   Перебор — for (const UClass* MergedClass : MergedClasses)
189     Перебор — for (const UClass* CurrentClass : CurrentAllowedClassFilters)
191       Если (CurrentClass == MergedClass || (!bExactClass && CurrentClass->IsChildOf(MergedClass)))
193         Вызывает AllowedClasses.Add(CurrentClass)
194         Выходит из ближайшего цикла или switch — break;
196       Если (!bExactClass && MergedClass->IsChildOf(CurrentClass))
198         Вызывает AllowedClasses.Add(MergedClass)
199         Выходит из ближайшего цикла или switch — break;
203   Если (AllowedClasses.IsEmpty())
206     Вызывает DisallowedClasses.Add(ObjectClass)
207     Возвращает false
210 Возвращает true
```

<a id="sym-1079971"></a>

## ShouldOwnInstance

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 50 · function

```
bool ShouldOwnInstance(const FObjectProperty * ObjectProperty,const FPropertyNode * ParentNode)
```

AST · строки 50–53

```
52 Возвращает ObjectProperty && ParentNode && ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference) && !ParentNode->IsIgnoringInstancedReference()
```

<a id="sym-1079972"></a>

## IsTemplate

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 55 · function

```
bool IsTemplate(UObject * Obj)
```

AST · строки 55–60

```
57 Возвращает Obj && (Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject)))
```

<a id="sym-1079973"></a>

## FPropertyValueImpl::FPropertyValueImpl

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 62 · function

```
FPropertyValueImpl::FPropertyValueImpl(TSharedPtr<FPropertyNode> InPropertyNode,FNotifyHook * InNotifyHook,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 62–69

```
63 Инициализирует — : PropertyNode( InPropertyNode ) , PropertyUtilities( InPropertyUtilities ) , NotifyHook( InNotifyHook ) , bInteractiveChangeInProgress( false ) , InvalidOperationError( nullptr )
68 Пустое тело функции.
```

<a id="sym-1079974"></a>

## FPropertyValueImpl::EnumerateObjectsToModify

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 71 · function

```
void FPropertyValueImpl::EnumerateObjectsToModify(FPropertyNode * InPropertyNode,const EnumerateObjectsToModifyFuncRef & InObjectsToModifyCallback) const
```

AST · строки 71–115

```
78 Объявляет — FComplexPropertyNode* ComplexNode = InPropertyNode->FindComplexParent();
79 Если (ComplexNode)
81   Объявляет — const bool bIsStruct = FComplexPropertyNode::EPT_StandaloneStructure == ComplexNode->GetPropertyType();
82   Объявляет — const int32 NumInstances = ComplexNode->GetInstancesNum();
84   Объявляет — const FObjectPropertyNode* ObjectNode = bIsStruct ? InPropertyNode->FindObjectItemParent() : nullptr;
85   Объявляет — const int32 NumObjectInstances = ObjectNode ? ObjectNode->GetInstancesNum() : 0;
86   Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
88     Объявляет — UObject* Object = nullptr;
89     Объявляет — uint8* StructAddress = nullptr;
90     Если (bIsStruct)
92       Записывает в StructAddress значение ComplexNode->GetMemoryOfInstance(Index)
96       Если (ObjectNode && NumInstances == NumObjectInstances)
98         Записывает в Object значение ObjectNode->GetInstanceAsUObject(Index).Get()
101     Иначе
103       Записывает в Object значение ComplexNode->GetInstanceAsUObject(Index).Get()
104       Записывает в StructAddress значение InPropertyNode->GetStartAddressFromObject(Object)
107     Объявляет — uint8* BaseAddress = InPropertyNode->GetValueBaseAddress(StructAddress, InPropertyNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData), bIsStruct);
109     Если (!InObjectsToModifyCallback(FObjectBaseAddress(Object, StructAddress, BaseAddress, bIsStruct), Index, NumInstances))
111       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1079975"></a>

## FPropertyValueImpl::GetObjectsToModify

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 117 · function

```
void FPropertyValueImpl::GetObjectsToModify(TArray<FObjectBaseAddress> & ObjectsToModify,FPropertyNode * InPropertyNode) const
```

AST · строки 117–128

```
119 Вызывает EnumerateObjectsToModify(InPropertyNode, [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects) -> bool { if (ObjectIndex == 0) { ObjectsToModify.Reserve(ObjectsToModify.Num() + NumObjects); } ObjectsToModify.Add(ObjectToModify); return true; })
```

<a id="sym-1079976"></a>

## FPropertyValueImpl::GetObjectsToModify::__anonfdc755b40102

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 120 · function

```
bool FPropertyValueImpl::GetObjectsToModify::__anonfdc755b40102(const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [&]
121 Если (ObjectIndex == 0)
123   Вызывает ObjectsToModify.Reserve(ObjectsToModify.Num() + NumObjects)
125 Вызывает ObjectsToModify.Add(ObjectToModify)
126 Возвращает true
```

<a id="sym-1079977"></a>

## FPropertyValueImpl::GetValueData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 130 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueData(void * & OutAddress) const
```

AST · строки 130–159

```
132 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Fail;
133 Записывает в OutAddress значение nullptr
134 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
135 Если (PropertyNodePin.IsValid())
137   Объявляет — uint8* ValueAddress = nullptr;
138   Объявляет — FReadAddressList ReadAddresses;
139   Объявляет — bool bAllValuesTheSame = PropertyNodePin->GetReadAddress( !!PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false, true );
141   Если ( (ReadAddresses.Num() > 0 && bAllValuesTheSame) || ReadAddresses.Num() == 1 )
143     Записывает в ValueAddress значение ReadAddresses.GetAddress(0)
144     Объявляет — const FProperty* Property = PropertyNodePin->GetProperty();
145     Если (ValueAddress && Property)
147       Объявляет — const int32 Index = 0;
148       Записывает в OutAddress значение ValueAddress + Index * Property->GetElementSize()
149       Записывает в Res значение FPropertyAccess::Success
152   Иначе
152     Если (ReadAddresses.Num() > 1)
154       Записывает в Res значение FPropertyAccess::MultipleValues
158 Возвращает Res
```

<a id="sym-1079978"></a>

## FPropertyValueImpl::GetValueEditStack

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 161 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueEditStack(FPropertyNodeEditStack & OutStack) const
```

AST · строки 161–172

```
163 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Fail;
165 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
166 Если (PropertyNodePin.IsValid())
168   Записывает в Res значение PropertyNodePin->GetSingleEditStack(OutStack)
171 Возвращает Res
```

<a id="sym-1079979"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 174 · function

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 174–184

```
176 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
177 Если ( PropertyNodePin.IsValid() && !PropertyNodePin->IsEditConst() )
179   Возвращает ImportText( InValue, PropertyNodePin.Get(), Flags )
183 Возвращает FPropertyAccess::Fail
```

<a id="sym-1079980"></a>

## FPropertyValueImpl::GetPropertyValueArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 186 · function

```
FString FPropertyValueImpl::GetPropertyValueArray() const
```

AST · строки 186–232

```
188 Объявляет — FString String;
189 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
190 Если ( PropertyNodePin.IsValid() )
192   Объявляет — FReadAddressList ReadAddresses;
194   Объявляет — bool bSingleValue = PropertyNodePin->GetReadAddress( !!PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false );
196   Если ( bSingleValue )
198     Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
199     Если ( NodeProperty != nullptr )
201       Объявляет — uint8* Addr = ReadAddresses.GetAddress(0);
202       Если ( Addr )
204         Если ( FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NodeProperty) )
206           Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
207           Записывает в String значение FString::Printf( TEXT("%%(%d)"), ArrayHelper.Num() )
209         Иначе
209           Если ( CastField<FSetProperty>(NodeProperty) != nullptr )
211             Записывает в String значение FString::Printf( TEXT("%%(%d)"), FScriptSetHelper::Num(Addr) )
213           Иначе
213             Если (FMapProperty* MapProperty = CastField<FMapProperty>(NodeProperty))
215               Объявляет — FScriptMapHelper MapHelper(MapProperty, Addr);
216               Записывает в String значение FString::Printf(TEXT("%%(%d)"), MapHelper.Num())
218             Иначе
220               Записывает в String значение FString::Printf( TEXT("%%[%d]"), NodeProperty->ArrayDim )
225   Иначе
227     Записывает в String значение NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values").ToString()
231 Возвращает String
```

<a id="sym-1079981"></a>

## LogAmbiguousArrayIndexWarning

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 234 · function

```
void LogAmbiguousArrayIndexWarning(const FPropertyNode * PropertyNode,const FString & CompetingName)
```

AST · строки 234–247

```
236 Объявляет — FString LogMessage = TEXT("Found multiple properties in a property change chain with matching names but mismatched indices:\n");
237 Цикл — for (const FPropertyNode* IterationNode = PropertyNode; (IterationNode != nullptr); IterationNode = IterationNode->GetParentNode())
239   Объявляет — const FProperty* Property = IterationNode->GetProperty();
240   Если (Property->GetName() == CompetingName && IterationNode->GetArrayIndex() != INDEX_NONE)
242     Обновляет LogMessage операцией += с FString::Format(TEXT(" - '{0}'\n"), { IterationNode->GetPropertyPath()})
245 Обновляет LogMessage операцией += с TEXT("This causes ambiguity in the property change notifications!")
246 Вызывает UE_LOGF(LogPropertyNode, Warning, "%ls", *LogMessage)
```

<a id="sym-1079982"></a>

## FPropertyValueImpl::GenerateArrayIndexMapToObjectNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 250 · function

```
void FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(TMap<FString,int32> & OutArrayIndexMap,FPropertyNode * PropertyNode)
```

AST · строки 250–295

```
252 Если ( PropertyNode )
254   Вызывает OutArrayIndexMap.Empty()
255   Цикл — for (FPropertyNode* IterationNode = PropertyNode; (IterationNode != nullptr); IterationNode = IterationNode->GetParentNode())
257     Объявляет — FProperty* Property = IterationNode->GetProperty();
258     Если (Property)
260       Объявляет — int32 NodeIndex = IterationNode->GetArrayIndex();
261       Если (int32* FoundIndex = OutArrayIndexMap.Find(Property->GetName()); FoundIndex)
263         Если (*FoundIndex != INDEX_NONE && NodeIndex != INDEX_NONE && *FoundIndex != NodeIndex)
280           Вызывает LogAmbiguousArrayIndexWarning(PropertyNode, Property->GetName())
283         Если (*FoundIndex == INDEX_NONE)
285           Записывает в *FoundIndex значение NodeIndex
288       Иначе
290         Вызывает OutArrayIndexMap.Add(Property->GetName(), IterationNode->GetArrayIndex())
```

<a id="sym-1079983"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 297 · function

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const FString & InValue,FPropertyNode * InPropertyNode,EPropertyValueSetFlags::Type Flags)
```

AST · строки 297–318

```
299 Объявляет — TArray<FObjectBaseAddress> ObjectsToModify;
300 Вызывает GetObjectsToModify(ObjectsToModify, InPropertyNode)
302 Объявляет — TArray<FString> Values;
303 Перебор — for (const FObjectBaseAddress& BaseAddress : ObjectsToModify)
305   Если (BaseAddress.BaseAddress)
307     Вызывает Values.Add(InValue)
311 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
312 Если (Values.Num() > 0)
314   Записывает в Result значение ImportText(ObjectsToModify, Values, InPropertyNode, Flags)
317 Возвращает Result
```

<a id="sym-1079984"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 320 · function

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const TArray<FObjectBaseAddress> & InObjects,const TArray<FString> & InValues,FPropertyNode * InPropertyNode,EPropertyValueSetFlags::Type Flags)
```

AST с фрагментами · строки 320–702

```
322 Вызывает check(InPropertyNode)
323 Объявляет — FProperty* NodeProperty = InPropertyNode->GetProperty();
325 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Success;
327 Если ( !NodeProperty )
330   Записывает в Result значение FPropertyAccess::Fail
332 Иначе
332   Если ( NodeProperty->IsA<FObjectProperty>() || NodeProperty->IsA<FNameProperty>() )
335     Перебор — for (const FString& Value : InValues)
337       Если (Value.Len() >= NAME_SIZE)
339         Записывает в Result значение FPropertyAccess::Fail
340         Выходит из ближайшего цикла или switch — break;
345 Если ( Result != FPropertyAccess::Fail )
347   Объявляет — UWorld* OldGWorld = nullptr;
349   Объявляет — bool bIsGameWorld = false;
352   Объявляет — UObject* FirstObject = InObjects[0].Object;
353   Если (UPackage* ObjectPackage = (FirstObject ? FirstObject->GetOutermost() : nullptr))
355     Объявляет — const bool bIsPIEPackage = ObjectPackage->HasAnyPackageFlags(PKG_PlayInEditor);
356     Если (GUnrealEd && GUnrealEd->PlayWorld && bIsPIEPackage && !GIsPlayInEditorWorld)
358       Записывает в OldGWorld значение SetPlayInEditorWorld(GUnrealEd->PlayWorld)
359       Записывает в bIsGameWorld значение true
365   Объявляет — bool bNotifiedPreChange = false;
366   Объявляет — UObject *NotifiedObj = nullptr;
367   Объявляет — TArray< TMap<FString,int32> > ArrayIndicesPerObject;
369   Объявляет — const bool bTransactable = (Flags & EPropertyValueSetFlags::NotTransactable) == 0;
370   Объявляет — const bool bFinished = ( Flags & EPropertyValueSetFlags::InteractiveChange) == 0;
372   Объявляет — EPropertyChangeType::Type ChangeEventFlags = bFinished ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive;
373   Если (Flags & EPropertyValueSetFlags::ResetToDefault)
375     Записывает в ChangeEventFlags значение ChangeEventFlags | EPropertyChangeType::ResetToDefault
379   Объявляет — TArray<const UObject*> TopLevelObjects;
380   Вызывает TopLevelObjects.Reserve(InObjects.Num())
382   Цикл — for (int32 ObjectIndex = 0 ; ObjectIndex < InObjects.Num() ; ++ObjectIndex)
384     Объявляет — const FObjectBaseAddress& Cur = InObjects[ObjectIndex];
385     Если (Cur.BaseAddress == nullptr)
388       Записывает в Result значение FPropertyAccess::Fail
389       Выходит из ближайшего цикла или switch — break;
392     Объявляет — UObject* CurObject = Cur.Object;
394     Если (CurObject)
396       Вызывает TopLevelObjects.Add(CurObject)
399     Объявляет — const FString& NewValue = InValues[ObjectIndex];
402     Объявляет — FString PreviousValue;
403     Вызывает FPropertyTextUtilities::PropertyToTextHelper(PreviousValue, InPropertyNode, NodeProperty, Cur, PPF_ForDiff)
406     Объявляет — FString PreviousContainerValue;
408     Объявляет — FPropertyNode* ParentNode = InPropertyNode->GetParentNode();
409     Объявляет — FProperty* Property = ParentNode ? ParentNode->GetProperty() : nullptr;
411     Объявляет — const bool bIsSparseClassData = InPropertyNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
412     Объявляет — const bool bIsStruct = Cur.bIsStruct;
414     Объявляет — bool bIsInContainer = false;
416     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
418       Записывает в bIsInContainer значение (ArrayProperty->Inner == NodeProperty)
420     Иначе
420       Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
423         Записывает в bIsInContainer значение SetProperty->ElementProp == NodeProperty
425         Если (bIsInContainer)
427           Объявляет — uint8* ValueBaseAddress = ParentNode->GetValueBaseAddress(Cur.StructAddress, bIsSparseClassData, bIsStruct);
438           Объявляет — static auto HasElement = [](const FScriptSetHelper& Helper, void* InBaseAddress, const FString& InElementValue) { FProperty* ElementProp = Helper.GetElementProperty(); void* TempElementStorage = ElementProp->AllocateAndInitializeValue(); ON_SCOPE_EXIT { ElementProp->DestroyAndFreeValue(TempElementStorage); }; for (FScriptSetHelper::FIterator It(Helper); It; ++It) { const uint8* Element = Helper.GetElementPtr(It); if (Element != InBaseAddress && ElementProp->ImportText_Direct(*InElementValue, TempElementStorage, nullptr, 0) && ElementProp->Identical(Element, TempElementStorage)) { return true; } } return false; };
461           Объявляет — FScriptSetHelper SetHelper(SetProperty, ValueBaseAddress);
462           Если (HasElement(SetHelper, Cur.BaseAddress, NewValue) && (Flags & EPropertyValueSetFlags::InteractiveChange) == 0)
466             Вызывает ShowInvalidOperationError(LOCTEXT("DuplicateSetElement", "Duplicate elements are not allowed in Set properties."))
468             Возвращает FPropertyAccess::Fail
472       Иначе
472         Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
474           Записывает в bIsInContainer значение MapProperty->KeyProp == NodeProperty
476           Если (bIsInContainer)
478             Объявляет — uint8* ValueBaseAddress = ParentNode->GetValueBaseAddress(Cur.StructAddress, bIsSparseClassData, bIsStruct);
489             Объявляет — static auto HasKey = [](const FScriptMapHelper& Helper, void* InBaseAddress, const FString& InKeyValue) { FProperty* KeyProp = Helper.GetKeyProperty(); void* TempKeyStorage = KeyProp->AllocateAndInitializeValue(); ON_SCOPE_EXIT { KeyProp->DestroyAndFreeValue(TempKeyStorage); }; for (FScriptMapHelper::FIterator It(Helper); It; ++It) { const uint8* PairPtr = Helper.GetPairPtr(It); const uint8* KeyPtr = KeyProp->ContainerPtrToValuePtr<const uint8>(PairPtr); if (KeyPtr != InBaseAddress && KeyProp->ImportText_Direct(*InKeyValue, TempKeyStorage, nullptr, 0) && KeyProp->Identical(KeyPtr, TempKeyStorage)) { return true; } } return false; };
513             Объявляет — FScriptMapHelper MapHelper(MapProperty, ValueBaseAddress);
514             Если (HasKey(MapHelper, Cur.BaseAddress, NewValue) && (Flags & EPropertyValueSetFlags::InteractiveChange) == 0)
518               Вызывает ShowInvalidOperationError(LOCTEXT("DuplicateMapKey", "Duplicate keys are not allowed in Map properties."))
520               Возвращает FPropertyAccess::Fail
523           Иначе
525             Записывает в bIsInContainer значение MapProperty->ValueProp == NodeProperty
529     Если (bIsInContainer)
531       Объявляет — uint8* Addr = ParentNode->GetValueBaseAddress(Cur.StructAddress, bIsSparseClassData, bIsStruct);
532       Вызывает Property->ExportText_Direct(PreviousContainerValue, Addr, Addr, nullptr, 0)
536     Вызывает ArrayIndicesPerObject.Add(TMap<FString,int32>())
537     Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[ObjectIndex], InPropertyNode)
543     Если (!bNotifiedPreChange && (FCString::Strcmp(*NewValue.TrimQuotes(), *PreviousValue) != 0 || (bFinished && bInteractiveChangeInProgress)))
547       Записывает в bNotifiedPreChange значение true
548       Записывает в NotifiedObj значение CurObject
550       Если (!bInteractiveChangeInProgress)
553         Если (GEditor && bTransactable)
557           Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "EditPropertyTransaction", "Edit {0}"), InPropertyNode->GetDisplayName()), nullptr)
561       Вызывает InPropertyNode->NotifyPreChange(NodeProperty, NotifyHook)
563       Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
565         Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(NodeProperty, ChangeEventFlags, MakeArrayView(TopLevelObjects));
566         Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
567         Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
570       Записывает в bInteractiveChangeInProgress значение (Flags & EPropertyValueSetFlags::InteractiveChange) != 0
573     Объявляет — const bool bWasSetOptional = !!(PropertyEditorHelpers::IsOptionalProperty(*InPropertyNode) && InPropertyNode->GetNumChildNodes());
576     Объявляет — EPropertyPortFlags PortFlags = (Flags & EPropertyValueSetFlags::InstanceObjects) != 0 ? PPF_InstanceSubobjects : PPF_None;
577     Вызывает FPropertyTextUtilities::TextToPropertyHelper(*NewValue, InPropertyNode, NodeProperty, Cur, PortFlags)
579     Если (Flags & EPropertyValueSetFlags::ResetToDefault)
581       Если (CurObject)
583         Объявляет — UObject* Archetype = FPropertyNode::GetArchetype(CurObject);
584         Если (Archetype)
586           Объявляет — TSharedRef< FPropertyPath > PropertyPath = FPropertyNode::CreatePropertyPath(InPropertyNode->AsShared());
588           Объявляет — const TArray<UE::FPropertyPathName> PathNames = PropertyPath->ToPropertyPathName();
590           Цикл — for (int32 i = 0; i < PathNames.Num(); i++)
592             Объявляет — const UE::FPropertyPathName& PathName = PathNames[i];
594             Объявляет — const UE::FPropertyValueInContainer ArchetypeValue = UE::TryResolvePropertyPath(PathName, Archetype);
595             Объявляет — const UE::FPropertyValueInContainer CurrObjValue = UE::TryResolvePropertyPath(PathName, CurObject);
597             Если (CurrObjValue && !CurrObjValue.IsDynamicContainerElement())
599               Если (ArchetypeValue && !ArchetypeValue.IsDynamicContainerElement())
601                 Объявляет — bool bWasSet = UE::FInitializedPropertyValueState(ArchetypeValue.Struct, ArchetypeValue.Container).IsSet(ArchetypeValue.Property, ArchetypeValue.ArrayIndex);
602                 Вызывает UE::FInitializedPropertyValueState(CurrObjValue.Struct, CurrObjValue.Container).SetTo(bWasSet, CurrObjValue.Property, CurrObjValue.ArrayIndex)
604               Иначе
606                 Вызывает UE::FInitializedPropertyValueState(CurrObjValue.Struct, CurrObjValue.Container).Clear(CurrObjValue.Property, CurrObjValue.ArrayIndex)
611       Операция — ;
616     Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(NodeProperty))
618       Если (bWasSetOptional != OptionalProperty->IsSet(Cur.BaseAddress))
620         Вызывает InPropertyNode->RequestRebuildChildren()
625     Объявляет — FString ValueAfterImport;
626     Вызывает FPropertyTextUtilities::PropertyToTextHelper(ValueAfterImport, InPropertyNode, NodeProperty, Cur, PPF_ForDiff)
628     Если (CurObject)
630       Если ((CurObject->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (CurObject->HasAnyFlags(RF_DefaultSubObject) && CurObject->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))) && !bIsGameWorld)
636         Если (!FOverridableManager::Get().IsEnabled(CurObject))
638           Вызывает InPropertyNode->PropagatePropertyChange(CurObject, *NewValue, PreviousContainerValue.IsEmpty() ? PreviousValue : PreviousContainerValue)
644     Если (FCString::Strcmp(*PreviousValue, *ValueAfterImport) != 0)
646       Если (CurObject && !InPropertyNode->ShouldSkipSerialization())
648         Вызывает CurObject->MarkPackageDirty()
652       Если (NodeProperty->GetOwner<FMapProperty>())
654         Объявляет — uint8* Addr = InPropertyNode->GetParentNode()->GetValueBaseAddress(Cur.StructAddress, bIsSparseClassData, bIsStruct);
655         Объявляет — FScriptMapHelper MapHelper(NodeProperty->GetOwner<FMapProperty>(), Addr);
656         Вызывает MapHelper.Rehash()
658       Иначе
658         Если (NodeProperty->GetOwner<FSetProperty>())
660           Объявляет — uint8* Addr = InPropertyNode->GetParentNode()->GetValueBaseAddress(Cur.StructAddress, bIsSparseClassData, bIsStruct);
661           Объявляет — FScriptSetHelper SetHelper(NodeProperty->GetOwner<FSetProperty>(), Addr);
662           Вызывает SetHelper.Rehash()
667   Объявляет — FPropertyChangedEvent ChangeEvent(NodeProperty, ChangeEventFlags, MakeArrayView(TopLevelObjects));
668   Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
671   Если (bNotifiedPreChange)
674     Вызывает InPropertyNode->NotifyPostChange( ChangeEvent, NotifyHook )
676     Если (bFinished)
678       Записывает в bInteractiveChangeInProgress значение false
680       Если (bTransactable)
683         Вызывает GEditor->EndTransaction()
688   Если (OldGWorld)
691     Вызывает RestoreEditorWorld( OldGWorld )
694   Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
696     Вызывает InPropertyNode->FixPropertiesInEvent(ChangeEvent)
697     Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
701 Возвращает Result
```

<a id="sym-1079985"></a>

## FPropertyValueImpl::ImportText::__anonfdc755b40202

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 439 · function

```
FPropertyValueImpl::ImportText::__anonfdc755b40202(const FScriptSetHelper& Helper, void* InBaseAddress, const FString& InElementValue)
```

Лямбда AST с фрагментами · строки 439–459

```
438 Захват лямбды — []
440 Объявляет — FProperty* ElementProp = Helper.GetElementProperty();
442 Объявляет — void* TempElementStorage = ElementProp->AllocateAndInitializeValue();
443 Операция — ON_SCOPE_EXIT { ElementProp->DestroyAndFreeValue(TempElementStorage); }
448 Цикл — for (FScriptSetHelper::FIterator It(Helper); It; ++It)
450   Объявляет — const uint8* Element = Helper.GetElementPtr(It);
452   Если (Element != InBaseAddress && ElementProp->ImportText_Direct(*InElementValue, TempElementStorage, nullptr, 0) && ElementProp->Identical(Element, TempElementStorage))
454     Возвращает true
458 Возвращает false
```

<a id="sym-1079986"></a>

## FPropertyValueImpl::ImportText::__anonfdc755b40302

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 490 · function

```
FPropertyValueImpl::ImportText::__anonfdc755b40302(const FScriptMapHelper& Helper, void* InBaseAddress, const FString& InKeyValue)
```

Лямбда AST с фрагментами · строки 490–511

```
489 Захват лямбды — []
491 Объявляет — FProperty* KeyProp = Helper.GetKeyProperty();
493 Объявляет — void* TempKeyStorage = KeyProp->AllocateAndInitializeValue();
494 Операция — ON_SCOPE_EXIT { KeyProp->DestroyAndFreeValue(TempKeyStorage); }
499 Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
501   Объявляет — const uint8* PairPtr = Helper.GetPairPtr(It);
502   Объявляет — const uint8* KeyPtr = KeyProp->ContainerPtrToValuePtr<const uint8>(PairPtr);
504   Если (KeyPtr != InBaseAddress && KeyProp->ImportText_Direct(*InKeyValue, TempKeyStorage, nullptr, 0) && KeyProp->Identical(KeyPtr, TempKeyStorage))
506     Возвращает true
510 Возвращает false
```

<a id="sym-1079987"></a>

## FPropertyValueImpl::EnumerateRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 704 · function

```
void FPropertyValueImpl::EnumerateRawData(const IPropertyHandle::EnumerateRawDataFuncRef & InRawDataCallback)
```

AST · строки 704–710

```
706 Вызывает EnumerateObjectsToModify(PropertyNode.Pin().Get(), [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects) -> bool { return InRawDataCallback(ObjectToModify.BaseAddress, ObjectIndex, NumObjects); })
```

<a id="sym-1079988"></a>

## FPropertyValueImpl::EnumerateRawData::__anonfdc755b40402

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 707 · function

```
bool FPropertyValueImpl::EnumerateRawData::__anonfdc755b40402(const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — [&]
708 Возвращает InRawDataCallback(ObjectToModify.BaseAddress, ObjectIndex, NumObjects)
```

<a id="sym-1079989"></a>

## FPropertyValueImpl::EnumerateConstRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 712 · function

```
void FPropertyValueImpl::EnumerateConstRawData(const IPropertyHandle::EnumerateConstRawDataFuncRef & InRawDataCallback) const
```

AST · строки 712–718

```
714 Вызывает EnumerateObjectsToModify(PropertyNode.Pin().Get(), [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects) -> bool { return InRawDataCallback(ObjectToModify.BaseAddress, ObjectIndex, NumObjects); })
```

<a id="sym-1079990"></a>

## FPropertyValueImpl::EnumerateConstRawData::__anonfdc755b40502

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 715 · function

```
bool FPropertyValueImpl::EnumerateConstRawData::__anonfdc755b40502(const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — [&]
716 Возвращает InRawDataCallback(ObjectToModify.BaseAddress, ObjectIndex, NumObjects)
```

<a id="sym-1079991"></a>

## FPropertyValueImpl::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 720 · function

```
void FPropertyValueImpl::AccessRawData(TArray<void * > & RawData)
```

AST · строки 720–732

```
722 Вызывает RawData.Empty()
723 Вызывает EnumerateObjectsToModify(PropertyNode.Pin().Get(), [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects) -> bool { if (ObjectIndex == 0) { RawData.Reserve(NumObjects); } RawData.Add(ObjectToModify.BaseAddress); return true; })
```

<a id="sym-1079992"></a>

## FPropertyValueImpl::AccessRawData::__anonfdc755b40602

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 724 · function

```
bool FPropertyValueImpl::AccessRawData::__anonfdc755b40602(const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 724–731

```
723 Захват лямбды — [&]
725 Если (ObjectIndex == 0)
727   Вызывает RawData.Reserve(NumObjects)
729 Вызывает RawData.Add(ObjectToModify.BaseAddress)
730 Возвращает true
```

<a id="sym-1079993"></a>

## FPropertyValueImpl::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 734 · function

```
void FPropertyValueImpl::AccessRawData(TArray<const void * > & RawData) const
```

AST · строки 734–746

```
736 Вызывает RawData.Empty()
737 Вызывает EnumerateObjectsToModify(PropertyNode.Pin().Get(), [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects) -> bool { if (ObjectIndex == 0) { RawData.Reserve(NumObjects); } RawData.Add(ObjectToModify.BaseAddress); return true; })
```

<a id="sym-1079994"></a>

## FPropertyValueImpl::AccessRawData::__anonfdc755b40702

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 738 · function

```
bool FPropertyValueImpl::AccessRawData::__anonfdc755b40702(const FObjectBaseAddress& ObjectToModify, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 738–745

```
737 Захват лямбды — [&]
739 Если (ObjectIndex == 0)
741   Вызывает RawData.Reserve(NumObjects)
743 Вызывает RawData.Add(ObjectToModify.BaseAddress)
744 Возвращает true
```

<a id="sym-1079995"></a>

## FPropertyValueImpl::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 748 · function

```
void FPropertyValueImpl::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

AST · строки 748–754

```
750 Если ( PropertyNode.IsValid() )
752   Вызывает PropertyNode.Pin()->OnPropertyValueChanged().Add( InOnPropertyValueChanged )
```

<a id="sym-1079996"></a>

## FPropertyValueImpl::SetOnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 756 · function

```
void FPropertyValueImpl::SetOnPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

AST · строки 756–762

```
758 Если ( PropertyNode.IsValid() )
760   Вызывает PropertyNode.Pin()->OnPropertyValueChangedWithData().Add(InOnPropertyValueChanged)
```

<a id="sym-1079997"></a>

## FPropertyValueImpl::SetOnChildPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 764 · function

```
void FPropertyValueImpl::SetOnChildPropertyValueChanged(const FSimpleDelegate & InOnChildPropertyValueChanged)
```

AST · строки 764–770

```
766 Если ( PropertyNode.IsValid() )
768   Вызывает PropertyNode.Pin()->OnChildPropertyValueChanged().Add( InOnChildPropertyValueChanged )
```

<a id="sym-1079998"></a>

## FPropertyValueImpl::SetOnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 772 · function

```
void FPropertyValueImpl::SetOnChildPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnChildPropertyValueChanged)
```

AST · строки 772–778

```
774 Если ( PropertyNode.IsValid() )
776   Вызывает PropertyNode.Pin()->OnChildPropertyValueChangedWithData().Add( InOnChildPropertyValueChanged )
```

<a id="sym-1079999"></a>

## FPropertyValueImpl::SetOnPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 780 · function

```
void FPropertyValueImpl::SetOnPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

AST · строки 780–786

```
782 Если (PropertyNode.IsValid())
784   Вызывает PropertyNode.Pin()->OnPropertyValuePreChange().Add(InOnPropertyValuePreChange)
```

<a id="sym-1080000"></a>

## FPropertyValueImpl::SetOnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 788 · function

```
void FPropertyValueImpl::SetOnChildPropertyValuePreChange(const FSimpleDelegate & InOnChildPropertyValuePreChange)
```

AST · строки 788–794

```
790 Если (PropertyNode.IsValid())
792   Вызывает PropertyNode.Pin()->OnChildPropertyValuePreChange().Add(InOnChildPropertyValuePreChange)
```

